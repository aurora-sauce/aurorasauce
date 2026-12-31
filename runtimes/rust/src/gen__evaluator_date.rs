// 📌 生成コード: src/asl/_evaluator_date.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_date() {
    g_set("_evaluator_date.datetime", py_module_of("datetime"));
    g_set("_evaluator_date._DATE_TEXT", py_load_global(&g_get("_evaluator_common._DATE_TEXT"), "_DATE_TEXT"));
    g_set("_evaluator_date._LIST_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"));
    g_set("_evaluator_date._TIME_TEXT", py_load_global(&g_get("_evaluator_common._TIME_TEXT"), "_TIME_TEXT"));
    g_set("_evaluator_date._WEEKDAY_NAMES", py_load_global(&g_get("_evaluator_common._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"));
    g_set("_evaluator_date.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t315_class = py_make_class("_DateMixin", vec![], vec![("_date_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
        signal_return(py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_current_moment"), &Vec::new(), &Vec::new()), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("now")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_current_moment"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("date"), v_str("datetime")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_labels, v_tuple(vec![v_str("年"), v_str("月"), v_str("日"), v_str("時"), v_str("分"), v_str("秒")]));
        cell_store(&v_parts, { let v_values = v_values.clone(); let v_labels = v_labels.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_label = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_values, "values"), cell_load(&v_labels, "labels")], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_value, t5_unpack[0].clone());
        cell_store(&v_label, t5_unpack[1].clone());
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_label, "label")], &Vec::new()));
    }
    v_list(items)
} });
        cell_store(&v_moment, py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![cell_load(&v_parts, "parts"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date")))) {
            signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_moment, "moment")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("year"), v_str("month"), v_str("day"), v_str("hour"), v_str("minute"), v_str("second"), v_str("weekday")]), &cell_load(&v_name, "name")))) {
        let t6_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t6_unpack[0].clone());
        cell_store(&v__, t6_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday")))) {
            signal_return(py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new())));
        }
        signal_return(py_call(&py_builtin("getattr"), &vec![cell_load(&v_moment, "moment"), cell_load(&v_name, "name")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_months"), v_str("add_years")]), &cell_load(&v_name, "name")))) {
        let t7_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t7_unpack[0].clone());
        cell_store(&v_has_time, t7_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_months, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_months")))), { let v_amount = v_amount.clone(); move || cell_load(&v_amount, "amount") }, { let v_amount = v_amount.clone(); move || py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(12)) }));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_self, "self"), "_shift_months"), &vec![cell_load(&v_moment, "moment"), cell_load(&v_months, "months")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_days"), v_str("add_weeks"), v_str("add_hours"), v_str("add_minutes"), v_str("add_seconds")]), &cell_load(&v_name, "name")))) {
        let t8_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t8_unpack[0].clone());
        cell_store(&v_has_time, t8_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_name, "name"), "removeprefix"), &vec![v_str("add_")], &Vec::new()));
        let t10_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_shifted = v_shifted.clone(); let v_moment = v_moment.clone(); let v_unit = v_unit.clone(); let v_amount = v_amount.clone(); move || {
    cell_store(&v_shifted, py_bin_op("+", &cell_load(&v_moment, "moment"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(None, py_dict_literal(vec![(Some(cell_load(&v_unit, "unit")), cell_load(&v_amount, "amount"))]))]))));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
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
        if py_truthy(&py_or(&cell_load(&v_has_time, "has_time"), { let v_unit = v_unit.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("days"), v_str("weeks")]), &cell_load(&v_unit, "unit")))) })) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("months_between"), v_str("years_between")]), &cell_load(&v_name, "name")))) {
        let t14_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t14_unpack[0].clone());
        cell_store(&v__, t14_unpack[1].clone());
        let t15_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t15_unpack[0].clone());
        cell_store(&v__, t15_unpack[1].clone());
        cell_store(&v_months, py_call(&py_attr(&cell_load(&v_self, "self"), "_complete_months"), &vec![py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("months_between")))) {
            signal_return(cell_load(&v_months, "months"));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(12)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(12))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_number"), v_str("is_weekend"), v_str("is_leap_year"), v_str("days_in_month"), v_str("start_of_month"), v_str("end_of_month")]), &cell_load(&v_name, "name")))) {
        let t16_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t16_unpack[0].clone());
        cell_store(&v_has_time, t16_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_number")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_moment, "moment"), "isoweekday"), &Vec::new(), &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_weekend")))) {
            signal_return(v_bool(py_compare_op(">=", &py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new()), &v_int(5))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_leap_year")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_month")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_month")))) {
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("day"), v_int(1))])));
        } else {
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("day"), py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")], &Vec::new()))])));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_short"), v_str("is_weekday"), v_str("day_of_year"), v_str("week_of_year"), v_str("quarter"), v_str("date_text")]), &cell_load(&v_name, "name")))) {
        let t17_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t17_unpack[0].clone());
        cell_store(&v__, t17_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_short")))) {
            signal_return(py_subscript(&py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new())), &v_int(0)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_weekday")))) {
            signal_return(v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new()), &v_int(5))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("day_of_year")))) {
            signal_return(py_attr(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "timetuple"), &Vec::new(), &Vec::new()), "tm_yday"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("week_of_year")))) {
            signal_return(py_subscript(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "isocalendar"), &Vec::new(), &Vec::new()), &v_int(1)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quarter")))) {
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(1)));
        }
        signal_return(v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "year"), 0, ""), "年", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "month"), 0, ""), "月", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "day"), 0, ""), "日（", &py_fstr_value(&py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new())), 0, ""), "）"])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_week"), v_str("end_of_week"), v_str("start_of_year"), v_str("end_of_year")]), &cell_load(&v_name, "name")))) {
        let t18_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t18_unpack[0].clone());
        cell_store(&v_has_time, t18_unpack[1].clone());
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_week"), v_str("end_of_week")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new()));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("end_of_week")))) {
                cell_store(&v_offset, py_aug_assign("-", &cell_load(&v_offset, "offset"), &v_int(6)));
            }
            let t20_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_shifted = v_shifted.clone(); let v_moment = v_moment.clone(); let v_offset = v_offset.clone(); move || {
    cell_store(&v_shifted, py_bin_op("-", &cell_load(&v_moment, "moment"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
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
                cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("month"), v_int(1)), (Some("day"), v_int(1))])));
            } else {
                cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("month"), v_int(12)), (Some("day"), v_int(31))])));
            }
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("minutes_between"), v_str("hours_between"), v_str("weeks_between"), v_str("business_days_between")]), &cell_load(&v_name, "name")))) {
        let t24_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t24_unpack[0].clone());
        cell_store(&v__, t24_unpack[1].clone());
        let t25_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t25_unpack[0].clone());
        cell_store(&v__, t25_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weeks_between")))) {
            cell_store(&v_days, py_attr(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new())), "days"));
            cell_store(&v_weeks, py_bin_op("//", &py_call(&py_builtin("abs"), &vec![cell_load(&v_days, "days")], &Vec::new()), &v_int(7)));
            signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_days, "days"), &v_int(0)))), { let v_weeks = v_weeks.clone(); move || py_unary("-", &cell_load(&v_weeks, "weeks")) }, { let v_weeks = v_weeks.clone(); move || cell_load(&v_weeks, "weeks") }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("business_days_between")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_business_days_between"), &vec![py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        cell_store(&v_difference, py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")));
        cell_store(&v_seconds, py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_difference, "difference"), "days"), &v_int(86400)), &py_attr(&cell_load(&v_difference, "difference"), "seconds")));
        cell_store(&v_unit, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minutes_between")))), move || v_int(60), move || v_int(3600)));
        cell_store(&v_whole, py_bin_op("//", &py_call(&py_builtin("abs"), &vec![cell_load(&v_seconds, "seconds")], &Vec::new()), &cell_load(&v_unit, "unit")));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_seconds, "seconds"), &v_int(0)))), { let v_whole = v_whole.clone(); move || py_unary("-", &cell_load(&v_whole, "whole")) }, { let v_whole = v_whole.clone(); move || cell_load(&v_whole, "whole") }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_business_days")))) {
        let t26_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t26_unpack[0].clone());
        cell_store(&v_has_time, t26_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_self, "self"), "_shift_business_days"), &vec![cell_load(&v_moment, "moment"), cell_load(&v_amount, "amount")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("duration_text")))) {
        cell_store(&v_seconds, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("秒数")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_duration_text"), &vec![cell_load(&v_seconds, "seconds")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_date"), v_str("is_valid_datetime")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_matched, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date._DATE_TEXT"), "_DATE_TEXT"), "fullmatch"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_matched, "matched"), &v_none()))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool((!py_eq(&v_bool((!py_is(&py_subscript(&py_call(&py_attr(&cell_load(&v_matched, "matched"), "groups"), &Vec::new(), &Vec::new()), &v_int(3)), &v_none()))), &v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_datetime"))))))) {
            signal_return(v_bool(false));
        }
        let t28_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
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
        let t32_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_first, t32_unpack[0].clone());
        cell_store(&v__, t32_unpack[1].clone());
        let t33_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_second, t33_unpack[0].clone());
        cell_store(&v__, t33_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_day")))) {
            signal_return(v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_first, "first"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_second, "second"), "date"), &Vec::new(), &Vec::new()))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_before")))) {
            signal_return(v_bool(py_compare_op("<", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))));
        }
        signal_return(v_bool(py_compare_op(">", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_between_dates"), v_str("clamp_date")]), &cell_load(&v_name, "name")))) {
        let t34_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t34_unpack[0].clone());
        cell_store(&v_has_time, t34_unpack[1].clone());
        let t35_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_lower, t35_unpack[0].clone());
        cell_store(&v_lower_has_time, t35_unpack[1].clone());
        let t36_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_upper, t36_unpack[0].clone());
        cell_store(&v_upper_has_time, t36_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_chosen, "chosen")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_chosen, "chosen"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date_range")))) {
        let t44_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t44_unpack[0].clone());
        cell_store(&v__, t44_unpack[1].clone());
        let t45_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t45_unpack[0].clone());
        cell_store(&v__, t45_unpack[1].clone());
        cell_store(&v_count, py_bin_op("+", &py_attr(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new())), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_count, "count"), &v_int(0)))) {
            signal_return(v_list(vec![]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_load_global(&g_get("_evaluator_date._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_range の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_date._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        cell_store(&v_first_day, py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()));
        signal_return({ let v_count = v_count.clone(); let v_first_day = v_first_day.clone(); {
    let v_offset = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t46_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
    loop {
        let Some(t47_item) = py_iter_next(&t46_iter) else { break; };
        cell_store(&v_offset, t47_item);
        items.push(py_call(&py_attr(&py_bin_op("+", &cell_load(&v_first_day, "first_day"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "isoformat"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nth_weekday_of_month")))) {
        cell_store(&v_year, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")], &Vec::new()));
        cell_store(&v_month, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")], &Vec::new()));
        cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
        cell_store(&v_nth, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("何番目か")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t48_cmp = v_int(1);
    let mut t49_cmp_result = true;
    let t50_cmp = if t49_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t49_cmp_result && !py_compare_op("<=", &t48_cmp, &t50_cmp) { t49_cmp_result = false; }
    let t51_cmp = if t49_cmp_result { v_int(7) } else { v_none() };
    if t49_cmp_result && !py_compare_op("<=", &t50_cmp, &t51_cmp) { t49_cmp_result = false; }
    v_bool(t49_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_weekday_of_month の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_weekday_of_month の何番目かは1 から 5、または末尾から数える -1 から -5 で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "date"), &Vec::new(), &Vec::new()));
        cell_store(&v_month_days, py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month")], &Vec::new()));
        cell_store(&v_matches, { let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); let v_weekday = v_weekday.clone(); {
    let v_day = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t56_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_month_days, "month_days"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t57_item) = py_iter_next(&t56_iter) else { break; };
        cell_store(&v_day, t57_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_first, "first"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "isoweekday"), &Vec::new(), &Vec::new()), &cell_load(&v_weekday, "weekday")))) {
            items.push(cell_load(&v_day, "day"));
        }
    }
    v_list(items)
} });
        cell_store(&v_index, py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_nth, "nth"), &v_int(0)))), { let v_nth = v_nth.clone(); move || py_bin_op("-", &cell_load(&v_nth, "nth"), &v_int(1)) }, { let v_matches = v_matches.clone(); let v_nth = v_nth.clone(); move || py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &cell_load(&v_nth, "nth")) }));
        if py_truthy(&v_bool(!py_truthy(&{
    let t58_cmp = v_int(0);
    let mut t59_cmp_result = true;
    let t60_cmp = if t59_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t59_cmp_result && !py_compare_op("<=", &t58_cmp, &t60_cmp) { t59_cmp_result = false; }
    let t61_cmp = if t59_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()) } else { v_none() };
    if t59_cmp_result && !py_compare_op("<", &t60_cmp, &t61_cmp) { t59_cmp_result = false; }
    v_bool(t59_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_weekday_of_month のその曜日はその月にありません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_first, "first"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("day"), py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_index, "index")))])), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_quarter"), v_str("end_of_quarter")]), &cell_load(&v_name, "name")))) {
        let t62_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t62_unpack[0].clone());
        cell_store(&v_has_time, t62_unpack[1].clone());
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_quarter")))) {
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("month"), cell_load(&v_first_month, "first_month")), (Some("day"), v_int(1))])));
        } else {
            cell_store(&v_last_month, py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(2)));
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("month"), cell_load(&v_last_month, "last_month")), (Some("day"), py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_last_month, "last_month")], &Vec::new()))])));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("age_on")))) {
        let t63_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_birth, t63_unpack[0].clone());
        cell_store(&v__, t63_unpack[1].clone());
        let t64_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_on, t64_unpack[0].clone());
        cell_store(&v__, t64_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_on, "on"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_birth, "birth"), "date"), &Vec::new(), &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": age_on の対象日は誕生日以降で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_age, py_bin_op("-", &py_attr(&cell_load(&v_on, "on"), "year"), &py_attr(&cell_load(&v_birth, "birth"), "year")));
        if py_truthy(&v_bool(py_compare_op("<", &v_tuple(vec![py_attr(&cell_load(&v_on, "on"), "month"), py_attr(&cell_load(&v_on, "on"), "day")]), &v_tuple(vec![py_attr(&cell_load(&v_birth, "birth"), "month"), py_attr(&cell_load(&v_birth, "birth"), "day")])))) {
            cell_store(&v_age, py_aug_assign("-", &cell_load(&v_age, "age"), &v_int(1)));
        }
        signal_return(cell_load(&v_age, "age"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("month_calendar")))) {
        cell_store(&v_year, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")], &Vec::new()));
        cell_store(&v_month, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")], &Vec::new()));
        cell_store(&v_first, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "date"), &Vec::new(), &Vec::new()));
        cell_store(&v_cells, py_bin_op("+", &py_bin_op("*", &v_list(vec![v_int(0)]), &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new())), &py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month")], &Vec::new()), &v_int(1))], &Vec::new())], &Vec::new())));
        while py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_cells, "cells")], &Vec::new()), &v_int(7))) {
            let t66_code = py_run_loop_body({ let v_cells = v_cells.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_cells, "cells"), "append"), &vec![v_int(0)], &Vec::new());
} });
            if t66_code == 1 { break; }
        }
        signal_return({ let v_cells = v_cells.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t67_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_cells, "cells")], &Vec::new()), v_int(7)], &Vec::new()));
    loop {
        let Some(t68_item) = py_iter_next(&t67_iter) else { break; };
        cell_store(&v_index, t68_item);
        items.push(py_subscript(&cell_load(&v_cells, "cells"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(7)), step: v_none() }))));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_year")))) {
        let t69_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t69_unpack[0].clone());
        cell_store(&v__, t69_unpack[1].clone());
        signal_return(py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year")], &Vec::new())), move || v_int(366), move || v_int(365)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("next_weekday"), v_str("prev_weekday")]), &cell_load(&v_name, "name")))) {
        let t70_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t70_unpack[0].clone());
        cell_store(&v_has_time, t70_unpack[1].clone());
        cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t71_cmp = v_int(1);
    let mut t72_cmp_result = true;
    let t73_cmp = if t72_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t72_cmp_result && !py_compare_op("<=", &t71_cmp, &t73_cmp) { t72_cmp_result = false; }
    let t74_cmp = if t72_cmp_result { v_int(7) } else { v_none() };
    if t72_cmp_result && !py_compare_op("<=", &t73_cmp, &t74_cmp) { t72_cmp_result = false; }
    v_bool(t72_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("next_weekday")))) {
            cell_store(&v_offset, py_or(&py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)), move || v_int(7)));
        } else {
            cell_store(&v_offset, py_unary("-", &py_or(&py_bin_op("%", &py_bin_op("-", &py_call(&py_attr(&cell_load(&v_moment, "moment"), "isoweekday"), &Vec::new(), &Vec::new()), &cell_load(&v_weekday, "weekday")), &v_int(7)), move || v_int(7))));
        }
        let t76_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_shifted = v_shifted.clone(); let v_moment = v_moment.clone(); let v_offset = v_offset.clone(); move || {
    cell_store(&v_shifted, py_bin_op("+", &cell_load(&v_moment, "moment"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))));
} }));
        match t76_result {
            Ok(()) => {}
            Err(t77_exc) => {
                let t77_exc = match t77_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t78_matched = false;
                if !t78_matched && py_exc_matches(&t77_exc, &py_builtin("OverflowError")) {
                    t78_matched = true;
                    py_current_exc_push(t77_exc.clone());
                    let t79_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t79_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t78_matched {
                    py_raise_value(t77_exc);
                }
            }
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fiscal_year"), v_str("fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t80_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t80_unpack[0].clone());
        cell_store(&v__, t80_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fiscal_year")))) {
            signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        }
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(3)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("japanese_era")))) {
        let t81_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t81_unpack[0].clone());
        cell_store(&v__, t81_unpack[1].clone());
        cell_store(&v_day, py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new()));
        let t82_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("令和"), py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![v_int(2019), v_int(5), v_int(1)], &Vec::new())]), v_tuple(vec![v_str("平成"), py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![v_int(1989), v_int(1), v_int(8)], &Vec::new())]), v_tuple(vec![v_str("昭和"), py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![v_int(1926), v_int(12), v_int(25)], &Vec::new())]), v_tuple(vec![v_str("大正"), py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![v_int(1912), v_int(7), v_int(30)], &Vec::new())]), v_tuple(vec![v_str("明治"), py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![v_int(1868), v_int(9), v_int(8)], &Vec::new())])]));
        loop {
            let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
            let t85_unpack = py_unpack(&t84_item, 2);
            cell_store(&v_era, t85_unpack[0].clone());
            cell_store(&v_start, t85_unpack[1].clone());
            let t86_code = py_run_loop_body({ let v_day = v_day.clone(); let v_start = v_start.clone(); let v_era_year = v_era_year.clone(); let v_label = v_label.clone(); let v_era = v_era.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_day, "day"), &cell_load(&v_start, "start")))) {
        cell_store(&v_era_year, py_bin_op("+", &py_bin_op("-", &py_attr(&cell_load(&v_day, "day"), "year"), &py_attr(&cell_load(&v_start, "start"), "year")), &v_int(1)));
        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_era_year, "era_year"), &v_int(1)))), move || v_str("元"), { let v_era_year = v_era_year.clone(); move || py_call(&py_builtin("str"), &vec![cell_load(&v_era_year, "era_year")], &Vec::new()) }));
        signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_era, "era"), 0, ""), &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "年"])));
    }
} });
            if t86_code == 1 { break; }
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": japanese_era は明治（1868-09-08）以降の日付で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("eto")))) {
        let t87_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t87_unpack[0].clone());
        cell_store(&v__, t87_unpack[1].clone());
        cell_store(&v_index, py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(4)), &v_int(60)));
        signal_return(py_bin_op("+", &py_subscript(&v_str("甲乙丙丁戊己庚辛壬癸"), &py_bin_op("%", &cell_load(&v_index, "index"), &v_int(10))), &py_subscript(&v_str("子丑寅卯辰巳午未申酉戌亥"), &py_bin_op("%", &cell_load(&v_index, "index"), &v_int(12)))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zodiac_sign")))) {
        let t88_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t88_unpack[0].clone());
        cell_store(&v__, t88_unpack[1].clone());
        cell_store(&v_bounds, v_tuple(vec![v_tuple(vec![v_int(1), v_int(20), v_str("水瓶座")]), v_tuple(vec![v_int(2), v_int(19), v_str("魚座")]), v_tuple(vec![v_int(3), v_int(21), v_str("牡羊座")]), v_tuple(vec![v_int(4), v_int(20), v_str("牡牛座")]), v_tuple(vec![v_int(5), v_int(21), v_str("双子座")]), v_tuple(vec![v_int(6), v_int(22), v_str("蟹座")]), v_tuple(vec![v_int(7), v_int(23), v_str("獅子座")]), v_tuple(vec![v_int(8), v_int(23), v_str("乙女座")]), v_tuple(vec![v_int(9), v_int(23), v_str("天秤座")]), v_tuple(vec![v_int(10), v_int(24), v_str("蠍座")]), v_tuple(vec![v_int(11), v_int(23), v_str("射手座")]), v_tuple(vec![v_int(12), v_int(22), v_str("山羊座")])]));
        cell_store(&v_sign, v_str("山羊座"));
        let t89_iter = py_iterate(&cell_load(&v_bounds, "bounds"));
        loop {
            let Some(t91_item) = py_iter_next(&t89_iter) else { break; };
            let t92_unpack = py_unpack(&t91_item, 3);
            cell_store(&v_month, t92_unpack[0].clone());
            cell_store(&v_day, t92_unpack[1].clone());
            cell_store(&v_label, t92_unpack[2].clone());
            let t93_code = py_run_loop_body({ let v_moment = v_moment.clone(); let v_month = v_month.clone(); let v_day = v_day.clone(); let v_sign = v_sign.clone(); let v_label = v_label.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">=", &v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![cell_load(&v_month, "month"), cell_load(&v_day, "day")])))) {
        cell_store(&v_sign, cell_load(&v_label, "label"));
    }
} });
            if t93_code == 1 { break; }
        }
        signal_return(cell_load(&v_sign, "sign"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("season")))) {
        let t94_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t94_unpack[0].clone());
        cell_store(&v__, t94_unpack[1].clone());
        signal_return(py_subscript(&v_tuple(vec![v_str("冬"), v_str("春"), v_str("夏"), v_str("秋")]), &py_bin_op("//", &py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(12)), &v_int(3))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_day_text")))) {
        let t95_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t95_unpack[0].clone());
        cell_store(&v__, t95_unpack[1].clone());
        let t96_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_base, t96_unpack[0].clone());
        cell_store(&v__, t96_unpack[1].clone());
        cell_store(&v_difference, py_attr(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_base, "base"), "date"), &Vec::new(), &Vec::new())), "days"));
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
    let t97_iter = py_iterate(&cell_load(&v_values, "values"));
    loop {
        let Some(t98_item) = py_iter_next(&t97_iter) else { break; };
        cell_store(&v_value, t98_item);
        items.push(py_call(&py_attr(&py_subscript(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), &v_int(0)), "date"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        let t99_unpack = py_unpack(&cell_load(&v_moments, "moments"), 4);
        cell_store(&v_first_start, t99_unpack[0].clone());
        cell_store(&v_first_end, t99_unpack[1].clone());
        cell_store(&v_second_start, t99_unpack[2].clone());
        cell_store(&v_second_end, t99_unpack[3].clone());
        if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_first_start, "first_start"), &cell_load(&v_first_end, "first_end"))), { let v_second_start = v_second_start.clone(); let v_second_end = v_second_end.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second_start, "second_start"), &cell_load(&v_second_end, "second_end"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": overlap_days の開始は終了以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_overlap_start, py_call(&py_builtin("max"), &vec![cell_load(&v_first_start, "first_start"), cell_load(&v_second_start, "second_start")], &Vec::new()));
        cell_store(&v_overlap_end, py_call(&py_builtin("min"), &vec![cell_load(&v_first_end, "first_end"), cell_load(&v_second_end, "second_end")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_overlap_start, "overlap_start"), &cell_load(&v_overlap_end, "overlap_end")))) {
            signal_return(v_int(0));
        }
        signal_return(py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_overlap_end, "overlap_end"), &cell_load(&v_overlap_start, "overlap_start")), "days"), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("month_range")))) {
        let t100_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t100_unpack[0].clone());
        cell_store(&v__, t100_unpack[1].clone());
        let t101_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t101_unpack[0].clone());
        cell_store(&v__, t101_unpack[1].clone());
        cell_store(&v_first_index, py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_start, "start"), "year"), &v_int(12)), &py_attr(&cell_load(&v_start, "start"), "month")), &v_int(1)));
        cell_store(&v_last_index, py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_end, "end"), "year"), &v_int(12)), &py_attr(&cell_load(&v_end, "end"), "month")), &v_int(1)));
        signal_return({ let v_first_index = v_first_index.clone(); let v_last_index = v_last_index.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t102_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first_index, "first_index"), py_bin_op("+", &cell_load(&v_last_index, "last_index"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t103_item) = py_iter_next(&t102_iter) else { break; };
        cell_store(&v_index, t103_item);
        items.push(v_string(py_fstr(&[&py_fstr_value(&py_bin_op("//", &cell_load(&v_index, "index"), &v_int(12)), 0, &py_str(&v_string(py_fstr(&["04d"])))), "-", &py_fstr_value(&py_bin_op("+", &py_bin_op("%", &cell_load(&v_index, "index"), &v_int(12)), &v_int(1)), 0, &py_str(&v_string(py_fstr(&["02d"]))))])));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_time")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_matched, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date._TIME_TEXT"), "_TIME_TEXT"), "fullmatch"), &vec![py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_matched, "matched"), &v_none()))) {
            signal_return(v_bool(false));
        }
        let t106_unpack = py_unpack(&{ let v_matched = v_matched.clone(); {
    let v_group = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_matched, "matched"), "groups"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t104_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_group = v_group.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t104_pull = t104_pull.clone(); let v_matched = v_matched.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t105_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t105_item) = t105_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_group, t105_item);
                return Some(py_cond(py_truthy(&v_bool((!py_is(&cell_load(&v_group, "group"), &v_none())))), { let v_group = v_group.clone(); move || py_call(&py_builtin("int"), &vec![cell_load(&v_group, "group")], &Vec::new()) }, move || v_int(0)));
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
        cell_store(&v_hour, t106_unpack[0].clone());
        cell_store(&v_minute, t106_unpack[1].clone());
        cell_store(&v_second, t106_unpack[2].clone());
        signal_return(py_and(&v_bool(py_compare_op("<=", &cell_load(&v_hour, "hour"), &v_int(23))), { let v_minute = v_minute.clone(); let v_second = v_second.clone(); move || py_and(&v_bool(py_compare_op("<=", &cell_load(&v_minute, "minute"), &v_int(59))), { let v_second = v_second.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_second, "second"), &v_int(59))) }) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("time_of_day"), v_str("seconds_since_midnight")]), &cell_load(&v_name, "name")))) {
        let t107_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t107_unpack[0].clone());
        cell_store(&v__, t107_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("time_of_day")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_moment, "moment"), "strftime"), &vec![v_str("%H:%M:%S")], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_moment, "moment"), "hour"), &v_int(3600)), &py_bin_op("*", &py_attr(&cell_load(&v_moment, "moment"), "minute"), &v_int(60))), &py_attr(&cell_load(&v_moment, "moment"), "second")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_month"), v_str("is_same_year")]), &cell_load(&v_name, "name")))) {
        let t108_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_first, t108_unpack[0].clone());
        cell_store(&v__, t108_unpack[1].clone());
        let t109_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_second, t109_unpack[0].clone());
        cell_store(&v__, t109_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_year")))) {
            signal_return(v_bool(py_eq(&py_attr(&cell_load(&v_first, "first"), "year"), &py_attr(&cell_load(&v_second, "second"), "year"))));
        }
        signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "year"), py_attr(&cell_load(&v_first, "first"), "month")]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "year"), py_attr(&cell_load(&v_second, "second"), "month")]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("half_year")))) {
        let t110_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t110_unpack[0].clone());
        cell_store(&v__, t110_unpack[1].clone());
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(2)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_fiscal_year"), v_str("end_of_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t111_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t111_unpack[0].clone());
        cell_store(&v_has_time, t111_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_fiscal_year")))) {
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_fiscal, "fiscal"), &v_int(1)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": start_of_fiscal_year の結果が日付の範囲を超えました"]))], &Vec::new()));
            }
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), cell_load(&v_fiscal, "fiscal")), (Some("month"), v_int(4)), (Some("day"), v_int(1))])));
        } else {
            if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1)), &v_int(9999)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": end_of_fiscal_year の結果が日付の範囲を超えました"]))], &Vec::new()));
            }
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))), (Some("month"), v_int(3)), (Some("day"), v_int(31))])));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_count_in_month"), v_str("business_days_in_month")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_year, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")], &Vec::new()));
        cell_store(&v_month, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")], &Vec::new()));
        cell_store(&v_first, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "date"), &Vec::new(), &Vec::new()));
        cell_store(&v_month_days, py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("business_days_in_month")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); {
    let v_day = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_month_days, "month_days"), &v_int(1))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t112_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_day = v_day.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t112_pull = t112_pull.clone(); let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t113_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t113_item) = t113_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_day, t113_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_first, "first"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "weekday"), &Vec::new(), &Vec::new()), &v_int(5))))) { continue; }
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
        cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t114_cmp = v_int(1);
    let mut t115_cmp_result = true;
    let t116_cmp = if t115_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t115_cmp_result && !py_compare_op("<=", &t114_cmp, &t116_cmp) { t115_cmp_result = false; }
    let t117_cmp = if t115_cmp_result { v_int(7) } else { v_none() };
    if t115_cmp_result && !py_compare_op("<=", &t116_cmp, &t117_cmp) { t115_cmp_result = false; }
    v_bool(t115_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weekday_count_in_month の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); let v_weekday = v_weekday.clone(); {
    let v_day = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_month_days, "month_days"), &v_int(1))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t118_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_day = v_day.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t118_pull = t118_pull.clone(); let v_month_days = v_month_days.clone(); let v_first = v_first.clone(); let v_weekday = v_weekday.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t119_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t119_item) = t119_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_day, t119_item);
                if !(py_truthy(&v_bool(py_eq(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_first, "first"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "isoweekday"), &Vec::new(), &Vec::new()), &cell_load(&v_weekday, "weekday"))))) { continue; }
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_remaining_in_month"), v_str("days_remaining_in_year")]), &cell_load(&v_name, "name")))) {
        let t120_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t120_unpack[0].clone());
        cell_store(&v__, t120_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_month")))) {
            signal_return(py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")], &Vec::new()), &py_attr(&cell_load(&v_moment, "moment"), "day")));
        }
        signal_return(py_bin_op("-", &py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year")], &Vec::new())), move || v_int(366), move || v_int(365)), &py_attr(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "timetuple"), &Vec::new(), &Vec::new()), "tm_yday")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("iso_week_text")))) {
        let t121_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t121_unpack[0].clone());
        cell_store(&v__, t121_unpack[1].clone());
        cell_store(&v_iso, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new()), "isocalendar"), &Vec::new(), &Vec::new()));
        signal_return(v_string(py_fstr(&[&py_fstr_value(&py_subscript(&cell_load(&v_iso, "iso"), &v_int(0)), 0, &py_str(&v_string(py_fstr(&["04d"])))), "-W", &py_fstr_value(&py_subscript(&cell_load(&v_iso, "iso"), &v_int(1)), 0, &py_str(&v_string(py_fstr(&["02d"])))), "-", &py_fstr_value(&py_subscript(&cell_load(&v_iso, "iso"), &v_int(2)), 0, "")])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_week"), v_str("is_same_quarter"), v_str("is_same_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t122_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_first, t122_unpack[0].clone());
        cell_store(&v__, t122_unpack[1].clone());
        let t123_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_second, t123_unpack[0].clone());
        cell_store(&v__, t123_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_week")))) {
            signal_return(v_bool(py_eq(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_first, "first"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()))]))), &py_bin_op("-", &py_call(&py_attr(&cell_load(&v_second, "second"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), py_call(&py_attr(&cell_load(&v_second, "second"), "weekday"), &Vec::new(), &Vec::new()))]))))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_quarter")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "year"), py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(1)), &v_int(3))]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "year"), py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(1)), &v_int(3))]))));
        }
        signal_return(v_bool(py_eq(&py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(4)))), { let v_first = v_first.clone(); move || py_attr(&cell_load(&v_first, "first"), "year") }, { let v_first = v_first.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "year"), &v_int(1)) }), &py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(4)))), { let v_second = v_second.clone(); move || py_attr(&cell_load(&v_second, "second"), "year") }, { let v_second = v_second.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "year"), &v_int(1)) }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_half_year"), v_str("end_of_half_year")]), &cell_load(&v_name, "name")))) {
        let t124_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t124_unpack[0].clone());
        cell_store(&v_has_time, t124_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_half_year")))) {
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("month"), py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7))), (Some("day"), v_int(1))])));
        } else {
            if py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))) {
                cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("month"), v_int(6)), (Some("day"), v_int(30))])));
            } else {
                cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("month"), v_int(12)), (Some("day"), v_int(31))])));
            }
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_quarter"), v_str("days_remaining_in_quarter"), v_str("days_remaining_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t125_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t125_unpack[0].clone());
        cell_store(&v__, t125_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_fiscal_year")))) {
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1)), &v_int(9999)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
            }
            cell_store(&v_end, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1)), v_int(3), v_int(31)], &Vec::new()));
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"));
        }
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_quarter")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(3))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t126_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t126_pull = t126_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t127_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t127_item) = t127_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t127_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")], &Vec::new()));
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
        cell_store(&v_last_month, py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(2)));
        cell_store(&v_end, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_last_month, "last_month"), py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_last_month, "last_month")], &Vec::new())], &Vec::new()));
        signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("business_days_in_year"), v_str("weekend_days_in_month"), v_str("weekend_days_in_year")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_year, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_month")))) {
            cell_store(&v_month, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("月")], &Vec::new()));
            cell_store(&v_first, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "date"), &Vec::new(), &Vec::new()));
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); let v_first = v_first.clone(); {
    let v_day = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month")], &Vec::new()), &v_int(1))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t128_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_day = v_day.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t128_pull = t128_pull.clone(); let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t129_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t129_item) = t129_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_day, t129_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_first, "first"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("day"), cell_load(&v_day, "day"))])), "weekday"), &Vec::new(), &Vec::new()), &v_int(5))))) { continue; }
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
        cell_store(&v_first, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "date"), &Vec::new(), &Vec::new()));
        cell_store(&v_year_days, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![cell_load(&v_year, "year")], &Vec::new())), move || v_int(366), move || v_int(365)));
        cell_store(&v_weekend, py_call(&py_builtin("sum"), &vec![{ let v_year_days = v_year_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_year_days, "year_days")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t130_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t130_pull = t130_pull.clone(); let v_year_days = v_year_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t131_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t131_item) = t131_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t131_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_attr(&py_bin_op("+", &cell_load(&v_first, "first"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "weekday"), &Vec::new(), &Vec::new()), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_year")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_year_days, "year_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date_from_day_of_year")))) {
        cell_store(&v_year, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")], &Vec::new()));
        cell_store(&v_ordinal, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年内の通日")], &Vec::new()));
        cell_store(&v_first, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "date"), &Vec::new(), &Vec::new()));
        cell_store(&v_year_days, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![cell_load(&v_year, "year")], &Vec::new())), move || v_int(366), move || v_int(365)));
        if py_truthy(&v_bool(!py_truthy(&{
    let t132_cmp = v_int(1);
    let mut t133_cmp_result = true;
    let t134_cmp = if t133_cmp_result { cell_load(&v_ordinal, "ordinal") } else { v_none() };
    if t133_cmp_result && !py_compare_op("<=", &t132_cmp, &t134_cmp) { t133_cmp_result = false; }
    let t135_cmp = if t133_cmp_result { cell_load(&v_year_days, "year_days") } else { v_none() };
    if t133_cmp_result && !py_compare_op("<=", &t134_cmp, &t135_cmp) { t133_cmp_result = false; }
    v_bool(t133_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_from_day_of_year の年内の通日は 1 から ", &py_fstr_value(&cell_load(&v_year_days, "year_days"), 0, ""), " の範囲で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_bin_op("+", &cell_load(&v_first, "first"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), py_bin_op("-", &cell_load(&v_ordinal, "ordinal"), &v_int(1)))]))), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("time_from_seconds")))) {
        cell_store(&v_seconds, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("秒数")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t136_cmp = v_int(0);
    let mut t137_cmp_result = true;
    let t138_cmp = if t137_cmp_result { cell_load(&v_seconds, "seconds") } else { v_none() };
    if t137_cmp_result && !py_compare_op("<=", &t136_cmp, &t138_cmp) { t137_cmp_result = false; }
    let t139_cmp = if t137_cmp_result { v_int(86399) } else { v_none() };
    if t137_cmp_result && !py_compare_op("<=", &t138_cmp, &t139_cmp) { t137_cmp_result = false; }
    v_bool(t137_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": time_from_seconds の秒数は0 から 86399 の範囲で書いてください"]))], &Vec::new()));
        }
        let t140_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_seconds, "seconds"), v_int(3600)], &Vec::new()), 2);
        cell_store(&v_hour, t140_unpack[0].clone());
        cell_store(&v_rest, t140_unpack[1].clone());
        let t141_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_rest, "rest"), v_int(60)], &Vec::new()), 2);
        cell_store(&v_minute, t141_unpack[0].clone());
        cell_store(&v_second, t141_unpack[1].clone());
        signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_hour, "hour"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&cell_load(&v_minute, "minute"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&cell_load(&v_second, "second"), 0, &py_str(&v_string(py_fstr(&["02d"]))))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_half_year"), v_str("is_same_fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t142_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_first, t142_unpack[0].clone());
        cell_store(&v__, t142_unpack[1].clone());
        let t143_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_second, t143_unpack[0].clone());
        cell_store(&v__, t143_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_half_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "year"), py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(6)))), move || v_int(1), move || v_int(2))]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "year"), py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(6)))), move || v_int(1), move || v_int(2))]))));
        }
        signal_return(v_bool(py_eq(&v_tuple(vec![py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(4)))), { let v_first = v_first.clone(); move || py_attr(&cell_load(&v_first, "first"), "year") }, { let v_first = v_first.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "year"), &v_int(1)) }), py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_first, "first"), "month"), &v_int(4)), &v_int(12)), &v_int(3))]), &v_tuple(vec![py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(4)))), { let v_second = v_second.clone(); move || py_attr(&cell_load(&v_second, "second"), "year") }, { let v_second = v_second.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "year"), &v_int(1)) }), py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_second, "second"), "month"), &v_int(4)), &v_int(12)), &v_int(3))]))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_month"), v_str("is_last_day_of_month")]), &cell_load(&v_name, "name")))) {
        let t144_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t144_unpack[0].clone());
        cell_store(&v__, t144_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_month")))) {
            signal_return(v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))));
        }
        signal_return(v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")], &Vec::new()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_quarters")))) {
        let t145_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t145_unpack[0].clone());
        cell_store(&v_has_time, t145_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_self, "self"), "_shift_months"), &vec![cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(3))], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quarters_between")))) {
        let t146_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t146_unpack[0].clone());
        cell_store(&v__, t146_unpack[1].clone());
        let t147_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t147_unpack[0].clone());
        cell_store(&v__, t147_unpack[1].clone());
        cell_store(&v_months, py_call(&py_attr(&cell_load(&v_self, "self"), "_complete_months"), &vec![py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new())], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(3)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(3))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_half_year"), v_str("days_remaining_in_half_year"), v_str("days_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t148_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t148_unpack[0].clone());
        cell_store(&v__, t148_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_fiscal_year")))) {
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            signal_return(py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))], &Vec::new())), move || v_int(366), move || v_int(365)));
        }
        cell_store(&v_first_month, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_half_year")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(6))], &Vec::new())));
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
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")], &Vec::new()));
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
        cell_store(&v_end, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), { let v_moment = v_moment.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), v_int(6), v_int(30)], &Vec::new()) }, { let v_moment = v_moment.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), v_int(12), v_int(31)], &Vec::new()) }));
        signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("business_days_in_quarter"), v_str("weekend_days_in_quarter")]), &cell_load(&v_name, "name")))) {
        let t151_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t151_unpack[0].clone());
        cell_store(&v__, t151_unpack[1].clone());
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)], &Vec::new()));
        cell_store(&v_quarter_days, py_call(&py_builtin("sum"), &vec![{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(3))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t152_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t152_pull = t152_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t153_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t153_item) = t153_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t153_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")], &Vec::new()));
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
        cell_store(&v_weekend, py_call(&py_builtin("sum"), &vec![{ let v_quarter_days = v_quarter_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_quarter_days, "quarter_days")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t154_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t154_pull = t154_pull.clone(); let v_quarter_days = v_quarter_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t155_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t155_item) = t155_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t155_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_attr(&py_bin_op("+", &cell_load(&v_first, "first"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "weekday"), &Vec::new(), &Vec::new()), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_quarter")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_quarter_days, "quarter_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_year")))) {
        cell_store(&v_year, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("年")], &Vec::new()));
        cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
        cell_store(&v_first, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "date"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t156_cmp = v_int(1);
    let mut t157_cmp_result = true;
    let t158_cmp = if t157_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t157_cmp_result && !py_compare_op("<=", &t156_cmp, &t158_cmp) { t157_cmp_result = false; }
    let t159_cmp = if t157_cmp_result { v_int(7) } else { v_none() };
    if t157_cmp_result && !py_compare_op("<=", &t158_cmp, &t159_cmp) { t157_cmp_result = false; }
    v_bool(t157_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weekday_count_in_year の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_first, "first"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)));
        cell_store(&v_year_days, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![cell_load(&v_year, "year")], &Vec::new())), move || v_int(366), move || v_int(365)));
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_year_days, "year_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("date_from_iso_week")))) {
        cell_store(&v_year, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ISO の年")], &Vec::new()));
        cell_store(&v_week, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ISO 週")], &Vec::new()));
        cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_make_moment"), &vec![v_list(vec![cell_load(&v_year, "year"), v_int(1), v_int(1)]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        if py_truthy(&v_bool(!py_truthy(&{
    let t160_cmp = v_int(1);
    let mut t161_cmp_result = true;
    let t162_cmp = if t161_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t161_cmp_result && !py_compare_op("<=", &t160_cmp, &t162_cmp) { t161_cmp_result = false; }
    let t163_cmp = if t161_cmp_result { v_int(7) } else { v_none() };
    if t161_cmp_result && !py_compare_op("<=", &t162_cmp, &t163_cmp) { t161_cmp_result = false; }
    v_bool(t161_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_from_iso_week の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_last_week, py_subscript(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_year, "year"), v_int(12), v_int(28)], &Vec::new()), "isocalendar"), &Vec::new(), &Vec::new()), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&{
    let t164_cmp = v_int(1);
    let mut t165_cmp_result = true;
    let t166_cmp = if t165_cmp_result { cell_load(&v_week, "week") } else { v_none() };
    if t165_cmp_result && !py_compare_op("<=", &t164_cmp, &t166_cmp) { t165_cmp_result = false; }
    let t167_cmp = if t165_cmp_result { cell_load(&v_last_week, "last_week") } else { v_none() };
    if t165_cmp_result && !py_compare_op("<=", &t166_cmp, &t167_cmp) { t165_cmp_result = false; }
    v_bool(t165_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": date_from_iso_week の ISO 週は1 から ", &py_fstr_value(&cell_load(&v_last_week, "last_week"), 0, ""), " の範囲で書いてください"]))], &Vec::new()));
        }
        let t169_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_year = v_year.clone(); let v_week = v_week.clone(); let v_weekday = v_weekday.clone(); move || {
    signal_return(py_call(&py_attr(&py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), "fromisocalendar"), &vec![cell_load(&v_year, "year"), cell_load(&v_week, "week"), cell_load(&v_weekday, "weekday")], &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
} }));
        match t169_result {
            Ok(()) => {}
            Err(t170_exc) => {
                let t170_exc = match t170_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t171_matched = false;
                if !t171_matched && py_exc_matches(&t170_exc, &py_builtin("ValueError")) {
                    t171_matched = true;
                    py_current_exc_push(t170_exc.clone());
                    let t172_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t172_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t171_matched {
                    py_raise_value(t170_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_year"), v_str("is_last_day_of_year"), v_str("days_remaining_in_week")]), &cell_load(&v_name, "name")))) {
        let t173_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t173_unpack[0].clone());
        cell_store(&v__, t173_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(1), v_int(1)]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_year")))) {
            signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(12), v_int(31)]))));
        }
        signal_return(py_bin_op("-", &v_int(6), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_time")))) {
        let t174_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_first, t174_unpack[0].clone());
        cell_store(&v__, t174_unpack[1].clone());
        let t175_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_second, t175_unpack[0].clone());
        cell_store(&v__, t175_unpack[1].clone());
        signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_first, "first"), "hour"), py_attr(&cell_load(&v_first, "first"), "minute"), py_attr(&cell_load(&v_first, "first"), "second")]), &v_tuple(vec![py_attr(&cell_load(&v_second, "second"), "hour"), py_attr(&cell_load(&v_second, "second"), "minute"), py_attr(&cell_load(&v_second, "second"), "second")]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_half_years")))) {
        let t176_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t176_unpack[0].clone());
        cell_store(&v_has_time, t176_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_self, "self"), "_shift_months"), &vec![cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(6))], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("half_years_between")))) {
        let t177_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t177_unpack[0].clone());
        cell_store(&v__, t177_unpack[1].clone());
        let t178_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t178_unpack[0].clone());
        cell_store(&v__, t178_unpack[1].clone());
        cell_store(&v_months, py_call(&py_attr(&cell_load(&v_self, "self"), "_complete_months"), &vec![py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new())], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(6)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(6))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("business_days_in_half_year"), v_str("weekend_days_in_half_year"), v_str("business_days_in_fiscal_year"), v_str("weekend_days_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t179_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t179_unpack[0].clone());
        cell_store(&v__, t179_unpack[1].clone());
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "endswith"), &vec![v_str("_half_year")], &Vec::new())) {
            cell_store(&v_first_month, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7)));
            cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)], &Vec::new()));
            cell_store(&v_period_days, py_call(&py_builtin("sum"), &vec![{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(6))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t180_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t180_pull = t180_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t181_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t181_item) = t181_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t181_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")], &Vec::new()));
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
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_fiscal, "fiscal"), &v_int(1)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
            }
            cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_fiscal, "fiscal"), v_int(4), v_int(1)], &Vec::new()));
            cell_store(&v_period_days, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))], &Vec::new())), move || v_int(366), move || v_int(365)));
        }
        cell_store(&v_weekend, py_call(&py_builtin("sum"), &vec![{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_period_days, "period_days")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t182_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t182_pull = t182_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t183_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t183_item) = t183_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t183_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("weekend_")], &Vec::new())) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_quarter")))) {
        let t184_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t184_unpack[0].clone());
        cell_store(&v__, t184_unpack[1].clone());
        cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t185_cmp = v_int(1);
    let mut t186_cmp_result = true;
    let t187_cmp = if t186_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t186_cmp_result && !py_compare_op("<=", &t185_cmp, &t187_cmp) { t186_cmp_result = false; }
    let t188_cmp = if t186_cmp_result { v_int(7) } else { v_none() };
    if t186_cmp_result && !py_compare_op("<=", &t187_cmp, &t188_cmp) { t186_cmp_result = false; }
    v_bool(t186_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weekday_count_in_quarter の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first_month, py_bin_op("+", &py_bin_op("*", &py_bin_op("//", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1)), &v_int(3)), &v_int(3)), &v_int(1)));
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)], &Vec::new()));
        cell_store(&v_quarter_days, py_call(&py_builtin("sum"), &vec![{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(3))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t189_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t189_pull = t189_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t190_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t190_item) = t190_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t190_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")], &Vec::new()));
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
        cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_first, "first"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)));
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_quarter_days, "quarter_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_fiscal_quarter"), v_str("end_of_fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t191_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t191_unpack[0].clone());
        cell_store(&v_has_time, t191_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_quarter_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(3)));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_quarter_index, "quarter_index"), &v_int(3))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("end_of_fiscal_quarter")))) {
            cell_store(&v_start_index, py_aug_assign("+", &cell_load(&v_start_index, "start_index"), &v_int(2)));
        }
        let t192_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_start_index, "start_index"), v_int(12)], &Vec::new()), 2);
        cell_store(&v_year, t192_unpack[0].clone());
        cell_store(&v_month, t192_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_year, "year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_day, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_fiscal_quarter")))), move || v_int(1), { let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month")], &Vec::new()) }));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), cell_load(&v_year, "year")), (Some("month"), cell_load(&v_month, "month")), (Some("day"), cell_load(&v_day, "day"))])));
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_quarter"), v_str("is_last_day_of_quarter"), v_str("is_leap_day")]), &cell_load(&v_name, "name")))) {
        let t193_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t193_unpack[0].clone());
        cell_store(&v__, t193_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_quarter")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(3)), &v_int(1))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_quarter")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(3)), &v_int(0))), { let v_moment = v_moment.clone(); let v_self = v_self.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month")], &Vec::new()))) }));
        }
        signal_return(v_bool(py_eq(&v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]), &v_tuple(vec![v_int(2), v_int(29)]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_decades")))) {
        let t194_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t194_unpack[0].clone());
        cell_store(&v_has_time, t194_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_self, "self"), "_shift_months"), &vec![cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(120))], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decades_between")))) {
        let t195_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t195_unpack[0].clone());
        cell_store(&v__, t195_unpack[1].clone());
        let t196_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t196_unpack[0].clone());
        cell_store(&v__, t196_unpack[1].clone());
        cell_store(&v_months, py_call(&py_attr(&cell_load(&v_self, "self"), "_complete_months"), &vec![py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new())], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(120)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(120))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_fiscal_quarter"), v_str("days_remaining_in_fiscal_quarter"), v_str("business_days_in_fiscal_quarter"), v_str("weekend_days_in_fiscal_quarter")]), &cell_load(&v_name, "name")))) {
        let t197_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t197_unpack[0].clone());
        cell_store(&v__, t197_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_quarter_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(3)));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_quarter_index, "quarter_index"), &v_int(3))));
        let t198_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_start_index, "start_index"), v_int(12)], &Vec::new()), 2);
        cell_store(&v_year, t198_unpack[0].clone());
        cell_store(&v_month, t198_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_year, "year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)], &Vec::new()));
        cell_store(&v_period_days, py_call(&py_builtin("sum"), &vec![{ let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t199_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t199_pull = t199_pull.clone(); let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t200_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t200_item) = t200_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t200_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_bin_op("//", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), &v_int(1))], &Vec::new()));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_fiscal_quarter")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_fiscal_quarter")))) {
            cell_store(&v_end, py_bin_op("+", &cell_load(&v_first, "first"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)))]))));
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"));
        }
        cell_store(&v_weekend, py_call(&py_builtin("sum"), &vec![{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_period_days, "period_days")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t201_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t201_pull = t201_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t202_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t202_item) = t202_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t202_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_fiscal_quarter")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weekday_count_in_half_year"), v_str("weekday_count_in_fiscal_year")]), &cell_load(&v_name, "name")))) {
        let t203_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t203_unpack[0].clone());
        cell_store(&v__, t203_unpack[1].clone());
        cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t204_cmp = v_int(1);
    let mut t205_cmp_result = true;
    let t206_cmp = if t205_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t205_cmp_result && !py_compare_op("<=", &t204_cmp, &t206_cmp) { t205_cmp_result = false; }
    let t207_cmp = if t205_cmp_result { v_int(7) } else { v_none() };
    if t205_cmp_result && !py_compare_op("<=", &t206_cmp, &t207_cmp) { t205_cmp_result = false; }
    v_bool(t205_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_half_year")))) {
            cell_store(&v_first_month, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(6)))), move || v_int(1), move || v_int(7)));
            cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_first_month, "first_month"), v_int(1)], &Vec::new()));
            cell_store(&v_period_days, py_call(&py_builtin("sum"), &vec![{ let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); {
    let v_month = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first_month, "first_month"), py_bin_op("+", &cell_load(&v_first_month, "first_month"), &v_int(6))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t208_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_month = v_month.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t208_pull = t208_pull.clone(); let v_first_month = v_first_month.clone(); let v_self = v_self.clone(); let v_moment = v_moment.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t209_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t209_item) = t209_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_month, t209_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), cell_load(&v_month, "month")], &Vec::new()));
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
            cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_fiscal, "fiscal"), &v_int(1)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
            }
            cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_fiscal, "fiscal"), v_int(4), v_int(1)], &Vec::new()));
            cell_store(&v_period_days, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_leap_year"), &vec![py_bin_op("+", &cell_load(&v_fiscal, "fiscal"), &v_int(1))], &Vec::new())), move || v_int(366), move || v_int(365)));
        }
        cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_first, "first"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)));
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_fiscal_half_year"), v_str("end_of_fiscal_half_year")]), &cell_load(&v_name, "name")))) {
        let t210_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t210_unpack[0].clone());
        cell_store(&v_has_time, t210_unpack[1].clone());
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_half_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &v_int(6)));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_half_index, "half_index"), &v_int(6))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("end_of_fiscal_half_year")))) {
            cell_store(&v_start_index, py_aug_assign("+", &cell_load(&v_start_index, "start_index"), &v_int(5)));
        }
        let t211_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_start_index, "start_index"), v_int(12)], &Vec::new()), 2);
        cell_store(&v_year, t211_unpack[0].clone());
        cell_store(&v_month, t211_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&{
    let t212_cmp = v_int(1);
    let mut t213_cmp_result = true;
    let t214_cmp = if t213_cmp_result { cell_load(&v_year, "year") } else { v_none() };
    if t213_cmp_result && !py_compare_op("<=", &t212_cmp, &t214_cmp) { t213_cmp_result = false; }
    let t215_cmp = if t213_cmp_result { v_int(9999) } else { v_none() };
    if t213_cmp_result && !py_compare_op("<=", &t214_cmp, &t215_cmp) { t213_cmp_result = false; }
    v_bool(t213_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_day, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_fiscal_half_year")))), move || v_int(1), { let v_self = v_self.clone(); let v_year = v_year.clone(); let v_month = v_month.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month")], &Vec::new()) }));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), cell_load(&v_year, "year")), (Some("month"), cell_load(&v_month, "month")), (Some("day"), cell_load(&v_day, "day"))])));
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_fiscal_year"), v_str("is_last_day_of_fiscal_year"), v_str("is_first_day_of_fiscal_half_year"), v_str("is_last_day_of_fiscal_half_year"), v_str("fiscal_half_year")]), &cell_load(&v_name, "name")))) {
        let t216_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t216_unpack[0].clone());
        cell_store(&v__, t216_unpack[1].clone());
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
    let t217_cmp = v_int(4);
    let mut t218_cmp_result = true;
    let t219_cmp = if t218_cmp_result { py_attr(&cell_load(&v_moment, "moment"), "month") } else { v_none() };
    if t218_cmp_result && !py_compare_op("<=", &t217_cmp, &t219_cmp) { t218_cmp_result = false; }
    let t220_cmp = if t218_cmp_result { v_int(9) } else { v_none() };
    if t218_cmp_result && !py_compare_op("<=", &t219_cmp, &t220_cmp) { t218_cmp_result = false; }
    v_bool(t218_cmp_result)
}), move || v_int(1), move || v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_centuries")))) {
        let t221_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t221_unpack[0].clone());
        cell_store(&v_has_time, t221_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_self, "self"), "_shift_months"), &vec![cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(1200))], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("centuries_between")))) {
        let t222_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t222_unpack[0].clone());
        cell_store(&v__, t222_unpack[1].clone());
        let t223_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t223_unpack[0].clone());
        cell_store(&v__, t223_unpack[1].clone());
        cell_store(&v_months, py_call(&py_attr(&cell_load(&v_self, "self"), "_complete_months"), &vec![py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new())], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(1200)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(1200))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_in_fiscal_half_year"), v_str("days_remaining_in_fiscal_half_year"), v_str("business_days_in_fiscal_half_year"), v_str("weekend_days_in_fiscal_half_year"), v_str("weekday_count_in_fiscal_quarter"), v_str("weekday_count_in_fiscal_half_year")]), &cell_load(&v_name, "name")))) {
        let t224_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t224_unpack[0].clone());
        cell_store(&v__, t224_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("weekday_count")], &Vec::new())) {
            cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&{
    let t225_cmp = v_int(1);
    let mut t226_cmp_result = true;
    let t227_cmp = if t226_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t226_cmp_result && !py_compare_op("<=", &t225_cmp, &t227_cmp) { t226_cmp_result = false; }
    let t228_cmp = if t226_cmp_result { v_int(7) } else { v_none() };
    if t226_cmp_result && !py_compare_op("<=", &t227_cmp, &t228_cmp) { t226_cmp_result = false; }
    v_bool(t226_cmp_result)
}))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
            }
        }
        cell_store(&v_fiscal, py_cond(py_truthy(&v_bool(py_compare_op(">=", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)))), { let v_moment = v_moment.clone(); move || py_attr(&cell_load(&v_moment, "moment"), "year") }, { let v_moment = v_moment.clone(); move || py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1)) }));
        cell_store(&v_period_months, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_fiscal_quarter")))), move || v_int(3), move || v_int(6)));
        cell_store(&v_period_index, py_bin_op("//", &py_bin_op("%", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(4)), &v_int(12)), &cell_load(&v_period_months, "period_months")));
        cell_store(&v_start_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fiscal, "fiscal"), &v_int(12)), &v_int(3)), &py_bin_op("*", &cell_load(&v_period_index, "period_index"), &cell_load(&v_period_months, "period_months"))));
        let t229_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_start_index, "start_index"), v_int(12)], &Vec::new()), 2);
        cell_store(&v_year, t229_unpack[0].clone());
        cell_store(&v_month, t229_unpack[1].clone());
        cell_store(&v_month, py_aug_assign("+", &cell_load(&v_month, "month"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_year, "year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month"), v_int(1)], &Vec::new()));
        cell_store(&v_period_days, py_call(&py_builtin("sum"), &vec![{ let v_period_months = v_period_months.clone(); let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_period_months, "period_months")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t230_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t230_pull = t230_pull.clone(); let v_period_months = v_period_months.clone(); let v_self = v_self.clone(); let v_start_index = v_start_index.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t231_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t231_item) = t231_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t231_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_days_in_month"), &vec![py_bin_op("//", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &cell_load(&v_start_index, "start_index"), &cell_load(&v_offset, "offset")), &v_int(12)), &v_int(1))], &Vec::new()));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_fiscal_half_year")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_fiscal_half_year")))) {
            cell_store(&v_elapsed, py_attr(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new()), &cell_load(&v_first, "first")), "days"));
            signal_return(py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_elapsed, "elapsed")));
        }
        if py_truthy(&v_bool((!py_is(&cell_load(&v_weekday, "weekday"), &v_none())))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_first, "first"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        cell_store(&v_weekend, py_call(&py_builtin("sum"), &vec![{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_period_days, "period_days")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t232_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t232_pull = t232_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t233_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t233_item) = t233_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t233_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_fiscal_half_year")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_half_year"), v_str("is_last_day_of_half_year"), v_str("is_first_day_of_week"), v_str("is_last_day_of_week")]), &cell_load(&v_name, "name")))) {
        let t234_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t234_unpack[0].clone());
        cell_store(&v__, t234_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_half_year")))) {
            signal_return(py_and(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(7)]), &py_attr(&cell_load(&v_moment, "moment"), "month"))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_last_day_of_half_year")))) {
            signal_return(v_bool(py_contains(&v_tuple(vec![v_tuple(vec![v_int(6), v_int(30)]), v_tuple(vec![v_int(12), v_int(31)])]), &v_tuple(vec![py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_week")))) {
            signal_return(v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new()), &v_int(0))));
        }
        signal_return(v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new()), &v_int(6))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_millennia")))) {
        let t235_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t235_unpack[0].clone());
        cell_store(&v_has_time, t235_unpack[1].clone());
        cell_store(&v_amount, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("足す数")], &Vec::new()));
        cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_self, "self"), "_shift_months"), &vec![cell_load(&v_moment, "moment"), py_bin_op("*", &cell_load(&v_amount, "amount"), &v_int(12000))], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_shifted, "shifted"), &v_none()))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&cell_load(&v_has_time, "has_time")) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("millennia_between")))) {
        let t236_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t236_unpack[0].clone());
        cell_store(&v__, t236_unpack[1].clone());
        let t237_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t237_unpack[0].clone());
        cell_store(&v__, t237_unpack[1].clone());
        cell_store(&v_months, py_call(&py_attr(&cell_load(&v_self, "self"), "_complete_months"), &vec![py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new())], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_months, "months"), &v_int(0)))), { let v_months = v_months.clone(); move || py_bin_op("//", &cell_load(&v_months, "months"), &v_int(12000)) }, { let v_months = v_months.clone(); move || py_unary("-", &py_bin_op("//", &py_unary("-", &cell_load(&v_months, "months")), &v_int(12000))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_decade"), v_str("end_of_decade"), v_str("days_in_decade"), v_str("days_remaining_in_decade"), v_str("business_days_in_decade"), v_str("weekend_days_in_decade"), v_str("weekday_count_in_decade")]), &cell_load(&v_name, "name")))) {
        let t238_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t238_unpack[0].clone());
        cell_store(&v_has_time, t238_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_decade")))) {
            cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&{
    let t239_cmp = v_int(1);
    let mut t240_cmp_result = true;
    let t241_cmp = if t240_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t240_cmp_result && !py_compare_op("<=", &t239_cmp, &t241_cmp) { t240_cmp_result = false; }
    let t242_cmp = if t240_cmp_result { v_int(7) } else { v_none() };
    if t240_cmp_result && !py_compare_op("<=", &t241_cmp, &t242_cmp) { t240_cmp_result = false; }
    v_bool(t240_cmp_result)
}))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(10)), &v_int(10)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)], &Vec::new()));
        cell_store(&v_last, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_bin_op("+", &cell_load(&v_start_year, "start_year"), &v_int(9)), v_int(12), v_int(31)], &Vec::new()));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_decade"), v_str("end_of_decade")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_decade")))), { let v_first = v_first.clone(); move || cell_load(&v_first, "first") }, { let v_last = v_last.clone(); move || cell_load(&v_last, "last") }));
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), py_attr(&cell_load(&v_target, "target"), "year")), (Some("month"), py_attr(&cell_load(&v_target, "target"), "month")), (Some("day"), py_attr(&cell_load(&v_target, "target"), "day"))])));
            if py_truthy(&cell_load(&v_has_time, "has_time")) {
                signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
        }
        cell_store(&v_period_days, py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &cell_load(&v_first, "first")), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_decade")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_decade")))) {
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"));
        }
        if py_truthy(&v_bool((!py_is(&cell_load(&v_weekday, "weekday"), &v_none())))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_first, "first"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        cell_store(&v_weekend, py_call(&py_builtin("sum"), &vec![{ let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_period_days, "period_days")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t243_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t243_pull = t243_pull.clone(); let v_period_days = v_period_days.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t244_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t244_item) = t244_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t244_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_decade")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_decade"), v_str("is_last_day_of_decade"), v_str("is_first_day_of_century"), v_str("is_last_day_of_century")]), &cell_load(&v_name, "name")))) {
        let t245_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t245_unpack[0].clone());
        cell_store(&v__, t245_unpack[1].clone());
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
        let t246_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t246_unpack[0].clone());
        cell_store(&v__, t246_unpack[1].clone());
        let t247_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t247_unpack[0].clone());
        cell_store(&v__, t247_unpack[1].clone());
        cell_store(&v_span, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_decade")))), move || v_int(10), move || v_int(100)));
        signal_return(v_bool(py_eq(&py_bin_op("//", &py_attr(&cell_load(&v_start, "start"), "year"), &cell_load(&v_span, "span")), &py_bin_op("//", &py_attr(&cell_load(&v_end, "end"), "year"), &cell_load(&v_span, "span")))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_century"), v_str("end_of_century"), v_str("days_in_century"), v_str("days_remaining_in_century"), v_str("business_days_in_century"), v_str("weekend_days_in_century"), v_str("weekday_count_in_century")]), &cell_load(&v_name, "name")))) {
        let t248_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t248_unpack[0].clone());
        cell_store(&v_has_time, t248_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_century")))) {
            cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&{
    let t249_cmp = v_int(1);
    let mut t250_cmp_result = true;
    let t251_cmp = if t250_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t250_cmp_result && !py_compare_op("<=", &t249_cmp, &t251_cmp) { t250_cmp_result = false; }
    let t252_cmp = if t250_cmp_result { v_int(7) } else { v_none() };
    if t250_cmp_result && !py_compare_op("<=", &t251_cmp, &t252_cmp) { t250_cmp_result = false; }
    v_bool(t250_cmp_result)
}))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(100)), &v_int(100)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)], &Vec::new()));
        cell_store(&v_last, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_bin_op("+", &cell_load(&v_start_year, "start_year"), &v_int(99)), v_int(12), v_int(31)], &Vec::new()));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_century"), v_str("end_of_century")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_century")))), { let v_first = v_first.clone(); move || cell_load(&v_first, "first") }, { let v_last = v_last.clone(); move || cell_load(&v_last, "last") }));
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), py_attr(&cell_load(&v_target, "target"), "year")), (Some("month"), py_attr(&cell_load(&v_target, "target"), "month")), (Some("day"), py_attr(&cell_load(&v_target, "target"), "day"))])));
            if py_truthy(&cell_load(&v_has_time, "has_time")) {
                signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
        }
        cell_store(&v_period_days, py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &cell_load(&v_first, "first")), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_century")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_century")))) {
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"));
        }
        if py_truthy(&v_bool((!py_is(&cell_load(&v_weekday, "weekday"), &v_none())))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_first, "first"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        let t253_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_period_days, "period_days"), v_int(7)], &Vec::new()), 2);
        cell_store(&v_full_weeks, t253_unpack[0].clone());
        cell_store(&v_rest, t253_unpack[1].clone());
        cell_store(&v_weekend, py_bin_op("+", &py_bin_op("*", &cell_load(&v_full_weeks, "full_weeks"), &v_int(2)), &py_call(&py_builtin("sum"), &vec![{ let v_rest = v_rest.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_rest, "rest")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t254_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t254_pull = t254_pull.clone(); let v_rest = v_rest.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t255_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t255_item) = t255_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t255_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_century")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_first_day_of_millennium"), v_str("is_last_day_of_millennium")]), &cell_load(&v_name, "name")))) {
        let t256_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t256_unpack[0].clone());
        cell_store(&v__, t256_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_first_day_of_millennium")))) {
            signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1000)), &v_int(0))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(1))) }) }));
        }
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1000)), &v_int(999))), { let v_moment = v_moment.clone(); move || py_and(&v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(12))), { let v_moment = v_moment.clone(); move || v_bool(py_eq(&py_attr(&cell_load(&v_moment, "moment"), "day"), &v_int(31))) }) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_millennium")))) {
        let t257_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t257_unpack[0].clone());
        cell_store(&v__, t257_unpack[1].clone());
        let t258_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t258_unpack[0].clone());
        cell_store(&v__, t258_unpack[1].clone());
        signal_return(v_bool(py_eq(&py_bin_op("//", &py_attr(&cell_load(&v_start, "start"), "year"), &v_int(1000)), &py_bin_op("//", &py_attr(&cell_load(&v_end, "end"), "year"), &v_int(1000)))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("decade_start_year"), v_str("century_start_year"), v_str("millennium_start_year")]), &cell_load(&v_name, "name")))) {
        let t259_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t259_unpack[0].clone());
        cell_store(&v__, t259_unpack[1].clone());
        cell_store(&v_span, py_subscript(&py_dict_literal(vec![(Some(v_str("decade_start_year")), v_int(10)), (Some(v_str("century_start_year")), v_int(100)), (Some(v_str("millennium_start_year")), v_int(1000))]), &cell_load(&v_name, "name")));
        signal_return(py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_span, "span")), &cell_load(&v_span, "span")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_millennium"), v_str("end_of_millennium"), v_str("days_in_millennium"), v_str("days_remaining_in_millennium"), v_str("business_days_in_millennium"), v_str("weekend_days_in_millennium"), v_str("weekday_count_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t260_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t260_unpack[0].clone());
        cell_store(&v_has_time, t260_unpack[1].clone());
        cell_store(&v_weekday, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekday_count_in_millennium")))) {
            cell_store(&v_weekday, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("曜日番号")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&{
    let t261_cmp = v_int(1);
    let mut t262_cmp_result = true;
    let t263_cmp = if t262_cmp_result { cell_load(&v_weekday, "weekday") } else { v_none() };
    if t262_cmp_result && !py_compare_op("<=", &t261_cmp, &t263_cmp) { t262_cmp_result = false; }
    let t264_cmp = if t262_cmp_result { v_int(7) } else { v_none() };
    if t262_cmp_result && !py_compare_op("<=", &t263_cmp, &t264_cmp) { t262_cmp_result = false; }
    v_bool(t262_cmp_result)
}))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください"]))], &Vec::new()));
            }
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(1000)), &v_int(1000)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)], &Vec::new()));
        cell_store(&v_last, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_bin_op("+", &cell_load(&v_start_year, "start_year"), &v_int(999)), v_int(12), v_int(31)], &Vec::new()));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("start_of_millennium"), v_str("end_of_millennium")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("start_of_millennium")))), { let v_first = v_first.clone(); move || cell_load(&v_first, "first") }, { let v_last = v_last.clone(); move || cell_load(&v_last, "last") }));
            cell_store(&v_shifted, py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), py_attr(&cell_load(&v_target, "target"), "year")), (Some("month"), py_attr(&cell_load(&v_target, "target"), "month")), (Some("day"), py_attr(&cell_load(&v_target, "target"), "day"))])));
            if py_truthy(&cell_load(&v_has_time, "has_time")) {
                signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_moment"), &vec![cell_load(&v_shifted, "shifted")], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_shifted, "shifted"), "date"), &Vec::new(), &Vec::new()), "isoformat"), &Vec::new(), &Vec::new()));
        }
        cell_store(&v_period_days, py_bin_op("+", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &cell_load(&v_first, "first")), "days"), &v_int(1)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_in_millennium")))) {
            signal_return(cell_load(&v_period_days, "period_days"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_remaining_in_millennium")))) {
            signal_return(py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"));
        }
        if py_truthy(&v_bool((!py_is(&cell_load(&v_weekday, "weekday"), &v_none())))) {
            cell_store(&v_offset, py_bin_op("%", &py_bin_op("-", &cell_load(&v_weekday, "weekday"), &py_call(&py_attr(&cell_load(&v_first, "first"), "isoweekday"), &Vec::new(), &Vec::new())), &v_int(7)));
            signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_period_days, "period_days"), &v_int(1)), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(1)));
        }
        let t265_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_period_days, "period_days"), v_int(7)], &Vec::new()), 2);
        cell_store(&v_full_weeks, t265_unpack[0].clone());
        cell_store(&v_rest, t265_unpack[1].clone());
        cell_store(&v_weekend, py_bin_op("+", &py_bin_op("*", &cell_load(&v_full_weeks, "full_weeks"), &v_int(2)), &py_call(&py_builtin("sum"), &vec![{ let v_rest = v_rest.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_rest, "rest")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t266_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t266_pull = t266_pull.clone(); let v_rest = v_rest.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t267_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t267_item) = t267_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t267_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weekend_days_in_millennium")))) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_period_days, "period_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("decade_end_year"), v_str("century_end_year"), v_str("millennium_end_year"), v_str("year_in_decade"), v_str("year_in_century"), v_str("year_in_millennium"), v_str("years_elapsed_in_decade"), v_str("years_elapsed_in_century"), v_str("years_elapsed_in_millennium"), v_str("years_remaining_in_decade"), v_str("years_remaining_in_century"), v_str("years_remaining_in_millennium"), v_str("leap_years_in_decade"), v_str("leap_years_in_century"), v_str("leap_years_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t268_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t268_unpack[0].clone());
        cell_store(&v__, t268_unpack[1].clone());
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
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "endswith"), &vec![v_str("_end_year")], &Vec::new())) {
            signal_return(cell_load(&v_end_year, "end_year"));
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("year_in_")], &Vec::new())) {
            signal_return(py_bin_op("+", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_start_year, "start_year")), &v_int(1)));
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("years_elapsed_in_")], &Vec::new())) {
            signal_return(py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_start_year, "start_year")));
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("years_remaining_in_")], &Vec::new())) {
            signal_return(py_bin_op("-", &cell_load(&v_end_year, "end_year"), &py_attr(&cell_load(&v_moment, "moment"), "year")));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_leap_years_through, py_func("leap_years_through", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t269_bound = py_bind("leap_years_through", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t269_bound[0].clone());
py_run_func({ let v_year = v_year.clone(); move || {
    signal_return(py_bin_op("+", &py_bin_op("-", &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(4)), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(100))), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(400))));
} })
}));
        signal_return(py_bin_op("-", &py_call(&cell_load(&v_leap_years_through, "leap_years_through"), &vec![cell_load(&v_end_year, "end_year")], &Vec::new()), &py_call(&cell_load(&v_leap_years_through, "leap_years_through"), &vec![py_bin_op("-", &cell_load(&v_start_year, "start_year"), &v_int(1))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_elapsed_in_decade"), v_str("days_elapsed_in_century"), v_str("days_elapsed_in_millennium"), v_str("months_elapsed_in_decade"), v_str("months_elapsed_in_century"), v_str("months_elapsed_in_millennium"), v_str("months_remaining_in_decade"), v_str("months_remaining_in_century"), v_str("months_remaining_in_millennium"), v_str("common_years_in_decade"), v_str("common_years_in_century"), v_str("common_years_in_millennium"), v_str("first_leap_year_in_decade"), v_str("first_leap_year_in_century"), v_str("first_leap_year_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t270_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t270_unpack[0].clone());
        cell_store(&v__, t270_unpack[1].clone());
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
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("months_elapsed_in_")], &Vec::new())) {
            signal_return(py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_start_year, "start_year")), &v_int(12)), &py_attr(&cell_load(&v_moment, "moment"), "month")), &v_int(1)));
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("months_remaining_in_")], &Vec::new())) {
            signal_return(py_bin_op("-", &py_bin_op("+", &py_bin_op("*", &py_bin_op("-", &cell_load(&v_end_year, "end_year"), &py_attr(&cell_load(&v_moment, "moment"), "year")), &v_int(12)), &v_int(12)), &py_attr(&cell_load(&v_moment, "moment"), "month")));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("days_elapsed_in_")], &Vec::new())) {
            signal_return(py_attr(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)], &Vec::new())), "days"));
        }
        cell_store(&v_is_leap_year, py_func("is_leap_year", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t271_bound = py_bind("is_leap_year", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t271_bound[0].clone());
py_run_func({ let v_year = v_year.clone(); move || {
    signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(4)), &v_int(0))), { let v_year = v_year.clone(); move || py_or(&v_bool((!py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(100)), &v_int(0)))), { let v_year = v_year.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(400)), &v_int(0))) }) }));
} })
}));
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("first_leap_year_in_")], &Vec::new())) {
            let t272_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_start_year, "start_year"), py_bin_op("+", &cell_load(&v_end_year, "end_year"), &v_int(1))], &Vec::new()));
            loop {
                let Some(t274_item) = py_iter_next(&t272_iter) else { break; };
                cell_store(&v_year, t274_item);
                let t275_code = py_run_loop_body({ let v_is_leap_year = v_is_leap_year.clone(); let v_year = v_year.clone(); move || {
    if py_truthy(&py_call(&cell_load(&v_is_leap_year, "is_leap_year"), &vec![cell_load(&v_year, "year")], &Vec::new())) {
        signal_return(cell_load(&v_year, "year"));
    }
} });
                if t275_code == 1 { break; }
            }
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_leap_years_through, py_func("leap_years_through", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t276_bound = py_bind("leap_years_through", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t276_bound[0].clone());
py_run_func({ let v_year = v_year.clone(); move || {
    signal_return(py_bin_op("+", &py_bin_op("-", &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(4)), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(100))), &py_bin_op("//", &cell_load(&v_year, "year"), &v_int(400))));
} })
}));
        cell_store(&v_leap_years, py_bin_op("-", &py_call(&cell_load(&v_leap_years_through, "leap_years_through"), &vec![cell_load(&v_end_year, "end_year")], &Vec::new()), &py_call(&cell_load(&v_leap_years_through, "leap_years_through"), &vec![py_bin_op("-", &cell_load(&v_start_year, "start_year"), &v_int(1))], &Vec::new())));
        signal_return(py_bin_op("-", &cell_load(&v_span, "span"), &cell_load(&v_leap_years, "leap_years")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("months_in_decade"), v_str("months_in_century"), v_str("months_in_millennium"), v_str("weeks_elapsed_in_decade"), v_str("weeks_elapsed_in_century"), v_str("weeks_elapsed_in_millennium"), v_str("weeks_remaining_in_decade"), v_str("weeks_remaining_in_century"), v_str("weeks_remaining_in_millennium"), v_str("business_days_elapsed_in_decade"), v_str("business_days_elapsed_in_century"), v_str("business_days_elapsed_in_millennium"), v_str("weekend_days_elapsed_in_decade"), v_str("weekend_days_elapsed_in_century"), v_str("weekend_days_elapsed_in_millennium")]), &cell_load(&v_name, "name")))) {
        let t277_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_moment, t277_unpack[0].clone());
        cell_store(&v__, t277_unpack[1].clone());
        cell_store(&v_span, v_int(10));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("century")))) {
            cell_store(&v_span, v_int(100));
        } else {
            if py_truthy(&v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("millennium")))) {
                cell_store(&v_span, v_int(1000));
            }
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("months_in_")], &Vec::new())) {
            signal_return(py_bin_op("*", &cell_load(&v_span, "span"), &v_int(12)));
        }
        cell_store(&v_start_year, py_bin_op("*", &py_bin_op("//", &py_attr(&cell_load(&v_moment, "moment"), "year"), &cell_load(&v_span, "span")), &cell_load(&v_span, "span")));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start_year, "start_year"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が日付の範囲を超えました"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![cell_load(&v_start_year, "start_year"), v_int(1), v_int(1)], &Vec::new()));
        cell_store(&v_elapsed_days, py_attr(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new()), &cell_load(&v_first, "first")), "days"));
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("weeks_elapsed_in_")], &Vec::new())) {
            signal_return(py_bin_op("//", &cell_load(&v_elapsed_days, "elapsed_days"), &v_int(7)));
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("weeks_remaining_in_")], &Vec::new())) {
            cell_store(&v_last, py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date"), &vec![py_bin_op("-", &py_bin_op("+", &cell_load(&v_start_year, "start_year"), &cell_load(&v_span, "span")), &v_int(1)), v_int(12), v_int(31)], &Vec::new()));
            signal_return(py_bin_op("//", &py_attr(&py_bin_op("-", &cell_load(&v_last, "last"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "date"), &Vec::new(), &Vec::new())), "days"), &v_int(7)));
        }
        let t278_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_elapsed_days, "elapsed_days"), v_int(7)], &Vec::new()), 2);
        cell_store(&v_full_weeks, t278_unpack[0].clone());
        cell_store(&v_rest, t278_unpack[1].clone());
        cell_store(&v_weekend, py_bin_op("+", &py_bin_op("*", &cell_load(&v_full_weeks, "full_weeks"), &v_int(2)), &py_call(&py_builtin("sum"), &vec![{ let v_rest = v_rest.clone(); let v_first = v_first.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_rest, "rest")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t279_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t279_pull = t279_pull.clone(); let v_rest = v_rest.clone(); let v_first = v_first.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t280_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t280_item) = t280_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t280_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("%", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_first, "first"), "weekday"), &Vec::new(), &Vec::new()), &cell_load(&v_offset, "offset")), &v_int(7)), &v_int(5))))) { continue; }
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
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("weekend_days_elapsed_in_")], &Vec::new())) {
            signal_return(cell_load(&v_weekend, "weekend"));
        }
        signal_return(py_bin_op("-", &cell_load(&v_elapsed_days, "elapsed_days"), &cell_load(&v_weekend, "weekend")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("days_between"), v_str("seconds_between")]), &cell_load(&v_name, "name")))) {
        let t281_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_start, t281_unpack[0].clone());
        cell_store(&v__, t281_unpack[1].clone());
        let t282_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_end, t282_unpack[0].clone());
        cell_store(&v__, t282_unpack[1].clone());
        cell_store(&v_difference, py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("days_between")))) {
            signal_return(py_attr(&py_bin_op("-", &py_call(&py_attr(&cell_load(&v_end, "end"), "date"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_start, "start"), "date"), &Vec::new(), &Vec::new())), "days"));
        }
        signal_return(py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_difference, "difference"), "days"), &v_int(86400)), &py_attr(&cell_load(&v_difference, "difference"), "seconds")));
    }
    let t283_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_moment"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
    cell_store(&v_moment, t283_unpack[0].clone());
    cell_store(&v__, t283_unpack[1].clone());
    cell_store(&v_pattern, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_with_pattern"), &vec![cell_load(&v_moment, "moment"), cell_load(&v_pattern, "pattern")], &Vec::new()));
} })
})), ("_current_moment", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t284_bound = py_bind("_current_moment", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_moment = cell(v_unbound());
py_run_func({ let v_moment = v_moment.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_moment, py_call(&py_attr(&cell_load(&v_self, "self"), "_clock"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_moment, "moment"), py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "datetime")], &Vec::new())) {
        if py_truthy(&v_bool((!py_is(&py_attr(&cell_load(&v_moment, "moment"), "tzinfo"), &v_none())))) {
            cell_store(&v_moment, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_moment, "moment"), "astimezone"), &Vec::new(), &Vec::new()), "replace"), &Vec::new(), &py_kwargs(vec![(Some("tzinfo"), v_none())])));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("microsecond"), v_int(0))])));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_moment, "moment"), py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "date")], &Vec::new())) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "datetime"), &vec![py_attr(&cell_load(&v_moment, "moment"), "year"), py_attr(&cell_load(&v_moment, "moment"), "month"), py_attr(&cell_load(&v_moment, "moment"), "day")], &Vec::new()));
    }
    py_raise_obj(&py_call(&py_builtin("TypeError"), &vec![v_str("clock は datetime を返してください")], &Vec::new()));
} })
})), ("_format_moment", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t285_bound = py_bind("_format_moment", &["moment"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t285_bound[0].clone());
py_run_func({ let v_moment = v_moment.clone(); move || {
    signal_return(v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "year"), 0, &py_str(&v_string(py_fstr(&["04d"])))), "-", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "month"), 0, &py_str(&v_string(py_fstr(&["02d"])))), "-", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "day"), 0, &py_str(&v_string(py_fstr(&["02d"])))), " ", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "hour"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "minute"), 0, &py_str(&v_string(py_fstr(&["02d"])))), ":", &py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "second"), 0, &py_str(&v_string(py_fstr(&["02d"]))))])));
} })
})), ("_make_moment", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t286_bound = py_bind("_make_moment", &["parts", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_parts = cell(t286_bound[0].clone());
let v_line = cell(t286_bound[1].clone());
let v_name = cell(t286_bound[2].clone());
let v_padded = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_padded = v_padded.clone(); let v_parts = v_parts.clone(); move || {
    cell_store(&v_padded, py_bin_op("+", &cell_load(&v_parts, "parts"), &py_bin_op("*", &v_list(vec![v_int(0)]), &py_bin_op("-", &v_int(6), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new())))));
    let t288_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_padded = v_padded.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "datetime"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_padded, "padded"))]), &Vec::new()));
} }));
    match t288_result {
        Ok(()) => {}
        Err(t289_exc) => {
            let t289_exc = match t289_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t290_matched = false;
            if !t290_matched && py_exc_matches(&t289_exc, &py_builtin("ValueError")) {
                t290_matched = true;
                py_current_exc_push(t289_exc.clone());
                let t291_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_date.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の日付・時刻は存在しません（月・日・時・分・秒の範囲を確認してください）"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t291_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t290_matched {
                py_raise_value(t289_exc);
            }
        }
    }
} })
})), ("_format_with_pattern", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t292_bound = py_bind("_format_with_pattern", &["moment", "pattern"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t292_bound[0].clone());
let v_pattern = cell(t292_bound[1].clone());
let v_replacements = cell(v_unbound());
let v_result = cell(v_unbound());
let v_token = cell(v_unbound());
py_run_func({ let v_moment = v_moment.clone(); let v_pattern = v_pattern.clone(); let v_replacements = v_replacements.clone(); let v_result = v_result.clone(); let v_token = v_token.clone(); move || {
    cell_store(&v_replacements, py_dict_literal(vec![(Some(v_str("YYYY")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "year"), 0, &py_str(&v_string(py_fstr(&["04d"]))))]))), (Some(v_str("MM")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "month"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("DD")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "day"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("HH")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "hour"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("mm")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "minute"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("ss")), v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_moment, "moment"), "second"), 0, &py_str(&v_string(py_fstr(&["02d"]))))]))), (Some(v_str("W")), py_subscript(&py_subscript(&py_load_global(&g_get("_evaluator_date._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"), &py_call(&py_attr(&cell_load(&v_moment, "moment"), "weekday"), &Vec::new(), &Vec::new())), &v_int(0)))]));
    cell_store(&v_result, cell_load(&v_pattern, "pattern"));
    let t293_iter = py_iterate(&v_tuple(vec![v_str("YYYY"), v_str("MM"), v_str("DD"), v_str("HH"), v_str("mm"), v_str("ss"), v_str("W")]));
    loop {
        let Some(t295_item) = py_iter_next(&t293_iter) else { break; };
        cell_store(&v_token, t295_item);
        let t296_code = py_run_loop_body({ let v_result = v_result.clone(); let v_token = v_token.clone(); let v_replacements = v_replacements.clone(); move || {
    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_result, "result"), "replace"), &vec![cell_load(&v_token, "token"), py_subscript(&cell_load(&v_replacements, "replacements"), &cell_load(&v_token, "token"))], &Vec::new()));
} });
        if t296_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_is_leap_year", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t297_bound = py_bind("_is_leap_year", &["year"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t297_bound[0].clone());
