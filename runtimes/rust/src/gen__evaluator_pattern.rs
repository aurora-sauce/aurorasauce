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
    let t264_class = py_make_class("_PatternMixin", vec![], vec![("_pattern_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(0))]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "escape", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_pattern")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは文字列で書いてください"]))]));
        }
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(1))), { let v_values = v_values.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_builtin("str")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定は文字列で書いてください"]))]));
        }
        let t4_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_compile_pattern", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")]);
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
        cell_store(&v_pattern, py_call_method_no_kw(&cell_load(&v_self, "self"), "_compile_pattern", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_count")))) {
            signal_return(py_attr(&cell_load(&v_pattern, "pattern"), "groups"));
        }
        signal_return({ let v_pattern = v_pattern.clone(); {
    let v__ = cell(v_unbound());
    let v_group_name = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t8_iter = py_iterate(&py_call(&py_builtin("sorted"), &[py_call_method_no_kw(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), "items", &[])], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t9_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_item, "item"), &v_int(1));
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
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_pattern_group_shape", &[cell_load(&v_name, "name"), cell_load(&v_group_value, "group_value"), cell_load(&v_line, "line")]);
        cell_store(&v_pattern, py_call_method_no_kw(&cell_load(&v_self, "self"), "_compile_pattern", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")]));
        if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_group_value, "group_value"), py_builtin("str")])) {
            signal_return(v_bool(py_contains(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_group_value, "group_value"))));
        }
        signal_return(v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_group_value, "group_value")]), &py_attr(&cell_load(&v_pattern, "pattern"), "groups"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_empty")))) {
        cell_store(&v_pattern, py_call_method_no_kw(&cell_load(&v_self, "self"), "_compile_pattern", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")]));
        signal_return(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[v_str("")]), &v_none()))));
    }
    cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_text, "text"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT"), 0, ""), " 文字までです"]))]));
    }
    cell_store(&v_replacement, v_none());
    cell_store(&v_limit, v_none());
    cell_store(&v_end_limit, v_none());
    cell_store(&v_position, v_int(0));
    cell_store(&v_group_value, v_none());
    cell_store(&v_mask, v_str("*"));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_replace"), v_str("pattern_replace_first"), v_str("pattern_replace_last"), v_str("pattern_replace_times"), v_str("pattern_replace_nth")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列は文字列で書いてください"]))]));
        }
        cell_store(&v_replacement, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_times")))) {
            cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("置き換える回数"), v_int(0), cell_load(&v_line, "line")]));
            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_nth")))) {
                cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")]));
                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
            } else {
                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
            }
        }
    } else {
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_take_matches"), v_str("pattern_drop_matches"), v_str("pattern_has_at_least"), v_str("pattern_has_at_most"), v_str("pattern_has_exactly"), v_str("pattern_matches_min_length"), v_str("pattern_matches_max_length"), v_str("pattern_matches_of_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_min_length"), v_str("pattern_matches_max_length"), v_str("pattern_matches_of_length")]), &cell_load(&v_name, "name")))), move || v_str("長さ"), move || v_str("件数")));
            cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_label, "label"), v_int(0), cell_load(&v_line, "line")]));
            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
        } else {
            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_between"), v_str("pattern_remove_between"), v_str("pattern_replace_between")]), &cell_load(&v_name, "name")))) {
                cell_store(&v_offset, v_int(0));
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_between")))) {
                    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")])))) {
                        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列は文字列で書いてください"]))]));
                    }
                    cell_store(&v_replacement, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
                    cell_store(&v_offset, v_int(1));
                }
                cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &py_bin_op("+", &v_int(2), &cell_load(&v_offset, "offset"))), v_str("開始の何番目か"), v_int(1), cell_load(&v_line, "line")]));
                cell_store(&v_end_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &py_bin_op("+", &v_int(3), &cell_load(&v_offset, "offset"))), v_str("終了の何番目か"), v_int(1), cell_load(&v_line, "line")]));
                if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了の何番目かは開始の何番目か以上で書いてください"]))]));
                }
                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &v_int(4), &cell_load(&v_offset, "offset")), stop: v_none(), step: v_none() }))));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_group")))) {
                    cell_store(&v_group_value, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
                    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_pattern_group_shape", &[cell_load(&v_name, "name"), cell_load(&v_group_value, "group_value"), cell_load(&v_line, "line")]);
                    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), py_builtin("str")])))) {
                        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列は文字列で書いてください"]))]));
                    }
                    cell_store(&v_replacement, py_subscript(&cell_load(&v_values, "values"), &v_int(3)));
                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                } else {
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_split_limit")))) {
                        cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("分ける件数"), v_int(1), cell_load(&v_line, "line")]));
                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                    } else {
                        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_at"), v_str("pattern_find_nth")]), &cell_load(&v_name, "name")))) {
                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_at")))) {
                                cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("位置"), v_int(0), cell_load(&v_line, "line")]));
                                if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
                                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置は 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), 0, ""), " までの整数で書いてください"]))]));
                                }
                            } else {
                                cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")]));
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
                                    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
                                        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))]));
                                    }
                                }
                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                            } else {
                                if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_find_from"), v_str("pattern_find_all_from"), v_str("pattern_count_from")]), &cell_load(&v_name, "name")))) {
                                    cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("開始位置"), v_int(0), cell_load(&v_line, "line")]));
                                    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
                                        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), 0, ""), " までの整数で書いてください"]))]));
                                    }
                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                } else {
                                    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_group"), v_str("pattern_group_all"), v_str("pattern_group_span"), v_str("pattern_group_spans_all"), v_str("pattern_named_group_all")]), &cell_load(&v_name, "name")))) {
                                        cell_store(&v_group_value, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
                                        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_pattern_group_shape", &[cell_load(&v_name, "name"), cell_load(&v_group_value, "group_value"), cell_load(&v_line, "line")]);
                                        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_named_group_all"))), { let v_group_value = v_group_value.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_group_value, "group_value"), py_builtin("str")]))) })) {
                                            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のグループは名前で書いてください"]))]));
                                        }
                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                    } else {
                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_join_matches")))) {
                                            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")])))) {
                                                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切りは文字列で書いてください"]))]));
                                            }
                                            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                        } else {
                                            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_containing"), v_str("pattern_matches_starting_with"), v_str("pattern_matches_ending_with"), v_str("pattern_matches_not_containing"), v_str("pattern_matches_not_starting_with"), v_str("pattern_matches_not_ending_with")]), &cell_load(&v_name, "name")))) {
                                                cell_store(&v_label, py_subscript(&py_dict_literal(vec![(Some(v_str("pattern_matches_containing")), v_str("部分")), (Some(v_str("pattern_matches_starting_with")), v_str("接頭辞")), (Some(v_str("pattern_matches_ending_with")), v_str("接尾辞")), (Some(v_str("pattern_matches_not_containing")), v_str("部分")), (Some(v_str("pattern_matches_not_starting_with")), v_str("接頭辞")), (Some(v_str("pattern_matches_not_ending_with")), v_str("接尾辞"))]), &cell_load(&v_name, "name")));
                                                if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")])))) {
                                                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))]));
                                                }
                                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                            } else {
                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_nth")))) {
                                                    cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")]));
                                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                } else {
                                                    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_every_nth_match"), v_str("pattern_nth_from_end_match")]), &cell_load(&v_name, "name")))) {
                                                        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_every_nth_match")))), move || v_str("間隔"), move || v_str("何番目か")));
                                                        cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_label, "label"), v_int(1), cell_load(&v_line, "line")]));
                                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                    } else {
                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_length_between")))) {
                                                            cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("短い側の長さ"), v_int(0), cell_load(&v_line, "line")]));
                                                            cell_store(&v_end_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("長い側の長さ"), v_int(0), cell_load(&v_line, "line")]));
                                                            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                                                                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長い側の長さは短い側の長さ以上で書いてください"]))]));
                                                            }
                                                            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                                                        } else {
                                                            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_longer_than"), v_str("pattern_matches_shorter_than")]), &cell_load(&v_name, "name")))) {
                                                                cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("長さ"), v_int(0), cell_load(&v_line, "line")]));
                                                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                            } else {
                                                                if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_drop_shortest_matches"), v_str("pattern_drop_longest_matches"), v_str("pattern_keep_shortest_matches"), v_str("pattern_keep_longest_matches"), v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than")]), &cell_load(&v_name, "name")))) {
                                                                    cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than")]), &cell_load(&v_name, "name")))), move || v_str("境界"), move || v_str("個数")));
                                                                    cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_label, "label"), v_int(0), cell_load(&v_line, "line")]));
                                                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(3), stop: v_none(), step: v_none() }))));
                                                                } else {
                                                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_reverse_sort_range_matches")))) {
                                                                        cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("開始位置"), v_int(0), cell_load(&v_line, "line")]));
                                                                        cell_store(&v_end_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("終了位置"), v_int(0), cell_load(&v_line, "line")]));
                                                                        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                                                                            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
                                                                        }
                                                                        cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                                                                    } else {
                                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_wrap_nth_match")))) {
                                                                            cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")]));
                                                                            let t16_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("前に付ける文字列"), py_subscript(&cell_load(&v_values, "values"), &v_int(3))]), v_tuple(vec![v_str("後ろに付ける文字列"), py_subscript(&cell_load(&v_values, "values"), &v_int(4))])]));
                                                                            loop {
                                                                                let Some(t18_item) = py_iter_next(&t16_iter) else { break; };
                                                                                let t19_unpack = py_unpack(&t18_item, 2);
                                                                                cell_store(&v_label, t19_unpack[0].clone());
                                                                                cell_store(&v_value, t19_unpack[1].clone());
                                                                                if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
                                                                                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))]));
                                                                                }
                                                                            }
                                                                            cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(5), stop: v_none(), step: v_none() }))));
                                                                        } else {
                                                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_between")))) {
                                                                                cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("開始の何番目か"), v_int(1), cell_load(&v_line, "line")]));
                                                                                cell_store(&v_end_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(3)), v_str("終了の何番目か"), v_int(1), cell_load(&v_line, "line")]));
                                                                                if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end_limit, "end_limit"), &cell_load(&v_limit, "limit")))) {
                                                                                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了の何番目かは開始の何番目か以上で書いてください"]))]));
                                                                                }
                                                                                if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(4)))) {
                                                                                    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(4)), py_builtin("str")]))), { let v_values = v_values.clone(); move || v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(4))]), &v_int(1)))) })) {
                                                                                        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の伏せる文字は 1 文字で書いてください"]))]));
                                                                                    }
                                                                                    cell_store(&v_mask, py_subscript(&cell_load(&v_values, "values"), &v_int(4)));
                                                                                }
                                                                                cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(5), stop: v_none(), step: v_none() }))));
                                                                            } else {
                                                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_nth")))) {
                                                                                    cell_store(&v_limit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_limit", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), v_str("何番目か"), v_int(1), cell_load(&v_line, "line")]));
                                                                                    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))) {
                                                                                        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), py_builtin("str")]))), { let v_values = v_values.clone(); move || v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(3))]), &v_int(1)))) })) {
                                                                                            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の伏せる文字は 1 文字で書いてください"]))]));
                                                                                        }
                                                                                        cell_store(&v_mask, py_subscript(&cell_load(&v_values, "values"), &v_int(3)));
                                                                                    }
                                                                                    cell_store(&v_flag_values, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(4), stop: v_none(), step: v_none() }))));
                                                                                } else {
                                                                                    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_mask"), v_str("pattern_mask_first"), v_str("pattern_mask_last")]), &cell_load(&v_name, "name")))) {
                                                                                        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
                                                                                            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")]))), { let v_values = v_values.clone(); move || v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), &v_int(1)))) })) {
                                                                                                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の伏せる文字は 1 文字で書いてください"]))]));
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
    cell_store(&v_pattern, py_call_method(&cell_load(&v_self, "self"), "_compile_pattern", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_flag_values, "flag_values"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("end_anchor"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_ends_with"))))])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches")))) {
        signal_return(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_full_matches")))) {
        signal_return(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "fullmatch", &[cell_load(&v_text, "text")]), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_starts_with")))) {
        signal_return(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "match", &[cell_load(&v_text, "text")]), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_ends_with")))) {
        signal_return(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]), &v_none()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find")))) {
        cell_store(&v_found, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]));
        signal_return(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))), move || v_str(""), { let v_found = v_found.clone(); move || py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_from")))) {
        cell_store(&v_found, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text"), cell_load(&v_position, "position")]));
        signal_return(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))), move || v_str(""), { let v_found = v_found.clone(); move || py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_all")))) {
        cell_store(&v_result, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t20_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t21_item) = py_iter_next(&t20_iter) else { break; };
        cell_store(&v_found, t21_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_groups")))) {
        cell_store(&v_found, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(v_list(vec![]));
        }
        signal_return(py_bin_op("+", &v_list(vec![py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]), &{ let v_found = v_found.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t22_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_found, "found"), "groups", &[]));
    loop {
        let Some(t23_item) = py_iter_next(&t22_iter) else { break; };
        cell_store(&v_group, t23_item);
        items.push(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_group, "group"), &v_none()))), move || v_str(""), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }));
    }
    v_list(items)
} }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count"), v_str("pattern_find_last"), v_str("pattern_position"), v_str("pattern_last_position"), v_str("pattern_groups_all"), v_str("pattern_positions"), v_str("pattern_spans"), v_str("pattern_named_groups_all")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matches, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")])]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_last")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call_method_no_kw(&py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &v_int(1))), "group", &[]) }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_position")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call_method_no_kw(&py_subscript(&cell_load(&v_matches, "matches"), &v_int(0)), "start", &[]) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_last_position")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call_method_no_kw(&py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &v_int(1))), "start", &[]) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_positions")))) {
            signal_return({ let v_matches = v_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t24_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t25_item) = py_iter_next(&t24_iter) else { break; };
        cell_store(&v_found, t25_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_spans")))) {
            signal_return({ let v_matches = v_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t26_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t27_item) = py_iter_next(&t26_iter) else { break; };
        cell_store(&v_found, t27_item);
        items.push(v_list(vec![py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[])]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_named_groups_all")))) {
            signal_return({ let v_matches = v_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t28_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t29_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_found, t29_item);
        items.push({ let v_found = v_found.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t30_iter = py_iterate(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_found, "found"), "groupdict", &[]), "items", &[]));
    loop {
        let Some(t31_item) = py_iter_next(&t30_iter) else { break; };
        let t32_unpack = py_unpack(&t31_item, 2);
        cell_store(&v_key, t32_unpack[0].clone());
        cell_store(&v_value, t32_unpack[1].clone());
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
    let t33_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t34_item) = py_iter_next(&t33_iter) else { break; };
        cell_store(&v_found, t34_item);
        items.push(py_bin_op("+", &v_list(vec![py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]), &{ let v_found = v_found.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t35_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_found, "found"), "groups", &[]));
    loop {
        let Some(t36_item) = py_iter_next(&t35_iter) else { break; };
        cell_store(&v_group, t36_item);
        items.push(py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_group, "group"), &v_none()))), move || v_str(""), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }));
    }
    v_list(items)
} }));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_at")))) {
        signal_return(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "match", &[cell_load(&v_text, "text"), cell_load(&v_position, "position")]), &v_none()))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_any_line_matches"), v_str("pattern_all_lines_match")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_any_line_matches")))) {
            signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t37_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_line_text = v_line_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t37_pull = t37_pull.clone(); let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t38_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t38_item) = t38_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_line_text, t38_item);
                return Some(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none()))));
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
        signal_return(py_call_no_kw(&py_builtin("all"), &[{ let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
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
                return Some(v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none()))));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_before"), v_str("pattern_after")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_before")))), { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_before")))) {
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_all")))) {
        cell_store(&v_group_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_group_number", &[cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        cell_store(&v_result, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); let v_group_number = v_group_number.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t41_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t42_item) = py_iter_next(&t41_iter) else { break; };
        cell_store(&v_found, t42_item);
        items.push(py_or(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[cell_load(&v_group_number, "group_number")]), move || v_str("")));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_find_nth")))) {
        py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
        let t43_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]), v_int(1)]));
        loop {
            let Some(t45_item) = py_iter_next(&t43_iter) else { break; };
            let t46_unpack = py_unpack(&t45_item, 2);
            cell_store(&v_index, t46_unpack[0].clone());
            cell_store(&v_found, t46_unpack[1].clone());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_index, "index"), &cell_load(&v_limit, "limit")))) {
                signal_return(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
            }
        }
        signal_return(v_str(""));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_longest_match"), v_str("pattern_shortest_match"), v_str("pattern_unique_matches"), v_str("pattern_match_lengths"), v_str("pattern_total_match_length"), v_str("pattern_match_ratio"), v_str("pattern_join_matches")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matches, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t47_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t48_item) = py_iter_next(&t47_iter) else { break; };
        cell_store(&v_found, t48_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_longest_match")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call(&py_builtin("max"), &[cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])) }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_shortest_match")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_call(&py_builtin("min"), &[cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])) }, move || v_str("")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_total_match_length")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t49_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t49_pull = t49_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t50_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t50_item) = t50_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t50_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_match_ratio")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
                signal_return(v_float(0.0));
            }
            signal_return(py_bin_op("/", &py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t51_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t51_pull = t51_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t52_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t52_item) = t52_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t52_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_join_matches")))) {
            cell_store(&v_separator, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_separator, "separator"), py_builtin("str")])), &v_none());
            cell_store(&v_total, py_bin_op("+", &py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t53_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t53_pull = t53_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t54_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t54_item) = t54_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t54_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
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
} }]), &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_separator, "separator")]), &py_call_no_kw(&py_builtin("max"), &[v_int(0), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &v_int(1))]))));
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
            }
            signal_return(py_call_method_no_kw(&cell_load(&v_separator, "separator"), "join", &[cell_load(&v_matches, "matches")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_unique_matches")))) {
            cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&py_builtin("dict"), "fromkeys", &[cell_load(&v_matches, "matches")])]));
        } else {
            cell_store(&v_result, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t55_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t56_item) = py_iter_next(&t55_iter) else { break; };
        cell_store(&v_match, t56_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_lines_without_matching")))) {
        cell_store(&v_result, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t57_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t58_item) = py_iter_next(&t57_iter) else { break; };
        cell_store(&v_line_text, t58_item);
        if py_truthy(&v_bool(py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none()))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_find_all_from"), v_str("pattern_count_from")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); let v_position = v_position.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t59_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text"), cell_load(&v_position, "position")]));
    loop {
        let Some(t60_item) = py_iter_next(&t59_iter) else { break; };
        cell_store(&v_found, t60_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_from")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_span")))) {
        cell_store(&v_group_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_group_number", &[cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        cell_store(&v_found, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(v_list(vec![]));
        }
        let t61_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_found, "found"), "span", &[cell_load(&v_group_number, "group_number")]), 2);
        cell_store(&v_start, t61_unpack[0].clone());
        cell_store(&v_end, t61_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_start, "start"), &py_unary("-", &v_int(1))))) {
            signal_return(v_list(vec![]));
        }
        signal_return(v_list(vec![cell_load(&v_start, "start"), cell_load(&v_end, "end")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_nth")))) {
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_pattern_replace", &[cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), v_str(""), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("nth"), cell_load(&v_limit, "limit"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_take_matches"), v_str("pattern_drop_matches"), v_str("pattern_matches_between"), v_str("pattern_match_frequencies"), v_str("pattern_most_common_match"), v_str("pattern_least_common_match")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matches, { let v_pattern = v_pattern.clone(); let v_text = v_text.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t62_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t63_item) = py_iter_next(&t62_iter) else { break; };
        cell_store(&v_found, t63_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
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
        let t64_iter = py_iterate(&cell_load(&v_matches, "matches"));
        loop {
            let Some(t66_item) = py_iter_next(&t64_iter) else { break; };
            cell_store(&v_match, t66_item);
            py_set_item(&cell_load(&v_frequencies, "frequencies"), &cell_load(&v_match, "match"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_frequencies, "frequencies"), "get", &[cell_load(&v_match, "match"), v_int(0)]), &v_int(1)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_match_frequencies")))) {
            signal_return(cell_load(&v_frequencies, "frequencies"));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_frequencies, "frequencies")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_most_common_match")))) {
            signal_return(py_call(&py_builtin("max"), &[cell_load(&v_frequencies, "frequencies")], &py_kwargs(vec![(Some("key"), { let v_frequencies = v_frequencies.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t67_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t67_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_frequencies, "frequencies"), &cell_load(&v_key, "key"));
}) })])));
        }
        signal_return(py_call(&py_builtin("min"), &[cell_load(&v_frequencies, "frequencies")], &py_kwargs(vec![(Some("key"), { let v_frequencies = v_frequencies.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t68_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t68_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_frequencies, "frequencies"), &cell_load(&v_key, "key"));
}) })])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count_lines_matching"), v_str("pattern_count_lines_without_matching"), v_str("pattern_first_line_matching"), v_str("pattern_last_line_matching")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        cell_store(&v_matching, { let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t69_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t70_item) = py_iter_next(&t69_iter) else { break; };
        cell_store(&v_line_text, t70_item);
        if py_truthy(&v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none())))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_lines_matching")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matching, "matching")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_lines_without_matching")))) {
            signal_return(py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lines, "lines")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matching, "matching")])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_first_line_matching")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matching, "matching")), { let v_matching = v_matching.clone(); move || py_subscript(&cell_load(&v_matching, "matching"), &v_int(0)) }, move || v_str("")));
        }
        signal_return(py_cond(py_truthy(&cell_load(&v_matching, "matching")), { let v_matching = v_matching.clone(); move || py_subscript(&cell_load(&v_matching, "matching"), &py_unary("-", &v_int(1))) }, move || v_str("")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group_spans_all")))) {
        cell_store(&v_group_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_group_number", &[cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        cell_store(&v_result, v_list(vec![]));
        let t71_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
        loop {
            let Some(t73_item) = py_iter_next(&t71_iter) else { break; };
            cell_store(&v_found, t73_item);
            let t74_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_found, "found"), "span", &[cell_load(&v_group_number, "group_number")]), 2);
            cell_store(&v_start, t74_unpack[0].clone());
            cell_store(&v_end, t74_unpack[1].clone());
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_start, "start"), &py_unary("-", &v_int(1))))), move || v_list(vec![]), { let v_start = v_start.clone(); let v_end = v_end.clone(); move || v_list(vec![cell_load(&v_start, "start"), cell_load(&v_end, "end")]) })]);
            if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
            }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_remove_between"), v_str("pattern_replace_between")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_pattern_replace", &[cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_between")))), move || v_str(""), { let v_replacement = v_replacement.clone(); move || cell_load(&v_replacement, "replacement") }), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("range_start"), cell_load(&v_limit, "limit")), (Some("range_end"), cell_load(&v_end_limit, "end_limit"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_has_at_least"), v_str("pattern_has_at_most"), v_str("pattern_has_exactly"), v_str("pattern_sort_matches"), v_str("pattern_reverse_matches"), v_str("pattern_matches_min_length"), v_str("pattern_matches_max_length"), v_str("pattern_gaps"), v_str("pattern_gap_lengths"), v_str("pattern_before_last"), v_str("pattern_after_last"), v_str("pattern_named_group_all"), v_str("pattern_remove_lines_matching")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_lines_matching")))) {
            cell_store(&v_result_lines, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t75_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t76_item) = py_iter_next(&t75_iter) else { break; };
        cell_store(&v_line_text, t76_item);
        if py_truthy(&v_bool(py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none()))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
            signal_return(py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_result_lines, "result_lines")]));
        }
        cell_store(&v_found_matches, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")])]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t77_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t78_item) = py_iter_next(&t77_iter) else { break; };
        cell_store(&v_found, t78_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_has_at_least"), v_str("pattern_has_at_most"), v_str("pattern_has_exactly")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_at_least")))) {
                signal_return(v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &cell_load(&v_limit, "limit"))));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_at_most")))) {
                signal_return(v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &cell_load(&v_limit, "limit"))));
            }
            signal_return(v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &cell_load(&v_limit, "limit"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_sort_matches")))) {
            signal_return(py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_matches, "matches")]));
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
    let t79_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t80_item) = py_iter_next(&t79_iter) else { break; };
        cell_store(&v_match, t80_item);
        if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t81_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t82_item) = py_iter_next(&t81_iter) else { break; };
        cell_store(&v_match, t82_item);
        if py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_limit, "limit")))) {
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
    let t83_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")]), &v_int(1))]));
    loop {
        let Some(t84_item) = py_iter_next(&t83_iter) else { break; };
        cell_store(&v_index, t84_item);
        items.push(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "end", &[]), stop: py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), "start", &[]), step: v_none() }))));
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_gaps")))) {
                signal_return(cell_load(&v_gaps, "gaps"));
            }
            signal_return({ let v_gaps = v_gaps.clone(); {
    let v_gap = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t85_iter = py_iterate(&cell_load(&v_gaps, "gaps"));
    loop {
        let Some(t86_item) = py_iter_next(&t85_iter) else { break; };
        cell_store(&v_gap, t86_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_gap, "gap")]));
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
                signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_method_no_kw(&cell_load(&v_last_match, "last_match"), "start", &[]), step: v_none() }))));
            }
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_last_match, "last_match"), "end", &[]), stop: v_none(), step: v_none() }))));
        }
        cell_store(&v_group_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_group_number", &[cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        signal_return({ let v_found_matches = v_found_matches.clone(); let v_group_number = v_group_number.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t87_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t88_item) = py_iter_next(&t87_iter) else { break; };
        cell_store(&v_found, t88_item);
        items.push(py_or(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[cell_load(&v_group_number, "group_number")]), move || v_str("")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_are_unique"), v_str("pattern_all_matches_same"), v_str("pattern_longest_matches"), v_str("pattern_shortest_matches"), v_str("pattern_matches_of_length"), v_str("pattern_matches_containing"), v_str("pattern_matches_starting_with"), v_str("pattern_matches_ending_with"), v_str("pattern_mask_first"), v_str("pattern_mask_last"), v_str("pattern_remove_lines_without_matching"), v_str("pattern_line_numbers_matching"), v_str("pattern_average_match_length")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_remove_lines_without_matching"), v_str("pattern_line_numbers_matching")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_lines_without_matching")))) {
                signal_return(py_call_method_no_kw(&v_str("\n"), "join", &[{ let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t89_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_line_text = v_line_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t89_pull = t89_pull.clone(); let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t90_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t90_item) = t90_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_line_text, t90_item);
                if !(py_truthy(&v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none()))))) { continue; }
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
} }]));
            }
            cell_store(&v_result, { let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let v_number = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t91_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_lines, "lines"), v_int(1)]));
    loop {
        let Some(t92_item) = py_iter_next(&t91_iter) else { break; };
        let t93_unpack = py_unpack(&t92_item, 2);
        cell_store(&v_number, t93_unpack[0].clone());
        cell_store(&v_line_text, t93_unpack[1].clone());
        if py_truthy(&v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none())))) {
            items.push(cell_load(&v_number, "number"));
        }
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
            }
            signal_return(cell_load(&v_result, "result"));
        }
        cell_store(&v_found_matches, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")])]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t94_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t95_item) = py_iter_next(&t94_iter) else { break; };
        cell_store(&v_found, t95_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_are_unique")))) {
            signal_return(v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_matches, "matches")])]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_all_matches_same")))) {
            signal_return(v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_matches, "matches")])]), &v_int(1))));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_longest_matches"), v_str("pattern_shortest_matches")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(v_list(vec![]));
            }
            cell_store(&v_lengths, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t96_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t97_item) = py_iter_next(&t96_iter) else { break; };
        cell_store(&v_match, t97_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
    }
    v_list(items)
} });
            cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_longest_matches")))), { let v_lengths = v_lengths.clone(); move || py_call_no_kw(&py_builtin("max"), &[cell_load(&v_lengths, "lengths")]) }, { let v_lengths = v_lengths.clone(); move || py_call_no_kw(&py_builtin("min"), &[cell_load(&v_lengths, "lengths")]) }));
            signal_return({ let v_matches = v_matches.clone(); let v_target = v_target.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t98_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t99_item) = py_iter_next(&t98_iter) else { break; };
        cell_store(&v_match, t99_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_target, "target")))) {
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
    let t100_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t101_item) = py_iter_next(&t100_iter) else { break; };
        cell_store(&v_match, t101_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_containing"), v_str("pattern_matches_starting_with"), v_str("pattern_matches_ending_with")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_needle, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_needle, "needle"), py_builtin("str")])), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_containing")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t102_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t103_item) = py_iter_next(&t102_iter) else { break; };
        cell_store(&v_match, t103_item);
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
    let t104_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t105_item) = py_iter_next(&t104_iter) else { break; };
        cell_store(&v_match, t105_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_match, "match"), "startswith", &[cell_load(&v_needle, "needle")])) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t106_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t107_item) = py_iter_next(&t106_iter) else { break; };
        cell_store(&v_match, t107_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_match, "match"), "endswith", &[cell_load(&v_needle, "needle")])) {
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
            signal_return(py_bin_op("/", &py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t108_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t108_pull = t108_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t109_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t109_item) = t109_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t109_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")])));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_found_matches, "found_matches")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        cell_store(&v_found, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_first")))), { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &v_int(0)) }, { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_unary("-", &v_int(1))) }));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() }))), &py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_has_empty_match"), v_str("pattern_has_nonempty_match"), v_str("pattern_matches_not_containing"), v_str("pattern_matches_not_starting_with"), v_str("pattern_matches_not_ending_with"), v_str("pattern_count_unique_matches"), v_str("pattern_median_match_length"), v_str("pattern_first_match_length"), v_str("pattern_last_match_length"), v_str("pattern_line_numbers_without_matching"), v_str("pattern_mask_nth"), v_str("pattern_wrap_first_match"), v_str("pattern_wrap_last_match")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_line_numbers_without_matching")))) {
            cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
            cell_store(&v_result, { let v_lines = v_lines.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let v_number = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t110_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_lines, "lines"), v_int(1)]));
    loop {
        let Some(t111_item) = py_iter_next(&t110_iter) else { break; };
        let t112_unpack = py_unpack(&t111_item, 2);
        cell_store(&v_number, t112_unpack[0].clone());
        cell_store(&v_line_text, t112_unpack[1].clone());
        if py_truthy(&v_bool(py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none()))) {
            items.push(cell_load(&v_number, "number"));
        }
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
            }
            signal_return(cell_load(&v_result, "result"));
        }
        cell_store(&v_found_matches, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")])]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t113_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t114_item) = py_iter_next(&t113_iter) else { break; };
        cell_store(&v_found, t114_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_empty_match")))) {
            signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t115_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t115_pull = t115_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t116_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t116_item) = t116_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t116_item);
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
} }]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_has_nonempty_match")))) {
            signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t117_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t117_pull = t117_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t118_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t118_item) = t118_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t118_item);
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
} }]));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_matches_not_containing"), v_str("pattern_matches_not_starting_with"), v_str("pattern_matches_not_ending_with")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_needle, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_needle, "needle"), py_builtin("str")])), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_matches_not_containing")))) {
                signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t119_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t120_item) = py_iter_next(&t119_iter) else { break; };
        cell_store(&v_match, t120_item);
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
    let t121_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t122_item) = py_iter_next(&t121_iter) else { break; };
        cell_store(&v_match, t122_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_match, "match"), "startswith", &[cell_load(&v_needle, "needle")])))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_needle = v_needle.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t123_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t124_item) = py_iter_next(&t123_iter) else { break; };
        cell_store(&v_match, t124_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_match, "match"), "endswith", &[cell_load(&v_needle, "needle")])))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_unique_matches")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_matches, "matches")])]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_median_match_length")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(v_float(0.0));
            }
            cell_store(&v_lengths, py_call_no_kw(&py_builtin("sorted"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t125_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t125_pull = t125_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t126_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t126_item) = t126_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t126_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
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
            cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lengths, "lengths")]), &v_int(2)));
            if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lengths, "lengths")]), &v_int(2))) {
                signal_return(py_call_no_kw(&py_builtin("float"), &[py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_middle, "middle"))]));
            }
            signal_return(py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_lengths, "lengths"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), &py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_middle, "middle"))), &v_int(2)));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_match_length"), v_str("pattern_last_match_length")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_first_match_length")))) {
                signal_return(py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_matches, "matches"), &v_int(0))]));
            }
            signal_return(py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &v_int(1)))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_nth")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")])))) {
                signal_return(cell_load(&v_text, "text"));
            }
            cell_store(&v_found, py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_limit, "limit"), &v_int(1))));
            signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() }))), &py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]), stop: v_none(), step: v_none() })))));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_found_matches, "found_matches")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        let t127_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_subscript(&cell_load(&v_values, "values"), &v_int(3))]), 2);
        cell_store(&v_left, t127_unpack[0].clone());
        cell_store(&v_right, t127_unpack[1].clone());
        py_assert(py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("str")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("str")]) })), &v_none());
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_left, "left")])), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_right, "right")])), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        cell_store(&v_found, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_wrap_first_match")))), { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &v_int(0)) }, { let v_found_matches = v_found_matches.clone(); move || py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_unary("-", &v_int(1))) }));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() }))), &cell_load(&v_left, "left")), &py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])), &cell_load(&v_right, "right")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_center_matches"), v_str("pattern_every_nth_match"), v_str("pattern_matches_length_between"), v_str("pattern_nth_from_end_match"), v_str("pattern_reverse_each_match"), v_str("pattern_sort_matches_by_length"), v_str("pattern_wrap_nth_match"), v_str("pattern_mask_between"), v_str("pattern_count_empty_matches"), v_str("pattern_count_nonempty_matches"), v_str("pattern_max_match_length"), v_str("pattern_min_match_length"), v_str("pattern_total_gap_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found_matches, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")])]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t128_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t129_item) = py_iter_next(&t128_iter) else { break; };
        cell_store(&v_found, t129_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_center_matches")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(v_list(vec![]));
            }
            cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &v_int(2)));
            if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &v_int(2))) {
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
    let t130_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t131_item) = py_iter_next(&t130_iter) else { break; };
        cell_store(&v_match, t131_item);
        if py_truthy(&{
    let t132_cmp = cell_load(&v_limit, "limit");
    let mut t133_cmp_result = true;
    let t134_cmp = if t133_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]) } else { v_none() };
    if t133_cmp_result && !py_compare_op("<=", &t132_cmp, &t134_cmp) { t133_cmp_result = false; }
    let t135_cmp = if t133_cmp_result { cell_load(&v_end_limit, "end_limit") } else { v_none() };
    if t133_cmp_result && !py_compare_op("<=", &t134_cmp, &t135_cmp) { t133_cmp_result = false; }
    v_bool(t133_cmp_result)
}) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_nth_from_end_match")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")])))) {
                signal_return(v_str(""));
            }
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &py_unary("-", &cell_load(&v_limit, "limit"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_sort_matches_by_length")))) {
            signal_return(py_call(&py_builtin("sorted"), &[cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_empty_matches")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t136_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t136_pull = t136_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t137_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t137_item) = t137_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t137_item);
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
} }]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_nonempty_matches")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t138_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t138_pull = t138_pull.clone(); let v_matches = v_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t139_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t139_item) = t139_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t139_item);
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
} }]));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_max_match_length"), v_str("pattern_min_match_length")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            cell_store(&v_lengths, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t140_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t141_item) = py_iter_next(&t140_iter) else { break; };
        cell_store(&v_match, t141_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_max_match_length")))) {
                signal_return(py_call_no_kw(&py_builtin("max"), &[cell_load(&v_lengths, "lengths")]));
            }
            signal_return(py_call_no_kw(&py_builtin("min"), &[cell_load(&v_lengths, "lengths")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_total_gap_length")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_found_matches = v_found_matches.clone(); {
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t142_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t142_pull = t142_pull.clone(); let v_found_matches = v_found_matches.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t143_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t143_item) = t143_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_index, t143_item);
                return Some(py_bin_op("-", &py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "start", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "end", &[])));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_reverse_each_match")))) {
            cell_store(&v_result, v_list(vec![]));
            cell_store(&v_last, v_int(0));
            let t144_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
            loop {
                let Some(t146_item) = py_iter_next(&t144_iter) else { break; };
                cell_store(&v_found, t146_item);
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() })))]);
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) })))]);
                cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))]);
            signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask_between")))) {
            py_assert(py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_end_limit = v_end_limit.clone(); move || v_bool((!py_is(&cell_load(&v_end_limit, "end_limit"), &v_none()))) })), &v_none());
            cell_store(&v_result, v_list(vec![]));
            cell_store(&v_last, v_int(0));
            let t147_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_found_matches, "found_matches"), v_int(1)]));
            loop {
                let Some(t149_item) = py_iter_next(&t147_iter) else { break; };
                let t150_unpack = py_unpack(&t149_item, 2);
                cell_store(&v_number, t150_unpack[0].clone());
                cell_store(&v_found, t150_unpack[1].clone());
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() })))]);
                if py_truthy(&{
    let t151_cmp = cell_load(&v_limit, "limit");
    let mut t152_cmp_result = true;
    let t153_cmp = if t152_cmp_result { cell_load(&v_number, "number") } else { v_none() };
    if t152_cmp_result && !py_compare_op("<=", &t151_cmp, &t153_cmp) { t152_cmp_result = false; }
    let t154_cmp = if t152_cmp_result { cell_load(&v_end_limit, "end_limit") } else { v_none() };
    if t152_cmp_result && !py_compare_op("<=", &t153_cmp, &t154_cmp) { t152_cmp_result = false; }
    v_bool(t152_cmp_result)
}) {
                    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]))]);
                } else {
                    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]);
                }
                cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))]);
            signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
        }
        py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")])))) {
            signal_return(cell_load(&v_text, "text"));
        }
        let t155_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), py_subscript(&cell_load(&v_values, "values"), &v_int(4))]), 2);
        cell_store(&v_left, t155_unpack[0].clone());
        cell_store(&v_right, t155_unpack[1].clone());
        py_assert(py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("str")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("str")]) })), &v_none());
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_left, "left")])), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_right, "right")])), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        cell_store(&v_found, py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_limit, "limit"), &v_int(1))));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() }))), &cell_load(&v_left, "left")), &py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])), &cell_load(&v_right, "right")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_half_matches"), v_str("pattern_second_half_matches"), v_str("pattern_even_index_matches"), v_str("pattern_odd_index_matches"), v_str("pattern_matches_longer_than"), v_str("pattern_matches_shorter_than"), v_str("pattern_upper_each_match"), v_str("pattern_lower_each_match"), v_str("pattern_sort_matches_by_length_desc"), v_str("pattern_match_length_range"), v_str("pattern_longest_gap_length"), v_str("pattern_shortest_gap_length"), v_str("pattern_average_gap_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found_matches, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")])]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t156_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t157_item) = py_iter_next(&t156_iter) else { break; };
        cell_store(&v_found, t157_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_half_matches"), v_str("pattern_second_half_matches")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), &v_int(1)), &v_int(2)));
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
    let t158_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t159_item) = py_iter_next(&t158_iter) else { break; };
        cell_store(&v_match, t159_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
            }
            signal_return({ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t160_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t161_item) = py_iter_next(&t160_iter) else { break; };
        cell_store(&v_match, t161_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_limit, "limit")))) {
            items.push(cell_load(&v_match, "match"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_sort_matches_by_length_desc")))) {
            signal_return(py_call(&py_builtin("sorted"), &[cell_load(&v_matches, "matches")], &py_kwargs(vec![(Some("key"), py_builtin("len")), (Some("reverse"), v_bool(true))])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_match_length_range")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matches, "matches")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            cell_store(&v_lengths, { let v_matches = v_matches.clone(); {
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t162_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t163_item) = py_iter_next(&t162_iter) else { break; };
        cell_store(&v_match, t163_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
    }
    v_list(items)
} });
            signal_return(py_bin_op("-", &py_call_no_kw(&py_builtin("max"), &[cell_load(&v_lengths, "lengths")]), &py_call_no_kw(&py_builtin("min"), &[cell_load(&v_lengths, "lengths")])));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_longest_gap_length"), v_str("pattern_shortest_gap_length"), v_str("pattern_average_gap_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_gaps, { let v_found_matches = v_found_matches.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t164_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")])]));
    loop {
        let Some(t165_item) = py_iter_next(&t164_iter) else { break; };
        cell_store(&v_index, t165_item);
        items.push(py_bin_op("-", &py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "start", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "end", &[])));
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
                signal_return(py_call_no_kw(&py_builtin("max"), &[cell_load(&v_gaps, "gaps")]));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_shortest_gap_length")))) {
                signal_return(py_call_no_kw(&py_builtin("min"), &[cell_load(&v_gaps, "gaps")]));
            }
            signal_return(py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_gaps, "gaps")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_gaps, "gaps")])));
        }
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t166_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
        loop {
            let Some(t168_item) = py_iter_next(&t166_iter) else { break; };
            cell_store(&v_found, t168_item);
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() })))]);
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_upper_each_match")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]), "upper", &[])]);
            } else {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]), "lower", &[])]);
            }
            cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))]);
        cell_store(&v_converted, py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_converted, "converted")]), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(cell_load(&v_converted, "converted"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_third_matches"), v_str("pattern_middle_third_matches"), v_str("pattern_last_third_matches"), v_str("pattern_drop_shortest_matches"), v_str("pattern_drop_longest_matches"), v_str("pattern_keep_shortest_matches"), v_str("pattern_keep_longest_matches"), v_str("pattern_adjacent_match_length_differences"), v_str("pattern_reverse_sort_range_matches"), v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than"), v_str("pattern_gap_length_range"), v_str("pattern_median_gap_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_found_matches, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")])]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        cell_store(&v_matches, { let v_found_matches = v_found_matches.clone(); {
    let v_found = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t169_iter = py_iterate(&cell_load(&v_found_matches, "found_matches"));
    loop {
        let Some(t170_item) = py_iter_next(&t169_iter) else { break; };
        cell_store(&v_found, t170_item);
        items.push(py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_first_third_matches"), v_str("pattern_middle_third_matches"), v_str("pattern_last_third_matches")]), &cell_load(&v_name, "name")))) {
            let t171_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), v_int(3)]), 2);
            cell_store(&v_base, t171_unpack[0].clone());
            cell_store(&v_extra, t171_unpack[1].clone());
            cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t172_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)]));
    loop {
        let Some(t173_item) = py_iter_next(&t172_iter) else { break; };
        cell_store(&v_index, t173_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
            cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
            cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("pattern_first_third_matches"), v_str("pattern_middle_third_matches"), v_str("pattern_last_third_matches")]), "index", &[cell_load(&v_name, "name")]));
            signal_return(py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_drop_shortest_matches"), v_str("pattern_drop_longest_matches"), v_str("pattern_keep_shortest_matches"), v_str("pattern_keep_longest_matches")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_limit, "limit"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から一致の個数（", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), 0, ""), " 個）までで書いてください"]))]));
            }
            cell_store(&v_shortest, v_bool(py_contains(&v_tuple(vec![v_str("pattern_drop_shortest_matches"), v_str("pattern_keep_shortest_matches")]), &cell_load(&v_name, "name"))));
            cell_store(&v_order, py_call(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")])])], &py_kwargs(vec![(Some("key"), { let v_shortest = v_shortest.clone(); let v_matches = v_matches.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t174_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t174_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_cond(py_truthy(&cell_load(&v_shortest, "shortest")), { let v_matches = v_matches.clone(); let v_i = v_i.clone(); move || py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_i, "i"))]) }, { let v_matches = v_matches.clone(); let v_i = v_i.clone(); move || py_unary("-", &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_i, "i"))])) }), cell_load(&v_i, "i")]);
}) })])));
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("pattern_keep_")])) {
                signal_return({ let v_order = v_order.clone(); let v_limit = v_limit.clone(); let v_matches = v_matches.clone(); {
    let v_i = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t175_iter = py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_limit, "limit"), step: v_none() }))));
    loop {
        let Some(t176_item) = py_iter_next(&t175_iter) else { break; };
        cell_store(&v_i, t176_item);
        items.push(py_subscript(&cell_load(&v_matches, "matches"), &cell_load(&v_i, "i")));
    }
    v_list(items)
} });
            }
            cell_store(&v_removed, py_call_no_kw(&py_builtin("set"), &[py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_limit, "limit"), step: v_none() })))]));
            signal_return({ let v_matches = v_matches.clone(); let v_removed = v_removed.clone(); {
    let v_i = cell(v_unbound());
    let v_match = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t177_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_matches, "matches")]));
    loop {
        let Some(t178_item) = py_iter_next(&t177_iter) else { break; };
        let t179_unpack = py_unpack(&t178_item, 2);
        cell_store(&v_i, t179_unpack[0].clone());
        cell_store(&v_match, t179_unpack[1].clone());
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
    let t180_iter = py_iterate(&cell_load(&v_matches, "matches"));
    loop {
        let Some(t181_item) = py_iter_next(&t180_iter) else { break; };
        cell_store(&v_match, t181_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]));
    }
    v_list(items)
} });
            signal_return({ let v_lengths = v_lengths.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t182_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lengths, "lengths")]), &v_int(1))]));
    loop {
        let Some(t183_item) = py_iter_next(&t182_iter) else { break; };
        cell_store(&v_index, t183_item);
        items.push(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_subscript(&cell_load(&v_lengths, "lengths"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_index, "index")))]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_reverse_sort_range_matches")))) {
            py_assert(py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_end_limit = v_end_limit.clone(); move || v_bool((!py_is(&cell_load(&v_end_limit, "end_limit"), &v_none()))) })), &v_none());
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end_limit, "end_limit"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end_limit, "end_limit"), 0, ""), " は範囲外です（一致は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]), 0, ""), " 件です）"]))]));
            }
            cell_store(&v_changed, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_matches, "matches")]));
            py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_limit, "limit"), stop: cell_load(&v_end_limit, "end_limit"), step: v_none() })), &py_call(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_matches, "matches"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_limit, "limit"), stop: cell_load(&v_end_limit, "end_limit"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))])));
            signal_return(cell_load(&v_changed, "changed"));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_count_matches_longer_than"), v_str("pattern_count_matches_shorter_than")]), &cell_load(&v_name, "name")))) {
            py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none())))), &v_none());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_count_matches_longer_than")))) {
                signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t184_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t184_pull = t184_pull.clone(); let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t185_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t185_item) = t185_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t185_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_limit, "limit"))))) { continue; }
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
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); {
    let v_match = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_matches, "matches")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t186_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_match = v_match.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t186_pull = t186_pull.clone(); let v_matches = v_matches.clone(); let v_limit = v_limit.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t187_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t187_item) = t187_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_match, t187_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_match, "match")]), &cell_load(&v_limit, "limit"))))) { continue; }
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
        cell_store(&v_gaps, { let v_found_matches = v_found_matches.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t188_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found_matches, "found_matches")])]));
    loop {
        let Some(t189_item) = py_iter_next(&t188_iter) else { break; };
        cell_store(&v_index, t189_item);
        items.push(py_bin_op("-", &py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &cell_load(&v_index, "index")), "start", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_found_matches, "found_matches"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "end", &[])));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_gap_length_range")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_gaps, "gaps")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            signal_return(py_bin_op("-", &py_call_no_kw(&py_builtin("max"), &[cell_load(&v_gaps, "gaps")]), &py_call_no_kw(&py_builtin("min"), &[cell_load(&v_gaps, "gaps")])));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_gaps, "gaps")))) {
            signal_return(v_float(0.0));
        }
        cell_store(&v_ordered, py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_gaps, "gaps")]));
        cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &v_int(2))) {
            signal_return(py_call_no_kw(&py_builtin("float"), &[py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle"))]));
        }
        signal_return(py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle"))])]), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_named_groups")))) {
        cell_store(&v_found, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(py_dict_literal(vec![]));
        }
        signal_return({ let v_found = v_found.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t190_iter = py_iterate(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_found, "found"), "groupdict", &[]), "items", &[]));
    loop {
        let Some(t191_item) = py_iter_next(&t190_iter) else { break; };
        let t192_unpack = py_unpack(&t191_item, 2);
        cell_store(&v_key, t192_unpack[0].clone());
        cell_store(&v_value, t192_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_value, "value"), &v_none()))), move || v_str(""), { let v_value = v_value.clone(); move || cell_load(&v_value, "value") }));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_group")))) {
        cell_store(&v_group_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_group_number", &[cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        cell_store(&v_found, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
            signal_return(v_str(""));
        }
        signal_return(py_or(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[cell_load(&v_group_number, "group_number")]), move || v_str("")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_lines_matching")))) {
        cell_store(&v_result, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_pattern = v_pattern.clone(); {
    let v_line_text = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t193_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t194_item) = py_iter_next(&t193_iter) else { break; };
        cell_store(&v_line_text, t194_item);
        if py_truthy(&v_bool((!py_is(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "search", &[cell_load(&v_line_text, "line_text")]), &v_none())))) {
            items.push(cell_load(&v_line_text, "line_text"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_split_keep")))) {
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t195_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
        loop {
            let Some(t197_item) = py_iter_next(&t195_iter) else { break; };
            cell_store(&v_found, t197_item);
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() })))]);
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]);
            cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
            if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
            }
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))]);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_split"), v_str("pattern_split_limit")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t198_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
        loop {
            let Some(t200_item) = py_iter_next(&t198_iter) else { break; };
            cell_store(&v_found, t200_item);
            if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_limit, "limit"), &v_none()))), { let v_result = v_result.clone(); let v_limit = v_limit.clone(); move || v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_bin_op("-", &cell_load(&v_limit, "limit"), &v_int(1)))) })) {
                break;
            }
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() })))]);
            cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))]);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pattern_remove_first"), v_str("pattern_remove_last")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_pattern_replace", &[cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), v_str(""), cell_load(&v_name, "name"), cell_load(&v_line, "line"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_first")))), move || v_int(1), move || v_none())], &py_kwargs(vec![(Some("last"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove_last"))))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_wrap_matches")))) {
        let t201_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_subscript(&cell_load(&v_values, "values"), &v_int(3))]), 2);
        cell_store(&v_left, t201_unpack[0].clone());
        cell_store(&v_right, t201_unpack[1].clone());
        py_assert(py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("str")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("str")]) })), &v_none());
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_total, v_int(0));
        cell_store(&v_last, v_int(0));
        let t202_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
        loop {
            let Some(t204_item) = py_iter_next(&t202_iter) else { break; };
            cell_store(&v_found, t204_item);
            cell_store(&v_chunk, py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() }))), &cell_load(&v_left, "left")), &py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])), &cell_load(&v_right, "right")));
            cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_chunk, "chunk")])));
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_chunk, "chunk")]);
            cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
        }
        cell_store(&v_tail, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() }))));
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_tail, "tail")])), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_tail, "tail")]);
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_remove")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_replace", &[cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), v_str(""), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_mask")))) {
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_last, v_int(0));
        let t205_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
        loop {
            let Some(t207_item) = py_iter_next(&t205_iter) else { break; };
            cell_store(&v_found, t207_item);
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() })))]);
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_bin_op("*", &cell_load(&v_mask, "mask"), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[])]))]);
            cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() })))]);
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
    }
    py_assert(py_truthy(&v_bool((!py_is(&cell_load(&v_replacement, "replacement"), &v_none())))), &v_none());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_group")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_replace_group", &[cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), cell_load(&v_group_value, "group_value"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    cell_store(&v_times, v_none());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_first")))) {
        cell_store(&v_times, v_int(1));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_times")))) {
            cell_store(&v_times, cell_load(&v_limit, "limit"));
        }
    }
    signal_return(py_call_method(&cell_load(&v_self, "self"), "_pattern_replace", &[cell_load(&v_pattern, "pattern"), cell_load(&v_text, "text"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line"), cell_load(&v_times, "times")], &py_kwargs(vec![(Some("last"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_last")))), (Some("nth"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pattern_replace_nth")))), { let v_limit = v_limit.clone(); move || cell_load(&v_limit, "limit") }, move || v_none()))])));
} })
})), ("_pattern_limit", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t208_bound = py_bind("_pattern_limit", &["name", "value", "label", "minimum", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t208_bound[0].clone());
let v_value = cell(t208_bound[1].clone());
let v_label = cell(t208_bound[2].clone());
let v_minimum = cell(t208_bound[3].clone());
let v_line = cell(t208_bound[4].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); let v_minimum = v_minimum.clone(); move || py_or(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_value, "value"), "is_integer", &[]))) }), { let v_value = v_value.clone(); let v_minimum = v_minimum.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_minimum, "minimum"))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は", &py_fstr_value(&cell_load(&v_minimum, "minimum"), 0, ""), " 以上の整数で書いてください"]))]));
}
return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_value, "value")]);
})), ("_check_pattern_group_shape", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t209_bound = py_bind("_check_pattern_group_shape", &["name", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t209_bound[0].clone());
let v_value = cell(t209_bound[1].clone());
let v_line = cell(t209_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
    if py_truthy(&cell_load(&v_value, "value")) {
        return v_none();
    }
} else {
    if py_truthy(&py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_and(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]))), { let v_value = v_value.clone(); move || py_call_method_no_kw(&cell_load(&v_value, "value"), "is_integer", &[]) }), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_value, "value"), &v_int(0))) }) })) {
        return v_none();
    }
}
py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のグループは 0 以上の整数か名前で書いてください"]))]));
})), ("_pattern_group_number", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t210_bound = py_bind("_pattern_group_number", &["pattern", "value", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t210_bound[0].clone());
let v_value = cell(t210_bound[1].clone());
let v_name = cell(t210_bound[2].clone());
let v_line = cell(t210_bound[3].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_value, "value")))) {
        return py_subscript(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_value, "value"));
    }
} else {
    if py_truthy(&py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); let v_pattern = v_pattern.clone(); move || v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_value, "value")]), &py_attr(&cell_load(&v_pattern, "pattern"), "groups"))) })) {
        return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_value, "value")]);
    }
}
py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に対応するグループがありません"]))]));
})), ("_compile_pattern", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t211_bound = py_bind("_compile_pattern", &["name", "value", "flag_values", "line", "end_anchor"], vec![v_bool(false)], &[], vec![], args, kwargs);
let v_name = cell(t211_bound[0].clone());
let v_value = cell(t211_bound[1].clone());
let v_flag_values = cell(t211_bound[2].clone());
let v_line = cell(t211_bound[3].clone());
let v_end_anchor = cell(t211_bound[4].clone());
let v_self = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_compiled = cell(v_unbound());
let v_error = cell(v_unbound());
let v_flag_text = cell(v_unbound());
let v_flags = cell(v_unbound());
let v_known = cell(v_unbound());
let v_position = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは文字列で書いてください"]))]));
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは空にできません"]))]));
}
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_value, "value")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_LIMIT"), "_PATTERN_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_LIMIT"), "_PATTERN_LIMIT"), 0, ""), " 文字までです"]))]));
}
cell_store(&v_flags, v_int(0));
if py_truthy(&cell_load(&v_flag_values, "flag_values")) {
    cell_store(&v_flag_text, py_subscript(&cell_load(&v_flag_values, "flag_values"), &v_int(0)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_flag_text, "flag_text"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定は文字列で書いてください"]))]));
    }
    cell_store(&v_known, py_dict_literal(vec![(Some(v_str("i")), py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "IGNORECASE")), (Some(v_str("m")), py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "MULTILINE")), (Some(v_str("s")), py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "DOTALL"))]));
    let t212_iter = py_iterate(&cell_load(&v_flag_text, "flag_text"));
    loop {
        let Some(t214_item) = py_iter_next(&t212_iter) else { break; };
        cell_store(&v_char, t214_item);
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_known, "known"), &cell_load(&v_char, "char"))))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定 '", &py_fstr_value(&cell_load(&v_char, "char"), 0, ""), "' は使えません（i / m / s だけです）"]))]));
        }
        if py_truthy(&py_bin_op("&", &cell_load(&v_flags, "flags"), &py_subscript(&cell_load(&v_known, "known"), &cell_load(&v_char, "char")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指定 '", &py_fstr_value(&cell_load(&v_char, "char"), 0, ""), "' が重なっています"]))]));
        }
        cell_store(&v_flags, py_aug_assign("|", &cell_load(&v_flags, "flags"), &py_subscript(&cell_load(&v_known, "known"), &cell_load(&v_char, "char"))));
    }
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_pattern_weight", &[cell_load(&v_value, "value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
let t216_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_compiled = v_compiled.clone(); let v_value = v_value.clone(); let v_flags = v_flags.clone(); move || {
    cell_store(&v_compiled, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "compile", &[cell_load(&v_value, "value"), cell_load(&v_flags, "flags")]));
} }));
match t216_result {
    Ok(()) => {}
    Err(t217_exc) => {
        let t217_exc = match t217_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t218_matched = false;
        if !t218_matched && py_exc_matches(&t217_exc, &py_attr(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "error")) {
            t218_matched = true;
            py_current_exc_push(t217_exc.clone());
            cell_store(&v_error, t217_exc.clone());
            let t219_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_position = v_position.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_position, py_bin_op("+", &py_or(&py_attr(&cell_load(&v_error, "error"), "pos"), move || v_int(0)), &v_int(1)));
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンが正しくありません（パターンの ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " 文字目付近: ", &py_fstr_value(&py_attr(&cell_load(&v_error, "error"), "msg"), 0, ""), "）"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t219_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t218_matched {
            py_raise_value(t217_exc);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_end_anchor, "end_anchor")))) {
    return cell_load(&v_compiled, "compiled");
}
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "compile", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_end_anchored_pattern", &[cell_load(&v_value, "value")]), cell_load(&v_flags, "flags")]);
})), ("_end_anchored_pattern", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t220_bound = py_bind("_end_anchored_pattern", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t220_bound[0].clone());
let v_char = cell(v_unbound());
let v_end = cell(v_unbound());
let v_flag_chars = cell(v_unbound());
let v_found = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_rest = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_prefix, v_str(""));
cell_store(&v_rest, cell_load(&v_value, "value"));
while py_truthy(&py_call_method_no_kw(&cell_load(&v_rest, "rest"), "startswith", &[v_str("(?#")])) {
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_rest, "rest"), "find", &[v_str(")")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
        break;
    }
    cell_store(&v_prefix, py_aug_assign("+", &cell_load(&v_prefix, "prefix"), &py_subscript(&cell_load(&v_rest, "rest"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })))));
    cell_store(&v_rest, py_subscript(&cell_load(&v_rest, "rest"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), stop: v_none(), step: v_none() }))));
}
cell_store(&v_flag_chars, v_list(vec![]));
while py_truthy(&v_bool(true)) {
    cell_store(&v_found, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match", &[v_str("\\(\\?([aiLmsux]+)\\)"), cell_load(&v_rest, "rest")]));
    if py_truthy(&v_bool(py_is(&cell_load(&v_found, "found"), &v_none()))) {
        break;
    }
    let t223_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[v_int(1)]));
    loop {
        let Some(t225_item) = py_iter_next(&t223_iter) else { break; };
        cell_store(&v_char, t225_item);
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_flag_chars, "flag_chars"), &cell_load(&v_char, "char"))))) {
            let _ = py_call_method_no_kw(&cell_load(&v_flag_chars, "flag_chars"), "append", &[cell_load(&v_char, "char")]);
        }
    }
    cell_store(&v_rest, py_subscript(&cell_load(&v_rest, "rest"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]), stop: v_none(), step: v_none() }))));
}
if py_truthy(&cell_load(&v_flag_chars, "flag_chars")) {
    cell_store(&v_rest, v_string(py_fstr(&["(?", &py_fstr_value(&py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_flag_chars, "flag_chars")]), 0, ""), ":", &py_fstr_value(&cell_load(&v_rest, "rest"), 0, ""), ")"])));
}
return v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix, "prefix"), 0, ""), "(?:", &py_fstr_value(&cell_load(&v_rest, "rest"), 0, ""), ")\\Z"]));
})), ("_check_pattern_weight", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t226_bound = py_bind("_check_pattern_weight", &["pattern", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t226_bound[0].clone());
let v_name = cell(t226_bound[1].clone());
let v_line = cell(t226_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stack, v_list(vec![v_list(vec![v_bool(false), v_bool(false)])]));
cell_store(&v_last_group, v_none());
cell_store(&v_quantified, v_bool(false));
cell_store(&v_position, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_pattern, "pattern")])))) {
    cell_store(&v_char, py_subscript(&cell_load(&v_pattern, "pattern"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\\")))) {
        cell_store(&v_following, py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))));
        if py_truthy(&py_and(&cell_load(&v_following, "following"), { let v_following = v_following.clone(); move || v_bool(py_contains(&v_str("123456789"), &cell_load(&v_following, "following"))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンでは後方参照（\\1 など）は使えません"]))]));
        }
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        continue;
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("[")))) {
        cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_skip_character_class", &[cell_load(&v_pattern, "pattern"), cell_load(&v_position, "position")]));
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        continue;
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("(")))) {
        let t228_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_pattern_group_open", &[cell_load(&v_pattern, "pattern"), cell_load(&v_position, "position"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), 2);
        cell_store(&v_position, t228_unpack[0].clone());
        cell_store(&v_opened, t228_unpack[1].clone());
        if py_truthy(&cell_load(&v_opened, "opened")) {
            let _ = py_call_method_no_kw(&cell_load(&v_stack, "stack"), "append", &[v_list(vec![v_bool(false), v_bool(false)])]);
        }
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        continue;
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str(")")))) {
        cell_store(&v_closed, py_cond(py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stack, "stack")]), &v_int(1)))), { let v_stack = v_stack.clone(); move || py_call_method_no_kw(&cell_load(&v_stack, "stack"), "pop", &[]) }, move || v_list(vec![v_bool(false), v_bool(false)])));
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0), &py_or(&py_subscript(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0)), { let v_closed = v_closed.clone(); move || py_subscript(&cell_load(&v_closed, "closed"), &v_int(0)) }));
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(1), &py_or(&py_subscript(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(1)), { let v_closed = v_closed.clone(); move || py_subscript(&cell_load(&v_closed, "closed"), &v_int(1)) }));
        cell_store(&v_last_group, cell_load(&v_closed, "closed"));
        cell_store(&v_quantified, v_bool(false));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        continue;
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("|")))) {
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(1), &v_bool(true));
        cell_store(&v_last_group, v_none());
        cell_store(&v_quantified, v_bool(false));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        continue;
    }
    if py_truthy(&v_bool(py_contains(&v_str("*+?"), &cell_load(&v_char, "char")))) {
        if py_truthy(&py_and(&cell_load(&v_quantified, "quantified"), { let v_char = v_char.clone(); move || v_bool(py_contains(&v_str("+?"), &cell_load(&v_char, "char"))) })) {
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
            continue;
        }
        if py_truthy(&v_bool(py_contains(&v_str("*+"), &cell_load(&v_char, "char")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_check_quantified_group", &[cell_load(&v_last_group, "last_group"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
        }
        py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0), &v_bool(true));
        cell_store(&v_quantified, v_bool(true));
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        continue;
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("{")))) {
        cell_store(&v_bounds, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match", &[v_str("\\{([0-9]*)(?:,([0-9]*))?\\}"), py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))]));
        if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_bounds, "bounds"), &v_none()))), { let v_bounds = v_bounds.clone(); move || py_or(&py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "group", &[v_int(1)]), { let v_bounds = v_bounds.clone(); move || py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "group", &[v_int(2)]) }) })) {
            let t229_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "groups", &[]));
            loop {
                let Some(t231_item) = py_iter_next(&t229_iter) else { break; };
                cell_store(&v_bound, t231_item);
                if py_truthy(&py_and(&cell_load(&v_bound, "bound"), { let v_bound = v_bound.clone(); move || v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_bound, "bound")]), &py_load_global(&g_get("_evaluator_pattern._PATTERN_REPEAT_LIMIT"), "_PATTERN_REPEAT_LIMIT"))) })) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンの繰り返し回数は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._PATTERN_REPEAT_LIMIT"), "_PATTERN_REPEAT_LIMIT"), 0, ""), " までです"]))]));
                }
            }
            cell_store(&v_upper, py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "group", &[v_int(2)]));
            if py_truthy(&v_bool(py_contains(&py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "group", &[v_int(0)]), &v_str(",")))) {
                cell_store(&v_repeats, py_cond(py_truthy(&cell_load(&v_upper, "upper")), { let v_upper = v_upper.clone(); move || py_call_no_kw(&py_builtin("int"), &[cell_load(&v_upper, "upper")]) }, move || v_none()));
            } else {
                cell_store(&v_repeats, py_call_no_kw(&py_builtin("int"), &[py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "group", &[v_int(1)])]));
            }
            if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_repeats, "repeats"), &v_none())), { let v_repeats = v_repeats.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_repeats, "repeats"), &v_int(1))) })) {
                let _ = py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_check_quantified_group", &[cell_load(&v_last_group, "last_group"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
            }
            py_set_item(&py_subscript(&cell_load(&v_stack, "stack"), &py_unary("-", &v_int(1))), &v_int(0), &v_bool(true));
            cell_store(&v_quantified, v_bool(true));
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "end", &[])));
            continue;
        }
    }
    cell_store(&v_last_group, v_none());
    cell_store(&v_quantified, v_bool(false));
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
}
v_none()
})), ("_check_quantified_group", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t232_bound = py_bind("_check_quantified_group", &["group", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_group = cell(t232_bound[0].clone());
let v_name = cell(t232_bound[1].clone());
let v_line = cell(t232_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_group, "group"), &v_none()))), { let v_group = v_group.clone(); move || py_or(&py_subscript(&cell_load(&v_group, "group"), &v_int(0)), { let v_group = v_group.clone(); move || py_subscript(&cell_load(&v_group, "group"), &v_int(1)) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンは重すぎるため使えません（2 回以上繰り返すグループの中に繰り返しや | は書けません）"]))]));
}
v_none()
})), ("_skip_character_class", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t233_bound = py_bind("_skip_character_class", &["pattern", "position"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t233_bound[0].clone());
let v_position = cell(t233_bound[1].clone());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), step: v_none() }))), &v_str("^")))) {
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
}
if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), step: v_none() }))), &v_str("]")))) {
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
}
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_pattern, "pattern")])))) {
    if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &cell_load(&v_position, "position")), &v_str("\\")))) {
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        continue;
    }
    if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_pattern, "pattern"), &cell_load(&v_position, "position")), &v_str("]")))) {
        return py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1));
    }
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
}
return cell_load(&v_position, "position");
})), ("_pattern_group_open", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t235_bound = py_bind("_pattern_group_open", &["pattern", "position", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t235_bound[0].clone());
let v_position = cell(t235_bound[1].clone());
let v_name = cell(t235_bound[2].clone());
let v_line = cell(t235_bound[3].clone());
let v_end = cell(v_unbound());
let v_flags_only = cell(v_unbound());
let v_label = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_scoped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_rest, py_subscript(&cell_load(&v_pattern, "pattern"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() }))));
let t236_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("(?="), v_str("先読み（(?=...)）")]), v_tuple(vec![v_str("(?!"), v_str("先読み（(?!...)）")]), v_tuple(vec![v_str("(?<="), v_str("後読み（(?<=...)）")]), v_tuple(vec![v_str("(?<!"), v_str("後読み（(?<!...)）")]), v_tuple(vec![v_str("(?P="), v_str("後方参照（(?P=...)）")]), v_tuple(vec![v_str("(?("), v_str("条件分岐（(?(...)...)）")])]));
loop {
    let Some(t238_item) = py_iter_next(&t236_iter) else { break; };
    let t239_unpack = py_unpack(&t238_item, 2);
    cell_store(&v_prefix, t239_unpack[0].clone());
    cell_store(&v_label, t239_unpack[1].clone());
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_rest, "rest"), "startswith", &[cell_load(&v_prefix, "prefix")])) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパターンでは", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は使えません"]))]));
    }
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_rest, "rest"), "startswith", &[v_str("(?#")])) {
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "find", &[v_str(")"), cell_load(&v_position, "position")]));
    return v_tuple(vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))), { let v_pattern = v_pattern.clone(); move || py_call_no_kw(&py_builtin("len"), &[cell_load(&v_pattern, "pattern")]) }, { let v_end = v_end.clone(); move || py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)) }), v_bool(false)]);
}
cell_store(&v_flags_only, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match", &[v_str("\\(\\?[aiLmsux-]+\\)"), cell_load(&v_rest, "rest")]));
if py_truthy(&v_bool((!py_is(&cell_load(&v_flags_only, "flags_only"), &v_none())))) {
    return v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &py_call_method_no_kw(&cell_load(&v_flags_only, "flags_only"), "end", &[])), v_bool(false)]);
}
let t240_iter = py_iterate(&v_tuple(vec![v_str("(?:"), v_str("(?>"), v_str("(?P<"), v_str("(?<")]));
loop {
    let Some(t242_item) = py_iter_next(&t240_iter) else { break; };
    cell_store(&v_prefix, t242_item);
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_rest, "rest"), "startswith", &[cell_load(&v_prefix, "prefix")])) {
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("(?P<"), v_str("(?<")]), &cell_load(&v_prefix, "prefix")))) {
            cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "find", &[v_str(">"), cell_load(&v_position, "position")]));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
                return v_tuple(vec![py_call_no_kw(&py_builtin("len"), &[cell_load(&v_pattern, "pattern")]), v_bool(true)]);
            }
            return v_tuple(vec![py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), v_bool(true)]);
        }
        return v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_prefix, "prefix")])), v_bool(true)]);
    }
}
cell_store(&v_scoped, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_pattern.re"), "re"), "match", &[v_str("\\(\\?[aiLmsux-]+:"), cell_load(&v_rest, "rest")]));
if py_truthy(&v_bool((!py_is(&cell_load(&v_scoped, "scoped"), &v_none())))) {
    return v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &py_call_method_no_kw(&cell_load(&v_scoped, "scoped"), "end", &[])), v_bool(true)]);
}
return v_tuple(vec![py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), v_bool(true)]);
})), ("_pattern_replace", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t243_bound = py_bind("_pattern_replace", &["pattern", "text", "replacement", "name", "line", "times", "last", "nth", "range_start", "range_end"], vec![v_none(), v_bool(false), v_none(), v_none(), v_none()], &[], vec![], args, kwargs);
let v_pattern = cell(t243_bound[0].clone());
let v_text = cell(t243_bound[1].clone());
let v_replacement = cell(t243_bound[2].clone());
let v_name = cell(t243_bound[3].clone());
let v_line = cell(t243_bound[4].clone());
let v_times = cell(t243_bound[5].clone());
let v_last = cell(t243_bound[6].clone());
let v_nth = cell(t243_bound[7].clone());
let v_range_start = cell(t243_bound[8].clone());
let v_range_end = cell(t243_bound[9].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_pieces, py_call_method_no_kw(&cell_load(&v_self, "self"), "_replacement_pieces", &[cell_load(&v_pattern, "pattern"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
if py_truthy(&cell_load(&v_last, "last")) {
    cell_store(&v_found_last, v_none());
    let t244_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t246_item) = py_iter_next(&t244_iter) else { break; };
        cell_store(&v_found, t246_item);
        cell_store(&v_found_last, cell_load(&v_found, "found"));
    }
    if py_truthy(&v_bool(py_is(&cell_load(&v_found_last, "found_last"), &v_none()))) {
        return cell_load(&v_text, "text");
    }
    cell_store(&v_result_text, py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_method_no_kw(&cell_load(&v_found_last, "found_last"), "start", &[]), step: v_none() }))), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_expanded_replacement", &[cell_load(&v_found_last, "found_last"), cell_load(&v_pieces, "pieces")])), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_method_no_kw(&cell_load(&v_found_last, "found_last"), "end", &[]), stop: v_none(), step: v_none() })))));
    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result_text, "result_text")]), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
    }
    return cell_load(&v_result_text, "result_text");
}
cell_store(&v_result, v_list(vec![]));
cell_store(&v_total, v_int(0));
cell_store(&v_last, v_int(0));
cell_store(&v_done, v_int(0));
let t247_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
loop {
    let Some(t249_item) = py_iter_next(&t247_iter) else { break; };
    cell_store(&v_found, t249_item);
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_times, "times"), &v_none()))), { let v_done = v_done.clone(); let v_times = v_times.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_done, "done"), &cell_load(&v_times, "times"))) })) {
        break;
    }
    cell_store(&v_done, py_aug_assign("+", &cell_load(&v_done, "done"), &v_int(1)));
    cell_store(&v_selected, v_bool(true));
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_nth, "nth"), &v_none()))), { let v_done = v_done.clone(); let v_nth = v_nth.clone(); move || v_bool((!py_eq(&cell_load(&v_done, "done"), &cell_load(&v_nth, "nth")))) })) {
        cell_store(&v_selected, v_bool(false));
    }
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_range_start, "range_start"), &v_none()))), { let v_range_start = v_range_start.clone(); let v_done = v_done.clone(); let v_range_end = v_range_end.clone(); move || v_bool(!py_truthy(&{
    let t250_cmp = cell_load(&v_range_start, "range_start");
    let mut t251_cmp_result = true;
    let t252_cmp = if t251_cmp_result { cell_load(&v_done, "done") } else { v_none() };
    if t251_cmp_result && !py_compare_op("<=", &t250_cmp, &t252_cmp) { t251_cmp_result = false; }
    let t253_cmp = if t251_cmp_result { py_or(&cell_load(&v_range_end, "range_end"), { let v_done = v_done.clone(); move || cell_load(&v_done, "done") }) } else { v_none() };
    if t251_cmp_result && !py_compare_op("<=", &t252_cmp, &t253_cmp) { t251_cmp_result = false; }
    v_bool(t251_cmp_result)
})) })) {
        cell_store(&v_selected, v_bool(false));
    }
    cell_store(&v_chunk, py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: py_call_method_no_kw(&cell_load(&v_found, "found"), "start", &[]), step: v_none() }))), &py_cond(py_truthy(&cell_load(&v_selected, "selected")), { let v_self = v_self.clone(); let v_found = v_found.clone(); let v_pieces = v_pieces.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_expanded_replacement", &[cell_load(&v_found, "found"), cell_load(&v_pieces, "pieces")]) }, { let v_found = v_found.clone(); move || py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[]) })));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_chunk, "chunk")])));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_chunk, "chunk")]);
    cell_store(&v_last, py_call_method_no_kw(&cell_load(&v_found, "found"), "end", &[]));
}
cell_store(&v_tail, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() }))));
if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_tail, "tail")])), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_tail, "tail")]);
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]);
})), ("_pattern_replace_group", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t254_bound = py_bind("_pattern_replace_group", &["pattern", "text", "group_value", "replacement", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t254_bound[0].clone());
let v_text = cell(t254_bound[1].clone());
let v_group_value = cell(t254_bound[2].clone());
let v_replacement = cell(t254_bound[3].clone());
let v_name = cell(t254_bound[4].clone());
let v_line = cell(t254_bound[5].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_group_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_group_number", &[cell_load(&v_pattern, "pattern"), cell_load(&v_group_value, "group_value"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
cell_store(&v_pieces, py_call_method_no_kw(&cell_load(&v_self, "self"), "_replacement_pieces", &[cell_load(&v_pattern, "pattern"), cell_load(&v_replacement, "replacement"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
cell_store(&v_result, v_list(vec![]));
cell_store(&v_total, v_int(0));
cell_store(&v_last, v_int(0));
let t255_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_pattern, "pattern"), "finditer", &[cell_load(&v_text, "text")]));
loop {
    let Some(t257_item) = py_iter_next(&t255_iter) else { break; };
    cell_store(&v_found, t257_item);
    let t258_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_found, "found"), "span", &[cell_load(&v_group_number, "group_number")]), 2);
    cell_store(&v_start, t258_unpack[0].clone());
    cell_store(&v_end, t258_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_start, "start"), &py_unary("-", &v_int(1))))) {
        continue;
    }
    cell_store(&v_chunk, py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_expanded_replacement", &[cell_load(&v_found, "found"), cell_load(&v_pieces, "pieces")])));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_chunk, "chunk")])));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_chunk, "chunk")]);
    cell_store(&v_last, cell_load(&v_end, "end"));
}
cell_store(&v_tail, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_last, "last"), stop: v_none(), step: v_none() }))));
if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_tail, "tail")])), &py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_pattern._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_tail, "tail")]);
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]);
})), ("_expanded_replacement", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t259_bound = py_bind("_expanded_replacement", &["found", "pieces"], vec![], &[], vec![], args, kwargs);
let v_found = cell(t259_bound[0].clone());
let v_pieces = cell(t259_bound[1].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&v_str(""), "join", &[{ let v_pieces = v_pieces.clone(); let v_found = v_found.clone(); {
    let v_piece = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_pieces, "pieces")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t260_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_piece = v_piece.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t260_pull = t260_pull.clone(); let v_pieces = v_pieces.clone(); let v_found = v_found.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t261_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t261_item) = t261_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_piece, t261_item);
                return Some(py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_piece, "piece"), py_builtin("str")])), { let v_piece = v_piece.clone(); move || cell_load(&v_piece, "piece") }, { let v_found = v_found.clone(); let v_piece = v_piece.clone(); move || py_or(&py_call_method_no_kw(&cell_load(&v_found, "found"), "group", &[cell_load(&v_piece, "piece")]), move || v_str("")) }));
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
})), ("_replacement_pieces", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t262_bound = py_bind("_replacement_pieces", &["pattern", "replacement", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_pattern = cell(t262_bound[0].clone());
let v_replacement = cell(t262_bound[1].clone());
let v_name = cell(t262_bound[2].clone());
let v_line = cell(t262_bound[3].clone());
let v_char = cell(v_unbound());
let v_end = cell(v_unbound());
let v_following = cell(v_unbound());
let v_key = cell(v_unbound());
let v_number = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_position = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_pieces, v_list(vec![]));
cell_store(&v_position, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_replacement, "replacement")])))) {
    cell_store(&v_char, py_subscript(&cell_load(&v_replacement, "replacement"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_char, "char"), &v_str("$"))))) {
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[cell_load(&v_char, "char")]);
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        continue;
    }
    cell_store(&v_following, py_subscript(&cell_load(&v_replacement, "replacement"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_following, "following"), &v_str("$")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[v_str("$")]);
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        continue;
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_following, "following"), &v_str("{")))) {
        cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_replacement, "replacement"), "find", &[v_str("}"), py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の ${...} が閉じていません"]))]));
        }
        cell_store(&v_key, py_subscript(&cell_load(&v_replacement, "replacement"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), stop: cell_load(&v_end, "end"), step: v_none() }))));
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_key, "key"), "isascii", &[]), { let v_key = v_key.clone(); move || py_call_method_no_kw(&cell_load(&v_key, "key"), "isdigit", &[]) })) {
            cell_store(&v_number, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_key, "key")]), &v_int(9)))), { let v_key = v_key.clone(); move || py_call_no_kw(&py_builtin("int"), &[cell_load(&v_key, "key")]) }, move || py_unary("-", &v_int(1))));
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_number, "number"), &v_int(0))), { let v_number = v_number.clone(); let v_pattern = v_pattern.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &py_attr(&cell_load(&v_pattern, "pattern"), "groups"))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の ${", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "} に対応するグループがありません"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[cell_load(&v_number, "number")]);
        } else {
            if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_key, "key")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_attr(&cell_load(&v_pattern, "pattern"), "groupindex"), &cell_load(&v_key, "key"))]);
            } else {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の ${", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "} に対応するグループがありません"]))]));
            }
        }
        cell_store(&v_position, py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)));
        continue;
    }
    if py_truthy(&py_and(&cell_load(&v_following, "following"), { let v_following = v_following.clone(); move || v_bool(py_contains(&v_str("0123456789"), &cell_load(&v_following, "following"))) })) {
        cell_store(&v_number, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_following, "following")]));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &py_attr(&cell_load(&v_pattern, "pattern"), "groups")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列の $", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " に対応するグループがありません"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[cell_load(&v_number, "number")]);
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
        continue;
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_pattern.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の置き換える文字列では $ の後ろに数字か {名前} か $ を書いてください"]))]));
}
return cell_load(&v_pieces, "pieces");
}))], t1_class_vars.clone());
    g_set("_evaluator_pattern._PatternMixin", t264_class);
}
