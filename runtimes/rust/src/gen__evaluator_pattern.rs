// 📌 生成コード: src/asl/_evaluator_pattern.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_pattern() {
    g_set("_evaluator_pattern.re", py_module_of("re"));
    g_set("_evaluator_pattern._PATTERN_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_LIMIT"), "_PATTERN_LIMIT"));
    g_set("_evaluator_pattern._PATTERN_REPEAT_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_REPEAT_LIMIT"), "_PATTERN_REPEAT_LIMIT"));
    g_set("_evaluator_pattern._PATTERN_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"));
    g_set("_evaluator_pattern._PATTERN_TEXT_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT"));
    g_set("_evaluator_pattern._TEXT_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"));
    g_set("_evaluator_pattern.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_pattern._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t289_class = py_make_class("_PatternMixin", vec![], vec![("_pattern_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_pattern_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_changed = cell(v_unbound());
let v_chunk = cell(v_unbound());
let v_converted = cell(v_unbound());
let v_end = cell(v_unbound());
let v_end_limit = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_flag_values = cell(v_unbound());
let v_found = cell(v_unbound());
let v_found_matches = cell(v_unbound());
let v_frequencies = cell(v_unbound());
let v_gaps = cell(v_unbound());
let v_group_number = cell(v_unbound());
let v_group_value = cell(v_unbound());
let v_index = cell(v_unbound());
let v_label = cell(v_unbound());
let v_last = cell(v_unbound());
let v_last_match = cell(v_unbound());
let v_left = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_mask = cell(v_unbound());
let v_match = cell(v_unbound());
let v_matches = cell(v_unbound());
let v_matching = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_needle = cell(v_unbound());
let v_number = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_order = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_pattern = cell(v_unbound());
let v_position = cell(v_unbound());
let v_removed = cell(v_unbound());
let v_replacement = cell(v_unbound());
let v_result = cell(v_unbound());
let v_result_lines = cell(v_unbound());
let v_right = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_shortest = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_tail = cell(v_unbound());
let v_target = cell(v_unbound());
let v_text = cell(v_unbound());
let v_times = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_base = v_base.clone(); let v_changed = v_changed.clone(); let v_chunk = v_chunk.clone(); let v_converted = v_converted.clone(); let v_end = v_end.clone(); let v_end_limit = v_end_limit.clone(); let v_extra = v_extra.clone(); let v_flag_values = v_flag_values.clone(); let v_found = v_found.clone(); let v_found_matches = v_found_matches.clone(); let v_frequencies = v_frequencies.clone(); let v_gaps = v_gaps.clone(); let v_group_number = v_group_number.clone(); let v_group_value = v_group_value.clone(); let v_index = v_index.clone(); let v_label = v_label.clone(); let v_last = v_last.clone(); let v_last_match = v_last_match.clone(); let v_left = v_left.clone(); let v_lengths = v_lengths.clone(); let v_limit = v_limit.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_mask = v_mask.clone(); let v_match = v_match.clone(); let v_matches = v_matches.clone(); let v_matching = v_matching.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_needle = v_needle.clone(); let v_number = v_number.clone(); let v_offset = v_offset.clone(); let v_order = v_order.clone(); let v_ordered = v_ordered.clone(); let v_pattern = v_pattern.clone(); let v_position = v_position.clone(); let v_removed = v_removed.clone(); let v_replacement = v_replacement.clone(); let v_result = v_result.clone(); let v_result_lines = v_result_lines.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_separator = v_separator.clone(); let v_shortest = v_shortest.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_tail = v_tail.clone(); let v_target = v_target.clone(); let v_text = v_text.clone(); let v_times = v_times.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_escape")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0))], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "escape"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_pattern")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(1))), { let v_values = v_values.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_builtin("str")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定は文字列で書いてください"]))], &Vec::new()));
        }
        let t4_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_compile_pattern"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")], &Vec::new());
} }));
        match t4_result {
            Ok(()) => {}
            Err(t5_exc) => {
                let t5_exc = match t5_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t6_matched = false;
                if !t6_matched && py_exc_matches(&t5_exc, &py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError")) {
                    t6_matched = true;
                    py_current_exc_push(t5_exc.clone());
                    let t7_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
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
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_group_count"), v_str("pattern_group_names")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_pattern, py_call(&py_attr(&cell_load(&v_self, "self"), "_compile_pattern"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_count")))) {
            signal_return(py_attr(&cell_load(&v_pattern, "pattern"), "groups"));
        }
        signal_return({ let v_pattern = v_pattern.clone(); {
    let v__ = cell(v_unbound());
    let v_group_name = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t8_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), "items"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t9_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
} })
}))])));
    loop {
        let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
        let t11_unpack = py_unpack(&t10_item, 2);
        cell_store(&v_group_name, t11_unpack[0].clone());
        cell_store(&v__, t11_unpack[1].clone());
        items.push(cell_load(&v_group_name, "group_name"));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_group")))) {
        cell_store(&v_group_value, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_pattern_group_shape"), &vec![cell_load(&v_name, "name"), cell_load(&v_group_value, "group_value"), cell_load(&v_line, "line")], &Vec::new());
        cell_store(&v_pattern, py_call(&py_attr(&cell_load(&v_self, "self"), "_compile_pattern"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_group_value, "group_value"), py_builtin("str")], &Vec::new())) {
            signal_return(v_bool(py_contains(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_group_value, "group_value"))));
        }
        signal_return(v_bool(py_compare_op("<=", &py_call(&py_builtin("int"), &vec![cell_load(&v_group_value, "group_value")], &Vec::new()), &py_attr(&cell_load(&v_pattern, "pattern"), "groups"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_empty")))) {
        cell_store(&v_pattern, py_call(&py_attr(&cell_load(&v_self, "self"), "_compile_pattern"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![v_str("")], &Vec::new()), &v_none()))));
    }
    cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_text, "text"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    cell_store(&v_replacement, v_none());
    cell_store(&v_limit, v_none());
    cell_store(&v_end_limit, v_none());
    cell_store(&v_position, v_int(0));
    cell_store(&v_group_value, v_none());
    cell_store(&v_mask, v_str("*"));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_replace"), v_str("pattern_replace_first"), v_str("pattern_replace_last"), v_str("pattern_replace_times"), v_str("pattern_replace_nth")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列は文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_replacement, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_times")))) {
            cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("置き換える回数"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_nth")))) {
                cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
            } else {
                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
            }
        }
    } else {
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_take_matches"), v_str("pattern_drop_matches"), v_str("pattern_has_at_least"), v_str("pattern_has_at_most"), v_str("pattern_has_exactly"), v_str("pattern_matches_min_length"), v_str("pattern_matches_max_length"), v_str("pattern_matches_of_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_min_length"), v_str("pattern_matches_max_length"), v_str("pattern_matches_of_length")]), &cell_load(&v_name, "name")))), move || v_str("長さ"), move || v_str("件数")));
            cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_label, "label"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
        } else {
            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_between"), v_str("pattern_remove_between"), v_str("pattern_replace_between")]), &cell_load(&v_name, "name")))) {
                cell_store(&v_offset, v_int(0));
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_between")))) {
                    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")], &Vec::new())))) {
                        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列は文字列で書いてください"]))], &Vec::new()));
                    }
                    cell_store(&v_replacement, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
                    cell_store(&v_offset, v_int(1));
                }
                cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &py_bin_op("+", &v_int(2), &cell_load(&v_offset, "offset"))), v_str("開始の何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                cell_store(&v_end_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &py_bin_op("+", &v_int(3), &cell_load(&v_offset, "offset"))), v_str("終了の何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了の何番目かは開始の何番目か以上で書いてください"]))], &Vec::new()));
                }
                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &v_int(4), &cell_load(&v_offset, "offset")), stop: v_none(), step: v_none() }))));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_group")))) {
                    cell_store(&v_group_value, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
                    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_pattern_group_shape"), &vec![cell_load(&v_name, "name"), cell_load(&v_group_value, "group_value"), cell_load(&v_line, "line")], &Vec::new());
                    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), py_builtin("str")], &Vec::new())))) {
                        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列は文字列で書いてください"]))], &Vec::new()));
                    }
                    cell_store(&v_replacement, py_subscript(&cell_load(&v_values, "values"), &v_int(3)));
                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                } else {
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_split_limit")))) {
                        cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("分ける件数"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                    } else {
                        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_at"), v_str("pattern_find_nth")]), &cell_load(&v_name, "name")))) {
                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_at")))) {
                                cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("位置"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
                                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置は 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), 0, ""), " までの整数で書いてください"]))], &Vec::new()));
                                }
                            } else {
                                cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                            }
                            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                        } else {
                            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_wrap_matches"), v_str("pattern_wrap_first_match"), v_str("pattern_wrap_last_match")]), &cell_load(&v_name, "name")))) {
                                let t12_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("前に付ける文字列"), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), v_tuple(vec![v_str("後ろに付ける文字列"), py_subscript(&cell_load(&v_values, "values"), &v_int(3))])]));
                                loop {
                                    let Some(t14_item) = py_iter_next(&t12_iter) else { break; };
                                    let t15_unpack = py_unpack(&t14_item, 2);
                                    cell_store(&v_label, t15_unpack[0].clone());
                                    cell_store(&v_value, t15_unpack[1].clone());
                                    let t16_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_label = v_label.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))], &Vec::new()));
    }
} });
                                    if t16_code == 1 { break; }
                                }
                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                            } else {
                                if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_find_from"), v_str("pattern_find_all_from"), v_str("pattern_count_from")]), &cell_load(&v_name, "name")))) {
                                    cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("開始位置"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
                                        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), 0, ""), " までの整数で書いてください"]))], &Vec::new()));
                                    }
                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                } else {
                                    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_group"), v_str("pattern_group_all"), v_str("pattern_group_span"), v_str("pattern_group_spans_all"), v_str("pattern_named_group_all")]), &cell_load(&v_name, "name")))) {
                                        cell_store(&v_group_value, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
                                        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_pattern_group_shape"), &vec![cell_load(&v_name, "name"), cell_load(&v_group_value, "group_value"), cell_load(&v_line, "line")], &Vec::new());
                                        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_named_group_all"))), { let v_group_value = v_group_value.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_group_value, "group_value"), py_builtin("str")], &Vec::new()))) })) {
                                            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のグループは名前で書いてください"]))], &Vec::new()));
                                        }
                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                    } else {
                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_join_matches")))) {
                                            if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")], &Vec::new())))) {
                                                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切りは文字列で書いてください"]))], &Vec::new()));
                                            }
                                            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                        } else {
                                            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_containing"), v_str("pattern_matches_starting_with"), v_str("pattern_matches_ending_with"), v_str("pattern_matches_not_containing"), v_str("pattern_matches_not_starting_with"), v_str("pattern_matches_not_ending_with")]), &cell_load(&v_name, "name")))) {
                                                cell_store(&v_label, py_subscript(&py_dict_literal(vec![(Some(v_str("pattern_matches_containing")), v_str("部分")), (Some(v_str("pattern_matches_starting_with")), v_str("接頭辞")), (Some(v_str("pattern_matches_ending_with")), v_str("接尾辞")), (Some(v_str("pattern_matches_not_containing")), v_str("部分")), (Some(v_str("pattern_matches_not_starting_with")), v_str("接頭辞")), (Some(v_str("pattern_matches_not_ending_with")), v_str("接尾辞"))]), &cell_load(&v_name, "name")));
                                                if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")], &Vec::new())))) {
                                                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))], &Vec::new()));
                                                }
                                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                            } else {
                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_nth")))) {
                                                    cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                } else {
                                                    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_every_nth_match"), v_str("pattern_nth_from_end_match")]), &cell_load(&v_name, "name")))) {
                                                        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_every_nth_match")))), move || v_str("間隔"), move || v_str("何番目か")));
                                                        cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_label, "label"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                    } else {
                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_length_between")))) {
                                                            cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("短い側の長さ"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                                            cell_store(&v_end_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("長い側の長さ"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                                            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                                                                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長い側の長さは短い側の長さ以上で書いてください"]))], &Vec::new()));
                                                            }
                                                            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                                                        } else {
                                                            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_longer_than"), v_str("pattern_matches_shorter_than")]), &cell_load(&v_name, "name")))) {
                                                                cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("長さ"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                            } else {
                                                                if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_drop_shortest_matches"), v_str("pattern_drop_longest_matches"), v_str("pattern_keep_shortest_matches"), v_str("pattern_keep_longest_matches"), v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than")]), &cell_load(&v_name, "name")))) {
                                                                    cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than")]), &cell_load(&v_name, "name")))), move || v_str("境界"), move || v_str("個数")));
                                                                    cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_label, "label"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                                } else {
                                                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_reverse_sort_range_matches")))) {
                                                                        cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("開始位置"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                                                        cell_store(&v_end_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("終了位置"), v_int(0), cell_load(&v_line, "line")], &Vec::new()));
                                                                        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                                                                            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
                                                                        }
                                                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                                                                    } else {
                                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_wrap_nth_match")))) {
                                                                            cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                                                                            let t17_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("前に付ける文字列"), py_subscript(&cell_load(&v_values, "values"), &v_int(3))]), v_tuple(vec![v_str("後ろに付ける文字列"), py_subscript(&cell_load(&v_values, "values"), &v_int(4))])]));
                                                                            loop {
                                                                                let Some(t19_item) = py_iter_next(&t17_iter) else { break; };
                                                                                let t20_unpack = py_unpack(&t19_item, 2);
                                                                                cell_store(&v_label, t20_unpack[0].clone());
                                                                                cell_store(&v_value, t20_unpack[1].clone());
                                                                                let t21_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_label = v_label.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))], &Vec::new()));
    }
} });
                                                                                if t21_code == 1 { break; }
                                                                            }
                                                                            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(5), stop: v_none(), step: v_none() }))));
                                                                        } else {
                                                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_between")))) {
                                                                                cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("開始の何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                                                                                cell_store(&v_end_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("終了の何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                                                                                if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                                                                                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了の何番目かは開始の何番目か以上で書いてください"]))], &Vec::new()));
                                                                                }
                                                                                if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(4)))) {
                                                                                    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(4)), py_builtin("str")], &Vec::new()))), { let v_values = v_values.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(4))], &Vec::new()), &v_int(1)))) })) {
                                                                                        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の伏せる文字は 1 文字で書いてください"]))], &Vec::new()));
                                                                                    }
                                                                                    cell_store(&v_mask, py_subscript(&cell_load(&v_values, "values"), &v_int(4)));
                                                                                }
                                                                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(5), stop: v_none(), step: v_none() }))));
                                                                            } else {
                                                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_nth")))) {
                                                                                    cell_store(&v_limit, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_limit"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")], &Vec::new()));
                                                                                    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))) {
                                                                                        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), py_builtin("str")], &Vec::new()))), { let v_values = v_values.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3))], &Vec::new()), &v_int(1)))) })) {
                                                                                            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の伏せる文字は 1 文字で書いてください"]))], &Vec::new()));
                                                                                        }
                                                                                        cell_store(&v_mask, py_subscript(&cell_load(&v_values, "values"), &v_int(3)));
                                                                                    }
                                                                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                                                                                } else {
                                                                                    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_mask"), v_str("pattern_mask_first"), v_str("pattern_mask_last")]), &cell_load(&v_name, "name")))) {
                                                                                        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
                                                                                            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")], &Vec::new()))), { let v_values = v_values.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2))], &Vec::new()), &v_int(1)))) })) {
                                                                                                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の伏せる文字は 1 文字で書いてください"]))], &Vec::new()));
                                                                                            }
                                                                                            cell_store(&v_mask, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
                                                                                        }
                                                                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                                                    } else {
                                                                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))));
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    cell_store(&v_pattern, py_call(&py_attr(&cell_load(&v_self, "self"), "_compile_pattern"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_flag_values, "flag_values"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("end_anchor"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_ends_with"))))])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches")))) {
        signal_return(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_full_matches")))) {
        signal_return(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "fullmatch"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_starts_with")))) {
        signal_return(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "match"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_ends_with")))) {
        signal_return(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find")))) {
        cell_store(&v_found, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))), move || v_str(""), { let v_found = v_found.clone(); move || py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_from")))) {
        cell_store(&v_found, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text"), cell_load(&v_position, "position")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))), move || v_str(""), { let v_found = v_found.clone(); move || py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_all")))) {
        cell_store(&v_result, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t22_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t23_item) = py_iter_next(&t22_iter) else { break; };
        cell_store(&v_found, t23_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_groups")))) {
        cell_store(&v_found, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(v_list(vec![]));
        }
        signal_return(py_bin_op("+", &v_list(vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())]), &{ let v_found = v_found.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t24_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_found, "found"), "groups"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t25_item) = py_iter_next(&t24_iter) else { break; };
        cell_store(&v_group, t25_item);
        items.push(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_group, "group"), &v_none()))), move || v_str(""), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }));
    }
    v_list(items)
} }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count"), v_str("pattern_find_last"), v_str("pattern_position"), v_str("pattern_last_position"), v_str("pattern_groups_all"), v_str("pattern_positions"), v_str("pattern_spans"), v_str("pattern_named_groups_all")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matches, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_last")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call(&py_attr(&py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &v_int(1))), "group"), &Vec::new(), &Vec::new()) }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_position")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call(&py_attr(&py_subscript(&cell_load(&v_matches, "matches"), &v_int(0)), "start"), &Vec::new(), &Vec::new()) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_last_position")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call(&py_attr(&py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &v_int(1))), "start"), &Vec::new(), &Vec::new()) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_positions")))) {
            signal_return({ let v_matches = v_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t26_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t27_item) = py_iter_next(&t26_iter) else { break; };
        cell_store(&v_found, t27_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_spans")))) {
            signal_return({ let v_matches = v_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t28_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t29_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_found, t29_item);
        items.push(v_list(vec![py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new())]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_named_groups_all")))) {
            signal_return({ let v_matches = v_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t30_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t31_item) = py_iter_next(&t30_iter) else { break; };
        cell_store(&v_found, t31_item);
        items.push({ let v_found = v_found.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t32_iter = py_iterate(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_found, "found"), "groupdict"), &Vec::new(), &Vec::new()), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        let t34_unpack = py_unpack(&t33_item, 2);
        cell_store(&v_key, t34_unpack[0].clone());
        cell_store(&v_value, t34_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_value, "value"), &v_none()))), move || v_str(""), { let v_value = v_value.clone(); move || cell_load(&v_value, "value") }));
    }
    result
} });
    }
    v_list(items)
} });
        }
        signal_return({ let v_matches = v_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t35_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t36_item) = py_iter_next(&t35_iter) else { break; };
        cell_store(&v_found, t36_item);
        items.push(py_bin_op("+", &v_list(vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())]), &{ let v_found = v_found.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t37_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_found, "found"), "groups"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t38_item) = py_iter_next(&t37_iter) else { break; };
        cell_store(&v_group, t38_item);
        items.push(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_group, "group"), &v_none()))), move || v_str(""), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }));
    }
    v_list(items)
} }));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_at")))) {
        signal_return(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "match"), &vec![cell_load(&v_text, "text"), cell_load(&v_position, "position")], &Vec::new()), &v_none()))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_any_line_matches"), v_str("pattern_all_lines_match")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_any_line_matches")))) {
            signal_return(py_call(&py_builtin("any"), &vec![{ let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t39_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_line_text = v_line_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t39_pull = t39_pull.clone(); let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t40_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t40_item) = t40_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_line_text, t40_item);
                return Some(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none()))));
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
        signal_return(py_call(&py_builtin("all"), &vec![{ let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t41_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_line_text = v_line_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t41_pull = t41_pull.clone(); let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t42_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t42_item) = t42_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_line_text, t42_item);
                return Some(v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none()))));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_before"), v_str("pattern_after")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_before")))), { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_before")))) {
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_all")))) {
        cell_store(&v_group_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_group_number"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_result, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); let v_group_number = v_group_number.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t43_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t44_item) = py_iter_next(&t43_iter) else { break; };
        cell_store(&v_found, t44_item);
        items.push(py_or(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &vec![cell_load(&v_group_number, "group_number")], &Vec::new()), move || v_str("")));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_nth")))) {
        py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
        let t45_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()), v_int(1)], &Vec::new()));
        loop {
            let Some(t47_item) = py_iter_next(&t45_iter) else { break; };
            let t48_unpack = py_unpack(&t47_item, 2);
            cell_store(&v_index, t48_unpack[0].clone());
            cell_store(&v_found, t48_unpack[1].clone());
            let t49_code = py_run_loop_body({ let v_index = v_index.clone(); let v_limit = v_limit.clone(); let v_found = v_found.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_index, "index"), &cell_load(&v_limit, "limit")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
} });
            if t49_code == 1 { break; }
        }
        signal_return(v_str(""));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_longest_match"), v_str("pattern_shortest_match"), v_str("pattern_unique_matches"), v_str("pattern_match_lengths"), v_str("pattern_total_match_length"), v_str("pattern_match_ratio"), v_str("pattern_join_matches")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matches, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t50_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t51_item) = py_iter_next(&t50_iter) else { break; };
        cell_store(&v_found, t51_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_longest_match")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call(&py_builtin("max"), &vec![cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])) }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_shortest_match")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call(&py_builtin("min"), &vec![cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])) }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_total_match_length")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t52_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t52_pull = t52_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t53_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t53_item) = t53_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t53_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_match_ratio")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
                signal_return(v_float(0.0));
            }
            signal_return(py_bin_op("/", &py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t54_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t54_pull = t54_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t55_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t55_item) = t55_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t55_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_join_matches")))) {
            cell_store(&v_separator, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_separator, "separator"), py_builtin("str")], &Vec::new())), &v_none());
            cell_store(&v_total, py_bin_op("+", &py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t56_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t56_pull = t56_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t57_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t57_item) = t57_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t57_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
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
} }], &Vec::new()), &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_separator, "separator")], &Vec::new()), &py_call(&py_builtin("max"), &vec![v_int(0), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &v_int(1))], &Vec::new()))));
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&cell_load(&v_separator, "separator"), "join"), &vec![cell_load(&v_matches, "matches")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_unique_matches")))) {
            cell_store(&v_result, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&py_builtin("dict"), "fromkeys"), &vec![cell_load(&v_matches, "matches")], &Vec::new())], &Vec::new()));
        } else {
            cell_store(&v_result, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t58_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t59_item) = py_iter_next(&t58_iter) else { break; };
        cell_store(&v_match, t59_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_lines_without_matching")))) {
        cell_store(&v_result, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t60_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t61_item) = py_iter_next(&t60_iter) else { break; };
        cell_store(&v_line_text, t61_item);
        if py_truthy(&v_bool(py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none()))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_find_all_from"), v_str("pattern_count_from")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); let v_position = v_position.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t62_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text"), cell_load(&v_position, "position")], &Vec::new()));
    loop {
        let Some(t63_item) = py_iter_next(&t62_iter) else { break; };
        cell_store(&v_found, t63_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_from")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_span")))) {
        cell_store(&v_group_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_group_number"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_found, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(v_list(vec![]));
        }
        let t64_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_found, "found"), "span"), &vec![cell_load(&v_group_number, "group_number")], &Vec::new()), 2);
        cell_store(&v_start, t64_unpack[0].clone());
        cell_store(&v_end, t64_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_start, "start"), &py_unary("-", &v_int(1))))) {
            signal_return(v_list(vec![]));
        }
        signal_return(v_list(vec![cell_load(&v_start, "start"), cell_load(&v_end, "end")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_nth")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_replace"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), v_str(""), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("nth"), cell_load(&v_limit, "limit"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_take_matches"), v_str("pattern_drop_matches"), v_str("pattern_matches_between"), v_str("pattern_match_frequencies"), v_str("pattern_most_common_match"), v_str("pattern_least_common_match")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matches, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t65_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t66_item) = py_iter_next(&t65_iter) else { break; };
        cell_store(&v_found, t66_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_take_matches")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_limit, "limit"), step: v_none() }))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_drop_matches")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_limit, "limit"), stop: v_none(), step: v_none() }))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_between")))) {
            py_assert(py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_end_limit = v_end_limit.clone(); move || v_bool((!py_is(&cell_load(&v_end_limit, "end_limit"), &v_none()))) })), &v_none());
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &cell_load(&v_limit, "limit"), &v_int(1)), stop: cell_load(&v_end_limit, "end_limit"), step: v_none() }))));
        }
        cell_store(&v_frequencies, py_dict_literal(vec![]));
        let t67_iter = py_iterate(&cell_load(&v_matches, "matches"));
        loop {
            let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
            cell_store(&v_match, t69_item);
            let t70_code = py_run_loop_body({ let v_frequencies = v_frequencies.clone(); let v_match = v_match.clone(); move || {
    py_set_item(&cell_load(&v_frequencies, "frequencies"), &cell_load(&v_match, "match"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_frequencies, "frequencies"), "get"), &vec![cell_load(&v_match, "match"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t70_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_match_frequencies")))) {
            signal_return(cell_load(&v_frequencies, "frequencies"));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_frequencies, "frequencies")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_most_common_match")))) {
            signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_frequencies, "frequencies")], &py_kwargs(vec![(Some("key"), { let v_frequencies = v_frequencies.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t71_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t71_bound[0].clone());
py_run_func({ let v_key = v_key.clone(); let v_frequencies = v_frequencies.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_frequencies, "frequencies"), &cell_load(&v_key, "key")));
} })
}) })])));
        }
        signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_frequencies, "frequencies")], &py_kwargs(vec![(Some("key"), { let v_frequencies = v_frequencies.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t72_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t72_bound[0].clone());
py_run_func({ let v_key = v_key.clone(); let v_frequencies = v_frequencies.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_frequencies, "frequencies"), &cell_load(&v_key, "key")));
} })
}) })])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count_lines_matching"), v_str("pattern_count_lines_without_matching"), v_str("pattern_first_line_matching"), v_str("pattern_last_line_matching")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        cell_store(&v_matching, { let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t73_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t74_item) = py_iter_next(&t73_iter) else { break; };
        cell_store(&v_line_text, t74_item);
        if py_truthy(&v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none())))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_lines_matching")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matching, "matching")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_lines_without_matching")))) {
            signal_return(py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_lines, "lines")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_matching, "matching")], &Vec::new())));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_first_line_matching")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matching, "matching")), { let v_matching = v_matching.clone(); move || py_subscript(&cell_load(&v_matching, "matching"), &v_int(0)) }, move || v_str("")));
        }
        signal_return(py_cond(py_truthy(&cell_load(&v_matching, "matching")), { let v_matching = v_matching.clone(); move || py_subscript(&cell_load(&v_matching, "matching"), &py_unary("-", &v_int(1))) }, move || v_str("")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_spans_all")))) {
        cell_store(&v_group_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_group_number"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_result, v_list(vec![]));
        let t75_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        loop {
            let Some(t77_item) = py_iter_next(&t75_iter) else { break; };
            cell_store(&v_found, t77_item);
            let t78_code = py_run_loop_body({ let v_start = v_start.clone(); let v_end = v_end.clone(); let v_found = v_found.clone(); let v_group_number = v_group_number.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    let t79_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_found, "found"), "span"), &vec![cell_load(&v_group_number, "group_number")], &Vec::new()), 2);
    cell_store(&v_start, t79_unpack[0].clone());
    cell_store(&v_end, t79_unpack[1].clone());
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_start, "start"), &py_unary("-", &v_int(1))))), move || v_list(vec![]), { let v_start = v_start.clone(); let v_end = v_end.clone(); move || v_list(vec![cell_load(&v_start, "start"), cell_load(&v_end, "end")]) })], &Vec::new());
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
    }
} });
            if t78_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_remove_between"), v_str("pattern_replace_between")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_replace"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_between")))), move || v_str(""), { let v_replacement = v_replacement.clone(); move || cell_load(&v_replacement, "replacement") }), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("range_start"), cell_load(&v_limit, "limit")), (Some("range_end"), cell_load(&v_end_limit, "end_limit"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_has_at_least"), v_str("pattern_has_at_most"), v_str("pattern_has_exactly"), v_str("pattern_sort_matches"), v_str("pattern_reverse_matches"), v_str("pattern_matches_min_length"), v_str("pattern_matches_max_length"), v_str("pattern_gaps"), v_str("pattern_gap_lengths"), v_str("pattern_before_last"), v_str("pattern_after_last"), v_str("pattern_named_group_all"), v_str("pattern_remove_lines_matching")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_lines_matching")))) {
            cell_store(&v_result_lines, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t80_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t81_item) = py_iter_next(&t80_iter) else { break; };
        cell_store(&v_line_text, t81_item);
        if py_truthy(&v_bool(py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none()))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
            signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_result_lines, "result_lines")], &Vec::new()));
        }
        cell_store(&v_found_matches, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t82_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t83_item) = py_iter_next(&t82_iter) else { break; };
        cell_store(&v_found, t83_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_has_at_least"), v_str("pattern_has_at_most"), v_str("pattern_has_exactly")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_at_least")))) {
                signal_return(v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &cell_load(&v_limit, "limit"))));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_at_most")))) {
                signal_return(v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &cell_load(&v_limit, "limit"))));
            }
            signal_return(v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &cell_load(&v_limit, "limit"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_sort_matches")))) {
            signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_matches, "matches")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_reverse_matches")))) {
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_min_length"), v_str("pattern_matches_max_length")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_min_length")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t84_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t85_item) = py_iter_next(&t84_iter) else { break; };
        cell_store(&v_match, t85_item);
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t86_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t87_item) = py_iter_next(&t86_iter) else { break; };
        cell_store(&v_match, t87_item);
        if py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_gaps"), v_str("pattern_gap_lengths")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_gaps, { let v_found_matches = v_found_matches.clone(); let v_text = v_text.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t88_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t89_item) = py_iter_next(&t88_iter) else { break; };
        cell_store(&v_index, t89_item);
        items.push(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "end"), &Vec::new(), &Vec::new()), stop: py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), "start"), &Vec::new(), &Vec::new()), step: v_none() }))));
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_gaps")))) {
                signal_return(cell_load(&v_gaps, "gaps"));
            }
            signal_return({ let v_gaps = v_gaps.clone(); {
    let v_gap = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t90_iter = py_iterate(&cell_load(&v_gaps, "gaps"));
    loop {
        let Some(t91_item) = py_iter_next(&t90_iter) else { break; };
        cell_store(&v_gap, t91_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_gap, "gap")], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_before_last"), v_str("pattern_after_last")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_found_matches, "found_matches")))) {
                signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_before_last")))), { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }, move || v_str("")));
            }
            cell_store(&v_last_match, py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_unary("-", &v_int(1))));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_before_last")))) {
                signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_attr(&cell_load(&v_last_match, "last_match"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))));
            }
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_last_match, "last_match"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() }))));
        }
        cell_store(&v_group_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_group_number"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return({ let v_found_matches = v_found_matches.clone(); let v_group_number = v_group_number.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t92_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t93_item) = py_iter_next(&t92_iter) else { break; };
        cell_store(&v_found, t93_item);
        items.push(py_or(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &vec![cell_load(&v_group_number, "group_number")], &Vec::new()), move || v_str("")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_are_unique"), v_str("pattern_all_matches_same"), v_str("pattern_longest_matches"), v_str("pattern_shortest_matches"), v_str("pattern_matches_of_length"), v_str("pattern_matches_containing"), v_str("pattern_matches_starting_with"), v_str("pattern_matches_ending_with"), v_str("pattern_mask_first"), v_str("pattern_mask_last"), v_str("pattern_remove_lines_without_matching"), v_str("pattern_line_numbers_matching"), v_str("pattern_average_match_length")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_remove_lines_without_matching"), v_str("pattern_line_numbers_matching")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_lines_without_matching")))) {
                signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![{ let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t94_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_line_text = v_line_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t94_pull = t94_pull.clone(); let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t95_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t95_item) = t95_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_line_text, t95_item);
                if !(py_truthy(&v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none()))))) { continue; }
                return Some(cell_load(&v_line_text, "line_text"));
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
            cell_store(&v_result, { let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let v_number = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t96_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_lines, "lines"), v_int(1)], &Vec::new()));
    loop {
        let Some(t97_item) = py_iter_next(&t96_iter) else { break; };
        let t98_unpack = py_unpack(&t97_item, 2);
        cell_store(&v_number, t98_unpack[0].clone());
        cell_store(&v_line_text, t98_unpack[1].clone());
        if py_truthy(&v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none())))) {
            items.push(cell_load(&v_number, "number"));
        }
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
            }
            signal_return(cell_load(&v_result, "result"));
        }
        cell_store(&v_found_matches, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t99_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t100_item) = py_iter_next(&t99_iter) else { break; };
        cell_store(&v_found, t100_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_are_unique")))) {
            signal_return(v_bool(py_eq(&py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_matches, "matches")], &Vec::new())], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_all_matches_same")))) {
            signal_return(v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_matches, "matches")], &Vec::new())], &Vec::new()), &v_int(1))));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_longest_matches"), v_str("pattern_shortest_matches")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(v_list(vec![]));
            }
            cell_store(&v_lengths, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t101_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t102_item) = py_iter_next(&t101_iter) else { break; };
        cell_store(&v_match, t102_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
    }
    v_list(items)
} });
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_longest_matches")))), { let v_lengths = v_lengths.clone(); move || py_call(&py_builtin("max"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()) }, { let v_lengths = v_lengths.clone(); move || py_call(&py_builtin("min"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()) }));
            signal_return({ let v_matches = v_matches.clone(); let v_target = v_target.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t103_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t104_item) = py_iter_next(&t103_iter) else { break; };
        cell_store(&v_match, t104_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_target, "target")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_of_length")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t105_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t106_item) = py_iter_next(&t105_iter) else { break; };
        cell_store(&v_match, t106_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_containing"), v_str("pattern_matches_starting_with"), v_str("pattern_matches_ending_with")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_needle, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_needle, "needle"), py_builtin("str")], &Vec::new())), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_containing")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t107_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t108_item) = py_iter_next(&t107_iter) else { break; };
        cell_store(&v_match, t108_item);
        if py_truthy(&v_bool(py_contains(&cell_load(&v_match, "match"), &cell_load(&v_needle, "needle")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_starting_with")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t109_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t110_item) = py_iter_next(&t109_iter) else { break; };
        cell_store(&v_match, t110_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_match, "match"), "startswith"), &vec![cell_load(&v_needle, "needle")], &Vec::new())) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t111_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t112_item) = py_iter_next(&t111_iter) else { break; };
        cell_store(&v_match, t112_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_match, "match"), "endswith"), &vec![cell_load(&v_needle, "needle")], &Vec::new())) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_average_match_length")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(v_float(0.0));
            }
            signal_return(py_bin_op("/", &py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t113_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t113_pull = t113_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t114_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t114_item) = t114_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t114_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new())));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_found_matches, "found_matches")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        cell_store(&v_found, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_first")))), { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &v_int(0)) }, { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_unary("-", &v_int(1))) }));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))), &py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())], &Vec::new()))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_has_empty_match"), v_str("pattern_has_nonempty_match"), v_str("pattern_matches_not_containing"), v_str("pattern_matches_not_starting_with"), v_str("pattern_matches_not_ending_with"), v_str("pattern_count_unique_matches"), v_str("pattern_median_match_length"), v_str("pattern_first_match_length"), v_str("pattern_last_match_length"), v_str("pattern_line_numbers_without_matching"), v_str("pattern_mask_nth"), v_str("pattern_wrap_first_match"), v_str("pattern_wrap_last_match")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_line_numbers_without_matching")))) {
            cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
            cell_store(&v_result, { let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let v_number = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t115_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_lines, "lines"), v_int(1)], &Vec::new()));
    loop {
        let Some(t116_item) = py_iter_next(&t115_iter) else { break; };
        let t117_unpack = py_unpack(&t116_item, 2);
        cell_store(&v_number, t117_unpack[0].clone());
        cell_store(&v_line_text, t117_unpack[1].clone());
        if py_truthy(&v_bool(py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none()))) {
            items.push(cell_load(&v_number, "number"));
        }
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
            }
            signal_return(cell_load(&v_result, "result"));
        }
        cell_store(&v_found_matches, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t118_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t119_item) = py_iter_next(&t118_iter) else { break; };
        cell_store(&v_found, t119_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_empty_match")))) {
            signal_return(py_call(&py_builtin("any"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t120_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t120_pull = t120_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t121_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t121_item) = t121_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t121_item);
                return Some(v_bool(py_eq(&cell_load(&v_match, "match"), &v_str(""))));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_nonempty_match")))) {
            signal_return(py_call(&py_builtin("any"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t122_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t122_pull = t122_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t123_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t123_item) = t123_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t123_item);
                return Some(v_bool((!py_eq(&cell_load(&v_match, "match"), &v_str("")))));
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
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_not_containing"), v_str("pattern_matches_not_starting_with"), v_str("pattern_matches_not_ending_with")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_needle, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_needle, "needle"), py_builtin("str")], &Vec::new())), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_not_containing")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t124_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t125_item) = py_iter_next(&t124_iter) else { break; };
        cell_store(&v_match, t125_item);
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_match, "match"), &cell_load(&v_needle, "needle"))))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_not_starting_with")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t126_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t127_item) = py_iter_next(&t126_iter) else { break; };
        cell_store(&v_match, t127_item);
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_match, "match"), "startswith"), &vec![cell_load(&v_needle, "needle")], &Vec::new())))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t128_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t129_item) = py_iter_next(&t128_iter) else { break; };
        cell_store(&v_match, t129_item);
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_match, "match"), "endswith"), &vec![cell_load(&v_needle, "needle")], &Vec::new())))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_unique_matches")))) {
            signal_return(py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_matches, "matches")], &Vec::new())], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_median_match_length")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(v_float(0.0));
            }
            cell_store(&v_lengths, py_call(&py_builtin("sorted"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t130_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t130_pull = t130_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t131_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t131_item) = t131_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t131_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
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
            cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()), &v_int(2)));
            if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()), &v_int(2))) {
                signal_return(py_call(&py_builtin("float"), &vec![py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_middle, "middle"))], &Vec::new()));
            }
            signal_return(py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_lengths, "lengths"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), &py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_middle, "middle"))), &v_int(2)));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_match_length"), v_str("pattern_last_match_length")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_first_match_length")))) {
                signal_return(py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_matches, "matches"), &v_int(0))], &Vec::new()));
            }
            signal_return(py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &v_int(1)))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_nth")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new())))) {
                signal_return(cell_load(&v_text, "text"));
            }
            cell_store(&v_found, py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_limit, "limit"), &v_int(1))));
            signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))), &py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())], &Vec::new()))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() })))));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_found_matches, "found_matches")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        let t132_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_subscript(&cell_load(&v_values, "values"), &v_int(3))]), 2);
        cell_store(&v_left, t132_unpack[0].clone());
        cell_store(&v_right, t132_unpack[1].clone());
        py_assert(py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("str")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("str")], &Vec::new()) })), &v_none());
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_left, "left")], &Vec::new())), &py_call(&py_builtin("len"), &vec![cell_load(&v_right, "right")], &Vec::new())), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        cell_store(&v_found, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_wrap_first_match")))), { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &v_int(0)) }, { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_unary("-", &v_int(1))) }));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))), &cell_load(&v_left, "left")), &py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())), &cell_load(&v_right, "right")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_center_matches"), v_str("pattern_every_nth_match"), v_str("pattern_matches_length_between"), v_str("pattern_nth_from_end_match"), v_str("pattern_reverse_each_match"), v_str("pattern_sort_matches_by_length"), v_str("pattern_wrap_nth_match"), v_str("pattern_mask_between"), v_str("pattern_count_empty_matches"), v_str("pattern_count_nonempty_matches"), v_str("pattern_max_match_length"), v_str("pattern_min_match_length"), v_str("pattern_total_gap_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found_matches, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t133_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t134_item) = py_iter_next(&t133_iter) else { break; };
        cell_store(&v_found, t134_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_center_matches")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(v_list(vec![]));
            }
            cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &v_int(2)));
            if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &v_int(2))) {
                signal_return(v_list(vec![py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_middle, "middle"))]));
            }
            signal_return(v_list(vec![py_subscript(&cell_load(&v_matches, "matches"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_middle, "middle"))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_every_nth_match")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: cell_load(&v_limit, "limit") }))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_length_between")))) {
            py_assert(py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_end_limit = v_end_limit.clone(); move || v_bool((!py_is(&cell_load(&v_end_limit, "end_limit"), &v_none()))) })), &v_none());
            signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); let v_end_limit = v_end_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t135_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t136_item) = py_iter_next(&t135_iter) else { break; };
        cell_store(&v_match, t136_item);
        if py_truthy(&{
    let t137_cmp = cell_load(&v_limit, "limit");
    let mut t138_cmp_result = true;
    let t139_cmp = if t138_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()) } else { v_none() };
    if t138_cmp_result && !py_compare_op("<=", &t137_cmp, &t139_cmp) { t138_cmp_result = false; }
    let t140_cmp = if t138_cmp_result { cell_load(&v_end_limit, "end_limit") } else { v_none() };
    if t138_cmp_result && !py_compare_op("<=", &t139_cmp, &t140_cmp) { t138_cmp_result = false; }
    v_bool(t138_cmp_result)
}) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_nth_from_end_match")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new())))) {
                signal_return(v_str(""));
            }
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &cell_load(&v_limit, "limit"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_sort_matches_by_length")))) {
            signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_empty_matches")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t141_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t141_pull = t141_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t142_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t142_item) = t142_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t142_item);
                if !(py_truthy(&v_bool(py_eq(&cell_load(&v_match, "match"), &v_str(""))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_nonempty_matches")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t143_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t143_pull = t143_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t144_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t144_item) = t144_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t144_item);
                if !(py_truthy(&v_bool((!py_eq(&cell_load(&v_match, "match"), &v_str("")))))) { continue; }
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
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_max_match_length"), v_str("pattern_min_match_length")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            cell_store(&v_lengths, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t145_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t146_item) = py_iter_next(&t145_iter) else { break; };
        cell_store(&v_match, t146_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_max_match_length")))) {
                signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()));
            }
            signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_total_gap_length")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_found_matches = v_found_matches.clone(); {
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t147_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t147_pull = t147_pull.clone(); let v_found_matches = v_found_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t148_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t148_item) = t148_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_index, t148_item);
                return Some(py_bin_op("-", &py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "start"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "end"), &Vec::new(), &Vec::new())));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_reverse_each_match")))) {
            cell_store(&v_result, v_list(vec![]));
            cell_store(&v_last, v_int(0));
            let t149_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
            loop {
                let Some(t151_item) = py_iter_next(&t149_iter) else { break; };
                cell_store(&v_found, t151_item);
                let t152_code = py_run_loop_body({ let v_result = v_result.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() })))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) })))], &Vec::new());
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
} });
                if t152_code == 1 { break; }
            }
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))], &Vec::new());
            signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_between")))) {
            py_assert(py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_end_limit = v_end_limit.clone(); move || v_bool((!py_is(&cell_load(&v_end_limit, "end_limit"), &v_none()))) })), &v_none());
            cell_store(&v_result, v_list(vec![]));
            cell_store(&v_last, v_int(0));
            let t153_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_found_matches, "found_matches"), v_int(1)], &Vec::new()));
            loop {
                let Some(t155_item) = py_iter_next(&t153_iter) else { break; };
                let t156_unpack = py_unpack(&t155_item, 2);
                cell_store(&v_number, t156_unpack[0].clone());
                cell_store(&v_found, t156_unpack[1].clone());
                let t157_code = py_run_loop_body({ let v_result = v_result.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); let v_limit = v_limit.clone(); let v_number = v_number.clone(); let v_end_limit = v_end_limit.clone(); let v_mask = v_mask.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() })))], &Vec::new());
    if py_truthy(&{
    let t158_cmp = cell_load(&v_limit, "limit");
    let mut t159_cmp_result = true;
    let t160_cmp = if t159_cmp_result { cell_load(&v_number, "number") } else { v_none() };
    if t159_cmp_result && !py_compare_op("<=", &t158_cmp, &t160_cmp) { t159_cmp_result = false; }
    let t161_cmp = if t159_cmp_result { cell_load(&v_end_limit, "end_limit") } else { v_none() };
    if t159_cmp_result && !py_compare_op("<=", &t160_cmp, &t161_cmp) { t159_cmp_result = false; }
    v_bool(t159_cmp_result)
}) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())], &Vec::new()))], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())], &Vec::new());
    }
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
} });
                if t157_code == 1 { break; }
            }
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))], &Vec::new());
            signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
        }
        py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new())))) {
            signal_return(cell_load(&v_text, "text"));
        }
        let t162_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), py_subscript(&cell_load(&v_values, "values"), &v_int(4))]), 2);
        cell_store(&v_left, t162_unpack[0].clone());
        cell_store(&v_right, t162_unpack[1].clone());
        py_assert(py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("str")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("str")], &Vec::new()) })), &v_none());
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_left, "left")], &Vec::new())), &py_call(&py_builtin("len"), &vec![cell_load(&v_right, "right")], &Vec::new())), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        cell_store(&v_found, py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_limit, "limit"), &v_int(1))));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))), &cell_load(&v_left, "left")), &py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())), &cell_load(&v_right, "right")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_half_matches"), v_str("pattern_second_half_matches"), v_str("pattern_even_index_matches"), v_str("pattern_odd_index_matches"), v_str("pattern_matches_longer_than"), v_str("pattern_matches_shorter_than"), v_str("pattern_upper_each_match"), v_str("pattern_lower_each_match"), v_str("pattern_sort_matches_by_length_desc"), v_str("pattern_match_length_range"), v_str("pattern_longest_gap_length"), v_str("pattern_shortest_gap_length"), v_str("pattern_average_gap_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found_matches, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t163_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t164_item) = py_iter_next(&t163_iter) else { break; };
        cell_store(&v_found, t164_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_half_matches"), v_str("pattern_second_half_matches")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), &v_int(1)), &v_int(2)));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_first_half_matches")))) {
                signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() }))));
            }
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() }))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_even_index_matches")))) {
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: v_int(2) }))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_odd_index_matches")))) {
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_int(2) }))));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_longer_than"), v_str("pattern_matches_shorter_than")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_longer_than")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t165_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t166_item) = py_iter_next(&t165_iter) else { break; };
        cell_store(&v_match, t166_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t167_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t168_item) = py_iter_next(&t167_iter) else { break; };
        cell_store(&v_match, t168_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_sort_matches_by_length_desc")))) {
            signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len")), (Some("reverse"), v_bool(true))])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_match_length_range")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            cell_store(&v_lengths, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t169_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t170_item) = py_iter_next(&t169_iter) else { break; };
        cell_store(&v_match, t170_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
    }
    v_list(items)
} });
            signal_return(py_bin_op("-", &py_call(&py_builtin("max"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()), &py_call(&py_builtin("min"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new())));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_longest_gap_length"), v_str("pattern_shortest_gap_length"), v_str("pattern_average_gap_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_gaps, { let v_found_matches = v_found_matches.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t171_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t172_item) = py_iter_next(&t171_iter) else { break; };
        cell_store(&v_index, t172_item);
        items.push(py_bin_op("-", &py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "start"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "end"), &Vec::new(), &Vec::new())));
    }
    v_list(items)
} });
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_gaps, "gaps")))) {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_average_gap_length")))) {
                    signal_return(v_float(0.0));
                }
                signal_return(py_unary("-", &v_int(1)));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_longest_gap_length")))) {
                signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_gaps, "gaps")], &Vec::new()));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_shortest_gap_length")))) {
                signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_gaps, "gaps")], &Vec::new()));
            }
            signal_return(py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_gaps, "gaps")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_gaps, "gaps")], &Vec::new())));
        }
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t173_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
        loop {
            let Some(t175_item) = py_iter_next(&t173_iter) else { break; };
            cell_store(&v_found, t175_item);
            let t176_code = py_run_loop_body({ let v_result = v_result.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); let v_name = v_name.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() })))], &Vec::new());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_upper_each_match")))) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()), "upper"), &Vec::new(), &Vec::new())], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()), "lower"), &Vec::new(), &Vec::new())], &Vec::new());
    }
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
} });
            if t176_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))], &Vec::new());
        cell_store(&v_converted, py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_converted, "converted")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_converted, "converted"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_third_matches"), v_str("pattern_middle_third_matches"), v_str("pattern_last_third_matches"), v_str("pattern_drop_shortest_matches"), v_str("pattern_drop_longest_matches"), v_str("pattern_keep_shortest_matches"), v_str("pattern_keep_longest_matches"), v_str("pattern_adjacent_match_length_differences"), v_str("pattern_reverse_sort_range_matches"), v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than"), v_str("pattern_gap_length_range"), v_str("pattern_median_gap_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found_matches, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t177_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t178_item) = py_iter_next(&t177_iter) else { break; };
        cell_store(&v_found, t178_item);
        items.push(py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_third_matches"), v_str("pattern_middle_third_matches"), v_str("pattern_last_third_matches")]), &cell_load(&v_name, "name")))) {
            let t179_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), v_int(3)], &Vec::new()), 2);
            cell_store(&v_base, t179_unpack[0].clone());
            cell_store(&v_extra, t179_unpack[1].clone());
            cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t180_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new()));
    loop {
        let Some(t181_item) = py_iter_next(&t180_iter) else { break; };
        cell_store(&v_index, t181_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
            cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
            cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("pattern_first_third_matches"), v_str("pattern_middle_third_matches"), v_str("pattern_last_third_matches")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_drop_shortest_matches"), v_str("pattern_drop_longest_matches"), v_str("pattern_keep_shortest_matches"), v_str("pattern_keep_longest_matches")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new())))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から一致の個数（", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), 0, ""), " 個）までで書いてください"]))], &Vec::new()));
            }
            cell_store(&v_shortest, v_bool(py_contains(&v_tuple(vec![v_str("pattern_drop_shortest_matches"), v_str("pattern_keep_shortest_matches")]), &cell_load(&v_name, "name"))));
            cell_store(&v_order, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_shortest = v_shortest.clone(); let v_matches = v_matches.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t182_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t182_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_shortest = v_shortest.clone(); let v_matches = v_matches.clone(); move || {
    signal_return(v_tuple(vec![py_cond(py_truthy(&cell_load(&v_shortest, "shortest")), { let v_matches = v_matches.clone(); let v_i = v_i.clone(); move || py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_i, "i"))], &Vec::new()) }, { let v_matches = v_matches.clone(); let v_i = v_i.clone(); move || py_unary("-", &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_i, "i"))], &Vec::new())) }), cell_load(&v_i, "i")]));
} })
}) })])));
            if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("pattern_keep_")], &Vec::new())) {
                signal_return({ let v_order = v_order.clone(); let v_limit = v_limit.clone(); let v_matches = v_matches.clone(); {
    let v_i = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t183_iter = py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_limit, "limit"), step: v_none() }))));
    loop {
        let Some(t184_item) = py_iter_next(&t183_iter) else { break; };
        cell_store(&v_i, t184_item);
        items.push(py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_i, "i")));
    }
    v_list(items)
} });
            }
            cell_store(&v_removed, py_call(&py_builtin("set"), &vec![py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_limit, "limit"), step: v_none() })))], &Vec::new()));
            signal_return({ let v_matches = v_matches.clone(); let v_removed = v_removed.clone(); {
    let v_i = cell(v_unbound());
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t185_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_matches, "matches")], &Vec::new()));
    loop {
        let Some(t186_item) = py_iter_next(&t185_iter) else { break; };
        let t187_unpack = py_unpack(&t186_item, 2);
        cell_store(&v_i, t187_unpack[0].clone());
        cell_store(&v_match, t187_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_removed, "removed"), &cell_load(&v_i, "i"))))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_adjacent_match_length_differences")))) {
            cell_store(&v_lengths, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t188_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t189_item) = py_iter_next(&t188_iter) else { break; };
        cell_store(&v_match, t189_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()));
    }
    v_list(items)
} });
            signal_return({ let v_lengths = v_lengths.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t190_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t191_item) = py_iter_next(&t190_iter) else { break; };
        cell_store(&v_index, t191_item);
        items.push(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_subscript(&cell_load(&v_lengths, "lengths"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_index, "index")))], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_reverse_sort_range_matches")))) {
            py_assert(py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_end_limit = v_end_limit.clone(); move || v_bool((!py_is(&cell_load(&v_end_limit, "end_limit"), &v_none()))) })), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end_limit, "end_limit"), &py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new())))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end_limit, "end_limit"), 0, ""), " は範囲外です（一致は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()), 0, ""), " 件です）"]))], &Vec::new()));
            }
            cell_store(&v_changed, py_call(&py_builtin("list"), &vec![cell_load(&v_matches, "matches")], &Vec::new()));
            py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_limit, "limit"), stop: cell_load(&v_end_limit, "end_limit"), step: v_none() })), &py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_limit, "limit"), stop: cell_load(&v_end_limit, "end_limit"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))])));
            signal_return(cell_load(&v_changed, "changed"));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_matches_longer_than")))) {
                signal_return(py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t192_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t192_pull = t192_pull.clone(); let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t193_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t193_item) = t193_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t193_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_limit, "limit"))))) { continue; }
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
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t194_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t194_pull = t194_pull.clone(); let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t195_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t195_item) = t195_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t195_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_match, "match")], &Vec::new()), &cell_load(&v_limit, "limit"))))) { continue; }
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
        cell_store(&v_gaps, { let v_found_matches = v_found_matches.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t196_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_call(&py_builtin("len"), &vec![cell_load(&v_found_matches, "found_matches")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t197_item) = py_iter_next(&t196_iter) else { break; };
        cell_store(&v_index, t197_item);
        items.push(py_bin_op("-", &py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "start"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "end"), &Vec::new(), &Vec::new())));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_gap_length_range")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_gaps, "gaps")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            signal_return(py_bin_op("-", &py_call(&py_builtin("max"), &vec![cell_load(&v_gaps, "gaps")], &Vec::new()), &py_call(&py_builtin("min"), &vec![cell_load(&v_gaps, "gaps")], &Vec::new())));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_gaps, "gaps")))) {
            signal_return(v_float(0.0));
        }
        cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![cell_load(&v_gaps, "gaps")], &Vec::new()));
        cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &v_int(2))) {
            signal_return(py_call(&py_builtin("float"), &vec![py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle"))], &Vec::new()));
        }
        signal_return(py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle"))])], &Vec::new()), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_named_groups")))) {
        cell_store(&v_found, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(py_dict_literal(vec![]));
        }
        signal_return({ let v_found = v_found.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t198_iter = py_iterate(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_found, "found"), "groupdict"), &Vec::new(), &Vec::new()), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t199_item) = py_iter_next(&t198_iter) else { break; };
        let t200_unpack = py_unpack(&t199_item, 2);
        cell_store(&v_key, t200_unpack[0].clone());
        cell_store(&v_value, t200_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_value, "value"), &v_none()))), move || v_str(""), { let v_value = v_value.clone(); move || cell_load(&v_value, "value") }));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group")))) {
        cell_store(&v_group_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_group_number"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_found, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(v_str(""));
        }
        signal_return(py_or(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &vec![cell_load(&v_group_number, "group_number")], &Vec::new()), move || v_str("")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_lines_matching")))) {
        cell_store(&v_result, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t201_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t202_item) = py_iter_next(&t201_iter) else { break; };
        cell_store(&v_line_text, t202_item);
        if py_truthy(&v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "search"), &vec![cell_load(&v_line_text, "line_text")], &Vec::new()), &v_none())))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_split_keep")))) {
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t203_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        loop {
            let Some(t205_item) = py_iter_next(&t203_iter) else { break; };
            cell_store(&v_found, t205_item);
            let t206_code = py_run_loop_body({ let v_result = v_result.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() })))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())], &Vec::new());
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
    }
} });
            if t206_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))], &Vec::new());
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_split"), v_str("pattern_split_limit")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t207_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        loop {
            let Some(t209_item) = py_iter_next(&t207_iter) else { break; };
            cell_store(&v_found, t209_item);
            let t210_code = py_run_loop_body({ let v_limit = v_limit.clone(); let v_result = v_result.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); move || {
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_result = v_result.clone(); let v_limit = v_limit.clone(); move || v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_bin_op("-", &cell_load(&v_limit, "limit"), &v_int(1)))) })) {
        signal_break();
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() })))], &Vec::new());
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
} });
            if t210_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))], &Vec::new());
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_remove_first"), v_str("pattern_remove_last")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_replace"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), v_str(""), cell_load(&v_name, "name"), cell_load(&v_line, "line"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_first")))), move || v_int(1), move || v_none())], &py_kwargs(vec![(Some("last"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_last"))))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_wrap_matches")))) {
        let t211_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_subscript(&cell_load(&v_values, "values"), &v_int(3))]), 2);
        cell_store(&v_left, t211_unpack[0].clone());
        cell_store(&v_right, t211_unpack[1].clone());
        py_assert(py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("str")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("str")], &Vec::new()) })), &v_none());
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_total, v_int(0));
        cell_store(&v_last, v_int(0));
        let t212_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        loop {
            let Some(t214_item) = py_iter_next(&t212_iter) else { break; };
            cell_store(&v_found, t214_item);
            let t215_code = py_run_loop_body({ let v_chunk = v_chunk.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let v_total = v_total.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_chunk, py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))), &cell_load(&v_left, "left")), &py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())), &cell_load(&v_right, "right")));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new());
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
} });
            if t215_code == 1 { break; }
        }
        cell_store(&v_tail, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() }))));
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_tail, "tail")], &Vec::new())), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_tail, "tail")], &Vec::new());
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_replace"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), v_str(""), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask")))) {
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t216_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        loop {
            let Some(t218_item) = py_iter_next(&t216_iter) else { break; };
            cell_store(&v_found, t218_item);
            let t219_code = py_run_loop_body({ let v_result = v_result.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); let v_mask = v_mask.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() })))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new())], &Vec::new()))], &Vec::new());
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
} });
            if t219_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))], &Vec::new());
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
    }
    py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_replacement, "replacement"), &v_none())))), &v_none());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_group")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_replace_group"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), cell_load(&v_group_value, "group_value"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_times, v_none());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_first")))) {
        cell_store(&v_times, v_int(1));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_times")))) {
            cell_store(&v_times, cell_load(&v_limit, "limit"));
        }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_replace"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line"), cell_load(&v_times, "times")], &py_kwargs(vec![(Some("last"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_last")))), (Some("nth"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_nth")))), { let v_limit = v_limit.clone(); move || cell_load(&v_limit, "limit") }, move || v_none()))])));
} })
})), ("_pattern_limit", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t220_bound = py_bind("_pattern_limit", &["name", "value", "label", "minimum", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t220_bound[0].clone());
let v_value = cell(t220_bound[1].clone());
let v_label = cell(t220_bound[2].clone());
let v_minimum = cell(t220_bound[3].clone());
let v_line = cell(t220_bound[4].clone());
py_run_func({ let v_label = v_label.clone(); let v_line = v_line.clone(); let v_minimum = v_minimum.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_pattern._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); let v_minimum = v_minimum.clone(); move || py_or(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_value, "value"), "is_integer"), &Vec::new(), &Vec::new()))) }), { let v_value = v_value.clone(); let v_minimum = v_minimum.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_minimum, "minimum"))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は", &py_fstr_value(&cell_load(&v_minimum, "minimum"), 0, ""), " 以上の整数で書いてください"]))], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} })
})), ("_check_pattern_group_shape", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t221_bound = py_bind("_check_pattern_group_shape", &["name", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t221_bound[0].clone());
let v_value = cell(t221_bound[1].clone());
let v_line = cell(t221_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
        if py_truthy(&cell_load(&v_value, "value")) {
            signal_return(v_none());
        }
    } else {
        if py_truthy(&py_and(&py_call(&py_load_global(&g_get("_evaluator_pattern._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_and(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()))), { let v_value = v_value.clone(); move || py_call(&py_attr(&cell_load(&v_value, "value"), "is_integer"), &Vec::new(), &Vec::new()) }), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_value, "value"), &v_int(0))) }) })) {
            signal_return(v_none());
        }
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のグループは 0 以上の整数か名前で書いてください"]))], &Vec::new()));
} })
})), ("_pattern_group_number", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t222_bound = py_bind("_pattern_group_number", &["pattern", "value", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t222_bound[0].clone());
let v_value = cell(t222_bound[1].clone());
let v_name = cell(t222_bound[2].clone());
let v_line = cell(t222_bound[3].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pattern = v_pattern.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
        if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_value, "value")))) {
            signal_return(py_subscript(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_value, "value")));
        }
    } else {
        if py_truthy(&py_and(&py_call(&py_load_global(&g_get("_evaluator_pattern._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); let v_pattern = v_pattern.clone(); move || v_bool(py_compare_op("<=", &py_call(&py_builtin("int"), &vec![cell_load(&v_value, "value")], &Vec::new()), &py_attr(&cell_load(&v_pattern, "pattern"), "groups"))) })) {
            signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        }
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に対応するグループがありません"]))], &Vec::new()));
} })
})), ("_compile_pattern", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t223_bound = py_bind("_compile_pattern", &["name", "value", "flag_values", "line", "end_anchor"], vec![v_bool(false)], &[], vec![], args, kwargs);
let v_name = cell(t223_bound[0].clone());
let v_value = cell(t223_bound[1].clone());
let v_flag_values = cell(t223_bound[2].clone());
let v_line = cell(t223_bound[3].clone());
let v_end_anchor = cell(t223_bound[4].clone());
let v_self = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_compiled = cell(v_unbound());
let v_error = cell(v_unbound());
let v_flag_text = cell(v_unbound());
let v_flags = cell(v_unbound());
let v_known = cell(v_unbound());
let v_position = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_compiled = v_compiled.clone(); let v_end_anchor = v_end_anchor.clone(); let v_error = v_error.clone(); let v_flag_text = v_flag_text.clone(); let v_flag_values = v_flag_values.clone(); let v_flags = v_flags.clone(); let v_known = v_known.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは空にできません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_value, "value")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_LIMIT"), "_PATTERN_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_LIMIT"), "_PATTERN_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    cell_store(&v_flags, v_int(0));
    if py_truthy(&cell_load(&v_flag_values, "flag_values")) {
        cell_store(&v_flag_text, py_subscript(&cell_load(&v_flag_values, "flag_values"), &v_int(0)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_flag_text, "flag_text"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定は文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_known, py_dict_literal(vec![(Some(v_str("i")), py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "IGNORECASE")), (Some(v_str("m")), py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "MULTILINE")), (Some(v_str("s")), py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "DOTALL"))]));
        let t224_iter = py_iterate(&cell_load(&v_flag_text, "flag_text"));
        loop {
            let Some(t226_item) = py_iter_next(&t224_iter) else { break; };
            cell_store(&v_char, t226_item);
            let t227_code = py_run_loop_body({ let v_char = v_char.clone(); let v_known = v_known.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_flags = v_flags.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_known, "known"), &cell_load(&v_char, "char"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定 '", &py_fstr_value(&cell_load(&v_char, "char"), 0, ""), "' は使えません（i / m / s だけです）"]))], &Vec::new()));
    }
    if py_truthy(&py_bin_op("&", &cell_load(&v_flags, "flags"), &py_subscript(&cell_load(&v_known, "known"), &cell_load(&v_char, "char")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定 '", &py_fstr_value(&cell_load(&v_char, "char"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    cell_store(&v_flags, py_aug_assign("|", &cell_load(&v_flags, "flags"), &py_subscript(&cell_load(&v_known, "known"), &cell_load(&v_char, "char"))));
} });
            if t227_code == 1 { break; }
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_pattern_weight"), &vec![cell_load(&v_value, "value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
    let t229_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_compiled = v_compiled.clone(); let v_value = v_value.clone(); let v_flags = v_flags.clone(); move || {
    cell_store(&v_compiled, py_call(&py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "compile"), &vec![cell_load(&v_value, "value"), cell_load(&v_flags, "flags")], &Vec::new()));
} }));
    match t229_result {
        Ok(()) => {}
        Err(t230_exc) => {
            let t230_exc = match t230_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t231_matched = false;
            if !t231_matched && py_exc_matches(&t230_exc, &py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "error")) {
                t231_matched = true;
                py_current_exc_push(t230_exc.clone());
                cell_store(&v_error, t230_exc.clone());
                let t232_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_position = v_position.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_position, py_bin_op("+", &py_or(&py_attr(&cell_load(&v_error, "error"), "pos"), move || v_int(0)), &v_int(1)));
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンが正しくありません（パターンの ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " 文字目付近: ", &py_fstr_value(&py_attr(&cell_load(&v_error, "error"), "msg"), 0, ""), "）"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t232_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t231_matched {
                py_raise_value(t230_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_end_anchor, "end_anchor")))) {
        signal_return(cell_load(&v_compiled, "compiled"));
    }
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "compile"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_end_anchored_pattern"), &vec![cell_load(&v_value, "value")], &Vec::new()), cell_load(&v_flags, "flags")], &Vec::new()));
} })
})), ("_end_anchored_pattern", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t233_bound = py_bind("_end_anchored_pattern", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t233_bound[0].clone());
let v_char = cell(v_unbound());
let v_end = cell(v_unbound());
let v_flag_chars = cell(v_unbound());
let v_found = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_rest = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_end = v_end.clone(); let v_flag_chars = v_flag_chars.clone(); let v_found = v_found.clone(); let v_prefix = v_prefix.clone(); let v_rest = v_rest.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_prefix, v_str(""));
    cell_store(&v_rest, cell_load(&v_value, "value"));
    while py_truthy(&py_call(&py_attr(&cell_load(&v_rest, "rest"), "startswith"), &vec![v_str("(?#")], &Vec::new())) {
        let t235_code = py_run_loop_body({ let v_end = v_end.clone(); let v_rest = v_rest.clone(); let v_prefix = v_prefix.clone(); move || {
    cell_store(&v_end, py_call(&py_attr(&cell_load(&v_rest, "rest"), "find"), &vec![v_str(")")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
        signal_break();
    }
    cell_store(&v_prefix, py_aug_assign("+", &cell_load(&v_prefix, "prefix"), &py_subscript(&cell_load(&v_rest, "rest"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })))));
    cell_store(&v_rest, py_subscript(&cell_load(&v_rest, "rest"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), stop: v_none(), step: v_none() }))));
} });
        if t235_code == 1 { break; }
    }
    cell_store(&v_flag_chars, v_list(vec![]));
    while py_truthy(&v_bool(true)) {
        let t237_code = py_run_loop_body({ let v_found = v_found.clone(); let v_rest = v_rest.clone(); let v_char = v_char.clone(); let v_flag_chars = v_flag_chars.clone(); move || {
    cell_store(&v_found, py_call(&py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match"), &vec![v_str("\\(\\?([aiLmsux]+)\\)"), cell_load(&v_rest, "rest")], &Vec::new()));
    if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
        signal_break();
    }
    let t238_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &vec![v_int(1)], &Vec::new()));
    loop {
        let Some(t240_item) = py_iter_next(&t238_iter) else { break; };
        cell_store(&v_char, t240_item);
        let t241_code = py_run_loop_body({ let v_char = v_char.clone(); let v_flag_chars = v_flag_chars.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_flag_chars, "flag_chars"), &cell_load(&v_char, "char"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_flag_chars, "flag_chars"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
    }
} });
        if t241_code == 1 { break; }
    }
    cell_store(&v_rest, py_subscript(&cell_load(&v_rest, "rest"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() }))));
} });
        if t237_code == 1 { break; }
    }
    if py_truthy(&cell_load(&v_flag_chars, "flag_chars")) {
        cell_store(&v_rest, v_string(py_fstr(&["(?", &py_fstr_value(&py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_flag_chars, "flag_chars")], &Vec::new()), 0, ""), ":", &py_fstr_value(&cell_load(&v_rest, "rest"), 0, ""), ")"])));
    }
    signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix, "prefix"), 0, ""), "(?:", &py_fstr_value(&cell_load(&v_rest, "rest"), 0, ""), ")\\Z"])));
} })
})), ("_check_pattern_weight", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t242_bound = py_bind("_check_pattern_weight", &["pattern", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t242_bound[0].clone());
let v_name = cell(t242_bound[1].clone());
let v_line = cell(t242_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_bounds = cell(v_unbound());
let v_char = cell(v_unbound());
let v_closed = cell(v_unbound());
let v_following = cell(v_unbound());
let v_last_group = cell(v_unbound());
let v_opened = cell(v_unbound());
let v_position = cell(v_unbound());
let v_quantified = cell(v_unbound());
let v_repeats = cell(v_unbound());
let v_stack = cell(v_unbound());
let v_upper = cell(v_unbound());
py_run_func({ let v_bound = v_bound.clone(); let v_bounds = v_bounds.clone(); let v_char = v_char.clone(); let v_closed = v_closed.clone(); let v_cls = v_cls.clone(); let v_following = v_following.clone(); let v_last_group = v_last_group.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_opened = v_opened.clone(); let v_pattern = v_pattern.clone(); let v_position = v_position.clone(); let v_quantified = v_quantified.clone(); let v_repeats = v_repeats.clone(); let v_stack = v_stack.clone(); let v_upper = v_upper.clone(); move || {
    cell_store(&v_stack, v_list(vec![v_list(vec![v_bool(false), v_bool(false)])]));
    cell_store(&v_last_group, v_none());
    cell_store(&v_quantified, v_bool(false));
    cell_store(&v_position, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_pattern, "pattern")], &Vec::new())))) {
        let t244_code = py_run_loop_body({ let v_char = v_char.clone(); let v_pattern = v_pattern.clone(); let v_position = v_position.clone(); let v_following = v_following.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_last_group = v_last_group.clone(); let v_quantified = v_quantified.clone(); let v_cls = v_cls.clone(); let v_opened = v_opened.clone(); let v_stack = v_stack.clone(); let v_closed = v_closed.clone(); let v_bounds = v_bounds.clone(); let v_bound = v_bound.clone(); let v_upper = v_upper.clone(); let v_repeats = v_repeats.clone(); move || {
    cell_store(&v_char, py_subscript(&cell_load(&v_pattern, "pattern"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\\")))) {
        cell_store(&v_following, py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))));
        if py_truthy(&py_and(&cell_load(&v_following, "following"), { let v_following = v_following.clone(); move || v_bool(py_contains(&v_str("123456789"), &cell_load(&v_following, "following"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンでは後方参照（\\1 など）は使えません"]))], &Vec::new()));
        }
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("[")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_cls, "cls"), "_skip_character_class"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_position, "position")], &Vec::new()));
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("(")))) {
        let t245_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_cls, "cls"), "_pattern_group_open"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_position, "position"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), 2);
        cell_store(&v_position, t245_unpack[0].clone());
        cell_store(&v_opened, t245_unpack[1].clone());
        if py_truthy(&cell_load(&v_opened, "opened")) {
            let _ = py_call(&py_attr(&cell_load(&v_stack, "stack"), "append"), &vec![v_list(vec![v_bool(false), v_bool(false)])], &Vec::new());
        }
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str(")")))) {
        cell_store(&v_closed, py_cond(py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_stack, "stack")], &Vec::new()), &v_int(1)))), { let v_stack = v_stack.clone(); move || py_call(&py_attr(&cell_load(&v_stack, "stack"), "pop"), &Vec::new(), &Vec::new()) }, move || v_list(vec![v_bool(false), v_bool(false)])));
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0), &py_or(&py_subscript(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0)), { let v_closed = v_closed.clone(); move || py_subscript(&cell_load(&v_closed, "closed"), &v_int(0)) }));
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(1), &py_or(&py_subscript(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(1)), { let v_closed = v_closed.clone(); move || py_subscript(&cell_load(&v_closed, "closed"), &v_int(1)) }));
        cell_store(&v_last_group, cell_load(&v_closed, "closed"));
        cell_store(&v_quantified, v_bool(false));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("|")))) {
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(1), &v_bool(true));
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_contains(&v_str("*+?"), &cell_load(&v_char, "char")))) {
        if py_truthy(&py_and(&cell_load(&v_quantified, "quantified"), { let v_char = v_char.clone(); move || v_bool(py_contains(&v_str("+?"), &cell_load(&v_char, "char"))) })) {
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
            signal_continue();
        }
        if py_truthy(&v_bool(py_contains(&v_str("*+"), &cell_load(&v_char, "char")))) {
            let _ = py_call(&py_attr(&cell_load(&v_cls, "cls"), "_check_quantified_group"), &vec![cell_load(&v_last_group, "last_group"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
        }
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0), &v_bool(true));
        cell_store(&v_quantified, v_bool(true));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("{")))) {
        cell_store(&v_bounds, py_call(&py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match"), &vec![v_str("\\{([0-9]*)(?:,([0-9]*))?\\}"), py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))], &Vec::new()));
        if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_bounds, "bounds"), &v_none()))), { let v_bounds = v_bounds.clone(); move || py_or(&py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "group"), &vec![v_int(1)], &Vec::new()), { let v_bounds = v_bounds.clone(); move || py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "group"), &vec![v_int(2)], &Vec::new()) }) })) {
            let t246_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "groups"), &Vec::new(), &Vec::new()));
            loop {
                let Some(t248_item) = py_iter_next(&t246_iter) else { break; };
                cell_store(&v_bound, t248_item);
                let t249_code = py_run_loop_body({ let v_bound = v_bound.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_bound, "bound"), { let v_bound = v_bound.clone(); move || v_bool(py_compare_op(">", &py_call(&py_builtin("int"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._PATTERN_REPEAT_LIMIT"), "_PATTERN_REPEAT_LIMIT"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンの繰り返し回数は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_REPEAT_LIMIT"), "_PATTERN_REPEAT_LIMIT"), 0, ""), " までです"]))], &Vec::new()));
    }
} });
                if t249_code == 1 { break; }
            }
            cell_store(&v_upper, py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "group"), &vec![v_int(2)], &Vec::new()));
            if py_truthy(&v_bool(py_contains(&py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "group"), &vec![v_int(0)], &Vec::new()), &v_str(",")))) {
                cell_store(&v_repeats, py_cond(py_truthy(&cell_load(&v_upper, "upper")), { let v_upper = v_upper.clone(); move || py_call(&py_builtin("int"), &vec![cell_load(&v_upper, "upper")], &Vec::new()) }, move || v_none()));
            } else {
                cell_store(&v_repeats, py_call(&py_builtin("int"), &vec![py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "group"), &vec![v_int(1)], &Vec::new())], &Vec::new()));
            }
            if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_repeats, "repeats"), &v_none())), { let v_repeats = v_repeats.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_repeats, "repeats"), &v_int(1))) })) {
                let _ = py_call(&py_attr(&cell_load(&v_cls, "cls"), "_check_quantified_group"), &vec![cell_load(&v_last_group, "last_group"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
            }
            py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0), &v_bool(true));
            cell_store(&v_quantified, v_bool(true));
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "end"), &Vec::new(), &Vec::new())));
            signal_continue();
        }
    }
    cell_store(&v_last_group, v_none());
    cell_store(&v_quantified, v_bool(false));
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
} });
        if t244_code == 1 { break; }
    }
} })
})), ("_check_quantified_group", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t250_bound = py_bind("_check_quantified_group", &["group", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_group = cell(t250_bound[0].clone());
let v_name = cell(t250_bound[1].clone());
let v_line = cell(t250_bound[2].clone());
py_run_func({ let v_group = v_group.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_group, "group"), &v_none()))), { let v_group = v_group.clone(); move || py_or(&py_subscript(&cell_load(&v_group, "group"), &v_int(0)), { let v_group = v_group.clone(); move || py_subscript(&cell_load(&v_group, "group"), &v_int(1)) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは重すぎるため使えません（2 回以上繰り返すグループの中に繰り返しや | は書けません）"]))], &Vec::new()));
    }
} })
})), ("_skip_character_class", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t251_bound = py_bind("_skip_character_class", &["pattern", "position"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t251_bound[0].clone());
let v_position = cell(t251_bound[1].clone());
py_run_func({ let v_pattern = v_pattern.clone(); let v_position = v_position.clone(); move || {
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
    if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), step: v_none() }))), &v_str("^")))) {
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), step: v_none() }))), &v_str("]")))) {
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
    }
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_pattern, "pattern")], &Vec::new())))) {
        let t253_code = py_run_loop_body({ let v_pattern = v_pattern.clone(); let v_position = v_position.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &cell_load(&v_position, "position")), &v_str("\\")))) {
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &cell_load(&v_position, "position")), &v_str("]")))) {
        signal_return(py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)));
    }
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
} });
        if t253_code == 1 { break; }
    }
    signal_return(cell_load(&v_position, "position"));
} })
})), ("_pattern_group_open", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t254_bound = py_bind("_pattern_group_open", &["pattern", "position", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t254_bound[0].clone());
let v_position = cell(t254_bound[1].clone());
let v_name = cell(t254_bound[2].clone());
let v_line = cell(t254_bound[3].clone());
let v_end = cell(v_unbound());
let v_flags_only = cell(v_unbound());
let v_label = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_scoped = cell(v_unbound());
py_run_func({ let v_end = v_end.clone(); let v_flags_only = v_flags_only.clone(); let v_label = v_label.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pattern = v_pattern.clone(); let v_position = v_position.clone(); let v_prefix = v_prefix.clone(); let v_rest = v_rest.clone(); let v_scoped = v_scoped.clone(); move || {
    cell_store(&v_rest, py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() }))));
    let t255_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("(?="), v_str("先読み（(?=...)）")]), v_tuple(vec![v_str("(?!"), v_str("先読み（(?!...)）")]), v_tuple(vec![v_str("(?<="), v_str("後読み（(?<=...)）")]), v_tuple(vec![v_str("(?<!"), v_str("後読み（(?<!...)）")]), v_tuple(vec![v_str("(?P="), v_str("後方参照（(?P=...)）")]), v_tuple(vec![v_str("(?("), v_str("条件分岐（(?(...)...)）")])]));
    loop {
        let Some(t257_item) = py_iter_next(&t255_iter) else { break; };
        let t258_unpack = py_unpack(&t257_item, 2);
        cell_store(&v_prefix, t258_unpack[0].clone());
        cell_store(&v_label, t258_unpack[1].clone());
        let t259_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_prefix = v_prefix.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_label = v_label.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_rest, "rest"), "startswith"), &vec![cell_load(&v_prefix, "prefix")], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンでは", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は使えません"]))], &Vec::new()));
    }
} });
        if t259_code == 1 { break; }
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_rest, "rest"), "startswith"), &vec![v_str("(?#")], &Vec::new())) {
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "find"), &vec![v_str(")"), cell_load(&v_position, "position")], &Vec::new()));
        signal_return(v_tuple(vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))), { let v_pattern = v_pattern.clone(); move || py_call(&py_builtin("len"), &vec![cell_load(&v_pattern, "pattern")], &Vec::new()) }, { let v_end = v_end.clone(); move || py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)) }), v_bool(false)]));
    }
    cell_store(&v_flags_only, py_call(&py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match"), &vec![v_str("\\(\\?[aiLmsux-]+\\)"), cell_load(&v_rest, "rest")], &Vec::new()));
    if py_truthy(&v_bool((!py_is(&cell_load(&v_flags_only, "flags_only"), &v_none())))) {
        signal_return(v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &py_call(&py_attr(&cell_load(&v_flags_only, "flags_only"), "end"), &Vec::new(), &Vec::new())), v_bool(false)]));
    }
    let t260_iter = py_iterate(&v_tuple(vec![v_str("(?:"), v_str("(?>"), v_str("(?P<"), v_str("(?<")]));
    loop {
        let Some(t262_item) = py_iter_next(&t260_iter) else { break; };
        cell_store(&v_prefix, t262_item);
        let t263_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_prefix = v_prefix.clone(); let v_end = v_end.clone(); let v_pattern = v_pattern.clone(); let v_position = v_position.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_rest, "rest"), "startswith"), &vec![cell_load(&v_prefix, "prefix")], &Vec::new())) {
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("(?P<"), v_str("(?<")]), &cell_load(&v_prefix, "prefix")))) {
            cell_store(&v_end, py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "find"), &vec![v_str(">"), cell_load(&v_position, "position")], &Vec::new()));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
                signal_return(v_tuple(vec![py_call(&py_builtin("len"), &vec![cell_load(&v_pattern, "pattern")], &Vec::new()), v_bool(true)]));
            }
            signal_return(v_tuple(vec![py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), v_bool(true)]));
        }
        signal_return(v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_prefix, "prefix")], &Vec::new())), v_bool(true)]));
    }
} });
        if t263_code == 1 { break; }
    }
    cell_store(&v_scoped, py_call(&py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match"), &vec![v_str("\\(\\?[aiLmsux-]+:"), cell_load(&v_rest, "rest")], &Vec::new()));
    if py_truthy(&v_bool((!py_is(&cell_load(&v_scoped, "scoped"), &v_none())))) {
        signal_return(v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &py_call(&py_attr(&cell_load(&v_scoped, "scoped"), "end"), &Vec::new(), &Vec::new())), v_bool(true)]));
    }
    signal_return(v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), v_bool(true)]));
} })
})), ("_pattern_replace", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t264_bound = py_bind("_pattern_replace", &["pattern", "text", "replacement", "name", "line", "times", "last", "nth", "range_start", "range_end"], vec![v_none(), v_bool(false), v_none(), v_none(), v_none()], &[], vec![], args, kwargs);
let v_pattern = cell(t264_bound[0].clone());
let v_text = cell(t264_bound[1].clone());
let v_replacement = cell(t264_bound[2].clone());
let v_name = cell(t264_bound[3].clone());
let v_line = cell(t264_bound[4].clone());
let v_times = cell(t264_bound[5].clone());
let v_last = cell(t264_bound[6].clone());
let v_nth = cell(t264_bound[7].clone());
let v_range_start = cell(t264_bound[8].clone());
let v_range_end = cell(t264_bound[9].clone());
let v_self = cell(self_value.clone());
let v_chunk = cell(v_unbound());
let v_done = cell(v_unbound());
let v_found = cell(v_unbound());
let v_found_last = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_result = cell(v_unbound());
let v_result_text = cell(v_unbound());
let v_selected = cell(v_unbound());
let v_tail = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_chunk = v_chunk.clone(); let v_done = v_done.clone(); let v_found = v_found.clone(); let v_found_last = v_found_last.clone(); let v_last = v_last.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_nth = v_nth.clone(); let v_pattern = v_pattern.clone(); let v_pieces = v_pieces.clone(); let v_range_end = v_range_end.clone(); let v_range_start = v_range_start.clone(); let v_replacement = v_replacement.clone(); let v_result = v_result.clone(); let v_result_text = v_result_text.clone(); let v_selected = v_selected.clone(); let v_self = v_self.clone(); let v_tail = v_tail.clone(); let v_text = v_text.clone(); let v_times = v_times.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_pieces, py_call(&py_attr(&cell_load(&v_self, "self"), "_replacement_pieces"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    if py_truthy(&cell_load(&v_last, "last")) {
        cell_store(&v_found_last, v_none());
        let t265_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        loop {
            let Some(t267_item) = py_iter_next(&t265_iter) else { break; };
            cell_store(&v_found, t267_item);
            let t268_code = py_run_loop_body({ let v_found_last = v_found_last.clone(); let v_found = v_found.clone(); move || {
    cell_store(&v_found_last, cell_load(&v_found, "found"));
} });
            if t268_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_is(&cell_load(&v_found_last, "found_last"), &v_none()))) {
            signal_return(cell_load(&v_text, "text"));
        }
        cell_store(&v_result_text, py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_attr(&cell_load(&v_found_last, "found_last"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))), &py_call(&py_attr(&cell_load(&v_self, "self"), "_expanded_replacement"), &vec![cell_load(&v_found_last, "found_last"), cell_load(&v_pieces, "pieces")], &Vec::new())), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_attr(&cell_load(&v_found_last, "found_last"), "end"), &Vec::new(), &Vec::new()), stop: v_none(), step: v_none() })))));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result_text, "result_text")], &Vec::new()), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result_text, "result_text"));
    }
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_total, v_int(0));
    cell_store(&v_last, v_int(0));
    cell_store(&v_done, v_int(0));
    let t269_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t271_item) = py_iter_next(&t269_iter) else { break; };
        cell_store(&v_found, t271_item);
        let t272_code = py_run_loop_body({ let v_times = v_times.clone(); let v_done = v_done.clone(); let v_selected = v_selected.clone(); let v_nth = v_nth.clone(); let v_range_start = v_range_start.clone(); let v_range_end = v_range_end.clone(); let v_chunk = v_chunk.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_found = v_found.clone(); let v_self = v_self.clone(); let v_pieces = v_pieces.clone(); let v_total = v_total.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_times, "times"), &v_none()))), { let v_done = v_done.clone(); let v_times = v_times.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_done, "done"), &cell_load(&v_times, "times"))) })) {
        signal_break();
    }
    cell_store(&v_done, py_aug_assign("+", &cell_load(&v_done, "done"), &v_int(1)));
    cell_store(&v_selected, v_bool(true));
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_nth, "nth"), &v_none()))), { let v_done = v_done.clone(); let v_nth = v_nth.clone(); move || v_bool((!py_eq(&cell_load(&v_done, "done"), &cell_load(&v_nth, "nth")))) })) {
        cell_store(&v_selected, v_bool(false));
    }
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_range_start, "range_start"), &v_none()))), { let v_range_start = v_range_start.clone(); let v_done = v_done.clone(); let v_range_end = v_range_end.clone(); move || v_bool(!py_truthy(&{
    let t273_cmp = cell_load(&v_range_start, "range_start");
    let mut t274_cmp_result = true;
    let t275_cmp = if t274_cmp_result { cell_load(&v_done, "done") } else { v_none() };
    if t274_cmp_result && !py_compare_op("<=", &t273_cmp, &t275_cmp) { t274_cmp_result = false; }
    let t276_cmp = if t274_cmp_result { py_or(&cell_load(&v_range_end, "range_end"), { let v_done = v_done.clone(); move || cell_load(&v_done, "done") }) } else { v_none() };
    if t274_cmp_result && !py_compare_op("<=", &t275_cmp, &t276_cmp) { t274_cmp_result = false; }
    v_bool(t274_cmp_result)
})) })) {
        cell_store(&v_selected, v_bool(false));
    }
    cell_store(&v_chunk, py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call(&py_attr(&cell_load(&v_found, "found"), "start"), &Vec::new(), &Vec::new()), step: v_none() }))), &py_cond(py_truthy(&cell_load(&v_selected, "selected")), { let v_self = v_self.clone(); let v_found = v_found.clone(); let v_pieces = v_pieces.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_expanded_replacement"), &vec![cell_load(&v_found, "found"), cell_load(&v_pieces, "pieces")], &Vec::new()) }, { let v_found = v_found.clone(); move || py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &Vec::new(), &Vec::new()) })));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new());
    cell_store(&v_last, py_call(&py_attr(&cell_load(&v_found, "found"), "end"), &Vec::new(), &Vec::new()));
} });
        if t272_code == 1 { break; }
    }
    cell_store(&v_tail, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() }))));
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_tail, "tail")], &Vec::new())), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_tail, "tail")], &Vec::new());
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
} })
})), ("_pattern_replace_group", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t277_bound = py_bind("_pattern_replace_group", &["pattern", "text", "group_value", "replacement", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t277_bound[0].clone());
let v_text = cell(t277_bound[1].clone());
let v_group_value = cell(t277_bound[2].clone());
let v_replacement = cell(t277_bound[3].clone());
let v_name = cell(t277_bound[4].clone());
let v_line = cell(t277_bound[5].clone());
let v_self = cell(self_value.clone());
let v_chunk = cell(v_unbound());
let v_end = cell(v_unbound());
let v_found = cell(v_unbound());
let v_group_number = cell(v_unbound());
let v_last = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_result = cell(v_unbound());
let v_start = cell(v_unbound());
let v_tail = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_chunk = v_chunk.clone(); let v_end = v_end.clone(); let v_found = v_found.clone(); let v_group_number = v_group_number.clone(); let v_group_value = v_group_value.clone(); let v_last = v_last.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pattern = v_pattern.clone(); let v_pieces = v_pieces.clone(); let v_replacement = v_replacement.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_tail = v_tail.clone(); let v_text = v_text.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_group_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_group_number"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    cell_store(&v_pieces, py_call(&py_attr(&cell_load(&v_self, "self"), "_replacement_pieces"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_total, v_int(0));
    cell_store(&v_last, v_int(0));
    let t278_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_pattern, "pattern"), "finditer"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t280_item) = py_iter_next(&t278_iter) else { break; };
        cell_store(&v_found, t280_item);
        let t281_code = py_run_loop_body({ let v_start = v_start.clone(); let v_end = v_end.clone(); let v_found = v_found.clone(); let v_group_number = v_group_number.clone(); let v_chunk = v_chunk.clone(); let v_text = v_text.clone(); let v_last = v_last.clone(); let v_self = v_self.clone(); let v_pieces = v_pieces.clone(); let v_total = v_total.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); move || {
    let t282_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_found, "found"), "span"), &vec![cell_load(&v_group_number, "group_number")], &Vec::new()), 2);
    cell_store(&v_start, t282_unpack[0].clone());
    cell_store(&v_end, t282_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_start, "start"), &py_unary("-", &v_int(1))))) {
        signal_continue();
    }
    cell_store(&v_chunk, py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_call(&py_attr(&cell_load(&v_self, "self"), "_expanded_replacement"), &vec![cell_load(&v_found, "found"), cell_load(&v_pieces, "pieces")], &Vec::new())));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new());
    cell_store(&v_last, cell_load(&v_end, "end"));
} });
        if t281_code == 1 { break; }
    }
    cell_store(&v_tail, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() }))));
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_tail, "tail")], &Vec::new())), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_tail, "tail")], &Vec::new());
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
} })
})), ("_expanded_replacement", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t283_bound = py_bind("_expanded_replacement", &["found", "pieces"], vec![], &[], vec![], args, kwargs);
let v_found = cell(t283_bound[0].clone());
let v_pieces = cell(t283_bound[1].clone());
py_run_func({ let v_found = v_found.clone(); let v_pieces = v_pieces.clone(); move || {
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_pieces = v_pieces.clone(); let v_found = v_found.clone(); {
    let v_piece = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_pieces, "pieces")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t284_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_piece = v_piece.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t284_pull = t284_pull.clone(); let v_pieces = v_pieces.clone(); let v_found = v_found.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t285_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t285_item) = t285_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_piece, t285_item);
                return Some(py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_piece, "piece"), py_builtin("str")], &Vec::new())), { let v_piece = v_piece.clone(); move || cell_load(&v_piece, "piece") }, { let v_found = v_found.clone(); let v_piece = v_piece.clone(); move || py_or(&py_call(&py_attr(&cell_load(&v_found, "found"), "group"), &vec![cell_load(&v_piece, "piece")], &Vec::new()), move || v_str("")) }));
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
} })
})), ("_replacement_pieces", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t286_bound = py_bind("_replacement_pieces", &["pattern", "replacement", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t286_bound[0].clone());
let v_replacement = cell(t286_bound[1].clone());
let v_name = cell(t286_bound[2].clone());
let v_line = cell(t286_bound[3].clone());
let v_char = cell(v_unbound());
let v_end = cell(v_unbound());
let v_following = cell(v_unbound());
let v_key = cell(v_unbound());
let v_number = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_position = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_end = v_end.clone(); let v_following = v_following.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_pattern = v_pattern.clone(); let v_pieces = v_pieces.clone(); let v_position = v_position.clone(); let v_replacement = v_replacement.clone(); move || {
    cell_store(&v_pieces, v_list(vec![]));
    cell_store(&v_position, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_replacement, "replacement")], &Vec::new())))) {
        let t288_code = py_run_loop_body({ let v_char = v_char.clone(); let v_replacement = v_replacement.clone(); let v_position = v_position.clone(); let v_pieces = v_pieces.clone(); let v_following = v_following.clone(); let v_end = v_end.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_key = v_key.clone(); let v_number = v_number.clone(); let v_pattern = v_pattern.clone(); move || {
    cell_store(&v_char, py_subscript(&cell_load(&v_replacement, "replacement"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_char, "char"), &v_str("$"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        signal_continue();
    }
    cell_store(&v_following, py_subscript(&cell_load(&v_replacement, "replacement"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_following, "following"), &v_str("$")))) {
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![v_str("$")], &Vec::new());
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_following, "following"), &v_str("{")))) {
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_replacement, "replacement"), "find"), &vec![v_str("}"), py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の ${...} が閉じていません"]))], &Vec::new()));
        }
        cell_store(&v_key, py_subscript(&cell_load(&v_replacement, "replacement"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), stop: cell_load(&v_end, "end"), step: v_none() }))));
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_key, "key"), "isascii"), &Vec::new(), &Vec::new()), { let v_key = v_key.clone(); move || py_call(&py_attr(&cell_load(&v_key, "key"), "isdigit"), &Vec::new(), &Vec::new()) })) {
            cell_store(&v_number, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_key, "key")], &Vec::new()), &v_int(9)))), { let v_key = v_key.clone(); move || py_call(&py_builtin("int"), &vec![cell_load(&v_key, "key")], &Vec::new()) }, move || py_unary("-", &v_int(1))));
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_number, "number"), &v_int(0))), { let v_number = v_number.clone(); let v_pattern = v_pattern.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &py_attr(&cell_load(&v_pattern, "pattern"), "groups"))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の ${", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "} に対応するグループがありません"]))], &Vec::new()));
            }
            let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![cell_load(&v_number, "number")], &Vec::new());
        } else {
            if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_key, "key")))) {
                let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_key, "key"))], &Vec::new());
            } else {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の ${", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "} に対応するグループがありません"]))], &Vec::new()));
            }
        }
        cell_store(&v_position, py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)));
        signal_continue();
    }
    if py_truthy(&py_and(&cell_load(&v_following, "following"), { let v_following = v_following.clone(); move || v_bool(py_contains(&v_str("0123456789"), &cell_load(&v_following, "following"))) })) {
        cell_store(&v_number, py_call(&py_builtin("int"), &vec![cell_load(&v_following, "following")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &py_attr(&cell_load(&v_pattern, "pattern"), "groups")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の $", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " に対応するグループがありません"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![cell_load(&v_number, "number")], &Vec::new());
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        signal_continue();
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列では $ の後ろに数字か {名前} か $ を書いてください"]))], &Vec::new()));
} });
        if t288_code == 1 { break; }
    }
    signal_return(cell_load(&v_pieces, "pieces"));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_pattern._PatternMixin", t289_class);
}