py_run_func({ let v_year = v_year.clone(); move || {
    signal_return(py_and(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(4)), &v_int(0))), { let v_year = v_year.clone(); move || py_or(&v_bool((!py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(100)), &v_int(0)))), { let v_year = v_year.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_year, "year"), &v_int(400)), &v_int(0))) }) }));
} })
})), ("_duration_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t298_bound = py_bind("_duration_text", &["seconds"], vec![], &[], vec![], args, kwargs);
let v_seconds = cell(t298_bound[0].clone());
let v_amount = cell(v_unbound());
let v_label = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_sign = cell(v_unbound());
let v_unit = cell(v_unbound());
py_run_func({ let v_amount = v_amount.clone(); let v_label = v_label.clone(); let v_parts = v_parts.clone(); let v_rest = v_rest.clone(); let v_seconds = v_seconds.clone(); let v_sign = v_sign.clone(); let v_unit = v_unit.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_seconds, "seconds"), &v_int(0)))) {
        signal_return(v_str("0秒"));
    }
    cell_store(&v_sign, py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_seconds, "seconds"), &v_int(0)))), move || v_str("-"), move || v_str("")));
    cell_store(&v_rest, py_call(&py_builtin("abs"), &vec![cell_load(&v_seconds, "seconds")], &Vec::new()));
    cell_store(&v_parts, v_list(vec![]));
    let t299_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_int(86400), v_str("日")]), v_tuple(vec![v_int(3600), v_str("時間")]), v_tuple(vec![v_int(60), v_str("分")]), v_tuple(vec![v_int(1), v_str("秒")])]));
    loop {
        let Some(t301_item) = py_iter_next(&t299_iter) else { break; };
        let t302_unpack = py_unpack(&t301_item, 2);
        cell_store(&v_unit, t302_unpack[0].clone());
        cell_store(&v_label, t302_unpack[1].clone());
        let t303_code = py_run_loop_body({ let v_amount = v_amount.clone(); let v_rest = v_rest.clone(); let v_unit = v_unit.clone(); let v_parts = v_parts.clone(); let v_label = v_label.clone(); move || {
    let t304_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_rest, "rest"), cell_load(&v_unit, "unit")], &Vec::new()), 2);
    cell_store(&v_amount, t304_unpack[0].clone());
    cell_store(&v_rest, t304_unpack[1].clone());
    if py_truthy(&cell_load(&v_amount, "amount")) {
        let _ = py_call(&py_attr(&cell_load(&v_parts, "parts"), "append"), &vec![v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_amount, "amount"), 0, ""), &py_fstr_value(&cell_load(&v_label, "label"), 0, "")]))], &Vec::new());
    }
} });
        if t303_code == 1 { break; }
    }
    signal_return(py_bin_op("+", &cell_load(&v_sign, "sign"), &py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_parts, "parts")], &Vec::new())));
} })
})), ("_shift_business_days", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t305_bound = py_bind("_shift_business_days", &["moment", "amount"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t305_bound[0].clone());
let v_amount = cell(t305_bound[1].clone());
let v_current = cell(v_unbound());
let v_remaining = cell(v_unbound());
let v_step = cell(v_unbound());
py_run_func({ let v_amount = v_amount.clone(); let v_current = v_current.clone(); let v_moment = v_moment.clone(); let v_remaining = v_remaining.clone(); let v_step = v_step.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_amount, "amount"), &v_int(0)))) {
        signal_return(cell_load(&v_moment, "moment"));
    }
    cell_store(&v_step, py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_amount, "amount"), &v_int(0)))), move || v_int(1), move || py_unary("-", &v_int(1))));
    cell_store(&v_remaining, py_call(&py_builtin("abs"), &vec![cell_load(&v_amount, "amount")], &Vec::new()));
    cell_store(&v_current, cell_load(&v_moment, "moment"));
    let t307_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_remaining = v_remaining.clone(); let v_current = v_current.clone(); let v_step = v_step.clone(); move || {
    while py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_remaining, "remaining"), &v_int(5)))) {
        let t310_code = py_run_loop_body({ let v_current = v_current.clone(); let v_step = v_step.clone(); let v_remaining = v_remaining.clone(); move || {
    cell_store(&v_current, py_aug_assign("+", &cell_load(&v_current, "current"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), py_bin_op("*", &v_int(7), &cell_load(&v_step, "step")))]))));
    cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &v_int(5)));
} });
        if t310_code == 1 { break; }
    }
    while py_truthy(&cell_load(&v_remaining, "remaining")) {
        let t312_code = py_run_loop_body({ let v_current = v_current.clone(); let v_step = v_step.clone(); let v_remaining = v_remaining.clone(); move || {
    cell_store(&v_current, py_aug_assign("+", &cell_load(&v_current, "current"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_date.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), cell_load(&v_step, "step"))]))));
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_current, "current"), "weekday"), &Vec::new(), &Vec::new()), &v_int(5)))) {
        cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &v_int(1)));
    }
} });
        if t312_code == 1 { break; }
    }
} }));
    match t307_result {
        Ok(()) => {}
        Err(t308_exc) => {
            let t308_exc = match t308_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t313_matched = false;
            if !t313_matched && py_exc_matches(&t308_exc, &py_builtin("OverflowError")) {
                t313_matched = true;
                py_current_exc_push(t308_exc.clone());
                let t314_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_none());
}));
                py_current_exc_pop();
                if let Err(payload) = t314_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t313_matched {
                py_raise_value(t308_exc);
            }
        }
    }
    signal_return(cell_load(&v_current, "current"));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_date._DateMixin", t315_class);
}
