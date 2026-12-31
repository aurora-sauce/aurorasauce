// 📌 生成コード: src/asl/_evaluator_numeric_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_numeric_expansion() {
    g_set("_evaluator_numeric_expansion.math", py_module_of("math"));
    g_set("_evaluator_numeric_expansion.Decimal", py_attr(&py_module_of("decimal"), "Decimal"));
    g_set("_evaluator_numeric_expansion._MASK64", py_load_global(&g_get("_evaluator_common._MASK64"), "_MASK64"));
    g_set("_evaluator_numeric_expansion.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t266_class = py_make_class("_NumericExpansionMixin", vec![], vec![("_integer_percent5_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_percent"), v_str("percent_of_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_percent")))) {
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_left, "left"), &v_int(100)));
    } else {
        cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_result, py_bin_op("/", &py_bin_op("*", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &v_int(100)));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_fractions"), v_str("multiply_fractions")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_numbers, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_index = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_values, "values")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_index, t5_unpack[0].clone());
        cell_store(&v_value, t5_unpack[1].clone());
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " つ目"]))]));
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
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_fractions")))) {
        cell_store(&v_numerator, py_bin_op("+", &py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")), &py_bin_op("*", &cell_load(&v_second_numerator, "second_numerator"), &cell_load(&v_first_denominator, "first_denominator"))));
        cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")));
    } else {
        cell_store(&v_numerator, py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_numerator, "second_numerator")));
        cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")));
    }
    cell_store(&v_divisor, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd", &[cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
    cell_store(&v_numerator, py_aug_assign("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")));
    cell_store(&v_denominator, py_aug_assign("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor")));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        cell_store(&v_numerator, py_unary("-", &cell_load(&v_numerator, "numerator")));
        cell_store(&v_denominator, py_unary("-", &cell_load(&v_denominator, "denominator")));
    }
    return v_list(vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]);
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_fibonacci_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    let t8_iter = py_iterate(&v_tuple(vec![py_bin_op("+", &py_bin_op("*", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &cell_load(&v_value, "value")), &v_int(4)), py_bin_op("-", &py_bin_op("*", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &cell_load(&v_value, "value")), &v_int(4))]));
    loop {
        let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
        cell_store(&v_candidate, t10_item);
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_candidate, "candidate"), &v_int(0)))) {
            cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[cell_load(&v_candidate, "candidate")]));
            if py_truthy(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &cell_load(&v_candidate, "candidate")))) {
                return v_bool(true);
            }
        }
    }
    return v_bool(false);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_harshad_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    return v_bool(py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &py_call_no_kw(&py_builtin("sum"), &[{ let v_value = v_value.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t11_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t11_pull = t11_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t12_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t12_item) = t12_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t12_item);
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
} }])), &v_int(0)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_armstrong_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    cell_store(&v_digits, py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")]));
    cell_store(&v_power, py_call_no_kw(&py_builtin("len"), &[cell_load(&v_digits, "digits")]));
    return v_bool(py_eq(&py_call_no_kw(&py_builtin("sum"), &[{ let v_digits = v_digits.clone(); let v_power = v_power.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t13_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t13_pull = t13_pull.clone(); let v_digits = v_digits.clone(); let v_power = v_power.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t14_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t14_item) = t14_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t14_item);
                return Some(py_bin_op("**", &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digit, "digit")]), &cell_load(&v_power, "power")));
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
} }]), &cell_load(&v_value, "value")));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_squarefree")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_squarefree の値は絶対値が 1000000000000 以下で書いてください"]))]));
    }
    cell_store(&v_rest, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
            if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
                return v_bool(false);
            }
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
    }
    return v_bool(true);
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("fibonacci_number")), v_int(10000)), (Some(v_str("catalan_number")), v_int(1000)), (Some(v_str("double_factorial")), v_int(1000)), (Some(v_str("primorial")), v_int(100)), (Some(v_str("partition_count")), v_int(500))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t16_cmp = v_int(0);
    let mut t17_cmp_result = true;
    let t18_cmp = if t17_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t17_cmp_result && !py_compare_op("<=", &t16_cmp, &t18_cmp) { t17_cmp_result = false; }
    let t19_cmp = if t17_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t17_cmp_result && !py_compare_op("<=", &t18_cmp, &t19_cmp) { t17_cmp_result = false; }
    v_bool(t17_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fibonacci_number")))) {
    let t20_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(1)]), 2);
    cell_store(&v_previous, t20_unpack[0].clone());
    cell_store(&v_current, t20_unpack[1].clone());
    let t21_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t23_item) = py_iter_next(&t21_iter) else { break; };
        cell_store(&v__, t23_item);
        let t24_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_previous, "previous"), &cell_load(&v_current, "current"))]), 2);
        cell_store(&v_previous, t24_unpack[0].clone());
        cell_store(&v_current, t24_unpack[1].clone());
    }
    return cell_load(&v_previous, "previous");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("catalan_number")))) {
    return py_bin_op("//", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "comb", &[py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), cell_load(&v_value, "value")]), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("double_factorial")))) {
    cell_store(&v_result, v_int(1));
    let t25_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value"), v_int(1), py_unary("-", &v_int(2))]));
    loop {
        let Some(t27_item) = py_iter_next(&t25_iter) else { break; };
        cell_store(&v_factor, t27_item);
        cell_store(&v_result, py_aug_assign("*", &cell_load(&v_result, "result"), &cell_load(&v_factor, "factor")));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("primorial")))) {
    cell_store(&v_result, v_int(1));
    let t28_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(2), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
    loop {
        let Some(t30_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_candidate, t30_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_prime", &[cell_load(&v_candidate, "candidate")])) {
            cell_store(&v_result, py_aug_assign("*", &cell_load(&v_result, "result"), &cell_load(&v_candidate, "candidate")));
        }
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_counts, py_bin_op("*", &v_list(vec![v_int(0)]), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))));
py_set_item(&cell_load(&v_counts, "counts"), &v_int(0), &v_int(1));
let t31_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
loop {
    let Some(t33_item) = py_iter_next(&t31_iter) else { break; };
    cell_store(&v_part, t33_item);
    let t34_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_part, "part"), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
    loop {
        let Some(t36_item) = py_iter_next(&t34_iter) else { break; };
        cell_store(&v_total, t36_item);
        let t37_obj = cell_load(&v_counts, "counts");
        let t38_idx = cell_load(&v_total, "total");
        py_set_item(&t37_obj, &t38_idx, &py_aug_assign("+", &py_subscript(&t37_obj, &t38_idx), &py_subscript(&cell_load(&v_counts, "counts"), &py_bin_op("-", &cell_load(&v_total, "total"), &cell_load(&v_part, "part")))));
    }
}
return py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value"));
})), ("_integer_percent6_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t39_bound = py_bind("_integer_percent6_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t39_bound[0].clone());
let v_values = cell(t39_bound[1].clone());
let v_line = cell(t39_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent7_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_to_per_mille"), v_str("per_mille_to_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_per_mille")))), { let v_value = v_value.clone(); move || py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10)) }, { let v_value = v_value.clone(); move || py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10)) }));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_numbers, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_index = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t40_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_values, "values")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t41_item) = py_iter_next(&t40_iter) else { break; };
        let t42_unpack = py_unpack(&t41_item, 2);
        cell_store(&v_index, t42_unpack[0].clone());
        cell_store(&v_value, t42_unpack[1].clone());
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " つ目"]))]));
    }
    v_list(items)
} });
    let t43_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(0)), py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(1))]), 2);
    cell_store(&v_first_numerator, t43_unpack[0].clone());
    cell_store(&v_first_denominator, t43_unpack[1].clone());
    let t44_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(2)), py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(3))]), 2);
    cell_store(&v_second_numerator, t44_unpack[0].clone());
    cell_store(&v_second_denominator, t44_unpack[1].clone());
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_first_denominator, "first_denominator"), &v_int(0))), { let v_second_denominator = v_second_denominator.clone(); move || v_bool(py_eq(&cell_load(&v_second_denominator, "second_denominator"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("compare_fractions")))) {
        cell_store(&v_left, py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")));
        cell_store(&v_right, py_bin_op("*", &cell_load(&v_second_numerator, "second_numerator"), &cell_load(&v_first_denominator, "first_denominator")));
        if py_truthy(&v_bool(py_compare_op("<", &py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")), &v_int(0)))) {
            let t45_unpack = py_unpack(&v_tuple(vec![cell_load(&v_right, "right"), cell_load(&v_left, "left")]), 2);
            cell_store(&v_left, t45_unpack[0].clone());
            cell_store(&v_right, t45_unpack[1].clone());
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))) {
            return py_unary("-", &v_int(1));
        }
        return py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))), move || v_int(1), move || v_int(0));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("subtract_fractions")))) {
        cell_store(&v_numerator, py_bin_op("-", &py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")), &py_bin_op("*", &cell_load(&v_second_numerator, "second_numerator"), &cell_load(&v_first_denominator, "first_denominator"))));
        cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_second_numerator, "second_numerator"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divide_fractions の割る分数の分子に 0 は渡せません"]))]));
        }
        cell_store(&v_numerator, py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")));
        cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_numerator, "second_numerator")));
    }
    cell_store(&v_divisor, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd", &[cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
    cell_store(&v_numerator, py_aug_assign("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")));
    cell_store(&v_denominator, py_aug_assign("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor")));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        cell_store(&v_numerator, py_unary("-", &cell_load(&v_numerator, "numerator")));
        cell_store(&v_denominator, py_unary("-", &cell_load(&v_denominator, "denominator")));
    }
    return v_list(vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]);
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pentagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(1))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(1)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(6)), &v_int(5))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hexagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(4)), &v_int(3))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pronic_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(1))]));
    return v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(1))));
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("pentagonal_number")), v_int(1000000)), (Some(v_str("hexagonal_number")), v_int(1000000)), (Some(v_str("lucas_number")), v_int(10000)), (Some(v_str("bell_number")), v_int(200)), (Some(v_str("derangement_count")), v_int(1000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t46_cmp = v_int(0);
    let mut t47_cmp_result = true;
    let t48_cmp = if t47_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t47_cmp_result && !py_compare_op("<=", &t46_cmp, &t48_cmp) { t47_cmp_result = false; }
    let t49_cmp = if t47_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t47_cmp_result && !py_compare_op("<=", &t48_cmp, &t49_cmp) { t47_cmp_result = false; }
    v_bool(t47_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pentagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(3), &cell_load(&v_value, "value")), &v_int(1))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hexagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), &v_int(1)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lucas_number")))) {
    let t50_unpack = py_unpack(&v_tuple(vec![v_int(2), v_int(1)]), 2);
    cell_store(&v_previous, t50_unpack[0].clone());
    cell_store(&v_current, t50_unpack[1].clone());
    let t51_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t53_item) = py_iter_next(&t51_iter) else { break; };
        cell_store(&v__, t53_item);
        let t54_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_previous, "previous"), &cell_load(&v_current, "current"))]), 2);
        cell_store(&v_previous, t54_unpack[0].clone());
        cell_store(&v_current, t54_unpack[1].clone());
    }
    return cell_load(&v_previous, "previous");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("bell_number")))) {
    cell_store(&v_row, v_list(vec![v_int(1)]));
    let t55_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t57_item) = py_iter_next(&t55_iter) else { break; };
        cell_store(&v__, t57_item);
        cell_store(&v_next_row, v_list(vec![py_subscript(&cell_load(&v_row, "row"), &py_unary("-", &v_int(1)))]));
        let t58_iter = py_iterate(&cell_load(&v_row, "row"));
        loop {
            let Some(t60_item) = py_iter_next(&t58_iter) else { break; };
            cell_store(&v_item, t60_item);
            let _ = py_call_method_no_kw(&cell_load(&v_next_row, "next_row"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_next_row, "next_row"), &py_unary("-", &v_int(1))), &cell_load(&v_item, "item"))]);
        }
        cell_store(&v_row, cell_load(&v_next_row, "next_row"));
    }
    return py_subscript(&cell_load(&v_row, "row"), &v_int(0));
}
let t61_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(0)]), 2);
cell_store(&v_previous, t61_unpack[0].clone());
cell_store(&v_current, t61_unpack[1].clone());
if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
    return cell_load(&v_previous, "previous");
}
let t62_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(2), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
loop {
    let Some(t64_item) = py_iter_next(&t62_iter) else { break; };
    cell_store(&v_count, t64_item);
    let t65_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("*", &py_bin_op("-", &cell_load(&v_count, "count"), &v_int(1)), &py_bin_op("+", &cell_load(&v_current, "current"), &cell_load(&v_previous, "previous")))]), 2);
    cell_store(&v_previous, t65_unpack[0].clone());
    cell_store(&v_current, t65_unpack[1].clone());
}
return cell_load(&v_current, "current");
})), ("_integer_percent7_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t66_bound = py_bind("_integer_percent7_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t66_bound[0].clone());
let v_values = cell(t66_bound[1].clone());
let v_line = cell(t66_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent8_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("per_mille_to_fraction")))) {
        cell_store(&v_decimal_value, py_bin_op("/", &py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.Decimal"), "Decimal"), &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")])]), &v_int(1000)));
        let t67_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_decimal_value, "decimal_value"), "as_integer_ratio", &[]), 2);
        cell_store(&v_numerator, t67_unpack[0].clone());
        cell_store(&v_denominator, t67_unpack[1].clone());
        cell_store(&v_divisor, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd", &[cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
        return v_list(vec![py_bin_op("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")), py_bin_op("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor"))]);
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_heptagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(40), &cell_load(&v_value, "value")), &v_int(9))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(40), &cell_load(&v_value, "value")), &v_int(9)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(10)), &v_int(7))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_octagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(12), &cell_load(&v_value, "value")), &v_int(4))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(12), &cell_load(&v_value, "value")), &v_int(4)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(6)), &v_int(4))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_sphenic_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_sphenic_number の値は 1000000000000 以下で書いてください"]))]));
    }
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_distinct, v_int(0));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
            cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
            if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
                return v_bool(false);
            }
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
        cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
    }
    return v_bool(py_eq(&cell_load(&v_distinct, "distinct"), &v_int(3)));
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("heptagonal_number")), v_int(1000000)), (Some(v_str("octagonal_number")), v_int(1000000)), (Some(v_str("tetrahedral_number")), v_int(1000000)), (Some(v_str("lazy_caterer_number")), v_int(1000000)), (Some(v_str("cake_number")), v_int(1000000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t69_cmp = v_int(0);
    let mut t70_cmp_result = true;
    let t71_cmp = if t70_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t70_cmp_result && !py_compare_op("<=", &t69_cmp, &t71_cmp) { t70_cmp_result = false; }
    let t72_cmp = if t70_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t70_cmp_result && !py_compare_op("<=", &t71_cmp, &t72_cmp) { t70_cmp_result = false; }
    v_bool(t70_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("heptagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(3))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(3), &cell_load(&v_value, "value")), &v_int(2)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tetrahedral_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(2))), &v_int(6));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lazy_caterer_number")))) {
    return py_bin_op("+", &py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &v_int(2)), &v_int(1));
}
return py_bin_op("//", &py_bin_op("+", &py_bin_op("+", &py_bin_op("**", &cell_load(&v_value, "value"), &v_int(3)), &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value"))), &v_int(6)), &v_int(6));
})), ("_integer_percent8_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t73_bound = py_bind("_integer_percent8_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t73_bound[0].clone());
let v_values = cell(t73_bound[1].clone());
let v_line = cell(t73_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent9_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_numerator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    cell_store(&v_scale, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_per_mille")))), move || v_int(1000), move || v_int(10000)));
    cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &cell_load(&v_scale, "scale")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("basis_points_to_fraction")))) {
        cell_store(&v_decimal_value, py_bin_op("/", &py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.Decimal"), "Decimal"), &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")])]), &v_int(10000)));
        let t74_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_decimal_value, "decimal_value"), "as_integer_ratio", &[]), 2);
        cell_store(&v_numerator, t74_unpack[0].clone());
        cell_store(&v_denominator, t74_unpack[1].clone());
        cell_store(&v_divisor, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd", &[cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
        return v_list(vec![py_bin_op("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")), py_bin_op("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor"))]);
    }
    cell_store(&v_result, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_basis_points")))), { let v_value = v_value.clone(); move || py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10000)) }, { let v_value = v_value.clone(); move || py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10000)) }));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_nonagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(56), &cell_load(&v_value, "value")), &v_int(25))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(56), &cell_load(&v_value, "value")), &v_int(25)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(5)), &v_int(14)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_decagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(16), &cell_load(&v_value, "value")), &v_int(9))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(16), &cell_load(&v_value, "value")), &v_int(9)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(3)), &v_int(8)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_semiprime_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(1)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_semiprime_number の値は 1000000000000 以下で書いてください"]))]));
    }
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_factors, v_int(0));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
            cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_factors, "factors"), &v_int(2)))) {
                return v_bool(false);
            }
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
        cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
    }
    return v_bool(py_eq(&cell_load(&v_factors, "factors"), &v_int(2)));
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("nonagonal_number")), v_int(1000000)), (Some(v_str("decagonal_number")), v_int(1000000)), (Some(v_str("square_pyramidal_number")), v_int(1000000)), (Some(v_str("jacobsthal_number")), v_int(10000)), (Some(v_str("pell_number")), v_int(10000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t77_cmp = v_int(0);
    let mut t78_cmp_result = true;
    let t79_cmp = if t78_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t78_cmp_result && !py_compare_op("<=", &t77_cmp, &t79_cmp) { t78_cmp_result = false; }
    let t80_cmp = if t78_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t78_cmp_result && !py_compare_op("<=", &t79_cmp, &t80_cmp) { t78_cmp_result = false; }
    v_bool(t78_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nonagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(7), &cell_load(&v_value, "value")), &v_int(5))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(3)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("square_pyramidal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), &v_int(1))), &v_int(6));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("jacobsthal_number")))) {
    let t81_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(1)]), 2);
    cell_store(&v_previous, t81_unpack[0].clone());
    cell_store(&v_current, t81_unpack[1].clone());
    let t82_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
        cell_store(&v__, t84_item);
        let t85_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_current, "current"), &py_bin_op("*", &v_int(2), &cell_load(&v_previous, "previous")))]), 2);
        cell_store(&v_previous, t85_unpack[0].clone());
        cell_store(&v_current, t85_unpack[1].clone());
    }
    return cell_load(&v_previous, "previous");
}
let t86_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(1)]), 2);
cell_store(&v_previous, t86_unpack[0].clone());
cell_store(&v_current, t86_unpack[1].clone());
let t87_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
loop {
    let Some(t89_item) = py_iter_next(&t87_iter) else { break; };
    cell_store(&v__, t89_item);
    let t90_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_current, "current")), &cell_load(&v_previous, "previous"))]), 2);
    cell_store(&v_previous, t90_unpack[0].clone());
    cell_store(&v_current, t90_unpack[1].clone());
}
return cell_load(&v_previous, "previous");
})), ("_integer_percent9_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t91_bound = py_bind("_integer_percent9_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t91_bound[0].clone());
let v_values = cell(t91_bound[1].clone());
let v_line = cell(t91_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent10_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_million")))) {
    cell_store(&v_numerator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000)));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hendecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(72), &cell_load(&v_value, "value")), &v_int(49))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(72), &cell_load(&v_value, "value")), &v_int(49)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(7)), &v_int(18)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_dodecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(4))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(4)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(2)), &v_int(5)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_practical_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_practical_number の値は 1000000000000 以下で書いてください"]))]));
    }
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_divisor_sum, v_int(1));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_divisor, "divisor"), &py_bin_op("+", &cell_load(&v_divisor_sum, "divisor_sum"), &v_int(1))))) {
                return v_bool(false);
            }
            cell_store(&v_power_sum, v_int(1));
            cell_store(&v_power, v_int(1));
            while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
                cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
                cell_store(&v_power, py_aug_assign("*", &cell_load(&v_power, "power"), &cell_load(&v_divisor, "divisor")));
                cell_store(&v_power_sum, py_aug_assign("+", &cell_load(&v_power_sum, "power_sum"), &cell_load(&v_power, "power")));
            }
            cell_store(&v_divisor_sum, py_aug_assign("*", &cell_load(&v_divisor_sum, "divisor_sum"), &cell_load(&v_power_sum, "power_sum")));
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
    }
    return v_bool(!py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1))), { let v_rest = v_rest.clone(); let v_divisor_sum = v_divisor_sum.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &py_bin_op("+", &cell_load(&v_divisor_sum, "divisor_sum"), &v_int(1)))) })));
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("hendecagonal_number")), v_int(1000000)), (Some(v_str("dodecagonal_number")), v_int(1000000)), (Some(v_str("pentagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("jacobsthal_lucas_number")), v_int(10000)), (Some(v_str("pell_lucas_number")), v_int(10000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t94_cmp = v_int(0);
    let mut t95_cmp_result = true;
    let t96_cmp = if t95_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t95_cmp_result && !py_compare_op("<=", &t94_cmp, &t96_cmp) { t95_cmp_result = false; }
    let t97_cmp = if t95_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t95_cmp_result && !py_compare_op("<=", &t96_cmp, &t97_cmp) { t95_cmp_result = false; }
    v_bool(t95_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hendecagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(9), &cell_load(&v_value, "value")), &v_int(7))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dodecagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(4)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pentagonal_pyramidal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("jacobsthal_lucas_number")))) {
    let t98_unpack = py_unpack(&v_tuple(vec![v_int(2), v_int(1)]), 2);
    cell_store(&v_previous, t98_unpack[0].clone());
    cell_store(&v_current, t98_unpack[1].clone());
    let t99_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t101_item) = py_iter_next(&t99_iter) else { break; };
        cell_store(&v__, t101_item);
        let t102_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_current, "current"), &py_bin_op("*", &v_int(2), &cell_load(&v_previous, "previous")))]), 2);
        cell_store(&v_previous, t102_unpack[0].clone());
        cell_store(&v_current, t102_unpack[1].clone());
    }
    return cell_load(&v_previous, "previous");
}
let t103_unpack = py_unpack(&v_tuple(vec![v_int(2), v_int(2)]), 2);
cell_store(&v_previous, t103_unpack[0].clone());
cell_store(&v_current, t103_unpack[1].clone());
let t104_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
loop {
    let Some(t106_item) = py_iter_next(&t104_iter) else { break; };
    cell_store(&v__, t106_item);
    let t107_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_current, "current")), &cell_load(&v_previous, "previous"))]), 2);
    cell_store(&v_previous, t107_unpack[0].clone());
    cell_store(&v_current, t107_unpack[1].clone());
}
return cell_load(&v_previous, "previous");
})), ("_integer_percent10_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t108_bound = py_bind("_integer_percent10_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t108_bound[0].clone());
let v_values = cell(t108_bound[1].clone());
let v_line = cell(t108_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent11_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_billion")))) {
    cell_store(&v_numerator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000)));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_tridecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(88), &cell_load(&v_value, "value")), &v_int(81))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(88), &cell_load(&v_value, "value")), &v_int(81)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(9)), &v_int(22)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_tetradecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(25))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(25)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(5)), &v_int(12)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_smith_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(4)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_smith_number の値は 1000000000000 以下で書いてください"]))]));
    }
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_factor_digit_sum, v_int(0));
    cell_store(&v_factors, v_int(0));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
            cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
            cell_store(&v_factor_digit_sum, py_aug_assign("+", &cell_load(&v_factor_digit_sum, "factor_digit_sum"), &py_call_no_kw(&py_builtin("sum"), &[{ let v_divisor = v_divisor.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("str"), &[cell_load(&v_divisor, "divisor")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t111_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t111_pull = t111_pull.clone(); let v_divisor = v_divisor.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t112_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t112_item) = t112_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t112_item);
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
} }])));
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
        cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
        cell_store(&v_factor_digit_sum, py_aug_assign("+", &cell_load(&v_factor_digit_sum, "factor_digit_sum"), &py_call_no_kw(&py_builtin("sum"), &[{ let v_rest = v_rest.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("str"), &[cell_load(&v_rest, "rest")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t113_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t113_pull = t113_pull.clone(); let v_rest = v_rest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t114_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t114_item) = t114_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t114_item);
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
} }])));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_factors, "factors"), &v_int(2)))) {
        return v_bool(false);
    }
    return v_bool(py_eq(&cell_load(&v_factor_digit_sum, "factor_digit_sum"), &py_call_no_kw(&py_builtin("sum"), &[{ let v_value = v_value.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t115_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t115_pull = t115_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t116_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t116_item) = t116_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t116_item);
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
} }])));
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("tridecagonal_number")), v_int(1000000)), (Some(v_str("tetradecagonal_number")), v_int(1000000)), (Some(v_str("hexagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("tribonacci_number")), v_int(10000)), (Some(v_str("padovan_number")), v_int(10000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t117_cmp = v_int(0);
    let mut t118_cmp_result = true;
    let t119_cmp = if t118_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t118_cmp_result && !py_compare_op("<=", &t117_cmp, &t119_cmp) { t118_cmp_result = false; }
    let t120_cmp = if t118_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t118_cmp_result && !py_compare_op("<=", &t119_cmp, &t120_cmp) { t118_cmp_result = false; }
    v_bool(t118_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tridecagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(11), &cell_load(&v_value, "value")), &v_int(9))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tetradecagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(6), &cell_load(&v_value, "value")), &v_int(5)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hexagonal_pyramidal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(1))), &v_int(6));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tribonacci_number")))) {
    let t121_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(0), v_int(1)]), 3);
    cell_store(&v_first, t121_unpack[0].clone());
    cell_store(&v_second, t121_unpack[1].clone());
    cell_store(&v_third, t121_unpack[2].clone());
    let t122_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t124_item) = py_iter_next(&t122_iter) else { break; };
        cell_store(&v__, t124_item);
        let t125_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")), &cell_load(&v_third, "third"))]), 3);
        cell_store(&v_first, t125_unpack[0].clone());
        cell_store(&v_second, t125_unpack[1].clone());
        cell_store(&v_third, t125_unpack[2].clone());
    }
    return cell_load(&v_first, "first");
}
let t126_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(1), v_int(1)]), 3);
cell_store(&v_first, t126_unpack[0].clone());
cell_store(&v_second, t126_unpack[1].clone());
cell_store(&v_third, t126_unpack[2].clone());
let t127_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
loop {
    let Some(t129_item) = py_iter_next(&t127_iter) else { break; };
    cell_store(&v__, t129_item);
    let t130_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))]), 3);
    cell_store(&v_first, t130_unpack[0].clone());
    cell_store(&v_second, t130_unpack[1].clone());
    cell_store(&v_third, t130_unpack[2].clone());
}
return cell_load(&v_first, "first");
})), ("_integer_percent11_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t131_bound = py_bind("_integer_percent11_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t131_bound[0].clone());
let v_values = cell(t131_bound[1].clone());
let v_line = cell(t131_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_trillion")))) {
    cell_store(&v_numerator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000000)));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pentadecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(104), &cell_load(&v_value, "value")), &v_int(121))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(104), &cell_load(&v_value, "value")), &v_int(121)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(11)), &v_int(26)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hexadecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(112), &cell_load(&v_value, "value")), &v_int(144))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(112), &cell_load(&v_value, "value")), &v_int(144)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(12)), &v_int(28)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_happy_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    cell_store(&v_seen, py_call_no_kw(&py_builtin("set"), &[]));
    cell_store(&v_current, cell_load(&v_value, "value"));
    while py_truthy(&py_and(&v_bool(!py_eq(&cell_load(&v_current, "current"), &v_int(1))), { let v_current = v_current.clone(); let v_seen = v_seen.clone(); move || v_bool(!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_current, "current"))) })) {
        let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_current, "current")]);
        cell_store(&v_current, py_call_no_kw(&py_builtin("sum"), &[{ let v_current = v_current.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("str"), &[cell_load(&v_current, "current")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t133_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t133_pull = t133_pull.clone(); let v_current = v_current.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t134_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t134_item) = t134_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t134_item);
                return Some(py_bin_op("*", &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digit, "digit")]), &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digit, "digit")])));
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
    return v_bool(py_eq(&cell_load(&v_current, "current"), &v_int(1)));
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("pentadecagonal_number")), v_int(1000000)), (Some(v_str("hexadecagonal_number")), v_int(1000000)), (Some(v_str("heptagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("perrin_number")), v_int(10000)), (Some(v_str("motzkin_number")), v_int(10000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t135_cmp = v_int(0);
    let mut t136_cmp_result = true;
    let t137_cmp = if t136_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t136_cmp_result && !py_compare_op("<=", &t135_cmp, &t137_cmp) { t136_cmp_result = false; }
    let t138_cmp = if t136_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t136_cmp_result && !py_compare_op("<=", &t137_cmp, &t138_cmp) { t136_cmp_result = false; }
    v_bool(t136_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pentadecagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(13), &cell_load(&v_value, "value")), &v_int(11))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hexadecagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(7), &cell_load(&v_value, "value")), &v_int(6)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("heptagonal_pyramidal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(2))), &v_int(6));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("perrin_number")))) {
    let t139_unpack = py_unpack(&v_tuple(vec![v_int(3), v_int(0), v_int(2)]), 3);
    cell_store(&v_first, t139_unpack[0].clone());
    cell_store(&v_second, t139_unpack[1].clone());
    cell_store(&v_third, t139_unpack[2].clone());
    let t140_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t142_item) = py_iter_next(&t140_iter) else { break; };
        cell_store(&v__, t142_item);
        let t143_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))]), 3);
        cell_store(&v_first, t143_unpack[0].clone());
        cell_store(&v_second, t143_unpack[1].clone());
        cell_store(&v_third, t143_unpack[2].clone());
    }
    return cell_load(&v_first, "first");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
    return v_int(1);
}
let t144_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(1)]), 2);
cell_store(&v_previous, t144_unpack[0].clone());
cell_store(&v_current, t144_unpack[1].clone());
let t145_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), cell_load(&v_value, "value")]));
loop {
    let Some(t147_item) = py_iter_next(&t145_iter) else { break; };
    cell_store(&v_index, t147_item);
    let t148_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("//", &py_bin_op("+", &py_bin_op("*", &py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_index, "index")), &v_int(3)), &cell_load(&v_current, "current")), &py_bin_op("*", &py_bin_op("*", &v_int(3), &cell_load(&v_index, "index")), &cell_load(&v_previous, "previous"))), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)))]), 2);
    cell_store(&v_previous, t148_unpack[0].clone());
    cell_store(&v_current, t148_unpack[1].clone());
}
return cell_load(&v_current, "current");
})), ("_integer_percent14_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t149_bound = py_bind("_integer_percent14_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t149_bound[0].clone());
let v_values = cell(t149_bound[1].clone());
let v_line = cell(t149_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_sextillion")))) {
    cell_store(&v_numerator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int_str("1000000000000000000000")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_ratio"), v_str("percent_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_henicosagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(152), &cell_load(&v_value, "value")), &v_int(289))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(152), &cell_load(&v_value, "value")), &v_int(289)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(17)), &v_int(38)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_docosagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(160), &cell_load(&v_value, "value")), &v_int(324))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(160), &cell_load(&v_value, "value")), &v_int(324)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(18)), &v_int(40)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_kaprekar_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(1)))) {
        return v_bool(true);
    }
    cell_store(&v_square, py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")));
    cell_store(&v_divisor, v_int(10));
    while py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_divisor, "divisor"), &cell_load(&v_square, "square")))) {
        let t151_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_square, "square"), cell_load(&v_divisor, "divisor")]), 2);
        cell_store(&v_left, t151_unpack[0].clone());
        cell_store(&v_right, t151_unpack[1].clone());
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_right, "right"), &v_int(0))), { let v_left = v_left.clone(); let v_right = v_right.clone(); let v_value = v_value.clone(); move || v_bool(py_eq(&py_bin_op("+", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &cell_load(&v_value, "value"))) })) {
            return v_bool(true);
        }
        cell_store(&v_divisor, py_aug_assign("*", &cell_load(&v_divisor, "divisor"), &v_int(10)));
    }
    return v_bool(false);
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("henicosagonal_number")), v_int(1000000)), (Some(v_str("docosagonal_number")), v_int(1000000)), (Some(v_str("decagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("derangement_number")), v_int(10000)), (Some(v_str("euler_up_down_number")), v_int(1000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t152_cmp = v_int(0);
    let mut t153_cmp_result = true;
    let t154_cmp = if t153_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t153_cmp_result && !py_compare_op("<=", &t152_cmp, &t154_cmp) { t153_cmp_result = false; }
    let t155_cmp = if t153_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t153_cmp_result && !py_compare_op("<=", &t154_cmp, &t155_cmp) { t153_cmp_result = false; }
    v_bool(t153_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("henicosagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(19), &cell_load(&v_value, "value")), &v_int(17))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("docosagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(10), &cell_load(&v_value, "value")), &v_int(9)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decagonal_pyramidal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(5))), &v_int(6));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("derangement_number")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_int(1);
    }
    let t156_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(0)]), 2);
    cell_store(&v_previous, t156_unpack[0].clone());
    cell_store(&v_current, t156_unpack[1].clone());
    let t157_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(2), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
    loop {
        let Some(t159_item) = py_iter_next(&t157_iter) else { break; };
        cell_store(&v_index, t159_item);
        let t160_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("*", &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1)), &py_bin_op("+", &cell_load(&v_current, "current"), &cell_load(&v_previous, "previous")))]), 2);
        cell_store(&v_previous, t160_unpack[0].clone());
        cell_store(&v_current, t160_unpack[1].clone());
    }
    return cell_load(&v_current, "current");
}
cell_store(&v_sequence, v_list(vec![v_int(1)]));
let t161_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
loop {
    let Some(t163_item) = py_iter_next(&t161_iter) else { break; };
    cell_store(&v_index, t163_item);
    let _ = py_call_method_no_kw(&cell_load(&v_sequence, "sequence"), "append", &[py_call_no_kw(&py_builtin("sum"), &[{ let v_index = v_index.clone(); let v_sequence = v_sequence.clone(); {
    let v_step = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), cell_load(&v_index, "index"), v_int(2)])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t164_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_step = v_step.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t164_pull = t164_pull.clone(); let v_index = v_index.clone(); let v_sequence = v_sequence.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t165_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t165_item) = t165_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_step, t165_item);
                return Some(py_bin_op("*", &py_bin_op("*", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "comb", &[py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1)), cell_load(&v_step, "step")]), &py_subscript(&cell_load(&v_sequence, "sequence"), &cell_load(&v_step, "step"))), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1)), &cell_load(&v_step, "step")))));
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
} }])]);
}
return py_subscript(&cell_load(&v_sequence, "sequence"), &cell_load(&v_value, "value"));
})), ("_integer_percent13_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t166_bound = py_bind("_integer_percent13_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t166_bound[0].clone());
let v_values = cell(t166_bound[1].clone());
let v_line = cell(t166_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_quintillion")))) {
    cell_store(&v_numerator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000000000000)));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_ratio"), v_str("percent_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_nonadecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(136), &cell_load(&v_value, "value")), &v_int(225))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(136), &cell_load(&v_value, "value")), &v_int(225)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(15)), &v_int(34)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_icosagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(144), &cell_load(&v_value, "value")), &v_int(256))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(144), &cell_load(&v_value, "value")), &v_int(256)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(16)), &v_int(36)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_powerful_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_powerful_number の値は 1000000000000 以下で書いてください"]))]));
    }
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
            if py_truthy(&v_bool(!py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
                return v_bool(false);
            }
            while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
                cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
            }
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
    }
    return v_bool(py_eq(&cell_load(&v_rest, "rest"), &v_int(1)));
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("nonadecagonal_number")), v_int(1000000)), (Some(v_str("icosagonal_number")), v_int(1000000)), (Some(v_str("nonagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("hofstadter_q_number")), v_int(10000)), (Some(v_str("integer_partition_number")), v_int(10000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t169_cmp = v_int(0);
    let mut t170_cmp_result = true;
    let t171_cmp = if t170_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t170_cmp_result && !py_compare_op("<=", &t169_cmp, &t171_cmp) { t170_cmp_result = false; }
    let t172_cmp = if t170_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t170_cmp_result && !py_compare_op("<=", &t171_cmp, &t172_cmp) { t170_cmp_result = false; }
    v_bool(t170_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nonadecagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(17), &cell_load(&v_value, "value")), &v_int(15))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("icosagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(9), &cell_load(&v_value, "value")), &v_int(8)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nonagonal_pyramidal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(7), &cell_load(&v_value, "value")), &v_int(4))), &v_int(6));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hofstadter_q_number")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_int(0);
    }
    cell_store(&v_sequence, v_list(vec![v_int(0), v_int(1), v_int(1)]));
    let t173_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
    loop {
        let Some(t175_item) = py_iter_next(&t173_iter) else { break; };
        cell_store(&v_index, t175_item);
        let _ = py_call_method_no_kw(&cell_load(&v_sequence, "sequence"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))))), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(2))))))]);
    }
    return py_subscript(&cell_load(&v_sequence, "sequence"), &cell_load(&v_value, "value"));
}
cell_store(&v_partitions, py_bin_op("*", &v_list(vec![v_int(0)]), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))));
py_set_item(&cell_load(&v_partitions, "partitions"), &v_int(0), &v_int(1));
let t176_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
loop {
    let Some(t178_item) = py_iter_next(&t176_iter) else { break; };
    cell_store(&v_total, t178_item);
    cell_store(&v_result, v_int(0));
    cell_store(&v_step, v_int(1));
    while py_truthy(&v_bool(true)) {
        cell_store(&v_first, py_bin_op("//", &py_bin_op("*", &cell_load(&v_step, "step"), &py_bin_op("-", &py_bin_op("*", &v_int(3), &cell_load(&v_step, "step")), &v_int(1))), &v_int(2)));
        cell_store(&v_second, py_bin_op("//", &py_bin_op("*", &cell_load(&v_step, "step"), &py_bin_op("+", &py_bin_op("*", &v_int(3), &cell_load(&v_step, "step")), &v_int(1))), &v_int(2)));
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_first, "first"), &cell_load(&v_total, "total"))), { let v_second = v_second.clone(); let v_total = v_total.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second, "second"), &cell_load(&v_total, "total"))) })) {
            break;
        }
        cell_store(&v_sign, py_cond(py_truthy(&py_bin_op("%", &cell_load(&v_step, "step"), &v_int(2))), move || v_int(1), move || py_unary("-", &v_int(1))));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_first, "first"), &cell_load(&v_total, "total")))) {
            cell_store(&v_result, py_aug_assign("+", &cell_load(&v_result, "result"), &py_bin_op("*", &cell_load(&v_sign, "sign"), &py_subscript(&cell_load(&v_partitions, "partitions"), &py_bin_op("-", &cell_load(&v_total, "total"), &cell_load(&v_first, "first"))))));
        }
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_second, "second"), &cell_load(&v_total, "total")))) {
            cell_store(&v_result, py_aug_assign("+", &cell_load(&v_result, "result"), &py_bin_op("*", &cell_load(&v_sign, "sign"), &py_subscript(&cell_load(&v_partitions, "partitions"), &py_bin_op("-", &cell_load(&v_total, "total"), &cell_load(&v_second, "second"))))));
        }
        cell_store(&v_step, py_aug_assign("+", &cell_load(&v_step, "step"), &v_int(1)));
    }
    py_set_item(&cell_load(&v_partitions, "partitions"), &cell_load(&v_total, "total"), &cell_load(&v_result, "result"));
}
return py_subscript(&cell_load(&v_partitions, "partitions"), &cell_load(&v_value, "value"));
})), ("_integer_percent12_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t180_bound = py_bind("_integer_percent12_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t180_bound[0].clone());
let v_values = cell(t180_bound[1].clone());
let v_line = cell(t180_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_quadrillion")))) {
    cell_store(&v_numerator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000000000)));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_ratio"), v_str("percent_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_heptadecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(120), &cell_load(&v_value, "value")), &v_int(169))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(120), &cell_load(&v_value, "value")), &v_int(169)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(13)), &v_int(30)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_octadecagonal_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(true);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(128), &cell_load(&v_value, "value")), &v_int(196))]));
    return py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(128), &cell_load(&v_value, "value")), &v_int(196)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(14)), &v_int(32)), &v_int(0))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_composite_number")))) {
    return py_and(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(1))), { let v_self = v_self.clone(); let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_prime", &[cell_load(&v_value, "value")]))) });
}
cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("heptadecagonal_number")), v_int(1000000)), (Some(v_str("octadecagonal_number")), v_int(1000000)), (Some(v_str("octagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("narayana_number")), v_int(10000)), (Some(v_str("recaman_number")), v_int(10000))]));
cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
if py_truthy(&v_bool(!py_truthy(&{
    let t181_cmp = v_int(0);
    let mut t182_cmp_result = true;
    let t183_cmp = if t182_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t182_cmp_result && !py_compare_op("<=", &t181_cmp, &t183_cmp) { t182_cmp_result = false; }
    let t184_cmp = if t182_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t182_cmp_result && !py_compare_op("<=", &t183_cmp, &t184_cmp) { t182_cmp_result = false; }
    v_bool(t182_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("heptadecagonal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(15), &cell_load(&v_value, "value")), &v_int(13))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octadecagonal_number")))) {
    return py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(7)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octagonal_pyramidal_number")))) {
    return py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), &v_int(1))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("narayana_number")))) {
    let t185_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(1), v_int(1)]), 3);
    cell_store(&v_first, t185_unpack[0].clone());
    cell_store(&v_second, t185_unpack[1].clone());
    cell_store(&v_third, t185_unpack[2].clone());
    let t186_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t188_item) = py_iter_next(&t186_iter) else { break; };
        cell_store(&v__, t188_item);
        let t189_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_third, "third"))]), 3);
        cell_store(&v_first, t189_unpack[0].clone());
        cell_store(&v_second, t189_unpack[1].clone());
        cell_store(&v_third, t189_unpack[2].clone());
    }
    return cell_load(&v_first, "first");
}
cell_store(&v_current, v_int(0));
cell_store(&v_seen, py_set_literal(vec![v_int(0)]));
let t190_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))]));
loop {
    let Some(t192_item) = py_iter_next(&t190_iter) else { break; };
    cell_store(&v_step, t192_item);
    cell_store(&v_candidate, py_bin_op("-", &cell_load(&v_current, "current"), &cell_load(&v_step, "step")));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_candidate, "candidate"), &v_int(0))), { let v_candidate = v_candidate.clone(); let v_seen = v_seen.clone(); move || v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_candidate, "candidate"))) })) {
        cell_store(&v_candidate, py_bin_op("+", &cell_load(&v_current, "current"), &cell_load(&v_step, "step")));
    }
    cell_store(&v_current, cell_load(&v_candidate, "candidate"));
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_current, "current")]);
}
return cell_load(&v_current, "current");
})), ("_divisor_sum", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t193_bound = py_bind("_divisor_sum", &["target"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t193_bound[0].clone());
let v_divisor = cell(v_unbound());
let v_total = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_total, v_int(0));
cell_store(&v_divisor, v_int(1));
while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool(!py_eq(&py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
            cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_bin_op("//", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor"))));
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &v_int(1)));
}
return cell_load(&v_total, "total");
})), ("_require_base", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t195_bound = py_bind("_require_base", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t195_bound[0].clone());
let v_line = cell(t195_bound[1].clone());
let v_name = cell(t195_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_base, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("進数")]));
if py_truthy(&v_bool(!py_truthy(&{
    let t196_cmp = v_int(2);
    let mut t197_cmp_result = true;
    let t198_cmp = if t197_cmp_result { cell_load(&v_base, "base") } else { v_none() };
    if t197_cmp_result && !py_compare_op("<=", &t196_cmp, &t198_cmp) { t197_cmp_result = false; }
    let t199_cmp = if t197_cmp_result { v_int(36) } else { v_none() };
    if t197_cmp_result && !py_compare_op("<=", &t198_cmp, &t199_cmp) { t197_cmp_result = false; }
    v_bool(t197_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の進数は 2 から 36 までで書いてください"]))]));
}
return cell_load(&v_base, "base");
})), ("_digits_in_base", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t200_bound = py_bind("_digits_in_base", &["value", "base"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t200_bound[0].clone());
let v_base = cell(t200_bound[1].clone());
let v_digits = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
    return v_list(vec![v_int(0)]);
}
cell_store(&v_digits, v_list(vec![]));
while py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(0)))) {
    let _ = py_call_method_no_kw(&cell_load(&v_digits, "digits"), "append", &[py_bin_op("%", &cell_load(&v_value, "value"), &cell_load(&v_base, "base"))]);
    cell_store(&v_value, py_aug_assign("//", &cell_load(&v_value, "value"), &cell_load(&v_base, "base")));
}
return py_subscript(&cell_load(&v_digits, "digits"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) })));
})), ("_from_base_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t202_bound = py_bind("_from_base_text", &["text", "base", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t202_bound[0].clone());
let v_base = cell(t202_bound[1].clone());
let v_line = cell(t202_bound[2].clone());
let v_body = cell(v_unbound());
let v_character = cell(v_unbound());
let v_digit = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_body, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("+"), v_str("-")]), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() })))))), { let v_text = v_text.clone(); move || py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }));
if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_body, "body"))), { let v_body = v_body.clone(); move || v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_body, "body")]), &v_int(10000))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_base の文字列は 1 文字から 10000 文字までの数字・英字で書いてください"]))]));
}
cell_store(&v_result, v_int(0));
let t203_iter = py_iterate(&cell_load(&v_body, "body"));
loop {
    let Some(t205_item) = py_iter_next(&t203_iter) else { break; };
    cell_store(&v_character, t205_item);
    if py_truthy(&{
    let t206_cmp = v_str("0");
    let mut t207_cmp_result = true;
    let t208_cmp = if t207_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t207_cmp_result && !py_compare_op("<=", &t206_cmp, &t208_cmp) { t207_cmp_result = false; }
    let t209_cmp = if t207_cmp_result { v_str("9") } else { v_none() };
    if t207_cmp_result && !py_compare_op("<=", &t208_cmp, &t209_cmp) { t207_cmp_result = false; }
    v_bool(t207_cmp_result)
}) {
        cell_store(&v_digit, py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_character, "character")]), &py_call_no_kw(&py_builtin("ord"), &[v_str("0")])));
    } else {
        if py_truthy(&{
    let t210_cmp = v_str("a");
    let mut t211_cmp_result = true;
    let t212_cmp = if t211_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t211_cmp_result && !py_compare_op("<=", &t210_cmp, &t212_cmp) { t211_cmp_result = false; }
    let t213_cmp = if t211_cmp_result { v_str("z") } else { v_none() };
    if t211_cmp_result && !py_compare_op("<=", &t212_cmp, &t213_cmp) { t211_cmp_result = false; }
    v_bool(t211_cmp_result)
}) {
            cell_store(&v_digit, py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_character, "character")]), &py_call_no_kw(&py_builtin("ord"), &[v_str("a")])), &v_int(10)));
        } else {
            if py_truthy(&{
    let t214_cmp = v_str("A");
    let mut t215_cmp_result = true;
    let t216_cmp = if t215_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t215_cmp_result && !py_compare_op("<=", &t214_cmp, &t216_cmp) { t215_cmp_result = false; }
    let t217_cmp = if t215_cmp_result { v_str("Z") } else { v_none() };
    if t215_cmp_result && !py_compare_op("<=", &t216_cmp, &t217_cmp) { t215_cmp_result = false; }
    v_bool(t215_cmp_result)
}) {
                cell_store(&v_digit, py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_character, "character")]), &py_call_no_kw(&py_builtin("ord"), &[v_str("A")])), &v_int(10)));
            } else {
                cell_store(&v_digit, cell_load(&v_base, "base"));
            }
        }
    }
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_digit, "digit"), &cell_load(&v_base, "base")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_base の文字列に ", &py_fstr_value(&cell_load(&v_base, "base"), 0, ""), " 進数で使えない文字があります"]))]));
    }
    cell_store(&v_result, py_bin_op("+", &py_bin_op("*", &cell_load(&v_result, "result"), &cell_load(&v_base, "base")), &cell_load(&v_digit, "digit")));
}
return py_cond(py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), &v_str("-")))), { let v_result = v_result.clone(); move || py_unary("-", &cell_load(&v_result, "result")) }, { let v_result = v_result.clone(); move || cell_load(&v_result, "result") });
})), ("_prime_count", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t218_bound = py_bind("_prime_count", &["limit"], vec![], &[], vec![], args, kwargs);
let v_limit = cell(t218_bound[0].clone());
let v_candidate = cell(v_unbound());
let v_sieve = cell(v_unbound());
let v_start = cell(v_unbound());
let v_step = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_limit, "limit"), &v_int(2)))) {
    return v_int(0);
}
cell_store(&v_sieve, py_bin_op("*", &py_call_no_kw(&py_builtin("bytearray"), &[v_bytes(vec![1])]), &py_bin_op("+", &cell_load(&v_limit, "limit"), &v_int(1))));
py_set_item(&cell_load(&v_sieve, "sieve"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(0), stop: v_int(2), step: v_none() })), &v_bytes(vec![0, 0]));
let t219_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(2), py_bin_op("+", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt", &[cell_load(&v_limit, "limit")]), &v_int(1))]));
loop {
    let Some(t221_item) = py_iter_next(&t219_iter) else { break; };
    cell_store(&v_candidate, t221_item);
    if py_truthy(&py_subscript(&cell_load(&v_sieve, "sieve"), &cell_load(&v_candidate, "candidate"))) {
        cell_store(&v_step, cell_load(&v_candidate, "candidate"));
        cell_store(&v_start, py_bin_op("*", &cell_load(&v_candidate, "candidate"), &cell_load(&v_candidate, "candidate")));
        py_set_item(&cell_load(&v_sieve, "sieve"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_limit, "limit"), &v_int(1)), step: cell_load(&v_step, "step") })), &py_bin_op("*", &v_bytes(vec![0]), &py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &cell_load(&v_limit, "limit"), &cell_load(&v_start, "start")), &cell_load(&v_step, "step")), &v_int(1))));
    }
}
return py_call_no_kw(&py_builtin("sum"), &[cell_load(&v_sieve, "sieve")]);
})), ("_integer_cbrt", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t222_bound = py_bind("_integer_cbrt", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t222_bound[0].clone());
let v_next_root = cell(v_unbound());
let v_root = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
    return v_int(0);
}
cell_store(&v_root, py_bin_op("<<", &v_int(1), &py_bin_op("//", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_value, "value"), "bit_length", &[]), &v_int(2)), &v_int(3))));
while py_truthy(&v_bool(true)) {
    cell_store(&v_next_root, py_bin_op("//", &py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_root, "root")), &py_bin_op("//", &cell_load(&v_value, "value"), &py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")))), &v_int(3)));
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_next_root, "next_root"), &cell_load(&v_root, "root")))) {
        return cell_load(&v_root, "root");
    }
    cell_store(&v_root, cell_load(&v_next_root, "next_root"));
}
v_none()
})), ("_is_prime", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t224_bound = py_bind("_is_prime", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t224_bound[0].clone());
let v__ = cell(v_unbound());
let v_base = cell(v_unbound());
let v_odd_part = cell(v_unbound());
let v_prime = cell(v_unbound());
let v_result = cell(v_unbound());
let v_shifts = cell(v_unbound());
let v_small_primes = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(2)))) {
    return v_bool(false);
}
cell_store(&v_small_primes, v_tuple(vec![v_int(2), v_int(3), v_int(5), v_int(7), v_int(11), v_int(13), v_int(17), v_int(19), v_int(23), v_int(29), v_int(31), v_int(37)]));
let t225_iter = py_iterate(&cell_load(&v_small_primes, "small_primes"));
loop {
    let Some(t227_item) = py_iter_next(&t225_iter) else { break; };
    cell_store(&v_prime, t227_item);
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &cell_load(&v_prime, "prime")), &v_int(0)))) {
        return v_bool(py_eq(&cell_load(&v_value, "value"), &cell_load(&v_prime, "prime")));
    }
}
cell_store(&v_odd_part, py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)));
cell_store(&v_shifts, v_int(0));
while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_odd_part, "odd_part"), &v_int(2)), &v_int(0)))) {
    cell_store(&v_odd_part, py_aug_assign("//", &cell_load(&v_odd_part, "odd_part"), &v_int(2)));
    cell_store(&v_shifts, py_aug_assign("+", &cell_load(&v_shifts, "shifts"), &v_int(1)));
}
let t229_iter = py_iterate(&v_tuple(vec![v_int(2), v_int(325), v_int(9375), v_int(28178), v_int(450775), v_int(9780504), v_int(1795265022)]));
loop {
    let Some(t231_item) = py_iter_next(&t229_iter) else { break; };
    cell_store(&v_base, t231_item);
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_base, "base"), &cell_load(&v_value, "value")), &v_int(0)))) {
        continue;
    }
    cell_store(&v_result, py_call_no_kw(&py_builtin("pow"), &[cell_load(&v_base, "base"), cell_load(&v_odd_part, "odd_part"), cell_load(&v_value, "value")]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_int(1), py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1))]), &cell_load(&v_result, "result")))) {
        continue;
    }
    let t232_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &cell_load(&v_shifts, "shifts"), &v_int(1))]));
    let mut t233_broke = false;
    loop {
        let Some(t234_item) = py_iter_next(&t232_iter) else { break; };
        cell_store(&v__, t234_item);
        cell_store(&v_result, py_bin_op("%", &py_bin_op("*", &cell_load(&v_result, "result"), &cell_load(&v_result, "result")), &cell_load(&v_value, "value")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_result, "result"), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1))))) {
            t233_broke = true;
            break;
        }
    }
    if !t233_broke {
        return v_bool(false);
    }
}
return v_bool(true);
})), ("_math_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t235_bound = py_bind("_math_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t235_bound[0].clone());
let v_values = cell(t235_bound[1].clone());
let v_line = cell(t235_bound[2].clone());
let v_self = cell(self_value.clone());
let v_functions = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_numbers, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t236_iter = py_iterate(&cell_load(&v_values, "values"));
    loop {
        let Some(t237_item) = py_iter_next(&t236_iter) else { break; };
        cell_store(&v_value, t237_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    v_list(items)
} });
if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("asin"), v_str("acos")]), &cell_load(&v_name, "name"))), { let v_numbers = v_numbers.clone(); move || v_bool(!py_truthy(&{
    let t238_cmp = py_unary("-", &v_int(1));
    let mut t239_cmp_result = true;
    let t240_cmp = if t239_cmp_result { py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(0)) } else { v_none() };
    if t239_cmp_result && !py_compare_op("<=", &t238_cmp, &t240_cmp) { t239_cmp_result = false; }
    let t241_cmp = if t239_cmp_result { v_int(1) } else { v_none() };
    if t239_cmp_result && !py_compare_op("<=", &t240_cmp, &t241_cmp) { t239_cmp_result = false; }
    v_bool(t239_cmp_result)
})) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは -1 から 1 までです"]))]));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("log"), v_str("log10"), v_str("log2")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(0)), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは正の数だけです"]))]));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("log"))), { let v_numbers = v_numbers.clone(); move || py_and(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_numbers, "numbers")]), &v_int(2))), { let v_numbers = v_numbers.clone(); move || py_or(&v_bool(py_compare_op("<=", &py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(1)), &v_int(0))), { let v_numbers = v_numbers.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(1)), &v_int(1))) }) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": log の底は 1 でない正の数で書いてください"]))]));
    }
}
cell_store(&v_functions, py_dict_literal(vec![(Some(v_str("sin")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "sin")), (Some(v_str("cos")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "cos")), (Some(v_str("tan")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "tan")), (Some(v_str("asin")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "asin")), (Some(v_str("acos")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "acos")), (Some(v_str("atan")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "atan")), (Some(v_str("atan2")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "atan2")), (Some(v_str("hypot")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "hypot")), (Some(v_str("degrees")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "degrees")), (Some(v_str("radians")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "radians")), (Some(v_str("exp")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "exp")), (Some(v_str("log")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log")), (Some(v_str("log10")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log10")), (Some(v_str("log2")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log2"))]));
let t243_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_functions = v_functions.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); move || {
    cell_store(&v_result, py_call_no_kw(&py_subscript(&cell_load(&v_functions, "functions"), &cell_load(&v_name, "name")), &py_arg_list(vec![ArgPart::Star(cell_load(&v_numbers, "numbers"))])));
} }));
match t243_result {
    Ok(()) => {}
    Err(t244_exc) => {
        let t244_exc = match t244_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t245_matched = false;
        if !t245_matched && py_exc_matches(&t244_exc, &v_tuple(vec![py_builtin("OverflowError"), py_builtin("ValueError")])) {
            t245_matched = true;
            py_current_exc_push(t244_exc.clone());
            let t246_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t246_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t245_matched {
            py_raise_value(t244_exc);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
})), ("_finite_number", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t247_bound = py_bind("_finite_number", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t247_bound[0].clone());
let v_line = cell(t247_bound[1].clone());
let v_name = cell(t247_bound[2].clone());
let v_self = cell(self_value.clone());
let v_number = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
let t249_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_number = v_number.clone(); move || {
    cell_store(&v_result, py_call_no_kw(&py_builtin("float"), &[cell_load(&v_number, "number")]));
} }));
match t249_result {
    Ok(()) => {}
    Err(t250_exc) => {
        let t250_exc = match t250_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t251_matched = false;
        if !t251_matched && py_exc_matches(&t250_exc, &py_builtin("OverflowError")) {
            t251_matched = true;
            py_current_exc_push(t250_exc.clone());
            let t252_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t252_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t251_matched {
            py_raise_value(t250_exc);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
})), ("_power", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t253_bound = py_bind("_power", &["base", "exponent", "line"], vec![], &[], vec![], args, kwargs);
let v_base = cell(t253_bound[0].clone());
let v_exponent = cell(t253_bound[1].clone());
let v_line = cell(t253_bound[2].clone());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_base, "base"), py_builtin("int")]), { let v_exponent = v_exponent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_exponent, "exponent"), py_builtin("int")]), { let v_exponent = v_exponent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_exponent, "exponent"), &v_int(0))) }) })) {
    if py_truthy(&py_and(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_base, "base")]), &v_int(1))), { let v_exponent = v_exponent.clone(); let v_base = v_base.clone(); move || v_bool(py_compare_op(">", &py_bin_op("*", &cell_load(&v_exponent, "exponent"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log10", &[py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_base, "base")])])), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return py_bin_op("**", &cell_load(&v_base, "base"), &cell_load(&v_exponent, "exponent"));
}
if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_base, "base"), &v_int(0))), { let v_exponent = v_exponent.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_exponent, "exponent"), &v_int(0))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 を負の数で累乗することはできません"]))]));
}
if py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_base, "base"), &v_int(0))), { let v_exponent = v_exponent.clone(); move || v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_exponent, "exponent"), py_builtin("int")]), { let v_exponent = v_exponent.clone(); move || py_call_method_no_kw(&cell_load(&v_exponent, "exponent"), "is_integer", &[]) }))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 負の数を小数で累乗することはできません"]))]));
}
let t255_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_base = v_base.clone(); let v_exponent = v_exponent.clone(); move || {
    cell_store(&v_result, py_bin_op("**", &py_call_no_kw(&py_builtin("float"), &[cell_load(&v_base, "base")]), &py_call_no_kw(&py_builtin("float"), &[cell_load(&v_exponent, "exponent")])));
} }));
match t255_result {
    Ok(()) => {}
    Err(t256_exc) => {
        let t256_exc = match t256_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t257_matched = false;
        if !t257_matched && py_exc_matches(&t256_exc, &py_builtin("OverflowError")) {
            t257_matched = true;
            py_current_exc_push(t256_exc.clone());
            let t258_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t258_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t257_matched {
            py_raise_value(t256_exc);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
})), ("_random_below", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t259_bound = py_bind("_random_below", &["count"], vec![], &[], vec![], args, kwargs);
let v_count = cell(t259_bound[0].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_bits = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_count, "count"), &v_int(1)))) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_next_random", &[]);
    return v_int(0);
}
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_bin_op("<<", &v_int(1), &v_int(64))))) {
    cell_store(&v_bits, py_call_method_no_kw(&cell_load(&v_count, "count"), "bit_length", &[]));
    while py_truthy(&v_bool(true)) {
        cell_store(&v_value, v_int(0));
        let t261_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("//", &py_bin_op("+", &cell_load(&v_bits, "bits"), &v_int(63)), &v_int(64))]));
        loop {
            let Some(t263_item) = py_iter_next(&t261_iter) else { break; };
            cell_store(&v__, t263_item);
            cell_store(&v_value, py_bin_op("|", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(64)), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_next_random", &[])));
        }
        cell_store(&v_value, py_aug_assign(">>", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &py_bin_op("//", &py_bin_op("+", &cell_load(&v_bits, "bits"), &v_int(63)), &v_int(64)), &v_int(64)), &cell_load(&v_bits, "bits"))));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_count, "count")))) {
            return cell_load(&v_value, "value");
        }
    }
}
cell_store(&v_limit, py_bin_op("-", &py_bin_op("<<", &v_int(1), &v_int(64)), &py_bin_op("%", &py_bin_op("<<", &v_int(1), &v_int(64)), &cell_load(&v_count, "count"))));
while py_truthy(&v_bool(true)) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_next_random", &[]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_limit, "limit")))) {
        return py_bin_op("%", &cell_load(&v_value, "value"), &cell_load(&v_count, "count"));
    }
}
v_none()
})), ("_next_random", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t265_bound = py_bind("_next_random", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_bin_op("&", &py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "_random_state"), &v_int_str("11400714819323198485")), &py_load_global(&g_get("_evaluator_numeric_expansion._MASK64"), "_MASK64")));
cell_store(&v_value, py_attr(&cell_load(&v_self, "self"), "_random_state"));
cell_store(&v_value, py_bin_op("&", &py_bin_op("*", &py_bin_op("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(30))), &v_int_str("13787848793156543929")), &py_load_global(&g_get("_evaluator_numeric_expansion._MASK64"), "_MASK64")));
cell_store(&v_value, py_bin_op("&", &py_bin_op("*", &py_bin_op("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(27))), &v_int_str("10723151780598845931")), &py_load_global(&g_get("_evaluator_numeric_expansion._MASK64"), "_MASK64")));
return py_bin_op("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(31)));
}))], t1_class_vars.clone());
    g_set("_evaluator_numeric_expansion._NumericExpansionMixin", t266_class);
}
