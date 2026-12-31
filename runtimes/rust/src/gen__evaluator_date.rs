// 📌 生成コード: src/asl/_evaluator_date.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_date() {
    g_set("_evaluator_date.datetime", py_module_of("datetime"));
    g_set("_evaluator_date._DATE_TEXT", py_load_global(&g_get("_evaluator_common._DATE_TEXT"), "_DATE_TEXT"));
    g_set("_evaluator_date._LIST_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"));
    g_set("_evaluator_date._TIME_TEXT", py_load_global(&g_get("_evaluator_common._TIME_TEXT"), "_TIME_TEXT"));
    g_set("_evaluator_date._WEEKDAY_NAMES", py_load_global(&g_get("_evaluator_common._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"));
    g_set("_evaluator_date.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t307_class = py_make_class("_DateMixin", vec![], vec![("_date_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_date_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_age = cell(v_unbound());
let v_amount = cell(v_unbound());
let v_base = cell(v_unbound());
let v_birth = cell(v_unbound());
let v_bounds = cell(v_unbound());
let v_cells = cell(v_unbound());
let v_chosen = cell(v_unbound());
let v_chosen_has_time = cell(v_unbound());
let v_count = cell(v_unbound());
let v_day = cell(v_unbound());
let v_days = cell(v_unbound());
let v_difference = cell(v_unbound());
let v_elapsed = cell(v_unbound());
let v_elapsed_days = cell(v_unbound());
let v_end = cell(v_unbound());
let v_end_year = cell(v_unbound());
let v_era = cell(v_unbound());
let v_era_year = cell(v_unbound());
let v_first = cell(v_unbound());
let v_first_day = cell(v_unbound());
let v_first_end = cell(v_unbound());
let v_first_index = cell(v_unbound());
let v_first_month = cell(v_unbound());
let v_first_start = cell(v_unbound());
let v_fiscal = cell(v_unbound());
let v_full_weeks = cell(v_unbound());
let v_half_index = cell(v_unbound());
let v_has_time = cell(v_unbound());
let v_hour = cell(v_unbound());
let v_index = cell(v_unbound());
let v_is_leap_year = cell(v_unbound());
let v_iso = cell(v_unbound());
let v_label = cell(v_unbound());
let v_labels = cell(v_unbound());
let v_last = cell(v_unbound());
let v_last_index = cell(v_unbound());
let v_last_month = cell(v_unbound());
let v_last_week = cell(v_unbound());
let v_leap_years = cell(v_unbound());
let v_leap_years_through = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_lower_has_time = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_matches = cell(v_unbound());
let v_minute = cell(v_unbound());
let v_moment = cell(v_unbound());
let v_moments = cell(v_unbound());
let v_month = cell(v_unbound());
let v_month_days = cell(v_unbound());
let v_months = cell(v_unbound());
let v_nth = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_on = cell(v_unbound());
let v_ordinal = cell(v_unbound());
let v_overlap_end = cell(v_unbound());
let v_overlap_start = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_pattern = cell(v_unbound());
let v_period_days = cell(v_unbound());
let v_period_index = cell(v_unbound());
let v_period_months = cell(v_unbound());
let v_quarter_days = cell(v_unbound());
let v_quarter_index = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_second = cell(v_unbound());
let v_second_end = cell(v_unbound());
let v_second_start = cell(v_unbound());
let v_seconds = cell(v_unbound());
let v_shifted = cell(v_unbound());
let v_sign = cell(v_unbound());
let v_span = cell(v_unbound());
let v_start = cell(v_unbound());
let v_start_index = cell(v_unbound());
let v_start_year = cell(v_unbound());
let v_target = cell(v_unbound());
let v_text = cell(v_unbound());
let v_unit = cell(v_unbound());
let v_upper = cell(v_unbound());
let v_upper_has_time = cell(v_unbound());
let v_value = cell(v_unbound());
let v_week = cell(v_unbound());
let v_weekday = cell(v_unbound());
let v_weekend = cell(v_unbound());
let v_weeks = cell(v_unbound());
let v_whole = cell(v_unbound());
let v_year = cell(v_unbound());
let v_year_days = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_age = v_age.clone(); let v_amount = v_amount.clone(); let v_base = v_base.clone(); let v_birth = v_birth.clone(); let v_bounds = v_bounds.clone(); let v_cells = v_cells.clone(); let v_chosen = v_chosen.clone(); let v_chosen_has_time = v_chosen_has_time.clone(); let v_count = v_count.clone(); let v_day = v_day.clone(); let v_days = v_days.clone(); let v_difference = v_difference.clone(); let v_elapsed = v_elapsed.clone(); let v_elapsed_days = v_elapsed_days.clone(); let v_end = v_end.clone(); let v_end_year = v_end_year.clone(); let v_era = v_era.clone(); let v_era_year = v_era_year.clone(); let v_first = v_first.clone(); let v_first_day = v_first_day.clone(); let v_first_end = v_first_end.clone(); let v_first_index = v_first_index.clone(); let v_first_month = v_first_month.clone(); let v_first_start = v_first_start.clone(); let v_fiscal = v_fiscal.clone(); let v_full_weeks = v_full_weeks.clone(); let v_half_index = v_half_index.clone(); let v_has_time = v_has_time.clone(); let v_hour = v_hour.clone(); let v_index = v_index.clone(); let v_is_leap_year = v_is_leap_year.clone(); let v_iso = v_iso.clone(); let v_label = v_label.clone(); let v_labels = v_labels.clone(); let v_last = v_last.clone(); let v_last_index = v_last_index.clone(); let v_last_month = v_last_month.clone(); let v_last_week = v_last_week.clone(); let v_leap_years = v_leap_years.clone(); let v_leap_years_through = v_leap_years_through.clone(); let v_line = v_line.clone(); let v_lower = v_lower.clone(); let v_lower_has_time = v_lower_has_time.clone(); let v_matched = v_matched.clone(); let v_matches = v_matches.clone(); let v_minute = v_minute.clone(); let v_moment = v_moment.clone(); let v_moments = v_moments.clone(); let v_month = v_month.clone(); let v_month_days = v_month_days.clone(); let v_months = v_months.clone(); let v_name = v_name.clone(); let v_nth = v_nth.clone(); let v_offset = v_offset.clone(); let v_on = v_on.clone(); let v_ordinal = v_ordinal.clone(); let v_overlap_end = v_overlap_end.clone(); let v_overlap_start = v_overlap_start.clone(); let v_parts = v_parts.clone(); let v_pattern = v_pattern.clone(); let v_period_days = v_period_days.clone(); let v_period_index = v_period_index.clone(); let v_period_months = v_period_months.clone(); let v_quarter_days = v_quarter_days.clone(); let v_quarter_index = v_quarter_index.clone(); let v_rest = v_rest.clone(); let v_second = v_second.clone(); let v_second_end = v_second_end.clone(); let v_second_start = v_second_start.clone(); let v_seconds = v_seconds.clone(); let v_self = v_self.clone(); let v_shifted = v_shifted.clone(); let v_sign = v_sign.clone(); let v_span = v_span.clone(); let v_start = v_start.clone(); let v_start_index = v_start_index.clone(); let v_start_year = v_start_year.clone(); let v_target = v_target.clone(); let v_text = v_text.clone(); let v_unit = v_unit.clone(); let v_upper = v_upper.clone(); let v_upper_has_time = v_upper_has_time.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_week = v_week.clone(); let v_weekday = v_weekday.clone(); let v_weekend = v_weekend.clone(); let v_weeks = v_weeks.clone(); let v_whole = v_whole.clone(); let v_year = v_year.clone(); let v_year_days = v_year_days.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("today")))) {
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_current_moment", &[]), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("now")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_current_moment", &[])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("date"), v_str("datetime")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_labels, v_tuple(vec![v_str("年"), v_str("月"), v_str("日"), v_str("時"), v_str("分"), v_str("秒")]));
        cell_store(&v_parts, { let v_values = v_values.clone(); let v_labels = v_labels.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_label = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_values, "values"), cell_load(&v_labels, "labels")], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_value, t5_unpack[0].clone());
        cell_store(&v_label, t5_unpack[1].clone());
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_label, "label")]));
    }
    v_list(items)
} });
        cell_store(&v_moment, py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[cell_load(&v_parts, "parts"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date")))) {
            signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[]), "isoformat", &[]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_moment, "moment")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("year"), v_str("month"), v_str("day"), v_str("hour"), v_str("minute"), v_str("second"), v_str("weekday")]), &cell_load(&v_name, "name")))) {
        let t6_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t6_unpack[0].clone());
        cell_store(&v__, t6_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday")))) {
            signal_return(py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[])));
        }
        signal_return(py_call_no_kw(&py_builtin("getattr"), &[cell_load(&v_moment, "moment"), cell_load(&v_name, "name")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_months"), v_str("add_years")]), &cell_load(&v_name, "name")))) {
        let t7_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t7_unpack[0].clone());
        cell_store(&v_has_time, t7_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_months, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_months")))), { let v_amount = v_amount.clone(); move || cell_load(&v_amount, "amount") }, { let v_amount = v_amount.clone(); move || py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(12)) }));
        cell_store(&v_shifted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_shift_months", &[cell_load(&v_moment, "moment"), cell_load(&v_months, "months")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_days"), v_str("add_weeks"), v_str("add_hours"), v_str("add_minutes"), v_str("add_seconds")]), &cell_load(&v_name, "name")))) {
        let t8_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t8_unpack[0].clone());
        cell_store(&v_has_time, t8_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_name, "name"), "removeprefix", &[v_str("add_")]));
        let t10_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_shifted = v_shifted.clone(); let v_moment = v_moment.clone(); let v_unit = v_unit.clone(); let v_amount = v_amount.clone(); move || {
    cell_store(&v_shifted, py_bin_op("+", &cell_load(&v_moment, "moment"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(None, py_dict_literal(vec![(Some(cell_load(&v_unit, "unit")), cell_load(&v_amount, "amount"))]))]))));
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
                    let t13_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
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
        if py_truthy(&py_or(&cell_load(&v_has_time, "has_time"), { let v_unit = v_unit.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("days"), v_str("weeks")]), &cell_load(&v_unit, "unit"))) })) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("months_between"), v_str("years_between")]), &cell_load(&v_name, "name")))) {
        let t14_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t14_unpack[0].clone());
        cell_store(&v__, t14_unpack[1].clone());
        let t15_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t15_unpack[0].clone());
        cell_store(&v__, t15_unpack[1].clone());
        cell_store(&v_months, py_call_method_no_kw(&cell_load(&v_self, "self"), "_complete_months", &[py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]), py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[])]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("months_between")))) {
            signal_return(cell_load(&v_months, "months"));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(12)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(12))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_number"), v_str("is_weekend"), v_str("is_leap_year"), v_str("days_in_month"), v_str("start_of_month"), v_str("end_of_month")]), &cell_load(&v_name, "name")))) {
        let t16_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t16_unpack[0].clone());
        cell_store(&v_has_time, t16_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_number")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_moment, "moment"), "isoweekday", &[]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_weekend")))) {
            signal_return(v_bool(py_compare_op(">=", &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[]), &v_int(5))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_leap_year")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[py_attr(&cell_load(&v_moment, "moment"), "year")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_month")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_month")))) {
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("day"), v_int(1))])));
        } else {
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("day"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")]))])));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_short"), v_str("is_weekday"), v_str("day_of_year"), v_str("week_of_year"), v_str("quarter"), v_str("date_text")]), &cell_load(&v_name, "name")))) {
        let t17_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t17_unpack[0].clone());
        cell_store(&v__, t17_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_short")))) {
            signal_return(py_subscript(&py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[])), &v_int(0)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_weekday")))) {
            signal_return(v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[]), &v_int(5))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("day_of_year")))) {
            signal_return(py_attr(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "timetuple", &[]), "tm_yday"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("week_of_year")))) {
            signal_return(py_subscript(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "isocalendar", &[]), &v_int(1)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quarter")))) {
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(1)));
        }
        signal_return(v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "year"), 0, ""), "年", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "month"), 0, ""), "月", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "day"), 0, ""), "日（", &py_fstr_value(&py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[])), 0, ""), "）"])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_week"), v_str("end_of_week"), v_str("start_of_year"), v_str("end_of_year")]), &cell_load(&v_name, "name")))) {
        let t18_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t18_unpack[0].clone());
        cell_store(&v_has_time, t18_unpack[1].clone());
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_week"), v_str("end_of_week")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[]));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("end_of_week")))) {
                cell_store(&v_offset, py_aug_assign("-", &cell_load(&v_offset, "offset"), &v_int(6)));
            }
            let t20_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_shifted = v_shifted.clone(); let v_moment = v_moment.clone(); let v_offset = v_offset.clone(); move || {
    cell_store(&v_shifted, py_bin_op("-", &cell_load(&v_moment, "moment"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))));
} }));
            match t20_result {
                Ok(()) => {}
                Err(t21_exc) => {
                    let t21_exc = match t21_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t22_matched = false;
                    if !t22_matched && py_exc_matches(&t21_exc, &py_builtin("OverflowError")) {
                        t22_matched = true;
                        py_current_exc_push(t21_exc.clone());
                        let t23_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t23_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t22_matched {
                        py_raise_value(t21_exc);
                    }
                }
            }
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_year")))) {
                cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("month"), v_int(1)), (Some("day"), v_int(1))])));
            } else {
                cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("month"), v_int(12)), (Some("day"), v_int(31))])));
            }
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("minutes_between"), v_str("hours_between"), v_str("weeks_between"), v_str("business_days_between")]), &cell_load(&v_name, "name")))) {
        let t24_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t24_unpack[0].clone());
        cell_store(&v__, t24_unpack[1].clone());
        let t25_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t25_unpack[0].clone());
        cell_store(&v__, t25_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weeks_between")))) {
            cell_store(&v_days, py_attr(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[]), &py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[])), "days"));
            cell_store(&v_weeks, py_bin_op("//", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_days, "days")]), &v_int(7)));
            signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_days, "days"), &v_int(0)))), { let v_weeks = v_weeks.clone(); move || py_unary("-", &cell_load(&v_weeks, "weeks")) }, { let v_weeks = v_weeks.clone(); move || cell_load(&v_weeks, "weeks") }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("business_days_between")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_business_days_between", &[py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]), py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[])]));
        }
        cell_store(&v_difference, py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")));
        cell_store(&v_seconds, py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_difference, "difference"), "days"), &v_int(86400)), &py_attr(&cell_load(&v_difference, "difference"), "seconds")));
        cell_store(&v_unit, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minutes_between")))), move || v_int(60), move || v_int(3600)));
        cell_store(&v_whole, py_bin_op("//", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_seconds, "seconds")]), &cell_load(&v_unit, "unit")));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_seconds, "seconds"), &v_int(0)))), { let v_whole = v_whole.clone(); move || py_unary("-", &cell_load(&v_whole, "whole")) }, { let v_whole = v_whole.clone(); move || cell_load(&v_whole, "whole") }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_business_days")))) {
        let t26_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t26_unpack[0].clone());
        cell_store(&v_has_time, t26_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_shifted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_shift_business_days", &[cell_load(&v_moment, "moment"), cell_load(&v_amount, "amount")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("duration_text")))) {
        cell_store(&v_seconds, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("秒数")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_duration_text", &[cell_load(&v_seconds, "seconds")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_date"), v_str("is_valid_datetime")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_matched, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date._DATE_TEXT"), "_DATE_TEXT"), "fullmatch", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[])]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_matched, "matched"), &v_none()))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(!py_eq(&v_bool(!py_is(&py_subscript(&py_call_method_no_kw(&cell_load(&v_matched, "matched"), "groups", &[]), &v_int(3)), &v_none())), &v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_datetime")))))) {
            signal_return(v_bool(false));
        }
        let t28_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
} }));
        match t28_result {
            Ok(()) => {}
            Err(t29_exc) => {
                let t29_exc = match t29_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t30_matched = false;
                if !t30_matched && py_exc_matches(&t29_exc, &py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError")) {
                    t30_matched = true;
                    py_current_exc_push(t29_exc.clone());
                    let t31_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t31_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t30_matched {
                    py_raise_value(t29_exc);
                }
            }
        }
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_before"), v_str("is_after"), v_str("is_same_day")]), &cell_load(&v_name, "name")))) {
        let t32_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_first, t32_unpack[0].clone());
        cell_store(&v__, t32_unpack[1].clone());
        let t33_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_second, t33_unpack[0].clone());
        cell_store(&v__, t33_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_day")))) {
            signal_return(v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_first, "first"), "date", &[]), &py_call_method_no_kw(&cell_load(&v_second, "second"), "date", &[]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_before")))) {
            signal_return(v_bool(py_compare_op("<", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))));
        }
        signal_return(v_bool(py_compare_op(">", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_between_dates"), v_str("clamp_date")]), &cell_load(&v_name, "name")))) {
        let t34_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t34_unpack[0].clone());
        cell_store(&v_has_time, t34_unpack[1].clone());
        let t35_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_lower, t35_unpack[0].clone());
        cell_store(&v_lower_has_time, t35_unpack[1].clone());
        let t36_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_upper, t36_unpack[0].clone());
        cell_store(&v_upper_has_time, t36_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_between_dates")))) {
            signal_return({
    let t37_cmp = cell_load(&v_lower, "lower");
    let mut t38_cmp_result = true;
    let t39_cmp = if t38_cmp_result { cell_load(&v_moment, "moment") } else { v_none() };
    if t38_cmp_result && !py_compare_op("<=", &t37_cmp, &t39_cmp) { t38_cmp_result = false; }
    let t40_cmp = if t38_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t38_cmp_result && !py_compare_op("<=", &t39_cmp, &t40_cmp) { t38_cmp_result = false; }
    v_bool(t38_cmp_result)
});
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_moment, "moment"), &cell_load(&v_lower, "lower")))) {
            let t41_unpack = py_unpack(&v_tuple(vec![cell_load(&v_lower, "lower"), cell_load(&v_lower_has_time, "lower_has_time")]), 2);
            cell_store(&v_chosen, t41_unpack[0].clone());
            cell_store(&v_chosen_has_time, t41_unpack[1].clone());
        } else {
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_moment, "moment"), &cell_load(&v_upper, "upper")))) {
                let t42_unpack = py_unpack(&v_tuple(vec![cell_load(&v_upper, "upper"), cell_load(&v_upper_has_time, "upper_has_time")]), 2);
                cell_store(&v_chosen, t42_unpack[0].clone());
                cell_store(&v_chosen_has_time, t42_unpack[1].clone());
            } else {
                let t43_unpack = py_unpack(&v_tuple(vec![cell_load(&v_moment, "moment"), cell_load(&v_has_time, "has_time")]), 2);
                cell_store(&v_chosen, t43_unpack[0].clone());
                cell_store(&v_chosen_has_time, t43_unpack[1].clone());
            }
        }
        if py_truthy(&cell_load(&v_chosen_has_time, "chosen_has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_chosen, "chosen")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_chosen, "chosen"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date_range")))) {
        let t44_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t44_unpack[0].clone());
        cell_store(&v__, t44_unpack[1].clone());
        let t45_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t45_unpack[0].clone());
        cell_store(&v__, t45_unpack[1].clone());
        cell_store(&v_count, py_bin_op("+", &py_attr(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[]), &py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[])), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_count, "count"), &v_int(0)))) {
            signal_return(v_list(vec![]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_load_global(&g_get("_evaluator_date._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_range の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_date._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
        }
        cell_store(&v_first_day, py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]));
        signal_return({ let v_count = v_count.clone(); let v_first_day = v_first_day.clone(); {
    let v_offset = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t46_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t47_item) = py_iter_next(&t46_iter) else { break; };
        cell_store(&v_offset, t47_item);
        items.push(py_call_method_no_kw(&py_bin_op("+", &cell_load(&v_first_day, "first_day"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "isoformat", &[]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nth_weekday_of_month")))) {
        cell_store(&v_year, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")]));
        cell_store(&v_month, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")]));
        cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
        cell_store(&v_nth, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("何番目か")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t48_cmp = v_int(1);
    let mut t49_cmp_result = true;
    let t50_cmp = if t49_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t49_cmp_result && !py_compare_op("<=", &t48_cmp, &t50_cmp) { t49_cmp_result = false; }
    let t51_cmp = if t49_cmp_result { v_int(7) } else { v_none() };
    if t49_cmp_result && !py_compare_op("<=", &t50_cmp, &t51_cmp) { t49_cmp_result = false; }
    v_bool(t49_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_weekday_of_month の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_nth, "nth"), &v_int(0))), { let v_nth = v_nth.clone(); move || v_bool(!py_truthy(&{
    let t52_cmp = py_unary("-", &v_int(5));
    let mut t53_cmp_result = true;
    let t54_cmp = if t53_cmp_result { cell_load(&v_nth, "nth") } else { v_none() };
    if t53_cmp_result && !py_compare_op("<=", &t52_cmp, &t54_cmp) { t53_cmp_result = false; }
    let t55_cmp = if t53_cmp_result { v_int(5) } else { v_none() };
    if t53_cmp_result && !py_compare_op("<=", &t54_cmp, &t55_cmp) { t53_cmp_result = false; }
    v_bool(t53_cmp_result)
})) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_weekday_of_month の何番目かは1 から 5、または末尾から数える -1 から -5 で書いてください"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "date", &[]));
        cell_store(&v_month_days, py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[cell_load(&v_year, "year"), cell_load(&v_month, "month")]));
        cell_store(&v_matches, { let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); let v_weekday = v_weekday.clone(); {
    let v_day = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t56_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_month_days, "month_days"), &v_int(1))]));
    loop {
        let Some(t57_item) = py_iter_next(&t56_iter) else { break; };
        cell_store(&v_day, t57_item);
        if py_truthy(&v_bool(py_eq(&py_call_method_no_kw(&py_call_method(&cell_load(&v_first, "first"), "replace", &[], &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "isoweekday", &[]), &cell_load(&v_weekday, "weekday")))) {
            items.push(cell_load(&v_day, "day"));
        }
    }
    v_list(items)
} });
        cell_store(&v_index, py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_nth, "nth"), &v_int(0)))), { let v_nth = v_nth.clone(); move || py_bin_op("-", &cell_load(&v_nth, "nth"), &v_int(1)) }, { let v_matches = v_matches.clone(); let v_nth = v_nth.clone(); move || py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &cell_load(&v_nth, "nth")) }));
        if py_truthy(&v_bool(!py_truthy(&{
    let t58_cmp = v_int(0);
    let mut t59_cmp_result = true;
    let t60_cmp = if t59_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t59_cmp_result && !py_compare_op("<=", &t58_cmp, &t60_cmp) { t59_cmp_result = false; }
    let t61_cmp = if t59_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]) } else { v_none() };
    if t59_cmp_result && !py_compare_op("<", &t60_cmp, &t61_cmp) { t59_cmp_result = false; }
    v_bool(t59_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_weekday_of_month のその曜日はその月にありません"]))]));
        }
        signal_return(py_call_method_no_kw(&py_call_method(&cell_load(&v_first, "first"), "replace", &[], &py_kwargs(vec![(Some("day"), py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_index, "index")))])), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_quarter"), v_str("end_of_quarter")]), &cell_load(&v_name, "name")))) {
        let t62_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t62_unpack[0].clone());
        cell_store(&v_has_time, t62_unpack[1].clone());
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_quarter")))) {
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("month"), cell_load(&v_first_month, "first_month")), (Some("day"), v_int(1))])));
        } else {
            cell_store(&v_last_month, py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(2)));
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("month"), cell_load(&v_last_month, "last_month")), (Some("day"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_last_month, "last_month")]))])));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("age_on")))) {
        let t63_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_birth, t63_unpack[0].clone());
        cell_store(&v__, t63_unpack[1].clone());
        let t64_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_on, t64_unpack[0].clone());
        cell_store(&v__, t64_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_on, "on"), "date", &[]), &py_call_method_no_kw(&cell_load(&v_birth, "birth"), "date", &[])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": age_on の対象日は誕生日以降で書いてください"]))]));
        }
        cell_store(&v_age, py_bin_op("-", &py_attr(&cell_load(&v_on, "on"), "year"), &py_attr(&cell_load(&v_birth, "birth"), "year")));
        if py_truthy(&v_bool(py_compare_op("<", &v_tuple(vec![py_attr(&cell_load(&v_on, "on"), "month"), py_attr(&cell_load(&v_on, "on"), "day")]), &v_tuple(vec![py_attr(&cell_load(&v_birth, "birth"), "month"), py_attr(&cell_load(&v_birth, "birth"), "day")])))) {
            cell_store(&v_age, py_aug_assign("-", &cell_load(&v_age, "age"), &v_int(1)));
        }
        signal_return(cell_load(&v_age, "age"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("month_calendar")))) {
        cell_store(&v_year, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")]));
        cell_store(&v_month, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")]));
        cell_store(&v_first, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "date", &[]));
        cell_store(&v_cells, py_bin_op("+", &py_bin_op("*", &v_list(vec![v_int(0)]), &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[])), &py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[cell_load(&v_year, "year"), cell_load(&v_month, "month")]), &v_int(1))])])));
        while py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_cells, "cells")]), &v_int(7))) {
            let _ = py_call_method_no_kw(&cell_load(&v_cells, "cells"), "append", &[v_int(0)]);
        }
        signal_return({ let v_cells = v_cells.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t66_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_cells, "cells")]), v_int(7)]));
    loop {
        let Some(t67_item) = py_iter_next(&t66_iter) else { break; };
        cell_store(&v_index, t67_item);
        items.push(py_subscript(&cell_load(&v_cells, "cells"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(7)), step: v_none() }))));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_year")))) {
        let t68_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t68_unpack[0].clone());
        cell_store(&v__, t68_unpack[1].clone());
        signal_return(py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[py_attr(&cell_load(&v_moment, "moment"), "year")])), move || v_int(366), move || v_int(365)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("next_weekday"), v_str("prev_weekday")]), &cell_load(&v_name, "name")))) {
        let t69_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t69_unpack[0].clone());
        cell_store(&v_has_time, t69_unpack[1].clone());
        cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t70_cmp = v_int(1);
    let mut t71_cmp_result = true;
    let t72_cmp = if t71_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t71_cmp_result && !py_compare_op("<=", &t70_cmp, &t72_cmp) { t71_cmp_result = false; }
    let t73_cmp = if t71_cmp_result { v_int(7) } else { v_none() };
    if t71_cmp_result && !py_compare_op("<=", &t72_cmp, &t73_cmp) { t71_cmp_result = false; }
    v_bool(t71_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("next_weekday")))) {
            cell_store(&v_offset, py_or(&py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "isoweekday", &[])), &v_int(7)), move || v_int(7)));
        } else {
            cell_store(&v_offset, py_unary("-", &py_or(&py_bin_op("%", &py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "isoweekday", &[]), &cell_load(&v_weekday, "weekday")), &v_int(7)), move || v_int(7))));
        }
        let t75_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_shifted = v_shifted.clone(); let v_moment = v_moment.clone(); let v_offset = v_offset.clone(); move || {
    cell_store(&v_shifted, py_bin_op("+", &cell_load(&v_moment, "moment"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))));
} }));
        match t75_result {
            Ok(()) => {}
            Err(t76_exc) => {
                let t76_exc = match t76_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t77_matched = false;
                if !t77_matched && py_exc_matches(&t76_exc, &py_builtin("OverflowError")) {
                    t77_matched = true;
                    py_current_exc_push(t76_exc.clone());
                    let t78_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t78_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t77_matched {
                    py_raise_value(t76_exc);
                }
            }
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fiscal_year"), v_str("fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t79_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t79_unpack[0].clone());
        cell_store(&v__, t79_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fiscal_year")))) {
            signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        }
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(3)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("japanese_era")))) {
        let t80_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t80_unpack[0].clone());
        cell_store(&v__, t80_unpack[1].clone());
        cell_store(&v_day, py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[]));
        let t81_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("令和"), py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[v_int(2019), v_int(5), v_int(1)])]), v_tuple(vec![v_str("平成"), py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[v_int(1989), v_int(1), v_int(8)])]), v_tuple(vec![v_str("昭和"), py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[v_int(1926), v_int(12), v_int(25)])]), v_tuple(vec![v_str("大正"), py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[v_int(1912), v_int(7), v_int(30)])]), v_tuple(vec![v_str("明治"), py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[v_int(1868), v_int(9), v_int(8)])])]));
        loop {
            let Some(t83_item) = py_iter_next(&t81_iter) else { break; };
            let t84_unpack = py_unpack(&t83_item, 2);
            cell_store(&v_era, t84_unpack[0].clone());
            cell_store(&v_start, t84_unpack[1].clone());
            if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_day, "day"), &cell_load(&v_start, "start")))) {
                cell_store(&v_era_year, py_bin_op("+", &py_bin_op("-", &py_attr(&cell_load(&v_day, "day"), "year"), &py_attr(&cell_load(&v_start, "start"), "year")), &v_int(1)));
                cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_era_year, "era_year"), &v_int(1)))), move || v_str("元"), { let v_era_year = v_era_year.clone(); move || py_call_no_kw(&py_builtin("str"), &[cell_load(&v_era_year, "era_year")]) }));
                signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_era, "era"), 0, ""), &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "年"])));
            }
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": japanese_era は明治（1868-09-08）以降の日付で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("eto")))) {
        let t85_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t85_unpack[0].clone());
        cell_store(&v__, t85_unpack[1].clone());
        cell_store(&v_index, py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(4)), &v_int(60)));
        signal_return(py_bin_op("+", &py_subscript(&v_str("甲乙丙丁戊己庚辛壬癸"), &py_bin_op("%", &cell_load(&v_index, "index"), &v_int(10))), &py_subscript(&v_str("子丑寅卯辰巳午未申酉戌亥"), &py_bin_op("%", &cell_load(&v_index, "index"), &v_int(12)))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zodiac_sign")))) {
        let t86_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t86_unpack[0].clone());
        cell_store(&v__, t86_unpack[1].clone());
        cell_store(&v_bounds, v_tuple(vec![v_tuple(vec![v_int(1), v_int(20), v_str("水瓶座")]), v_tuple(vec![v_int(2), v_int(19), v_str("魚座")]), v_tuple(vec![v_int(3), v_int(21), v_str("牡羊座")]), v_tuple(vec![v_int(4), v_int(20), v_str("牡牛座")]), v_tuple(vec![v_int(5), v_int(21), v_str("双子座")]), v_tuple(vec![v_int(6), v_int(22), v_str("蟹座")]), v_tuple(vec![v_int(7), v_int(23), v_str("獅子座")]), v_tuple(vec![v_int(8), v_int(23), v_str("乙女座")]), v_tuple(vec![v_int(9), v_int(23), v_str("天秤座")]), v_tuple(vec![v_int(10), v_int(24), v_str("蠍座")]), v_tuple(vec![v_int(11), v_int(23), v_str("射手座")]), v_tuple(vec![v_int(12), v_int(22), v_str("山羊座")])]));
        cell_store(&v_sign, v_str("山羊座"));
        let t87_iter = py_iterate(&cell_load(&v_bounds, "bounds"));
        loop {
            let Some(t89_item) = py_iter_next(&t87_iter) else { break; };
            let t90_unpack = py_unpack(&t89_item, 3);
            cell_store(&v_month, t90_unpack[0].clone());
            cell_store(&v_day, t90_unpack[1].clone());
            cell_store(&v_label, t90_unpack[2].clone());
            if py_truthy(&v_bool(py_compare_op(">=", &v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![cell_load(&v_month, "month"), cell_load(&v_day, "day")])))) {
                cell_store(&v_sign, cell_load(&v_label, "label"));
            }
        }
        signal_return(cell_load(&v_sign, "sign"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("season")))) {
        let t91_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t91_unpack[0].clone());
        cell_store(&v__, t91_unpack[1].clone());
        signal_return(py_subscript(&v_tuple(vec![v_str("冬"), v_str("春"), v_str("夏"), v_str("秋")]), &py_bin_op("//", &py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(12)), &v_int(3))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_day_text")))) {
        let t92_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t92_unpack[0].clone());
        cell_store(&v__, t92_unpack[1].clone());
        let t93_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_base, t93_unpack[0].clone());
        cell_store(&v__, t93_unpack[1].clone());
        cell_store(&v_difference, py_attr(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[]), &py_call_method_no_kw(&cell_load(&v_base, "base"), "date", &[])), "days"));
        cell_store(&v_labels, py_dict_literal(vec![(Some(py_unary("-", &v_int(2))), v_str("一昨日")), (Some(py_unary("-", &v_int(1))), v_str("昨日")), (Some(v_int(0)), v_str("今日")), (Some(v_int(1)), v_str("明日")), (Some(v_int(2)), v_str("明後日"))]));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_labels, "labels"), &cell_load(&v_difference, "difference")))) {
            signal_return(py_subscript(&cell_load(&v_labels, "labels"), &cell_load(&v_difference, "difference")));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_difference, "difference"), &v_int(0)))) {
            signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_difference, "difference"), 0, ""), "日後"])));
        }
        signal_return(v_string(py_fstr(&[&py_fstr_value(&py_unary("-", &cell_load(&v_difference, "difference")), 0, ""), "日前"])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("overlap_days")))) {
        cell_store(&v_moments, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t94_iter = py_iterate(&cell_load(&v_values, "values"));
    loop {
        let Some(t95_item) = py_iter_next(&t94_iter) else { break; };
        cell_store(&v_value, t95_item);
        items.push(py_call_method_no_kw(&py_subscript(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), &v_int(0)), "date", &[]));
    }
    v_list(items)
} });
        let t96_unpack = py_unpack(&cell_load(&v_moments, "moments"), 4);
        cell_store(&v_first_start, t96_unpack[0].clone());
        cell_store(&v_first_end, t96_unpack[1].clone());
        cell_store(&v_second_start, t96_unpack[2].clone());
        cell_store(&v_second_end, t96_unpack[3].clone());
        if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_first_start, "first_start"), &cell_load(&v_first_end, "first_end"))), { let v_second_start = v_second_start.clone(); let v_second_end = v_second_end.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second_start, "second_start"), &cell_load(&v_second_end, "second_end"))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": overlap_days の開始は終了以下で書いてください"]))]));
        }
        cell_store(&v_overlap_start, py_call_no_kw(&py_builtin("max"), &[cell_load(&v_first_start, "first_start"), cell_load(&v_second_start, "second_start")]));
        cell_store(&v_overlap_end, py_call_no_kw(&py_builtin("min"), &[cell_load(&v_first_end, "first_end"), cell_load(&v_second_end, "second_end")]));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_overlap_start, "overlap_start"), &cell_load(&v_overlap_end, "overlap_end")))) {
            signal_return(v_int(0));
        }
        signal_return(py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_overlap_end, "overlap_end"), &cell_load(&v_overlap_start, "overlap_start")), "days"), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("month_range")))) {
        let t97_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t97_unpack[0].clone());
        cell_store(&v__, t97_unpack[1].clone());
        let t98_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t98_unpack[0].clone());
        cell_store(&v__, t98_unpack[1].clone());
        cell_store(&v_first_index, py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_start, "start"), "year"), &v_int(12)), &py_attr(&cell_load(&v_start, "start"), "month")), &v_int(1)));
        cell_store(&v_last_index, py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_end, "end"), "year"), &v_int(12)), &py_attr(&cell_load(&v_end, "end"), "month")), &v_int(1)));
        signal_return({ let v_first_index = v_first_index.clone(); let v_last_index = v_last_index.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t99_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first_index, "first_index"), py_bin_op("+", &cell_load(&v_last_index, "last_index"), &v_int(1))]));
    loop {
        let Some(t100_item) = py_iter_next(&t99_iter) else { break; };
        cell_store(&v_index, t100_item);
        items.push(v_string(py_fstr(&[&py_fstr_value(&py_bin_op("//", &cell_load(&v_index, "index"), &v_int(12)), 0, &py_str(&v_string(py_fstr(&["04d"])))), "-", &py_fstr_value(&py_bin_op("+", &py_bin_op("%", &cell_load(&v_index, "index"), &v_int(12)), &v_int(1)), 0, &py_str(&v_string(py_fstr(&["02d"]))))])));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_time")))) {
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_matched, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date._TIME_TEXT"), "_TIME_TEXT"), "fullmatch", &[py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_matched, "matched"), &v_none()))) {
            signal_return(v_bool(false));
        }
        let t103_unpack = py_unpack(&{ let v_matched = v_matched.clone(); {
    let v_group = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_matched, "matched"), "groups", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t101_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_group = v_group.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t101_pull = t101_pull.clone(); let v_matched = v_matched.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t102_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t102_item) = t102_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_group, t102_item);
                return Some(py_cond(py_truthy(&v_bool(!py_is(&cell_load(&v_group, "group"), &v_none()))), { let v_group = v_group.clone(); move || py_call_no_kw(&py_builtin("int"), &[cell_load(&v_group, "group")]) }, move || v_int(0)));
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
} }, 3);
        cell_store(&v_hour, t103_unpack[0].clone());
        cell_store(&v_minute, t103_unpack[1].clone());
        cell_store(&v_second, t103_unpack[2].clone());
        signal_return(py_and(&v_bool(py_compare_op("<=", &cell_load(&v_hour, "hour"), &v_int(23))), { let v_minute = v_minute.clone(); let v_second = v_second.clone(); move || py_and(&v_bool(py_compare_op("<=", &cell_load(&v_minute, "minute"), &v_int(59))), { let v_second = v_second.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_second, "second"), &v_int(59))) }) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("time_of_day"), v_str("seconds_since_midnight")]), &cell_load(&v_name, "name")))) {
        let t104_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t104_unpack[0].clone());
        cell_store(&v__, t104_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("time_of_day")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_moment, "moment"), "strftime", &[v_str("%H:%M:%S")]));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_moment, "moment"), "hour"), &v_int(3600)), &py_bin_op("*", &py_attr(&cell_load(&v_moment, "moment"), "minute"), &v_int(60))), &py_attr(&cell_load(&v_moment, "moment"), "second")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_month"), v_str("is_same_year")]), &cell_load(&v_name, "name")))) {
        let t105_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_first, t105_unpack[0].clone());
        cell_store(&v__, t105_unpack[1].clone());
        let t106_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_second, t106_unpack[0].clone());
        cell_store(&v__, t106_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_year")))) {
            signal_return(v_bool(py_eq(&py_attr(&cell_load(&v_first, "first"), "year"), &py_attr(&cell_load(&v_second, "second"), "year"))));
        }
        signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "year"), py_attr(&cell_load(&v_first, "first"), "month")]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "year"), py_attr(&cell_load(&v_second, "second"), "month")]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("half_year")))) {
        let t107_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t107_unpack[0].clone());
        cell_store(&v__, t107_unpack[1].clone());
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(2)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_fiscal_year"), v_str("end_of_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t108_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t108_unpack[0].clone());
        cell_store(&v_has_time, t108_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_fiscal_year")))) {
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_fiscal, "fiscal"), &v_int(1)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": start_of_fiscal_year の結果が日付の範囲を超えました"]))]));
            }
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), cell_load(&v_fiscal, "fiscal")), (Some("month"), v_int(4)), (Some("day"), v_int(1))])));
        } else {
            if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1)), &v_int(9999)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": end_of_fiscal_year の結果が日付の範囲を超えました"]))]));
            }
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))), (Some("month"), v_int(3)), (Some("day"), v_int(31))])));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_count_in_month"), v_str("business_days_in_month")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_year, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")]));
        cell_store(&v_month, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")]));
        cell_store(&v_first, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "date", &[]));
        cell_store(&v_month_days, py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[cell_load(&v_year, "year"), cell_load(&v_month, "month")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("business_days_in_month")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); {
    let v_day = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_month_days, "month_days"), &v_int(1))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t109_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_day = v_day.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t109_pull = t109_pull.clone(); let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t110_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t110_item) = t110_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_day, t110_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&py_call_method(&cell_load(&v_first, "first"), "replace", &[], &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "weekday", &[]), &v_int(5))))) { continue; }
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
        cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t111_cmp = v_int(1);
    let mut t112_cmp_result = true;
    let t113_cmp = if t112_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t112_cmp_result && !py_compare_op("<=", &t111_cmp, &t113_cmp) { t112_cmp_result = false; }
    let t114_cmp = if t112_cmp_result { v_int(7) } else { v_none() };
    if t112_cmp_result && !py_compare_op("<=", &t113_cmp, &t114_cmp) { t112_cmp_result = false; }
    v_bool(t112_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weekday_count_in_month の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
        }
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); let v_weekday = v_weekday.clone(); {
    let v_day = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_month_days, "month_days"), &v_int(1))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t115_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_day = v_day.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t115_pull = t115_pull.clone(); let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); let v_weekday = v_weekday.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t116_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t116_item) = t116_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_day, t116_item);
                if !(py_truthy(&v_bool(py_eq(&py_call_method_no_kw(&py_call_method(&cell_load(&v_first, "first"), "replace", &[], &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "isoweekday", &[]), &cell_load(&v_weekday, "weekday"))))) { continue; }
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_remaining_in_month"), v_str("days_remaining_in_year")]), &cell_load(&v_name, "name")))) {
        let t117_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t117_unpack[0].clone());
        cell_store(&v__, t117_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_month")))) {
            signal_return(py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")]), &py_attr(&cell_load(&v_moment, "moment"), "day")));
        }
        signal_return(py_bin_op("-", &py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[py_attr(&cell_load(&v_moment, "moment"), "year")])), move || v_int(366), move || v_int(365)), &py_attr(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "timetuple", &[]), "tm_yday")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("iso_week_text")))) {
        let t118_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t118_unpack[0].clone());
        cell_store(&v__, t118_unpack[1].clone());
        cell_store(&v_iso, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[]), "isocalendar", &[]));
        signal_return(v_string(py_fstr(&[&py_fstr_value(&py_subscript(&cell_load(&v_iso, "iso"), &v_int(0)), 0, &py_str(&v_string(py_fstr(&["04d"])))), "-W", &py_fstr_value(&py_subscript(&cell_load(&v_iso, "iso"), &v_int(1)), 0, &py_str(&v_string(py_fstr(&["02d"])))), "-", &py_fstr_value(&py_subscript(&cell_load(&v_iso, "iso"), &v_int(2)), 0, "")])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_week"), v_str("is_same_quarter"), v_str("is_same_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t119_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_first, t119_unpack[0].clone());
        cell_store(&v__, t119_unpack[1].clone());
        let t120_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_second, t120_unpack[0].clone());
        cell_store(&v__, t120_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_week")))) {
            signal_return(v_bool(py_eq(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_first, "first"), "date", &[]), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]))]))), &py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_second, "second"), "date", &[]), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), py_call_method_no_kw(&cell_load(&v_second, "second"), "weekday", &[]))]))))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_quarter")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "year"), py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(1)), &v_int(3))]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "year"), py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(1)), &v_int(3))]))));
        }
        signal_return(v_bool(py_eq(&py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(4)))), { let v_first = v_first.clone(); move || py_attr(&cell_load(&v_first, "first"), "year") }, { let v_first = v_first.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "year"), &v_int(1)) }), &py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(4)))), { let v_second = v_second.clone(); move || py_attr(&cell_load(&v_second, "second"), "year") }, { let v_second = v_second.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "year"), &v_int(1)) }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_half_year"), v_str("end_of_half_year")]), &cell_load(&v_name, "name")))) {
        let t121_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t121_unpack[0].clone());
        cell_store(&v_has_time, t121_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_half_year")))) {
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("month"), py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7))), (Some("day"), v_int(1))])));
        } else {
            if py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))) {
                cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("month"), v_int(6)), (Some("day"), v_int(30))])));
            } else {
                cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("month"), v_int(12)), (Some("day"), v_int(31))])));
            }
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_quarter"), v_str("days_remaining_in_quarter"), v_str("days_remaining_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t122_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t122_unpack[0].clone());
        cell_store(&v__, t122_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_fiscal_year")))) {
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1)), &v_int(9999)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
            }
            cell_store(&v_end, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1)), v_int(3), v_int(31)]));
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"));
        }
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_quarter")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(3))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t123_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t123_pull = t123_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t124_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t124_item) = t124_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t124_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")]));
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
        cell_store(&v_last_month, py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(2)));
        cell_store(&v_end, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_last_month, "last_month"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_last_month, "last_month")])]));
        signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("business_days_in_year"), v_str("weekend_days_in_month"), v_str("weekend_days_in_year")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_year, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_month")))) {
            cell_store(&v_month, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")]));
            cell_store(&v_first, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "date", &[]));
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); let v_first = v_first.clone(); {
    let v_day = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[cell_load(&v_year, "year"), cell_load(&v_month, "month")]), &v_int(1))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t125_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_day = v_day.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t125_pull = t125_pull.clone(); let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t126_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t126_item) = t126_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_day, t126_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call_method_no_kw(&py_call_method(&cell_load(&v_first, "first"), "replace", &[], &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "weekday", &[]), &v_int(5))))) { continue; }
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
        cell_store(&v_first, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "date", &[]));
        cell_store(&v_year_days, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[cell_load(&v_year, "year")])), move || v_int(366), move || v_int(365)));
        cell_store(&v_weekend, py_call_no_kw(&py_builtin("sum"), &[{ let v_year_days = v_year_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_year_days, "year_days")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t127_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t127_pull = t127_pull.clone(); let v_year_days = v_year_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t128_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t128_item) = t128_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t128_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call_method_no_kw(&py_bin_op("+", &cell_load(&v_first, "first"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "weekday", &[]), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_year")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_year_days, "year_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date_from_day_of_year")))) {
        cell_store(&v_year, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")]));
        cell_store(&v_ordinal, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年内の通日")]));
        cell_store(&v_first, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "date", &[]));
        cell_store(&v_year_days, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[cell_load(&v_year, "year")])), move || v_int(366), move || v_int(365)));
        if py_truthy(&v_bool(!py_truthy(&{
    let t129_cmp = v_int(1);
    let mut t130_cmp_result = true;
    let t131_cmp = if t130_cmp_result { cell_load(&v_ordinal, "ordinal") } else { v_none() };
    if t130_cmp_result && !py_compare_op("<=", &t129_cmp, &t131_cmp) { t130_cmp_result = false; }
    let t132_cmp = if t130_cmp_result { cell_load(&v_year_days, "year_days") } else { v_none() };
    if t130_cmp_result && !py_compare_op("<=", &t131_cmp, &t132_cmp) { t130_cmp_result = false; }
    v_bool(t130_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_from_day_of_year の年内の通日は 1 から ", &py_fstr_value(&cell_load(&v_year_days, "year_days"), 0, ""), " の範囲で書いてください"]))]));
        }
        signal_return(py_call_method_no_kw(&py_bin_op("+", &cell_load(&v_first, "first"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), py_bin_op("-", &cell_load(&v_ordinal, "ordinal"), &v_int(1)))]))), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("time_from_seconds")))) {
        cell_store(&v_seconds, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("秒数")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t133_cmp = v_int(0);
    let mut t134_cmp_result = true;
    let t135_cmp = if t134_cmp_result { cell_load(&v_seconds, "seconds") } else { v_none() };
    if t134_cmp_result && !py_compare_op("<=", &t133_cmp, &t135_cmp) { t134_cmp_result = false; }
    let t136_cmp = if t134_cmp_result { v_int(86399) } else { v_none() };
    if t134_cmp_result && !py_compare_op("<=", &t135_cmp, &t136_cmp) { t134_cmp_result = false; }
    v_bool(t134_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": time_from_seconds の秒数は0 から 86399 の範囲で書いてください"]))]));
        }
        let t137_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_seconds, "seconds"), v_int(3600)]), 2);
        cell_store(&v_hour, t137_unpack[0].clone());
        cell_store(&v_rest, t137_unpack[1].clone());
        let t138_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_rest, "rest"), v_int(60)]), 2);
        cell_store(&v_minute, t138_unpack[0].clone());
        cell_store(&v_second, t138_unpack[1].clone());
        signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_hour, "hour"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&cell_load(&v_minute, "minute"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&cell_load(&v_second, "second"), 0, &py_str(&v_string(py_fstr(&["02d"]))))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_half_year"), v_str("is_same_fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t139_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_first, t139_unpack[0].clone());
        cell_store(&v__, t139_unpack[1].clone());
        let t140_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_second, t140_unpack[0].clone());
        cell_store(&v__, t140_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_half_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "year"), py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(6)))), move || v_int(1), move || v_int(2))]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "year"), py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(6)))), move || v_int(1), move || v_int(2))]))));
        }
        signal_return(v_bool(py_eq(&v_tuple(vec![py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(4)))), { let v_first = v_first.clone(); move || py_attr(&cell_load(&v_first, "first"), "year") }, { let v_first = v_first.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "year"), &v_int(1)) }), py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(4)), &v_int(12)), &v_int(3))]), &v_tuple(vec![py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(4)))), { let v_second = v_second.clone(); move || py_attr(&cell_load(&v_second, "second"), "year") }, { let v_second = v_second.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "year"), &v_int(1)) }), py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(4)), &v_int(12)), &v_int(3))]))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_month"), v_str("is_last_day_of_month")]), &cell_load(&v_name, "name")))) {
        let t141_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t141_unpack[0].clone());
        cell_store(&v__, t141_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_month")))) {
            signal_return(v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))));
        }
        signal_return(v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_quarters")))) {
        let t142_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t142_unpack[0].clone());
        cell_store(&v_has_time, t142_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_shifted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_shift_months", &[cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(3))]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quarters_between")))) {
        let t143_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t143_unpack[0].clone());
        cell_store(&v__, t143_unpack[1].clone());
        let t144_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t144_unpack[0].clone());
        cell_store(&v__, t144_unpack[1].clone());
        cell_store(&v_months, py_call_method_no_kw(&cell_load(&v_self, "self"), "_complete_months", &[py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]), py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[])]));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(3)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(3))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_half_year"), v_str("days_remaining_in_half_year"), v_str("days_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t145_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t145_unpack[0].clone());
        cell_store(&v__, t145_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_fiscal_year")))) {
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            signal_return(py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))])), move || v_int(366), move || v_int(365)));
        }
        cell_store(&v_first_month, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_half_year")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(6))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t146_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t146_pull = t146_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t147_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t147_item) = t147_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t147_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")]));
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
        cell_store(&v_end, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), { let v_moment = v_moment.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_attr(&cell_load(&v_moment, "moment"), "year"), v_int(6), v_int(30)]) }, { let v_moment = v_moment.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_attr(&cell_load(&v_moment, "moment"), "year"), v_int(12), v_int(31)]) }));
        signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("business_days_in_quarter"), v_str("weekend_days_in_quarter")]), &cell_load(&v_name, "name")))) {
        let t148_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t148_unpack[0].clone());
        cell_store(&v__, t148_unpack[1].clone());
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)]));
        cell_store(&v_quarter_days, py_call_no_kw(&py_builtin("sum"), &[{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(3))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t149_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t149_pull = t149_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t150_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t150_item) = t150_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t150_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")]));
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
        cell_store(&v_weekend, py_call_no_kw(&py_builtin("sum"), &[{ let v_quarter_days = v_quarter_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_quarter_days, "quarter_days")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t151_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t151_pull = t151_pull.clone(); let v_quarter_days = v_quarter_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t152_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t152_item) = t152_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t152_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call_method_no_kw(&py_bin_op("+", &cell_load(&v_first, "first"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "weekday", &[]), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_quarter")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_quarter_days, "quarter_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_year")))) {
        cell_store(&v_year, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")]));
        cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
        cell_store(&v_first, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "date", &[]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t153_cmp = v_int(1);
    let mut t154_cmp_result = true;
    let t155_cmp = if t154_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t154_cmp_result && !py_compare_op("<=", &t153_cmp, &t155_cmp) { t154_cmp_result = false; }
    let t156_cmp = if t154_cmp_result { v_int(7) } else { v_none() };
    if t154_cmp_result && !py_compare_op("<=", &t155_cmp, &t156_cmp) { t154_cmp_result = false; }
    v_bool(t154_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weekday_count_in_year の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
        }
        cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_first, "first"), "isoweekday", &[])), &v_int(7)));
        cell_store(&v_year_days, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[cell_load(&v_year, "year")])), move || v_int(366), move || v_int(365)));
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_year_days, "year_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date_from_iso_week")))) {
        cell_store(&v_year, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ISO の年")]));
        cell_store(&v_week, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ISO 週")]));
        cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_moment", &[v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
        if py_truthy(&v_bool(!py_truthy(&{
    let t157_cmp = v_int(1);
    let mut t158_cmp_result = true;
    let t159_cmp = if t158_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t158_cmp_result && !py_compare_op("<=", &t157_cmp, &t159_cmp) { t158_cmp_result = false; }
    let t160_cmp = if t158_cmp_result { v_int(7) } else { v_none() };
    if t158_cmp_result && !py_compare_op("<=", &t159_cmp, &t160_cmp) { t158_cmp_result = false; }
    v_bool(t158_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_from_iso_week の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
        }
        cell_store(&v_last_week, py_subscript(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_year, "year"), v_int(12), v_int(28)]), "isocalendar", &[]), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&{
    let t161_cmp = v_int(1);
    let mut t162_cmp_result = true;
    let t163_cmp = if t162_cmp_result { cell_load(&v_week, "week") } else { v_none() };
    if t162_cmp_result && !py_compare_op("<=", &t161_cmp, &t163_cmp) { t162_cmp_result = false; }
    let t164_cmp = if t162_cmp_result { cell_load(&v_last_week, "last_week") } else { v_none() };
    if t162_cmp_result && !py_compare_op("<=", &t163_cmp, &t164_cmp) { t162_cmp_result = false; }
    v_bool(t162_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_from_iso_week の ISO 週は1 から ", &py_fstr_value(&cell_load(&v_last_week, "last_week"), 0, ""), " の範囲で書いてください"]))]));
        }
        let t166_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_year = v_year.clone(); let v_week = v_week.clone(); let v_weekday = v_weekday.clone(); move || {
    signal_return(py_call_method_no_kw(&py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), "fromisocalendar", &[cell_load(&v_year, "year"), cell_load(&v_week, "week"), cell_load(&v_weekday, "weekday")]), "isoformat", &[]));
} }));
        match t166_result {
            Ok(()) => {}
            Err(t167_exc) => {
                let t167_exc = match t167_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t168_matched = false;
                if !t168_matched && py_exc_matches(&t167_exc, &py_builtin("ValueError")) {
                    t168_matched = true;
                    py_current_exc_push(t167_exc.clone());
                    let t169_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t169_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t168_matched {
                    py_raise_value(t167_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_year"), v_str("is_last_day_of_year"), v_str("days_remaining_in_week")]), &cell_load(&v_name, "name")))) {
        let t170_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t170_unpack[0].clone());
        cell_store(&v__, t170_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(1), v_int(1)]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(12), v_int(31)]))));
        }
        signal_return(py_bin_op("-", &v_int(6), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_time")))) {
        let t171_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_first, t171_unpack[0].clone());
        cell_store(&v__, t171_unpack[1].clone());
        let t172_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_second, t172_unpack[0].clone());
        cell_store(&v__, t172_unpack[1].clone());
        signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "hour"), py_attr(&cell_load(&v_first, "first"), "minute"), py_attr(&cell_load(&v_first, "first"), "second")]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "hour"), py_attr(&cell_load(&v_second, "second"), "minute"), py_attr(&cell_load(&v_second, "second"), "second")]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_half_years")))) {
        let t173_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t173_unpack[0].clone());
        cell_store(&v_has_time, t173_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_shifted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_shift_months", &[cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(6))]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("half_years_between")))) {
        let t174_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t174_unpack[0].clone());
        cell_store(&v__, t174_unpack[1].clone());
        let t175_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t175_unpack[0].clone());
        cell_store(&v__, t175_unpack[1].clone());
        cell_store(&v_months, py_call_method_no_kw(&cell_load(&v_self, "self"), "_complete_months", &[py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]), py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[])]));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(6)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(6))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("business_days_in_half_year"), v_str("weekend_days_in_half_year"), v_str("business_days_in_fiscal_year"), v_str("weekend_days_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t176_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t176_unpack[0].clone());
        cell_store(&v__, t176_unpack[1].clone());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "endswith", &[v_str("_half_year")])) {
            cell_store(&v_first_month, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7)));
            cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)]));
            cell_store(&v_period_days, py_call_no_kw(&py_builtin("sum"), &[{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(6))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t177_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t177_pull = t177_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t178_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t178_item) = t178_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t178_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")]));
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
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_fiscal, "fiscal"), &v_int(1)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
            }
            cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_fiscal, "fiscal"), v_int(4), v_int(1)]));
            cell_store(&v_period_days, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))])), move || v_int(366), move || v_int(365)));
        }
        cell_store(&v_weekend, py_call_no_kw(&py_builtin("sum"), &[{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_period_days, "period_days")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t179_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t179_pull = t179_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t180_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t180_item) = t180_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t180_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("weekend_")])) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_quarter")))) {
        let t181_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t181_unpack[0].clone());
        cell_store(&v__, t181_unpack[1].clone());
        cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t182_cmp = v_int(1);
    let mut t183_cmp_result = true;
    let t184_cmp = if t183_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t183_cmp_result && !py_compare_op("<=", &t182_cmp, &t184_cmp) { t183_cmp_result = false; }
    let t185_cmp = if t183_cmp_result { v_int(7) } else { v_none() };
    if t183_cmp_result && !py_compare_op("<=", &t184_cmp, &t185_cmp) { t183_cmp_result = false; }
    v_bool(t183_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weekday_count_in_quarter の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
        }
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)]));
        cell_store(&v_quarter_days, py_call_no_kw(&py_builtin("sum"), &[{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(3))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t186_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t186_pull = t186_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t187_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t187_item) = t187_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t187_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")]));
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
        cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_first, "first"), "isoweekday", &[])), &v_int(7)));
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_quarter_days, "quarter_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_fiscal_quarter"), v_str("end_of_fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t188_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t188_unpack[0].clone());
        cell_store(&v_has_time, t188_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_quarter_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(3)));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_quarter_index, "quarter_index"), &v_int(3))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("end_of_fiscal_quarter")))) {
            cell_store(&v_start_index, py_aug_assign("+", &cell_load(&v_start_index, "start_index"), &v_int(2)));
        }
        let t189_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_start_index, "start_index"), v_int(12)]), 2);
        cell_store(&v_year, t189_unpack[0].clone());
        cell_store(&v_month, t189_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_year, "year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_day, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_fiscal_quarter")))), move || v_int(1), { let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[cell_load(&v_year, "year"), cell_load(&v_month, "month")]) }));
        cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), cell_load(&v_year, "year")), (Some("month"), cell_load(&v_month, "month")), (Some("day"), cell_load(&v_day, "day"))])));
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_quarter"), v_str("is_last_day_of_quarter"), v_str("is_leap_day")]), &cell_load(&v_name, "name")))) {
        let t190_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t190_unpack[0].clone());
        cell_store(&v__, t190_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_quarter")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(3)), &v_int(1))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_quarter")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(3)), &v_int(0))), { let v_moment = v_moment.clone(); let v_self = v_self.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")]))) }));
        }
        signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(2), v_int(29)]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_decades")))) {
        let t191_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t191_unpack[0].clone());
        cell_store(&v_has_time, t191_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_shifted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_shift_months", &[cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(120))]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decades_between")))) {
        let t192_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t192_unpack[0].clone());
        cell_store(&v__, t192_unpack[1].clone());
        let t193_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t193_unpack[0].clone());
        cell_store(&v__, t193_unpack[1].clone());
        cell_store(&v_months, py_call_method_no_kw(&cell_load(&v_self, "self"), "_complete_months", &[py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]), py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[])]));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(120)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(120))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_fiscal_quarter"), v_str("days_remaining_in_fiscal_quarter"), v_str("business_days_in_fiscal_quarter"), v_str("weekend_days_in_fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t194_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t194_unpack[0].clone());
        cell_store(&v__, t194_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_quarter_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(3)));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_quarter_index, "quarter_index"), &v_int(3))));
        let t195_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_start_index, "start_index"), v_int(12)]), 2);
        cell_store(&v_year, t195_unpack[0].clone());
        cell_store(&v_month, t195_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_year, "year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]));
        cell_store(&v_period_days, py_call_no_kw(&py_builtin("sum"), &[{ let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t196_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t196_pull = t196_pull.clone(); let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t197_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t197_item) = t197_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t197_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_bin_op("//", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), &v_int(1))]));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_fiscal_quarter")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_fiscal_quarter")))) {
            cell_store(&v_end, py_bin_op("+", &cell_load(&v_first, "first"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)))]))));
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"));
        }
        cell_store(&v_weekend, py_call_no_kw(&py_builtin("sum"), &[{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_period_days, "period_days")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t198_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t198_pull = t198_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t199_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t199_item) = t199_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t199_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_fiscal_quarter")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_count_in_half_year"), v_str("weekday_count_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t200_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t200_unpack[0].clone());
        cell_store(&v__, t200_unpack[1].clone());
        cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t201_cmp = v_int(1);
    let mut t202_cmp_result = true;
    let t203_cmp = if t202_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t202_cmp_result && !py_compare_op("<=", &t201_cmp, &t203_cmp) { t202_cmp_result = false; }
    let t204_cmp = if t202_cmp_result { v_int(7) } else { v_none() };
    if t202_cmp_result && !py_compare_op("<=", &t203_cmp, &t204_cmp) { t202_cmp_result = false; }
    v_bool(t202_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_half_year")))) {
            cell_store(&v_first_month, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7)));
            cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)]));
            cell_store(&v_period_days, py_call_no_kw(&py_builtin("sum"), &[{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(6))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t205_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t205_pull = t205_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t206_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t206_item) = t206_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t206_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")]));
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
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_fiscal, "fiscal"), &v_int(1)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
            }
            cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_fiscal, "fiscal"), v_int(4), v_int(1)]));
            cell_store(&v_period_days, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_leap_year", &[py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))])), move || v_int(366), move || v_int(365)));
        }
        cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_first, "first"), "isoweekday", &[])), &v_int(7)));
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_fiscal_half_year"), v_str("end_of_fiscal_half_year")]), &cell_load(&v_name, "name")))) {
        let t207_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t207_unpack[0].clone());
        cell_store(&v_has_time, t207_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_half_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(6)));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_half_index, "half_index"), &v_int(6))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("end_of_fiscal_half_year")))) {
            cell_store(&v_start_index, py_aug_assign("+", &cell_load(&v_start_index, "start_index"), &v_int(5)));
        }
        let t208_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_start_index, "start_index"), v_int(12)]), 2);
        cell_store(&v_year, t208_unpack[0].clone());
        cell_store(&v_month, t208_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&{
    let t209_cmp = v_int(1);
    let mut t210_cmp_result = true;
    let t211_cmp = if t210_cmp_result { cell_load(&v_year, "year") } else { v_none() };
    if t210_cmp_result && !py_compare_op("<=", &t209_cmp, &t211_cmp) { t210_cmp_result = false; }
    let t212_cmp = if t210_cmp_result { v_int(9999) } else { v_none() };
    if t210_cmp_result && !py_compare_op("<=", &t211_cmp, &t212_cmp) { t210_cmp_result = false; }
    v_bool(t210_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_day, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_fiscal_half_year")))), move || v_int(1), { let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[cell_load(&v_year, "year"), cell_load(&v_month, "month")]) }));
        cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), cell_load(&v_year, "year")), (Some("month"), cell_load(&v_month, "month")), (Some("day"), cell_load(&v_day, "day"))])));
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_fiscal_year"), v_str("is_last_day_of_fiscal_year"), v_str("is_first_day_of_fiscal_half_year"), v_str("is_last_day_of_fiscal_half_year"), v_str("fiscal_half_year")]), &cell_load(&v_name, "name")))) {
        let t213_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t213_unpack[0].clone());
        cell_store(&v__, t213_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_fiscal_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(4), v_int(1)]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_fiscal_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(3), v_int(31)]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_fiscal_half_year")))) {
            signal_return(py_and(&v_bool(py_contains(&v_tuple(vec![v_int(4), v_int(10)]), &py_attr(&cell_load(&v_moment, "moment"), "month"))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_fiscal_half_year")))) {
            signal_return(v_bool(py_contains(&v_tuple(vec![v_tuple(vec![v_int(9), v_int(30)]), v_tuple(vec![v_int(3), v_int(31)])]), &v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]))));
        }
        signal_return(py_cond(py_truthy(&{
    let t214_cmp = v_int(4);
    let mut t215_cmp_result = true;
    let t216_cmp = if t215_cmp_result { py_attr(&cell_load(&v_moment, "moment"), "month") } else { v_none() };
    if t215_cmp_result && !py_compare_op("<=", &t214_cmp, &t216_cmp) { t215_cmp_result = false; }
    let t217_cmp = if t215_cmp_result { v_int(9) } else { v_none() };
    if t215_cmp_result && !py_compare_op("<=", &t216_cmp, &t217_cmp) { t215_cmp_result = false; }
    v_bool(t215_cmp_result)
}), move || v_int(1), move || v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_centuries")))) {
        let t218_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t218_unpack[0].clone());
        cell_store(&v_has_time, t218_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_shifted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_shift_months", &[cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(1200))]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("centuries_between")))) {
        let t219_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t219_unpack[0].clone());
        cell_store(&v__, t219_unpack[1].clone());
        let t220_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t220_unpack[0].clone());
        cell_store(&v__, t220_unpack[1].clone());
        cell_store(&v_months, py_call_method_no_kw(&cell_load(&v_self, "self"), "_complete_months", &[py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]), py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[])]));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(1200)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(1200))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_fiscal_half_year"), v_str("days_remaining_in_fiscal_half_year"), v_str("business_days_in_fiscal_half_year"), v_str("weekend_days_in_fiscal_half_year"), v_str("weekday_count_in_fiscal_quarter"), v_str("weekday_count_in_fiscal_half_year")]), &cell_load(&v_name, "name")))) {
        let t221_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t221_unpack[0].clone());
        cell_store(&v__, t221_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("weekday_count")])) {
            cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
            if py_truthy(&v_bool(!py_truthy(&{
    let t222_cmp = v_int(1);
    let mut t223_cmp_result = true;
    let t224_cmp = if t223_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t223_cmp_result && !py_compare_op("<=", &t222_cmp, &t224_cmp) { t223_cmp_result = false; }
    let t225_cmp = if t223_cmp_result { v_int(7) } else { v_none() };
    if t223_cmp_result && !py_compare_op("<=", &t224_cmp, &t225_cmp) { t223_cmp_result = false; }
    v_bool(t223_cmp_result)
}))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
            }
        }
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_period_months, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_fiscal_quarter")))), move || v_int(3), move || v_int(6)));
        cell_store(&v_period_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &cell_load(&v_period_months, "period_months")));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_period_index, "period_index"), &cell_load(&v_period_months, "period_months"))));
        let t226_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_start_index, "start_index"), v_int(12)]), 2);
        cell_store(&v_year, t226_unpack[0].clone());
        cell_store(&v_month, t226_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_year, "year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]));
        cell_store(&v_period_days, py_call_no_kw(&py_builtin("sum"), &[{ let v_period_months = v_period_months.clone(); let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_period_months, "period_months")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t227_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t227_pull = t227_pull.clone(); let v_period_months = v_period_months.clone(); let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t228_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t228_item) = t228_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t228_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_days_in_month", &[py_bin_op("//", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), &v_int(1))]));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_fiscal_half_year")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_fiscal_half_year")))) {
            cell_store(&v_elapsed, py_attr(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[]), &cell_load(&v_first, "first")), "days"));
            signal_return(py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_elapsed, "elapsed")));
        }
        if py_truthy(&v_bool(!py_is(&cell_load(&v_weekday, "weekday"), &v_none()))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_first, "first"), "isoweekday", &[])), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        cell_store(&v_weekend, py_call_no_kw(&py_builtin("sum"), &[{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_period_days, "period_days")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t229_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t229_pull = t229_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t230_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t230_item) = t230_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t230_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_fiscal_half_year")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_half_year"), v_str("is_last_day_of_half_year"), v_str("is_first_day_of_week"), v_str("is_last_day_of_week")]), &cell_load(&v_name, "name")))) {
        let t231_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t231_unpack[0].clone());
        cell_store(&v__, t231_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_half_year")))) {
            signal_return(py_and(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(7)]), &py_attr(&cell_load(&v_moment, "moment"), "month"))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_half_year")))) {
            signal_return(v_bool(py_contains(&v_tuple(vec![v_tuple(vec![v_int(6), v_int(30)]), v_tuple(vec![v_int(12), v_int(31)])]), &v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_week")))) {
            signal_return(v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[]), &v_int(0))));
        }
        signal_return(v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[]), &v_int(6))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_millennia")))) {
        let t232_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t232_unpack[0].clone());
        cell_store(&v_has_time, t232_unpack[1].clone());
        cell_store(&v_amount, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")]));
        cell_store(&v_shifted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_shift_months", &[cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(12000))]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
        }
        signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("millennia_between")))) {
        let t233_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t233_unpack[0].clone());
        cell_store(&v__, t233_unpack[1].clone());
        let t234_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t234_unpack[0].clone());
        cell_store(&v__, t234_unpack[1].clone());
        cell_store(&v_months, py_call_method_no_kw(&cell_load(&v_self, "self"), "_complete_months", &[py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[]), py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[])]));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(12000)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(12000))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_decade"), v_str("end_of_decade"), v_str("days_in_decade"), v_str("days_remaining_in_decade"), v_str("business_days_in_decade"), v_str("weekend_days_in_decade"), v_str("weekday_count_in_decade")]), &cell_load(&v_name, "name")))) {
        let t235_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t235_unpack[0].clone());
        cell_store(&v_has_time, t235_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_decade")))) {
            cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
            if py_truthy(&v_bool(!py_truthy(&{
    let t236_cmp = v_int(1);
    let mut t237_cmp_result = true;
    let t238_cmp = if t237_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t237_cmp_result && !py_compare_op("<=", &t236_cmp, &t238_cmp) { t237_cmp_result = false; }
    let t239_cmp = if t237_cmp_result { v_int(7) } else { v_none() };
    if t237_cmp_result && !py_compare_op("<=", &t238_cmp, &t239_cmp) { t237_cmp_result = false; }
    v_bool(t237_cmp_result)
}))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(10)), &v_int(10)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)]));
        cell_store(&v_last, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_bin_op("+", &cell_load(&v_start_year, "start_year"), &v_int(9)), v_int(12), v_int(31)]));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_decade"), v_str("end_of_decade")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_decade")))), { let v_first = v_first.clone(); move || cell_load(&v_first, "first") }, { let v_last = v_last.clone(); move || cell_load(&v_last, "last") }));
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), py_attr(&cell_load(&v_target, "target"), "year")), (Some("month"), py_attr(&cell_load(&v_target, "target"), "month")), (Some("day"), py_attr(&cell_load(&v_target, "target"), "day"))])));
            if py_truthy(&cell_load(&v_has_time, "has_time")) {
                signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
            }
            signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
        }
        cell_store(&v_period_days, py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &cell_load(&v_first, "first")), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_decade")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_decade")))) {
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"));
        }
        if py_truthy(&v_bool(!py_is(&cell_load(&v_weekday, "weekday"), &v_none()))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_first, "first"), "isoweekday", &[])), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        cell_store(&v_weekend, py_call_no_kw(&py_builtin("sum"), &[{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_period_days, "period_days")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t240_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t240_pull = t240_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t241_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t241_item) = t241_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t241_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_decade")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_decade"), v_str("is_last_day_of_decade"), v_str("is_first_day_of_century"), v_str("is_last_day_of_century")]), &cell_load(&v_name, "name")))) {
        let t242_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t242_unpack[0].clone());
        cell_store(&v__, t242_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_decade")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(10)), &v_int(0))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_decade")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(10)), &v_int(9))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(12))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(31))) }) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_century")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(100)), &v_int(0))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }) }));
        }
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(100)), &v_int(99))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(12))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(31))) }) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_decade"), v_str("is_same_century")]), &cell_load(&v_name, "name")))) {
        let t243_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t243_unpack[0].clone());
        cell_store(&v__, t243_unpack[1].clone());
        let t244_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t244_unpack[0].clone());
        cell_store(&v__, t244_unpack[1].clone());
        cell_store(&v_span, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_decade")))), move || v_int(10), move || v_int(100)));
        signal_return(v_bool(py_eq(&py_bin_op("//", &py_attr(&cell_load(&v_start, "start"), "year"), &cell_load(&v_span, "span")), &py_bin_op("//", &py_attr(&cell_load(&v_end, "end"), "year"), &cell_load(&v_span, "span")))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_century"), v_str("end_of_century"), v_str("days_in_century"), v_str("days_remaining_in_century"), v_str("business_days_in_century"), v_str("weekend_days_in_century"), v_str("weekday_count_in_century")]), &cell_load(&v_name, "name")))) {
        let t245_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t245_unpack[0].clone());
        cell_store(&v_has_time, t245_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_century")))) {
            cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
            if py_truthy(&v_bool(!py_truthy(&{
    let t246_cmp = v_int(1);
    let mut t247_cmp_result = true;
    let t248_cmp = if t247_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t247_cmp_result && !py_compare_op("<=", &t246_cmp, &t248_cmp) { t247_cmp_result = false; }
    let t249_cmp = if t247_cmp_result { v_int(7) } else { v_none() };
    if t247_cmp_result && !py_compare_op("<=", &t248_cmp, &t249_cmp) { t247_cmp_result = false; }
    v_bool(t247_cmp_result)
}))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(100)), &v_int(100)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)]));
        cell_store(&v_last, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_bin_op("+", &cell_load(&v_start_year, "start_year"), &v_int(99)), v_int(12), v_int(31)]));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_century"), v_str("end_of_century")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_century")))), { let v_first = v_first.clone(); move || cell_load(&v_first, "first") }, { let v_last = v_last.clone(); move || cell_load(&v_last, "last") }));
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), py_attr(&cell_load(&v_target, "target"), "year")), (Some("month"), py_attr(&cell_load(&v_target, "target"), "month")), (Some("day"), py_attr(&cell_load(&v_target, "target"), "day"))])));
            if py_truthy(&cell_load(&v_has_time, "has_time")) {
                signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
            }
            signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
        }
        cell_store(&v_period_days, py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &cell_load(&v_first, "first")), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_century")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_century")))) {
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"));
        }
        if py_truthy(&v_bool(!py_is(&cell_load(&v_weekday, "weekday"), &v_none()))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_first, "first"), "isoweekday", &[])), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        let t250_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_period_days, "period_days"), v_int(7)]), 2);
        cell_store(&v_full_weeks, t250_unpack[0].clone());
        cell_store(&v_rest, t250_unpack[1].clone());
        cell_store(&v_weekend, py_bin_op("+", &py_bin_op("*", &cell_load(&v_full_weeks, "full_weeks"), &v_int(2)), &py_call_no_kw(&py_builtin("sum"), &[{ let v_rest = v_rest.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_rest, "rest")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t251_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t251_pull = t251_pull.clone(); let v_rest = v_rest.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t252_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t252_item) = t252_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t252_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_century")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_millennium"), v_str("is_last_day_of_millennium")]), &cell_load(&v_name, "name")))) {
        let t253_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t253_unpack[0].clone());
        cell_store(&v__, t253_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_millennium")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1000)), &v_int(0))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }) }));
        }
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1000)), &v_int(999))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(12))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(31))) }) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_millennium")))) {
        let t254_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t254_unpack[0].clone());
        cell_store(&v__, t254_unpack[1].clone());
        let t255_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t255_unpack[0].clone());
        cell_store(&v__, t255_unpack[1].clone());
        signal_return(v_bool(py_eq(&py_bin_op("//", &py_attr(&cell_load(&v_start, "start"), "year"), &v_int(1000)), &py_bin_op("//", &py_attr(&cell_load(&v_end, "end"), "year"), &v_int(1000)))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("decade_start_year"), v_str("century_start_year"), v_str("millennium_start_year")]), &cell_load(&v_name, "name")))) {
        let t256_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t256_unpack[0].clone());
        cell_store(&v__, t256_unpack[1].clone());
        cell_store(&v_span, py_subscript(&py_dict_literal(vec![(Some(v_str("decade_start_year")), v_int(10)), (Some(v_str("century_start_year")), v_int(100)), (Some(v_str("millennium_start_year")), v_int(1000))]), &cell_load(&v_name, "name")));
        signal_return(py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_span, "span")), &cell_load(&v_span, "span")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_millennium"), v_str("end_of_millennium"), v_str("days_in_millennium"), v_str("days_remaining_in_millennium"), v_str("business_days_in_millennium"), v_str("weekend_days_in_millennium"), v_str("weekday_count_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t257_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t257_unpack[0].clone());
        cell_store(&v_has_time, t257_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_millennium")))) {
            cell_store(&v_weekday, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")]));
            if py_truthy(&v_bool(!py_truthy(&{
    let t258_cmp = v_int(1);
    let mut t259_cmp_result = true;
    let t260_cmp = if t259_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t259_cmp_result && !py_compare_op("<=", &t258_cmp, &t260_cmp) { t259_cmp_result = false; }
    let t261_cmp = if t259_cmp_result { v_int(7) } else { v_none() };
    if t259_cmp_result && !py_compare_op("<=", &t260_cmp, &t261_cmp) { t259_cmp_result = false; }
    v_bool(t259_cmp_result)
}))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))]));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1000)), &v_int(1000)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)]));
        cell_store(&v_last, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_bin_op("+", &cell_load(&v_start_year, "start_year"), &v_int(999)), v_int(12), v_int(31)]));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_millennium"), v_str("end_of_millennium")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_millennium")))), { let v_first = v_first.clone(); move || cell_load(&v_first, "first") }, { let v_last = v_last.clone(); move || cell_load(&v_last, "last") }));
            cell_store(&v_shifted, py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), py_attr(&cell_load(&v_target, "target"), "year")), (Some("month"), py_attr(&cell_load(&v_target, "target"), "month")), (Some("day"), py_attr(&cell_load(&v_target, "target"), "day"))])));
            if py_truthy(&cell_load(&v_has_time, "has_time")) {
                signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_moment", &[cell_load(&v_shifted, "shifted")]));
            }
            signal_return(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_shifted, "shifted"), "date", &[]), "isoformat", &[]));
        }
        cell_store(&v_period_days, py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &cell_load(&v_first, "first")), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_millennium")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_millennium")))) {
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"));
        }
        if py_truthy(&v_bool(!py_is(&cell_load(&v_weekday, "weekday"), &v_none()))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call_method_no_kw(&cell_load(&v_first, "first"), "isoweekday", &[])), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        let t262_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_period_days, "period_days"), v_int(7)]), 2);
        cell_store(&v_full_weeks, t262_unpack[0].clone());
        cell_store(&v_rest, t262_unpack[1].clone());
        cell_store(&v_weekend, py_bin_op("+", &py_bin_op("*", &cell_load(&v_full_weeks, "full_weeks"), &v_int(2)), &py_call_no_kw(&py_builtin("sum"), &[{ let v_rest = v_rest.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_rest, "rest")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t263_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t263_pull = t263_pull.clone(); let v_rest = v_rest.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t264_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t264_item) = t264_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t264_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_millennium")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("decade_end_year"), v_str("century_end_year"), v_str("millennium_end_year"), v_str("year_in_decade"), v_str("year_in_century"), v_str("year_in_millennium"), v_str("years_elapsed_in_decade"), v_str("years_elapsed_in_century"), v_str("years_elapsed_in_millennium"), v_str("years_remaining_in_decade"), v_str("years_remaining_in_century"), v_str("years_remaining_in_millennium"), v_str("leap_years_in_decade"), v_str("leap_years_in_century"), v_str("leap_years_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t265_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t265_unpack[0].clone());
        cell_store(&v__, t265_unpack[1].clone());
        cell_store(&v_span, v_int(10));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("century")))) {
            cell_store(&v_span, v_int(100));
        } else {
            if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("millennium")))) {
                cell_store(&v_span, v_int(1000));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_span, "span")), &cell_load(&v_span, "span")));
        cell_store(&v_end_year, py_bin_op("-", &py_bin_op("+", &cell_load(&v_start_year, "start_year"), &cell_load(&v_span, "span")), &v_int(1)));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "endswith", &[v_str("_end_year")])) {
            signal_return(cell_load(&v_end_year, "end_year"));
        }
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("year_in_")])) {
            signal_return(py_bin_op("+", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_start_year, "start_year")), &v_int(1)));
        }
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("years_elapsed_in_")])) {
            signal_return(py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_start_year, "start_year")));
        }
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("years_remaining_in_")])) {
            signal_return(py_bin_op("-", &cell_load(&v_end_year, "end_year"), &py_attr(&cell_load(&v_moment, "moment"), "year")));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_leap_years_through, py_func("leap_years_through", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t266_bound = py_bind("leap_years_through", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t266_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_bin_op("+", &py_bin_op("-", &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(4)), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(100))), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(400)));
}));
        signal_return(py_bin_op("-", &py_call_no_kw(&cell_load(&v_leap_years_through, "leap_years_through"), &[cell_load(&v_end_year, "end_year")]), &py_call_no_kw(&cell_load(&v_leap_years_through, "leap_years_through"), &[py_bin_op("-", &cell_load(&v_start_year, "start_year"), &v_int(1))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_elapsed_in_decade"), v_str("days_elapsed_in_century"), v_str("days_elapsed_in_millennium"), v_str("months_elapsed_in_decade"), v_str("months_elapsed_in_century"), v_str("months_elapsed_in_millennium"), v_str("months_remaining_in_decade"), v_str("months_remaining_in_century"), v_str("months_remaining_in_millennium"), v_str("common_years_in_decade"), v_str("common_years_in_century"), v_str("common_years_in_millennium"), v_str("first_leap_year_in_decade"), v_str("first_leap_year_in_century"), v_str("first_leap_year_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t267_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t267_unpack[0].clone());
        cell_store(&v__, t267_unpack[1].clone());
        cell_store(&v_span, v_int(10));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("century")))) {
            cell_store(&v_span, v_int(100));
        } else {
            if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("millennium")))) {
                cell_store(&v_span, v_int(1000));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_span, "span")), &cell_load(&v_span, "span")));
        cell_store(&v_end_year, py_bin_op("-", &py_bin_op("+", &cell_load(&v_start_year, "start_year"), &cell_load(&v_span, "span")), &v_int(1)));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("months_elapsed_in_")])) {
            signal_return(py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_start_year, "start_year")), &v_int(12)), &py_attr(&cell_load(&v_moment, "moment"), "month")), &v_int(1)));
        }
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("months_remaining_in_")])) {
            signal_return(py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_bin_op("-", &cell_load(&v_end_year, "end_year"), &py_attr(&cell_load(&v_moment, "moment"), "year")), &v_int(12)), &v_int(12)), &py_attr(&cell_load(&v_moment, "moment"), "month")));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("days_elapsed_in_")])) {
            signal_return(py_attr(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)])), "days"));
        }
        cell_store(&v_is_leap_year, py_func("is_leap_year", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t268_bound = py_bind("is_leap_year", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t268_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_and(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(4)), &v_int(0))), { let v_year = v_year.clone(); move || py_or(&v_bool(!py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(100)), &v_int(0))), { let v_year = v_year.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(400)), &v_int(0))) }) });
}));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("first_leap_year_in_")])) {
            let t269_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_start_year, "start_year"), py_bin_op("+", &cell_load(&v_end_year, "end_year"), &v_int(1))]));
            loop {
                let Some(t271_item) = py_iter_next(&t269_iter) else { break; };
                cell_store(&v_year, t271_item);
                if py_truthy(&py_call_no_kw(&cell_load(&v_is_leap_year, "is_leap_year"), &[cell_load(&v_year, "year")])) {
                    signal_return(cell_load(&v_year, "year"));
                }
            }
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_leap_years_through, py_func("leap_years_through", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t272_bound = py_bind("leap_years_through", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t272_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_bin_op("+", &py_bin_op("-", &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(4)), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(100))), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(400)));
}));
        cell_store(&v_leap_years, py_bin_op("-", &py_call_no_kw(&cell_load(&v_leap_years_through, "leap_years_through"), &[cell_load(&v_end_year, "end_year")]), &py_call_no_kw(&cell_load(&v_leap_years_through, "leap_years_through"), &[py_bin_op("-", &cell_load(&v_start_year, "start_year"), &v_int(1))])));
        signal_return(py_bin_op("-", &cell_load(&v_span, "span"), &cell_load(&v_leap_years, "leap_years")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("months_in_decade"), v_str("months_in_century"), v_str("months_in_millennium"), v_str("weeks_elapsed_in_decade"), v_str("weeks_elapsed_in_century"), v_str("weeks_elapsed_in_millennium"), v_str("weeks_remaining_in_decade"), v_str("weeks_remaining_in_century"), v_str("weeks_remaining_in_millennium"), v_str("business_days_elapsed_in_decade"), v_str("business_days_elapsed_in_century"), v_str("business_days_elapsed_in_millennium"), v_str("weekend_days_elapsed_in_decade"), v_str("weekend_days_elapsed_in_century"), v_str("weekend_days_elapsed_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t273_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_moment, t273_unpack[0].clone());
        cell_store(&v__, t273_unpack[1].clone());
        cell_store(&v_span, v_int(10));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("century")))) {
            cell_store(&v_span, v_int(100));
        } else {
            if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("millennium")))) {
                cell_store(&v_span, v_int(1000));
            }
        }
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("months_in_")])) {
            signal_return(py_bin_op("*", &cell_load(&v_span, "span"), &v_int(12)));
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_span, "span")), &cell_load(&v_span, "span")));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)]));
        cell_store(&v_elapsed_days, py_attr(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[]), &cell_load(&v_first, "first")), "days"));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("weeks_elapsed_in_")])) {
            signal_return(py_bin_op("//", &cell_load(&v_elapsed_days, "elapsed_days"), &v_int(7)));
        }
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("weeks_remaining_in_")])) {
            cell_store(&v_last, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date", &[py_bin_op("-", &py_bin_op("+", &cell_load(&v_start_year, "start_year"), &cell_load(&v_span, "span")), &v_int(1)), v_int(12), v_int(31)]));
            signal_return(py_bin_op("//", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "date", &[])), "days"), &v_int(7)));
        }
        let t274_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_elapsed_days, "elapsed_days"), v_int(7)]), 2);
        cell_store(&v_full_weeks, t274_unpack[0].clone());
        cell_store(&v_rest, t274_unpack[1].clone());
        cell_store(&v_weekend, py_bin_op("+", &py_bin_op("*", &cell_load(&v_full_weeks, "full_weeks"), &v_int(2)), &py_call_no_kw(&py_builtin("sum"), &[{ let v_rest = v_rest.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_rest, "rest")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t275_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t275_pull = t275_pull.clone(); let v_rest = v_rest.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t276_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t276_item) = t276_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t276_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_first, "first"), "weekday", &[]), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("weekend_days_elapsed_in_")])) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_elapsed_days, "elapsed_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_between"), v_str("seconds_between")]), &cell_load(&v_name, "name")))) {
        let t277_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_start, t277_unpack[0].clone());
        cell_store(&v__, t277_unpack[1].clone());
        let t278_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
        cell_store(&v_end, t278_unpack[0].clone());
        cell_store(&v__, t278_unpack[1].clone());
        cell_store(&v_difference, py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_between")))) {
            signal_return(py_attr(&py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_end, "end"), "date", &[]), &py_call_method_no_kw(&cell_load(&v_start, "start"), "date", &[])), "days"));
        }
        signal_return(py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_difference, "difference"), "days"), &v_int(86400)), &py_attr(&cell_load(&v_difference, "difference"), "seconds")));
    }
    let t279_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_moment", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
    cell_store(&v_moment, t279_unpack[0].clone());
    cell_store(&v__, t279_unpack[1].clone());
    cell_store(&v_pattern, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_with_pattern", &[cell_load(&v_moment, "moment"), cell_load(&v_pattern, "pattern")]));
} })
})), ("_current_moment", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t280_bound = py_bind("_current_moment", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_moment = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_moment, py_call_method_no_kw(&cell_load(&v_self, "self"), "_clock", &[]));
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_moment, "moment"), py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "datetime")])) {
    if py_truthy(&v_bool(!py_is(&py_attr(&cell_load(&v_moment, "moment"), "tzinfo"), &v_none()))) {
        cell_store(&v_moment, py_call_method(&py_call_method_no_kw(&cell_load(&v_moment, "moment"), "astimezone", &[]), "replace", &[], &py_kwargs(vec![(Some("tzinfo"), v_none())])));
    }
    return py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("microsecond"), v_int(0))]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_moment, "moment"), py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date")])) {
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "datetime", &[py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]);
}
py_raise_obj(&py_call_no_kw(&py_builtin("TypeError"), &[v_str("clock は datetime を返してください")]));
})), ("_format_moment", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t281_bound = py_bind("_format_moment", &["moment"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t281_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "year"), 0, &py_str(&v_string(py_fstr(&["04d"])))), "-", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "month"), 0, &py_str(&v_string(py_fstr(&["02d"])))), "-", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "day"), 0, &py_str(&v_string(py_fstr(&["02d"])))), " ", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "hour"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "minute"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "second"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]));
})), ("_make_moment", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t282_bound = py_bind("_make_moment", &["parts", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_parts = cell(t282_bound[0].clone());
let v_line = cell(t282_bound[1].clone());
let v_name = cell(t282_bound[2].clone());
let v_padded = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_padded = v_padded.clone(); let v_parts = v_parts.clone(); move || {
    cell_store(&v_padded, py_bin_op("+", &cell_load(&v_parts, "parts"), &py_bin_op("*", &v_list(vec![v_int(0)]), &py_bin_op("-", &v_int(6), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")])))));
    let t284_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_padded = v_padded.clone(); move || {
    signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "datetime", &py_arg_list(vec![ArgPart::Star(cell_load(&v_padded, "padded"))])));
} }));
    match t284_result {
        Ok(()) => {}
        Err(t285_exc) => {
            let t285_exc = match t285_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t286_matched = false;
            if !t286_matched && py_exc_matches(&t285_exc, &py_builtin("ValueError")) {
                t286_matched = true;
                py_current_exc_push(t285_exc.clone());
                let t287_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の日付・時刻は存在しません（月・日・時・分・秒の範囲を確認してください）"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t287_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t286_matched {
                py_raise_value(t285_exc);
            }
        }
    }
} })
})), ("_format_with_pattern", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t288_bound = py_bind("_format_with_pattern", &["moment", "pattern"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t288_bound[0].clone());
let v_pattern = cell(t288_bound[1].clone());
let v_replacements = cell(v_unbound());
let v_result = cell(v_unbound());
let v_token = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_replacements, py_dict_literal(vec![(Some(v_str("YYYY")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "year"), 0, &py_str(&v_string(py_fstr(&["04d"]))))]))), (Some(v_str("MM")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "month"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("DD")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "day"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("HH")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "hour"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("mm")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "minute"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("ss")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "second"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("W")), py_subscript(&py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call_method_no_kw(&cell_load(&v_moment, "moment"), "weekday", &[])), &v_int(0)))]));
cell_store(&v_result, cell_load(&v_pattern, "pattern"));
let t289_iter = py_iterate(&v_tuple(vec![v_str("YYYY"), v_str("MM"), v_str("DD"), v_str("HH"), v_str("mm"), v_str("ss"), v_str("W")]));
loop {
    let Some(t291_item) = py_iter_next(&t289_iter) else { break; };
    cell_store(&v_token, t291_item);
    cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_result, "result"), "replace", &[cell_load(&v_token, "token"), py_subscript(&cell_load(&v_replacements, "replacements"), &cell_load(&v_token, "token"))]));
}
return cell_load(&v_result, "result");
})), ("_is_leap_year", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t292_bound = py_bind("_is_leap_year", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t292_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_and(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(4)), &v_int(0))), { let v_year = v_year.clone(); move || py_or(&v_bool(!py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(100)), &v_int(0))), { let v_year = v_year.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(400)), &v_int(0))) }) });
})), ("_duration_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t293_bound = py_bind("_duration_text", &["seconds"], vec![], &[], vec![], args, kwargs);
let v_seconds = cell(t293_bound[0].clone());
let v_amount = cell(v_unbound());
let v_label = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_sign = cell(v_unbound());
let v_unit = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_seconds, "seconds"), &v_int(0)))) {
    return v_str("0秒");
}
cell_store(&v_sign, py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_seconds, "seconds"), &v_int(0)))), move || v_str("-"), move || v_str("")));
cell_store(&v_rest, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_seconds, "seconds")]));
cell_store(&v_parts, v_list(vec![]));
let t294_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_int(86400), v_str("日")]), v_tuple(vec![v_int(3600), v_str("時間")]), v_tuple(vec![v_int(60), v_str("分")]), v_tuple(vec![v_int(1), v_str("秒")])]));
loop {
    let Some(t296_item) = py_iter_next(&t294_iter) else { break; };
    let t297_unpack = py_unpack(&t296_item, 2);
    cell_store(&v_unit, t297_unpack[0].clone());
    cell_store(&v_label, t297_unpack[1].clone());
    let t298_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_rest, "rest"), cell_load(&v_unit, "unit")]), 2);
    cell_store(&v_amount, t298_unpack[0].clone());
    cell_store(&v_rest, t298_unpack[1].clone());
    if py_truthy(&cell_load(&v_amount, "amount")) {
        let _ = py_call_method_no_kw(&cell_load(&v_parts, "parts"), "append", &[v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_amount, "amount"), 0, ""), &py_fstr_value(&cell_load(&v_label, "label"), 0, "")]))]);
    }
}
return py_bin_op("+", &cell_load(&v_sign, "sign"), &py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_parts, "parts")]));
})), ("_shift_business_days", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t299_bound = py_bind("_shift_business_days", &["moment", "amount"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t299_bound[0].clone());
let v_amount = cell(t299_bound[1].clone());
let v_current = cell(v_unbound());
let v_remaining = cell(v_unbound());
let v_step = cell(v_unbound());
py_run_func({ let v_amount = v_amount.clone(); let v_current = v_current.clone(); let v_moment = v_moment.clone(); let v_remaining = v_remaining.clone(); let v_step = v_step.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_amount, "amount"), &v_int(0)))) {
        signal_return(cell_load(&v_moment, "moment"));
    }
    cell_store(&v_step, py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_amount, "amount"), &v_int(0)))), move || v_int(1), move || py_unary("-", &v_int(1))));
    cell_store(&v_remaining, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_amount, "amount")]));
    cell_store(&v_current, cell_load(&v_moment, "moment"));
    let t301_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_remaining = v_remaining.clone(); let v_current = v_current.clone(); let v_step = v_step.clone(); move || {
    while py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_remaining, "remaining"), &v_int(5)))) {
        cell_store(&v_current, py_aug_assign("+", &cell_load(&v_current, "current"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), py_bin_op("*", &v_int(7), &cell_load(&v_step, "step")))]))));
        cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &v_int(5)));
    }
    while py_truthy(&cell_load(&v_remaining, "remaining")) {
        cell_store(&v_current, py_aug_assign("+", &cell_load(&v_current, "current"), &py_call_method(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), cell_load(&v_step, "step"))]))));
        if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_current, "current"), "weekday", &[]), &v_int(5)))) {
            cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &v_int(1)));
        }
    }
} }));
    match t301_result {
        Ok(()) => {}
        Err(t302_exc) => {
            let t302_exc = match t302_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t305_matched = false;
            if !t305_matched && py_exc_matches(&t302_exc, &py_builtin("OverflowError")) {
                t305_matched = true;
                py_current_exc_push(t302_exc.clone());
                let t306_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_none());
}));
                py_current_exc_pop();
                if let Err(payload) = t306_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t305_matched {
                py_raise_value(t302_exc);
            }
        }
    }
    signal_return(cell_load(&v_current, "current"));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_date._DateMixin", t307_class);
}
