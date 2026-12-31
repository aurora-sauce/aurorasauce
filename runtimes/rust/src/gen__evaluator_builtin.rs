// 📌 生成コード: src/asl/_evaluator_builtin.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_builtin() {
    g_set("_evaluator_builtin.re", py_module_of("re"));
    g_set("_evaluator_builtin.unicodedata", py_module_of("unicodedata"));
    g_set("_evaluator_builtin._BUILTIN_ARITY", py_load_global(&g_get("_evaluator_arity._BUILTIN_ARITY"), "_BUILTIN_ARITY"));
    g_set("_evaluator_builtin._COLLECTION_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._COLLECTION_BUILTINS"), "_COLLECTION_BUILTINS"));
    g_set("_evaluator_builtin._DATE_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._DATE_BUILTINS"), "_DATE_BUILTINS"));
    g_set("_evaluator_builtin._ENCODING_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._ENCODING_BUILTINS"), "_ENCODING_BUILTINS"));
    g_set("_evaluator_builtin._FILE_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._FILE_BUILTINS"), "_FILE_BUILTINS"));
    g_set("_evaluator_builtin._LIST_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._LIST_BUILTINS"), "_LIST_BUILTINS"));
    g_set("_evaluator_builtin._PATTERN_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._PATTERN_BUILTINS"), "_PATTERN_BUILTINS"));
    g_set("_evaluator_builtin._RANDOM_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._RANDOM_BUILTINS"), "_RANDOM_BUILTINS"));
    g_set("_evaluator_builtin._STATISTICS_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._STATISTICS_BUILTINS"), "_STATISTICS_BUILTINS"));
    g_set("_evaluator_builtin._TYPE_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._TYPE_BUILTINS"), "_TYPE_BUILTINS"));
    g_set("_evaluator_builtin._TEXT_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"));
    g_set("_evaluator_builtin.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_builtin.Environment", py_load_global(&g_get("_evaluator_common.Environment"), "Environment"));
    g_set("_evaluator_builtin.CallExpr", py_load_global(&g_get("ast.CallExpr"), "CallExpr"));
    g_set("_evaluator_builtin._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t341_class = py_make_class("_BuiltinMixin", vec![], vec![("_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_builtin", &["call", "env"], vec![], &[], vec![], args, kwargs);
let v_call = cell(t2_bound[0].clone());
let v_env = cell(t2_bound[1].clone());
let v_self = cell(self_value.clone());
let v_after = cell(v_unbound());
let v_allowed = cell(v_unbound());
let v_arity = cell(v_unbound());
let v_base = cell(v_unbound());
let v_before = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_candidate = cell(v_unbound());
let v_candidates = cell(v_unbound());
let v_char = cell(v_unbound());
let v_chars = cell(v_unbound());
let v_checked = cell(v_unbound());
let v_code = cell(v_unbound());
let v_count = cell(v_unbound());
let v_counts = cell(v_unbound());
let v_current = cell(v_unbound());
let v_decomposed = cell(v_unbound());
let v_end = cell(v_unbound());
let v_expected = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_fill = cell(v_unbound());
let v_form = cell(v_unbound());
let v_found = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_items = cell(v_unbound());
let v_keep = cell(v_unbound());
let v_kept = cell(v_unbound());
let v_kept_chars = cell(v_unbound());
let v_kept_words = cell(v_unbound());
let v_key = cell(v_unbound());
let v_label = cell(v_unbound());
let v_left = cell(v_unbound());
let v_length = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_letters = cell(v_unbound());
let v_line = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_low = cell(v_unbound());
let v_marker = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_matches = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_minimum = cell(v_unbound());
let v_name = cell(v_unbound());
let v_new = cell(v_unbound());
let v_number = cell(v_unbound());
let v_old = cell(v_unbound());
let v_order = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_char = cell(v_unbound());
let v_padding = cell(v_unbound());
let v_pairs = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_position = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_removed = cell(v_unbound());
let v_replaced = cell(v_unbound());
let v_replacement = cell(v_unbound());
let v_result = cell(v_unbound());
let v_result_length = cell(v_unbound());
let v_result_parts = cell(v_unbound());
let v_row = cell(v_unbound());
let v_seen = cell(v_unbound());
let v_seen_chars = cell(v_unbound());
let v_seen_words = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_sentence = cell(v_unbound());
let v_sentences = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_shortest = cell(v_unbound());
let v_size = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_squeezed = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_step = cell(v_unbound());
let v_stripped = cell(v_unbound());
let v_suffix = cell(v_unbound());
let v_tail = cell(v_unbound());
let v_target = cell(v_unbound());
let v_targets = cell(v_unbound());
let v_text = cell(v_unbound());
let v_times = cell(v_unbound());
let v_unique = cell(v_unbound());
let v_upper_next = cell(v_unbound());
let v_values = cell(v_unbound());
let v_vowels = cell(v_unbound());
let v_width = cell(v_unbound());
let v_word = cell(v_unbound());
let v_words = cell(v_unbound());
py_run_func({ let v_after = v_after.clone(); let v_allowed = v_allowed.clone(); let v_arity = v_arity.clone(); let v_base = v_base.clone(); let v_before = v_before.clone(); let v_bound = v_bound.clone(); let v_call = v_call.clone(); let v_candidate = v_candidate.clone(); let v_candidates = v_candidates.clone(); let v_char = v_char.clone(); let v_chars = v_chars.clone(); let v_checked = v_checked.clone(); let v_code = v_code.clone(); let v_count = v_count.clone(); let v_counts = v_counts.clone(); let v_current = v_current.clone(); let v_decomposed = v_decomposed.clone(); let v_end = v_end.clone(); let v_env = v_env.clone(); let v_expected = v_expected.clone(); let v_extra = v_extra.clone(); let v_fill = v_fill.clone(); let v_form = v_form.clone(); let v_found = v_found.clone(); let v_high = v_high.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_items = v_items.clone(); let v_keep = v_keep.clone(); let v_kept = v_kept.clone(); let v_kept_chars = v_kept_chars.clone(); let v_kept_words = v_kept_words.clone(); let v_key = v_key.clone(); let v_label = v_label.clone(); let v_left = v_left.clone(); let v_length = v_length.clone(); let v_lengths = v_lengths.clone(); let v_letters = v_letters.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_low = v_low.clone(); let v_marker = v_marker.clone(); let v_matched = v_matched.clone(); let v_matches = v_matches.clone(); let v_middle = v_middle.clone(); let v_minimum = v_minimum.clone(); let v_name = v_name.clone(); let v_new = v_new.clone(); let v_number = v_number.clone(); let v_old = v_old.clone(); let v_order = v_order.clone(); let v_other = v_other.clone(); let v_other_char = v_other_char.clone(); let v_padding = v_padding.clone(); let v_pairs = v_pairs.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_position = v_position.clone(); let v_positions = v_positions.clone(); let v_prefix = v_prefix.clone(); let v_previous = v_previous.clone(); let v_removed = v_removed.clone(); let v_replaced = v_replaced.clone(); let v_replacement = v_replacement.clone(); let v_result = v_result.clone(); let v_result_length = v_result_length.clone(); let v_result_parts = v_result_parts.clone(); let v_row = v_row.clone(); let v_seen = v_seen.clone(); let v_seen_chars = v_seen_chars.clone(); let v_seen_words = v_seen_words.clone(); let v_segment = v_segment.clone(); let v_self = v_self.clone(); let v_sentence = v_sentence.clone(); let v_sentences = v_sentences.clone(); let v_separator = v_separator.clone(); let v_shift = v_shift.clone(); let v_shortest = v_shortest.clone(); let v_size = v_size.clone(); let v_sizes = v_sizes.clone(); let v_squeezed = v_squeezed.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_step = v_step.clone(); let v_stripped = v_stripped.clone(); let v_suffix = v_suffix.clone(); let v_tail = v_tail.clone(); let v_target = v_target.clone(); let v_targets = v_targets.clone(); let v_text = v_text.clone(); let v_times = v_times.clone(); let v_unique = v_unique.clone(); let v_upper_next = v_upper_next.clone(); let v_values = v_values.clone(); let v_vowels = v_vowels.clone(); let v_width = v_width.clone(); let v_word = v_word.clone(); let v_words = v_words.clone(); move || {
    cell_store(&v_arity, py_subscript(&py_load_global(&g_get("_evaluator_builtin._BUILTIN_ARITY"), "_BUILTIN_ARITY"), &py_attr(&cell_load(&v_call, "call"), "name")));
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_arity, "arity"), py_builtin("str")]), { let v_arity = v_arity.clone(); move || py_call_method_no_kw(&cell_load(&v_arity, "arity"), "endswith", &[v_str("+")]) })) {
        cell_store(&v_minimum, py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_arity, "arity"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() })))]));
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_call, "call"), "arguments")]), &cell_load(&v_minimum, "minimum")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), " の引数は ", &py_fstr_value(&cell_load(&v_minimum, "minimum"), 0, ""), " 個以上ですが、", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_call, "call"), "arguments")]), 0, ""), " 個渡されています"]))]));
        }
    } else {
        cell_store(&v_allowed, py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_arity, "arity"), py_builtin("tuple")])), { let v_arity = v_arity.clone(); move || cell_load(&v_arity, "arity") }, { let v_arity = v_arity.clone(); move || v_tuple(vec![cell_load(&v_arity, "arity")]) }));
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_allowed, "allowed"), &py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_call, "call"), "arguments")])))) {
            cell_store(&v_expected, py_call_method_no_kw(&v_str(" 個か "), "join", &[{ let v_allowed = v_allowed.clone(); {
    let v_count = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_allowed, "allowed")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t3_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_count = v_count.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t3_pull = t3_pull.clone(); let v_allowed = v_allowed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t4_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t4_item) = t4_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_count, t4_item);
                return Some(py_call_no_kw(&py_builtin("str"), &[cell_load(&v_count, "count")]));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), " の引数は ", &py_fstr_value(&cell_load(&v_expected, "expected"), 0, ""), " 個ですが、", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_call, "call"), "arguments")]), 0, ""), " 個渡されています"]))]));
        }
    }
    cell_store(&v_values, { let v_call = v_call.clone(); let v_self = v_self.clone(); let v_env = v_env.clone(); {
    let v_argument = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t5_iter = py_iterate(&py_attr(&cell_load(&v_call, "call"), "arguments"));
    loop {
        let Some(t6_item) = py_iter_next(&t5_iter) else { break; };
        cell_store(&v_argument, t6_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[cell_load(&v_argument, "argument"), cell_load(&v_env, "env")]));
    }
    v_list(items)
} });
    cell_store(&v_line, py_attr(&cell_load(&v_call, "call"), "line"));
    cell_store(&v_name, py_attr(&cell_load(&v_call, "call"), "name"));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("args")))) {
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_attr(&cell_load(&v_self, "self"), "_arguments")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("env"), v_str("has_env")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_env_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wait")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_wait_builtin", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._TYPE_BUILTINS"), "_TYPE_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_type_builtin", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_builtin", &[cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), v_tuple(vec![py_builtin("list"), py_builtin("str"), py_builtin("dict")])])) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(0))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count に渡せるのはリストか文字列か辞書だけです"]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys"), v_str("values"), v_str("has"), v_str("remove")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys")))) {
            signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "keys", &[])]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("values")))) {
            signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[])]));
        }
        cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has")))) {
            signal_return(v_bool(py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))));
        }
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_target, "target")]), 0, "")]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_target, "target"), "pop", &[cell_load(&v_key, "key")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("push"), v_str("pop")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("push")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_target, "target"), "append", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1))]);
            signal_return(cell_load(&v_target, "target"));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストから pop はできません"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_target, "target"), "pop", &[]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._FILE_BUILTINS"), "_FILE_BUILTINS"), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("read_file"), v_str("read_lines"), v_str("write_file"), v_str("append_file"), v_str("write_lines"), v_str("append_lines"), v_str("append_line")]), &cell_load(&v_name, "name")))) {
            signal_return(cell_load(&v_result, "result"));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_normalize_path_result", &[cell_load(&v_result, "result")]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._LIST_BUILTINS"), "_LIST_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._STATISTICS_BUILTINS"), "_STATISTICS_BUILTINS"), &cell_load(&v_name, "name")))) {
        let t8_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); move || {
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_statistics_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
} }));
        match t8_result {
            Ok(()) => {}
            Err(t9_exc) => {
                let t9_exc = match t9_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t10_matched = false;
                if !t10_matched && py_exc_matches(&t9_exc, &py_builtin("OverflowError")) {
                    t10_matched = true;
                    py_current_exc_push(t9_exc.clone());
                    let t11_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t11_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t10_matched {
                    py_raise_value(t9_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._COLLECTION_BUILTINS"), "_COLLECTION_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_collection_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("parse_json"), v_str("to_json"), v_str("is_valid_json"), v_str("format_json"), v_str("minify_json"), v_str("to_json_pretty"), v_str("parse_json_lines"), v_str("to_json_lines"), v_str("is_valid_json_lines"), v_str("sort_json"), v_str("to_json_sorted"), v_str("json_keys")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("parse_csv"), v_str("to_csv"), v_str("parse_csv_records"), v_str("to_csv_records"), v_str("is_valid_csv"), v_str("csv_header"), v_str("csv_shape")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_json"), v_str("json_to_csv"), v_str("parse_query_string"), v_str("to_query_string"), v_str("parse_key_values"), v_str("to_key_values"), v_str("parse_markdown_table"), v_str("to_markdown_table"), v_str("is_valid_query_string"), v_str("is_valid_key_values"), v_str("is_valid_markdown_table"), v_str("parse_ini"), v_str("to_ini"), v_str("is_valid_ini"), v_str("json_lines_to_json"), v_str("json_to_json_lines"), v_str("csv_to_markdown_table"), v_str("markdown_table_to_csv"), v_str("format_csv"), v_str("sort_csv"), v_str("json_depth"), v_str("parse_toml"), v_str("to_toml"), v_str("is_valid_toml"), v_str("ini_to_json"), v_str("json_to_ini"), v_str("key_values_to_json"), v_str("json_to_key_values"), v_str("format_ini"), v_str("sort_ini"), v_str("sort_key_values"), v_str("format_query_string"), v_str("csv_column"), v_str("markdown_table_shape"), v_str("toml_to_json"), v_str("json_to_toml"), v_str("format_toml"), v_str("sort_toml"), v_str("query_string_to_json"), v_str("json_to_query_string"), v_str("markdown_table_to_json"), v_str("json_to_markdown_table"), v_str("format_markdown_table"), v_str("sort_markdown_table"), v_str("markdown_table_column"), v_str("transpose_csv"), v_str("reverse_csv_rows"), v_str("ini_to_toml"), v_str("toml_to_ini"), v_str("query_string_to_key_values"), v_str("key_values_to_query_string"), v_str("format_key_values"), v_str("format_json_lines"), v_str("sort_json_lines"), v_str("transpose_markdown_table"), v_str("reverse_markdown_table_rows"), v_str("reverse_csv_columns"), v_str("count_csv_rows"), v_str("count_markdown_table_rows"), v_str("ini_sections"), v_str("csv_to_json_lines"), v_str("json_lines_to_csv"), v_str("markdown_table_to_json_lines"), v_str("json_lines_to_markdown_table"), v_str("ini_to_csv"), v_str("csv_to_ini"), v_str("reverse_json_lines"), v_str("reverse_key_values"), v_str("reverse_query_string"), v_str("count_json_lines"), v_str("count_ini_keys"), v_str("ini_key_counts"), v_str("toml_keys"), v_str("key_values_to_csv"), v_str("csv_to_key_values"), v_str("query_string_to_csv"), v_str("csv_to_query_string"), v_str("ini_to_json_lines"), v_str("json_lines_to_ini"), v_str("json_lines_keys"), v_str("markdown_table_header"), v_str("count_csv_columns"), v_str("count_markdown_table_columns"), v_str("count_ini_sections"), v_str("count_toml_keys"), v_str("toml_sections"), v_str("key_values_to_json_lines"), v_str("json_lines_to_key_values"), v_str("query_string_to_json_lines"), v_str("json_lines_to_query_string"), v_str("toml_to_csv"), v_str("csv_to_toml"), v_str("query_string_keys"), v_str("key_values_keys"), v_str("toml_section_keys"), v_str("json_lines_values"), v_str("count_query_string_pairs"), v_str("count_key_values"), v_str("count_toml_sections"), v_str("ini_to_markdown_table"), v_str("markdown_table_to_ini"), v_str("toml_to_markdown_table"), v_str("markdown_table_to_toml"), v_str("key_values_to_markdown_table"), v_str("markdown_table_to_key_values"), v_str("query_string_to_markdown_table"), v_str("markdown_table_to_query_string"), v_str("toml_to_json_lines"), v_str("json_lines_to_toml"), v_str("ini_section_keys"), v_str("toml_key_counts"), v_str("count_toml_entries"), v_str("key_values_to_toml"), v_str("toml_to_key_values"), v_str("query_string_to_toml"), v_str("toml_to_query_string"), v_str("ini_section_values"), v_str("toml_section_values"), v_str("query_string_values"), v_str("key_values_values"), v_str("first_third_json_lines"), v_str("middle_third_json_lines"), v_str("last_third_json_lines"), v_str("reverse_sort_range_json_lines"), v_str("adjacent_json_line_length_differences")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_data_format_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._PATTERN_BUILTINS"), "_PATTERN_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_pattern_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._ENCODING_BUILTINS"), "_ENCODING_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_encoding_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._DATE_BUILTINS"), "_DATE_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_date_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("floor"), v_str("ceil"), v_str("trunc"), v_str("round"), v_str("abs"), v_str("min"), v_str("max"), v_str("sqrt"), v_str("power"), v_str("divide_trunc"), v_str("sign"), v_str("clamp"), v_str("between"), v_str("lerp"), v_str("inverse_lerp"), v_str("map_range"), v_str("gcd"), v_str("lcm"), v_str("is_even"), v_str("is_odd"), v_str("round_to"), v_str("factorial"), v_str("is_prime"), v_str("divisors"), v_str("prime_factors"), v_str("digit_sum"), v_str("digit_count"), v_str("is_multiple_of"), v_str("is_coprime"), v_str("percent_of"), v_str("percent_change"), v_str("increase_by_percent"), v_str("decrease_by_percent"), v_str("is_perfect_square"), v_str("is_perfect_cube"), v_str("integer_sqrt"), v_str("next_prime"), v_str("prev_prime"), v_str("prime_count"), v_str("to_base"), v_str("from_base"), v_str("digits_of"), v_str("from_digits"), v_str("simplify_fraction"), v_str("percent_to_fraction"), v_str("compound_percent"), v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference"), v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum"), v_str("mobius_function"), v_str("liouville_function"), v_str("integer_log2"), v_str("bit_count"), v_str("bit_length"), v_str("trailing_zeros"), v_str("one_bit_ratio"), v_str("percent_point_change"), v_str("percent_to_ratio"), v_str("remaining_percent"), v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions"), v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion"), v_str("is_heptadecagonal_number"), v_str("is_octadecagonal_number"), v_str("is_composite_number"), v_str("heptadecagonal_number"), v_str("octadecagonal_number"), v_str("octagonal_pyramidal_number"), v_str("narayana_number"), v_str("recaman_number"), v_str("ratio_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_ratio"), v_str("percent_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_percent"), v_str("fraction_to_parts_per_quadrillion"), v_str("is_nonadecagonal_number"), v_str("is_icosagonal_number"), v_str("is_powerful_number"), v_str("nonadecagonal_number"), v_str("icosagonal_number"), v_str("nonagonal_pyramidal_number"), v_str("hofstadter_q_number"), v_str("integer_partition_number"), v_str("ratio_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_ratio"), v_str("percent_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_percent"), v_str("fraction_to_parts_per_quintillion"), v_str("is_henicosagonal_number"), v_str("is_docosagonal_number"), v_str("is_kaprekar_number"), v_str("henicosagonal_number"), v_str("docosagonal_number"), v_str("decagonal_pyramidal_number"), v_str("derangement_number"), v_str("euler_up_down_number"), v_str("ratio_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_ratio"), v_str("percent_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_percent"), v_str("fraction_to_parts_per_sextillion"), v_str("pi"), v_str("e"), v_str("tau"), v_str("sin"), v_str("cos"), v_str("tan"), v_str("asin"), v_str("acos"), v_str("atan"), v_str("atan2"), v_str("hypot"), v_str("degrees"), v_str("radians"), v_str("exp"), v_str("log"), v_str("log10"), v_str("log2")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._RANDOM_BUILTINS"), "_RANDOM_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("number")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("text")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("join")))) {
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_separator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_separator, "separator"), "join", &[{ let v_items = v_items.clone(); let v_self = v_self.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t12_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t12_pull = t12_pull.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t13_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t13_item) = t13_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t13_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_item, "item")]));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("join_lines")))) {
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        let t14_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_items, "items")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t16_item) = py_iter_next(&t14_iter) else { break; };
            let t17_unpack = py_unpack(&t16_item, 2);
            cell_store(&v_index, t17_unpack[0].clone());
            cell_store(&v_item, t17_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("str")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": join_lines の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))]));
            }
            if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\n"))), { let v_item = v_item.clone(); move || v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\r"))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": join_lines の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目に改行は入れられません"]))]));
            }
        }
        cell_store(&v_result, py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_items, "items")]));
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": join_lines の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains"))), { let v_values = v_values.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("list")]) })) {
        signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_values = v_values.clone(); let v_self = v_self.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_values, "values"), &v_int(0))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t18_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t18_pull = t18_pull.clone(); let v_values = v_values.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t19_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t19_item) = t19_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t19_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])]));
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
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains"))), { let v_values = v_values.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("str")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": contains に渡せるのは文字列かリストだけです"]))]));
    }
    cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("upper")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "upper", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lower")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "lower", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains")))) {
        cell_store(&v_part, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(v_bool(py_contains(&cell_load(&v_text, "text"), &cell_load(&v_part, "part"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace")))) {
        cell_store(&v_old, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_new, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_old, "old")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace の探す文字列は空にできません"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "replace", &[cell_load(&v_old, "old"), cell_load(&v_new, "new")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice")))) {
        cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_slice_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("開始位置")]));
        cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_slice_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), v_str("終了位置")]));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の開始位置は終了位置以下で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), 0, ""), " 文字です）"]))]));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("repeat_text")))) {
        cell_store(&v_times, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_times, "times"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_text の回数は 0 以上で書いてください"]))]));
        }
        if py_truthy(&py_and(&cell_load(&v_text, "text"), { let v_times = v_times.clone(); let v_text = v_text.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_times, "times"), &py_bin_op("//", &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_text の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(py_bin_op("*", &cell_load(&v_text, "text"), &cell_load(&v_times, "times")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pad_left"), v_str("pad_right"), v_str("pad_center")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_width, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("幅")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_width, "width"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の幅は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_width, "width"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の幅は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))]));
        }
        cell_store(&v_fill, v_str(" "));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))) {
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の埋める文字は文字列で書いてください"]))]));
            }
            cell_store(&v_fill, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_fill, "fill")]), &v_int(1)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の埋める文字は 1 文字で書いてください"]))]));
            }
        }
        cell_store(&v_padding, py_bin_op("-", &cell_load(&v_width, "width"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_padding, "padding"), &v_int(0)))) {
            signal_return(cell_load(&v_text, "text"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pad_left")))) {
            signal_return(py_bin_op("+", &py_bin_op("*", &cell_load(&v_fill, "fill"), &cell_load(&v_padding, "padding")), &cell_load(&v_text, "text")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pad_right")))) {
            signal_return(py_bin_op("+", &cell_load(&v_text, "text"), &py_bin_op("*", &cell_load(&v_fill, "fill"), &cell_load(&v_padding, "padding"))));
        }
        cell_store(&v_left, py_bin_op("//", &cell_load(&v_padding, "padding"), &v_int(2)));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fill, "fill"), &cell_load(&v_left, "left")), &cell_load(&v_text, "text")), &py_bin_op("*", &cell_load(&v_fill, "fill"), &py_bin_op("-", &cell_load(&v_padding, "padding"), &cell_load(&v_left, "left")))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_lines")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("starts_with"), v_str("ends_with")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("starts_with")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[cell_load(&v_part, "part")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "endswith", &[cell_load(&v_part, "part")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_text"), v_str("find_text")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_part, "part")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の探す文字列は空にできません"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_text")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "count", &[cell_load(&v_part, "part")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "find", &[cell_load(&v_part, "part")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_text"), v_str("drop_text")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("文字数")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字数は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_text")))) {
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_words")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wrap_text")))) {
        cell_store(&v_width, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("幅")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_width, "width"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_text の幅は 1 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_width, "width"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_text の幅は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_wrap_text", &[cell_load(&v_text, "text"), cell_load(&v_width, "width")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_lines")))) {
        signal_return(py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words")))) {
        signal_return(py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("find_last_text")))) {
        cell_store(&v_part, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_part, "part")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": find_last_text の探す文字列は空にできません"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "rfind", &[cell_load(&v_part, "part")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_times")))) {
        cell_store(&v_old, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_new, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_times, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_old, "old")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_times の探す文字列は空にできません"]))]));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_times, "times"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_times の回数は 0 以上で書いてください"]))]));
        }
        cell_store(&v_replaced, py_call_no_kw(&py_builtin("min"), &[cell_load(&v_times, "times"), py_call_method_no_kw(&cell_load(&v_text, "text"), "count", &[cell_load(&v_old, "old")])]));
        cell_store(&v_result_length, py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_bin_op("*", &cell_load(&v_replaced, "replaced"), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_new, "new")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_old, "old")])))));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_times の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "replace", &[cell_load(&v_old, "old"), cell_load(&v_new, "new"), cell_load(&v_times, "times")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_prefix"), v_str("remove_suffix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_prefix")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "removeprefix", &[cell_load(&v_part, "part")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "removesuffix", &[cell_load(&v_part, "part")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_left")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "lstrip", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_right")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "rstrip", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indent_lines")))) {
        cell_store(&v_prefix, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_prefix, "prefix"), &v_str("\n"))), { let v_prefix = v_prefix.clone(); move || v_bool(py_contains(&cell_load(&v_prefix, "prefix"), &v_str("\r"))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": indent_lines の行頭に付ける文字列に改行は入れられません"]))]));
        }
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        cell_store(&v_result, py_call_method_no_kw(&v_str("\n"), "join", &[{ let v_lines = v_lines.clone(); let v_prefix = v_prefix.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t20_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t20_pull = t20_pull.clone(); let v_lines = v_lines.clone(); let v_prefix = v_prefix.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t21_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t21_item) = t21_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t21_item);
                return Some(py_cond(py_truthy(&cell_load(&v_entry, "entry")), { let v_prefix = v_prefix.clone(); let v_entry = v_entry.clone(); move || py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_entry, "entry")) }, { let v_entry = v_entry.clone(); move || cell_load(&v_entry, "entry") }));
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
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": indent_lines の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dedent_lines")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_dedent_lines", &[cell_load(&v_text, "text")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("number_lines")))) {
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        cell_store(&v_result, py_call_method_no_kw(&v_str("\n"), "join", &[{ let v_lines = v_lines.clone(); {
    let v_entry = cell(v_unbound());
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_lines, "lines")], &py_kwargs(vec![(Some("start"), v_int(1))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t22_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t22_pull = t22_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t23_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t23_item) = t23_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t24_unpack = py_unpack(&t23_item, 2);
                cell_store(&v_index, t24_unpack[0].clone());
                cell_store(&v_entry, t24_unpack[1].clone());
                return Some(py_cond(py_truthy(&cell_load(&v_entry, "entry")), { let v_index = v_index.clone(); let v_entry = v_entry.clone(); move || v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), ". ", &py_fstr_value(&cell_load(&v_entry, "entry"), 0, "")])) }, { let v_index = v_index.clone(); move || v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), "."])) }));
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
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": number_lines の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_blank"), v_str("is_digits"), v_str("is_letters"), v_str("is_palindrome")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_blank")))) {
            signal_return(v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_digits")))) {
            signal_return(py_and(&py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_text, "text")]), { let v_text = v_text.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t25_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t25_pull = t25_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t26_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t26_item) = t26_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t26_item);
                return Some(v_bool(py_eq(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category", &[cell_load(&v_char, "char")]), &v_str("Nd"))));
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
} }]) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_letters")))) {
            signal_return(py_and(&py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_text, "text")]), { let v_text = v_text.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t27_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t27_pull = t27_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t28_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t28_item) = t28_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t28_item);
                return Some(py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category", &[cell_load(&v_char, "char")]), "startswith", &[v_str("L")]));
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
} }]) }));
        }
        signal_return(v_bool(py_eq(&cell_load(&v_text, "text"), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("capitalize_text")))) {
        signal_return(py_bin_op("+", &py_call_method_no_kw(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper", &[]), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("title_case")))) {
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.re"), "re"), "split", &[v_str("(\\s+)"), cell_load(&v_text, "text")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t29_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t29_pull = t29_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t30_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t30_item) = t30_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t30_item);
                return Some(py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_part, "part"), "isspace", &[])), { let v_part = v_part.clone(); move || cell_load(&v_part, "part") }, { let v_part = v_part.clone(); move || py_bin_op("+", &py_call_method_no_kw(&py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower", &[])) }));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_case")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "swapcase", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_text")))) {
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("collapse_spaces")))) {
        signal_return(py_call_method_no_kw(&v_str(" "), "join", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("truncate_text")))) {
        cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("文字数")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": truncate_text の文字数は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_length, "length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": truncate_text の文字数は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))]));
        }
        cell_store(&v_marker, v_str("…"));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))) {
            cell_store(&v_marker, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        if py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &cell_load(&v_length, "length")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_marker, "marker")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": truncate_text の文字数は省略記号の長さ以上で書いてください"]))]));
        }
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("-", &cell_load(&v_length, "length"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_marker, "marker")])), step: v_none() }))), &cell_load(&v_marker, "marker")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ensure_prefix"), v_str("ensure_suffix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ensure_prefix")))) {
            cell_store(&v_result, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[cell_load(&v_part, "part")])), { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }, { let v_part = v_part.clone(); let v_text = v_text.clone(); move || py_bin_op("+", &cell_load(&v_part, "part"), &cell_load(&v_text, "text")) }));
        } else {
            cell_store(&v_result, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "endswith", &[cell_load(&v_part, "part")])), { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }, { let v_text = v_text.clone(); let v_part = v_part.clone(); move || py_bin_op("+", &cell_load(&v_text, "text"), &cell_load(&v_part, "part")) }));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("snake_case"), v_str("camel_case"), v_str("kebab_case")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_self, "self"), "_case_words", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("snake_case")))) {
            signal_return(py_call_method_no_kw(&v_str("_"), "join", &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t31_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t31_pull = t31_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t32_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t32_item) = t32_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t32_item);
                return Some(py_call_method_no_kw(&cell_load(&v_word, "word"), "lower", &[]));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kebab_case")))) {
            signal_return(py_call_method_no_kw(&v_str("-"), "join", &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t33_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t33_pull = t33_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t34_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t34_item) = t34_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t34_item);
                return Some(py_call_method_no_kw(&cell_load(&v_word, "word"), "lower", &[]));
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
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            signal_return(v_str(""));
        }
        signal_return(py_bin_op("+", &py_call_method_no_kw(&py_subscript(&cell_load(&v_words, "words"), &v_int(0)), "lower", &[]), &py_call_method_no_kw(&v_str(""), "join", &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t35_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t35_pull = t35_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t36_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t36_item) = t36_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t36_item);
                return Some(py_bin_op("+", &py_call_method_no_kw(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower", &[])));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("normalize_text")))) {
        cell_store(&v_form, v_str("NFC"));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
            cell_store(&v_form, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
            if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("NFC"), v_str("NFD"), v_str("NFKC"), v_str("NFKD")]), &cell_load(&v_form, "form")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": normalize_text の形式は \"NFC\" / \"NFD\" / \"NFKC\" / \"NFKD\" のどれかで書いてください"]))]));
            }
        }
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "normalize", &[cell_load(&v_form, "form"), cell_load(&v_text, "text")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("strip_accents")))) {
        cell_store(&v_decomposed, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "normalize", &[v_str("NFKD"), cell_load(&v_text, "text")]));
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "normalize", &[v_str("NFC"), py_call_method_no_kw(&v_str(""), "join", &[{ let v_decomposed = v_decomposed.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_decomposed, "decomposed")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t37_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t37_pull = t37_pull.clone(); let v_decomposed = v_decomposed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t38_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t38_item) = t38_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t38_item);
                if !(py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category", &[cell_load(&v_char, "char")]), &v_str("Mn"))))) { continue; }
                return Some(cell_load(&v_char, "char"));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("squeeze_chars")))) {
        cell_store(&v_targets, v_none());
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
            cell_store(&v_targets, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_targets, "targets")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": squeeze_chars の対象文字は空にできません"]))]));
            }
        }
        cell_store(&v_squeezed, v_list(vec![]));
        let t39_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t41_item) = py_iter_next(&t39_iter) else { break; };
            cell_store(&v_char, t41_item);
            if py_truthy(&py_and(&cell_load(&v_squeezed, "squeezed"), { let v_squeezed = v_squeezed.clone(); let v_char = v_char.clone(); let v_targets = v_targets.clone(); move || py_and(&v_bool(py_eq(&py_subscript(&cell_load(&v_squeezed, "squeezed"), &py_unary("-", &v_int(1))), &cell_load(&v_char, "char"))), { let v_targets = v_targets.clone(); let v_char = v_char.clone(); move || py_or(&v_bool(py_is(&cell_load(&v_targets, "targets"), &v_none())), { let v_char = v_char.clone(); let v_targets = v_targets.clone(); move || v_bool(py_contains(&cell_load(&v_targets, "targets"), &cell_load(&v_char, "char"))) }) }) })) {
                continue;
            }
            let _ = py_call_method_no_kw(&cell_load(&v_squeezed, "squeezed"), "append", &[cell_load(&v_char, "char")]);
        }
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_squeezed, "squeezed")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate_text")))) {
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回す文字数")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        cell_store(&v_shift, py_bin_op("%", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])));
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_chunks")))) {
        cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("塊の文字数")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_chunks の塊の文字数は 1 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_chunks の塊の文字数は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))]));
        }
        signal_return({ let v_text = v_text.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t42_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), cell_load(&v_size, "size")]));
    loop {
        let Some(t43_item) = py_iter_next(&t42_iter) else { break; };
        cell_store(&v_start, t43_item);
        items.push(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() }))));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_sentences")))) {
        cell_store(&v_sentences, v_list(vec![]));
        cell_store(&v_start, v_int(0));
        let t44_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_text, "text")]));
        loop {
            let Some(t46_item) = py_iter_next(&t44_iter) else { break; };
            let t47_unpack = py_unpack(&t46_item, 2);
            cell_store(&v_index, t47_unpack[0].clone());
            cell_store(&v_char, t47_unpack[1].clone());
            if py_truthy(&v_bool(!py_contains(&v_str("。！？.!?"), &cell_load(&v_char, "char")))) {
                continue;
            }
            if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("."))), { let v_index = v_index.clone(); let v_text = v_text.clone(); move || py_and(&{
    let t48_cmp = v_int(0);
    let mut t49_cmp_result = true;
    let t50_cmp = if t49_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t49_cmp_result && !py_compare_op("<", &t48_cmp, &t50_cmp) { t49_cmp_result = false; }
    let t51_cmp = if t49_cmp_result { py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &v_int(1)) } else { v_none() };
    if t49_cmp_result && !py_compare_op("<", &t50_cmp, &t51_cmp) { t49_cmp_result = false; }
    v_bool(t49_cmp_result)
}, { let v_text = v_text.clone(); let v_index = v_index.clone(); move || py_and(&py_call_method_no_kw(&py_subscript(&cell_load(&v_text, "text"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "isdigit", &[]), { let v_text = v_text.clone(); let v_index = v_index.clone(); move || py_call_method_no_kw(&py_subscript(&cell_load(&v_text, "text"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), "isdigit", &[]) }) }) })) {
                continue;
            }
            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("。"), v_str("！"), v_str("？"), v_str("."), v_str("!"), v_str("?")]), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(2)), step: v_none() })))))) {
                continue;
            }
            cell_store(&v_sentence, py_call_method_no_kw(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), step: v_none() }))), "strip", &[]));
            if py_truthy(&cell_load(&v_sentence, "sentence")) {
                let _ = py_call_method_no_kw(&cell_load(&v_sentences, "sentences"), "append", &[cell_load(&v_sentence, "sentence")]);
            }
            cell_store(&v_start, py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)));
        }
        cell_store(&v_tail, py_call_method_no_kw(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() }))), "strip", &[]));
        if py_truthy(&cell_load(&v_tail, "tail")) {
            let _ = py_call_method_no_kw(&cell_load(&v_sentences, "sentences"), "append", &[cell_load(&v_tail, "tail")]);
        }
        signal_return(cell_load(&v_sentences, "sentences"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("partition_text"), v_str("rpartition_text")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_separator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_separator, "separator")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切りは空にできません"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("partition_text")))) {
            let t52_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_text, "text"), "partition", &[cell_load(&v_separator, "separator")]), 3);
            cell_store(&v_before, t52_unpack[0].clone());
            cell_store(&v_found, t52_unpack[1].clone());
            cell_store(&v_after, t52_unpack[2].clone());
        } else {
            let t53_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_text, "text"), "rpartition", &[cell_load(&v_separator, "separator")]), 3);
            cell_store(&v_before, t53_unpack[0].clone());
            cell_store(&v_found, t53_unpack[1].clone());
            cell_store(&v_after, t53_unpack[2].clone());
        }
        signal_return(v_list(vec![cell_load(&v_before, "before"), cell_load(&v_found, "found"), cell_load(&v_after, "after")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_ascii")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "isascii", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pascal_case"), v_str("constant_case")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_self, "self"), "_case_words", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("constant_case")))) {
            signal_return(py_call_method_no_kw(&v_str("_"), "join", &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t54_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t54_pull = t54_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t55_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t55_item) = t55_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t55_item);
                return Some(py_call_method_no_kw(&cell_load(&v_word, "word"), "upper", &[]));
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
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t56_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t56_pull = t56_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t57_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t57_item) = t57_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t57_item);
                return Some(py_bin_op("+", &py_call_method_no_kw(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower", &[])));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sentence_case")))) {
        cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_stripped, "stripped")))) {
            signal_return(v_str(""));
        }
        signal_return(py_bin_op("+", &py_call_method_no_kw(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower", &[])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("initials")))) {
        cell_store(&v_separator, v_str(""));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
            cell_store(&v_separator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_separator, "separator"), "join", &[{ let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t58_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t58_pull = t58_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t59_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t59_item) = t59_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t59_item);
                return Some(py_call_method_no_kw(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper", &[]));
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
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": initials の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_word"), v_str("last_word"), v_str("longest_word"), v_str("shortest_word")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_word")))) {
            signal_return(py_subscript(&cell_load(&v_words, "words"), &v_int(0)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("last_word")))) {
            signal_return(py_subscript(&cell_load(&v_words, "words"), &py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_word")))) {
            signal_return(py_call(&py_builtin("max"), &[cell_load(&v_words, "words")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
        }
        signal_return(py_call(&py_builtin("min"), &[cell_load(&v_words, "words")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("char_counts")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t60_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t62_item) = py_iter_next(&t60_iter) else { break; };
            cell_store(&v_char, t62_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_char, "char"), v_int(0)]), &v_int(1)));
        }
        signal_return(cell_load(&v_counts, "counts"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("most_common_char")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": most_common_char は空の文字列には使えません"]))]));
        }
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t63_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t65_item) = py_iter_next(&t63_iter) else { break; };
            cell_store(&v_char, t65_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_char, "char"), v_int(0)]), &v_int(1)));
        }
        signal_return(py_call(&py_builtin("max"), &[cell_load(&v_counts, "counts")], &py_kwargs(vec![(Some("key"), { let v_counts = v_counts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t66_bound = py_bind("<lambda>", &["char"], vec![], &[], vec![], args, kwargs);
let v_char = cell(t66_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"));
}) })])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("edit_distance")))) {
        cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": edit_distance は長さの積が ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までの文字列に使えます"]))]));
        }
        cell_store(&v_previous, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), &v_int(1))])]));
        let t67_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_text, "text")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
            let t70_unpack = py_unpack(&t69_item, 2);
            cell_store(&v_index, t70_unpack[0].clone());
            cell_store(&v_char, t70_unpack[1].clone());
            cell_store(&v_current, v_list(vec![cell_load(&v_index, "index")]));
            let t71_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_other, "other")], &py_kwargs(vec![(Some("start"), v_int(1))])));
            loop {
                let Some(t73_item) = py_iter_next(&t71_iter) else { break; };
                let t74_unpack = py_unpack(&t73_item, 2);
                cell_store(&v_position, t74_unpack[0].clone());
                cell_store(&v_other_char, t74_unpack[1].clone());
                let _ = py_call_method_no_kw(&cell_load(&v_current, "current"), "append", &[py_call_no_kw(&py_builtin("min"), &[py_bin_op("+", &py_subscript(&cell_load(&v_previous, "previous"), &cell_load(&v_position, "position")), &v_int(1)), py_bin_op("+", &py_subscript(&cell_load(&v_current, "current"), &py_bin_op("-", &cell_load(&v_position, "position"), &v_int(1))), &v_int(1)), py_bin_op("+", &py_subscript(&cell_load(&v_previous, "previous"), &py_bin_op("-", &cell_load(&v_position, "position"), &v_int(1))), &v_bool(!py_eq(&cell_load(&v_char, "char"), &cell_load(&v_other_char, "other_char"))))])]);
            }
            cell_store(&v_previous, cell_load(&v_current, "current"));
        }
        signal_return(py_subscript(&cell_load(&v_previous, "previous"), &py_unary("-", &v_int(1))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("contains_any"), v_str("contains_all")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_parts, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_checked, v_list(vec![]));
        let t75_iter = py_iterate(&cell_load(&v_parts, "parts"));
        loop {
            let Some(t77_item) = py_iter_next(&t75_iter) else { break; };
            cell_store(&v_part, t77_item);
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_part, "part"), py_builtin("str")]))), { let v_part = v_part.clone(); move || v_bool(!py_truthy(&cell_load(&v_part, "part"))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_checked, "checked"), "append", &[cell_load(&v_part, "part")]);
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains_any")))) {
            signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t78_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t78_pull = t78_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t79_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t79_item) = t79_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t79_item);
                return Some(v_bool(py_contains(&cell_load(&v_text, "text"), &cell_load(&v_part, "part"))));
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
        signal_return(py_call_no_kw(&py_builtin("all"), &[{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t80_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t80_pull = t80_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t81_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t81_item) = t81_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t81_item);
                return Some(v_bool(py_contains(&cell_load(&v_text, "text"), &cell_load(&v_part, "part"))));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("dot_case"), v_str("train_case")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_self, "self"), "_case_words", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dot_case")))) {
            signal_return(py_call_method_no_kw(&v_str("."), "join", &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t82_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t82_pull = t82_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t83_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t83_item) = t83_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t83_item);
                return Some(py_call_method_no_kw(&cell_load(&v_word, "word"), "lower", &[]));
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
        signal_return(py_call_method_no_kw(&v_str("-"), "join", &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t84_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t84_pull = t84_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t85_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t85_item) = t85_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t85_item);
                return Some(py_bin_op("+", &py_call_method_no_kw(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper", &[]), &py_call_method_no_kw(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower", &[])));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_words"), v_str("sort_words")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_words")))) {
            signal_return(py_call_method_no_kw(&v_str(" "), "join", &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_words, "words")])]));
        }
        signal_return(py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_words, "words")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nth_word")))) {
        cell_store(&v_number, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("何番目か")]));
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t86_cmp = v_int(1);
    let mut t87_cmp_result = true;
    let t88_cmp = if t87_cmp_result { cell_load(&v_number, "number") } else { v_none() };
    if t87_cmp_result && !py_compare_op("<=", &t86_cmp, &t88_cmp) { t87_cmp_result = false; }
    let t89_cmp = if t87_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]) } else { v_none() };
    if t87_cmp_result && !py_compare_op("<=", &t88_cmp, &t89_cmp) { t87_cmp_result = false; }
    v_bool(t87_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_word の何番目かは 1 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]), 0, ""), " までで書いてください"]))]));
        }
        signal_return(py_subscript(&cell_load(&v_words, "words"), &py_bin_op("-", &cell_load(&v_number, "number"), &v_int(1))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_line"), v_str("last_line")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
            signal_return(v_str(""));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_line")))), { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &v_int(0)) }, { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("word_counts"), v_str("most_common_word")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t90_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        loop {
            let Some(t92_item) = py_iter_next(&t90_iter) else { break; };
            cell_store(&v_word, t92_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_word, "word"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_word, "word"), v_int(0)]), &v_int(1)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("word_counts")))) {
            signal_return(cell_load(&v_counts, "counts"));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_counts, "counts")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": most_common_word は単語の無い文字列には使えません"]))]));
        }
        signal_return(py_call(&py_builtin("max"), &[cell_load(&v_counts, "counts")], &py_kwargs(vec![(Some("key"), { let v_counts = v_counts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t93_bound = py_bind("<lambda>", &["word"], vec![], &[], vec![], args, kwargs);
let v_word = cell(t93_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_word, "word"));
}) })])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("least_common_char")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": least_common_char は空の文字列には使えません"]))]));
        }
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t94_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t96_item) = py_iter_next(&t94_iter) else { break; };
            cell_store(&v_char, t96_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_char, "char"), v_int(0)]), &v_int(1)));
        }
        signal_return(py_call(&py_builtin("min"), &[cell_load(&v_counts, "counts")], &py_kwargs(vec![(Some("key"), { let v_counts = v_counts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t97_bound = py_bind("<lambda>", &["char"], vec![], &[], vec![], args, kwargs);
let v_char = cell(t97_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"));
}) })])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_word_length")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": average_word_length は単語の無い文字列には使えません"]))]));
        }
        signal_return(py_bin_op("/", &py_call_no_kw(&py_builtin("sum"), &[{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t98_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t98_pull = t98_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t99_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t99_item) = t99_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t99_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_anagram")))) {
        cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(v_bool(py_eq(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_text, "text")]), &py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_other, "other")]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hamming_distance")))) {
        cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hamming_distance は同じ文字数の文字列同士で書いてください"]))]));
        }
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_text = v_text.clone(); let v_other = v_other.clone(); {
    let v_char = cell(v_unbound());
    let v_other_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_text, "text"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t100_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let v_other_char = v_other_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t100_pull = t100_pull.clone(); let v_text = v_text.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t101_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t101_item) = t101_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t102_unpack = py_unpack(&t101_item, 2);
                cell_store(&v_char, t102_unpack[0].clone());
                cell_store(&v_other_char, t102_unpack[1].clone());
                if !(py_truthy(&v_bool(!py_eq(&cell_load(&v_char, "char"), &cell_load(&v_other_char, "other_char"))))) { continue; }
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("starts_with_any"), v_str("ends_with_any")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_parts, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_checked, v_list(vec![]));
        let t103_iter = py_iterate(&cell_load(&v_parts, "parts"));
        loop {
            let Some(t105_item) = py_iter_next(&t103_iter) else { break; };
            cell_store(&v_part, t105_item);
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_part, "part"), py_builtin("str")]))), { let v_part = v_part.clone(); move || v_bool(!py_truthy(&cell_load(&v_part, "part"))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_checked, "checked"), "append", &[cell_load(&v_part, "part")]);
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("starts_with_any")))) {
            signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t106_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t106_pull = t106_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t107_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t107_item) = t107_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t107_item);
                return Some(py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[cell_load(&v_part, "part")]));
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
        signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t108_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t108_pull = t108_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t109_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t109_item) = t109_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t109_item);
                return Some(py_call_method_no_kw(&cell_load(&v_text, "text"), "endswith", &[cell_load(&v_part, "part")]));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_unique_char"), v_str("last_unique_char")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t110_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t112_item) = py_iter_next(&t110_iter) else { break; };
            cell_store(&v_char, t112_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_char, "char"), v_int(0)]), &v_int(1)));
        }
        cell_store(&v_unique, { let v_text = v_text.clone(); let v_counts = v_counts.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t113_iter = py_iterate(&cell_load(&v_text, "text"));
    loop {
        let Some(t114_item) = py_iter_next(&t113_iter) else { break; };
        cell_store(&v_char, t114_item);
        if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char")), &v_int(1)))) {
            items.push(cell_load(&v_char, "char"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_unique, "unique")))) {
            signal_return(v_str(""));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_unique_char")))), { let v_unique = v_unique.clone(); move || py_subscript(&cell_load(&v_unique, "unique"), &v_int(0)) }, { let v_unique = v_unique.clone(); move || py_subscript(&cell_load(&v_unique, "unique"), &py_unary("-", &v_int(1))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("alternating_case")))) {
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_upper_next, v_bool(false));
        let t115_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t117_item) = py_iter_next(&t115_iter) else { break; };
            cell_store(&v_char, t117_item);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isalpha", &[])) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_cond(py_truthy(&cell_load(&v_upper_next, "upper_next")), { let v_char = v_char.clone(); move || py_call_method_no_kw(&cell_load(&v_char, "char"), "upper", &[]) }, { let v_char = v_char.clone(); move || py_call_method_no_kw(&cell_load(&v_char, "char"), "lower", &[]) })]);
                cell_store(&v_upper_next, v_bool(!py_truthy(&cell_load(&v_upper_next, "upper_next"))));
            } else {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_char, "char")]);
            }
        }
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rot13_text"), v_str("caesar_shift")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_shift, v_int(13));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("caesar_shift")))) {
            cell_store(&v_shift, py_bin_op("%", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]), &v_int(26)));
        }
        cell_store(&v_result, v_list(vec![]));
        let t118_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t120_item) = py_iter_next(&t118_iter) else { break; };
            cell_store(&v_char, t120_item);
            if py_truthy(&{
    let t121_cmp = v_str("a");
    let mut t122_cmp_result = true;
    let t123_cmp = if t122_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t122_cmp_result && !py_compare_op("<=", &t121_cmp, &t123_cmp) { t122_cmp_result = false; }
    let t124_cmp = if t122_cmp_result { v_str("z") } else { v_none() };
    if t122_cmp_result && !py_compare_op("<=", &t123_cmp, &t124_cmp) { t122_cmp_result = false; }
    v_bool(t122_cmp_result)
}) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_no_kw(&py_builtin("chr"), &[py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &py_call_no_kw(&py_builtin("ord"), &[v_str("a")])), &cell_load(&v_shift, "shift")), &v_int(26)), &py_call_no_kw(&py_builtin("ord"), &[v_str("a")]))])]);
            } else {
                if py_truthy(&{
    let t125_cmp = v_str("A");
    let mut t126_cmp_result = true;
    let t127_cmp = if t126_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t126_cmp_result && !py_compare_op("<=", &t125_cmp, &t127_cmp) { t126_cmp_result = false; }
    let t128_cmp = if t126_cmp_result { v_str("Z") } else { v_none() };
    if t126_cmp_result && !py_compare_op("<=", &t127_cmp, &t128_cmp) { t126_cmp_result = false; }
    v_bool(t126_cmp_result)
}) {
                    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_no_kw(&py_builtin("chr"), &[py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &py_call_no_kw(&py_builtin("ord"), &[v_str("A")])), &cell_load(&v_shift, "shift")), &v_int(26)), &py_call_no_kw(&py_builtin("ord"), &[v_str("A")]))])]);
                } else {
                    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_char, "char")]);
                }
            }
        }
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mask_text")))) {
        cell_store(&v_keep, v_int(1));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
            cell_store(&v_keep, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("残す文字数")]));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_keep, "keep"), &v_int(0)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": mask_text の残す文字数は 0 以上で書いてください"]))]));
            }
        }
        if py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_bin_op("*", &cell_load(&v_keep, "keep"), &v_int(2))))) {
            signal_return(py_bin_op("*", &v_str("*"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_keep, "keep"), &v_int(0)))) {
            signal_return(py_bin_op("*", &v_str("*"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_keep, "keep"), step: v_none() }))), &py_bin_op("*", &v_str("*"), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_bin_op("*", &cell_load(&v_keep, "keep"), &v_int(2))))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_keep, "keep")), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_empty_lines"), v_str("sort_lines"), v_str("unique_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_empty_lines")))) {
            cell_store(&v_lines, { let v_lines = v_lines.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t129_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t130_item) = py_iter_next(&t129_iter) else { break; };
        cell_store(&v_row, t130_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_row, "row"), "strip", &[])) {
            items.push(cell_load(&v_row, "row"));
        }
    }
    v_list(items)
} });
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_lines")))) {
                cell_store(&v_lines, py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_lines, "lines")]));
            } else {
                cell_store(&v_seen, py_call_no_kw(&py_builtin("set"), &[]));
                cell_store(&v_kept, v_list(vec![]));
                let t131_iter = py_iterate(&cell_load(&v_lines, "lines"));
                loop {
                    let Some(t133_item) = py_iter_next(&t131_iter) else { break; };
                    cell_store(&v_row, t133_item);
                    if py_truthy(&v_bool(!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_row, "row")))) {
                        let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_row, "row")]);
                        let _ = py_call_method_no_kw(&cell_load(&v_kept, "kept"), "append", &[cell_load(&v_row, "row")]);
                    }
                }
                cell_store(&v_lines, cell_load(&v_kept, "kept"));
            }
        }
        signal_return(py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_lines, "lines")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pangram")))) {
        cell_store(&v_letters, { let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t134_iter = py_iterate(&cell_load(&v_text, "text"));
    loop {
        let Some(t135_item) = py_iter_next(&t134_iter) else { break; };
        cell_store(&v_char, t135_item);
        if py_truthy(&py_and(&{
    let t136_cmp = v_str("a");
    let mut t137_cmp_result = true;
    let t138_cmp = if t137_cmp_result { py_call_method_no_kw(&cell_load(&v_char, "char"), "lower", &[]) } else { v_none() };
    if t137_cmp_result && !py_compare_op("<=", &t136_cmp, &t138_cmp) { t137_cmp_result = false; }
    let t139_cmp = if t137_cmp_result { v_str("z") } else { v_none() };
    if t137_cmp_result && !py_compare_op("<=", &t138_cmp, &t139_cmp) { t137_cmp_result = false; }
    v_bool(t137_cmp_result)
}, { let v_char = v_char.clone(); move || py_call_method_no_kw(&cell_load(&v_char, "char"), "isascii", &[]) })) {
            items.push(py_call_method_no_kw(&cell_load(&v_char, "char"), "lower", &[]));
        }
    }
    py_to_set(&items)
} });
        signal_return(v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_letters, "letters")]), &v_int(26))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_isogram")))) {
        cell_store(&v_letters, { let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t140_iter = py_iterate(&cell_load(&v_text, "text"));
    loop {
        let Some(t141_item) = py_iter_next(&t140_iter) else { break; };
        cell_store(&v_char, t141_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isalpha", &[])) {
            items.push(py_call_method_no_kw(&cell_load(&v_char, "char"), "lower", &[]));
        }
    }
    v_list(items)
} });
        signal_return(v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_letters, "letters")]), &py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_letters, "letters")])]))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("find_any"), v_str("find_last_any"), v_str("count_any"), v_str("replace_any"), v_str("remove_any"), v_str("split_any")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_candidates, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_candidates", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_matches, py_call_method_no_kw(&cell_load(&v_self, "self"), "_find_any_matches", &[cell_load(&v_text, "text"), cell_load(&v_candidates, "candidates")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("find_any")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_subscript(&py_subscript(&cell_load(&v_matches, "matches"), &v_int(0)), &v_int(0)) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("find_last_any")))) {
            cell_store(&v_positions, { let v_text = v_text.clone(); let v_candidates = v_candidates.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t142_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])]));
    loop {
        let Some(t143_item) = py_iter_next(&t142_iter) else { break; };
        cell_store(&v_index, t143_item);
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_candidates = v_candidates.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); {
    let v_candidate = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_candidates, "candidates")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t144_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_candidate = v_candidate.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t144_pull = t144_pull.clone(); let v_candidates = v_candidates.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t145_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t145_item) = t145_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_candidate, t145_item);
                return Some(py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[cell_load(&v_candidate, "candidate"), cell_load(&v_index, "index")]));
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
} }])) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} });
            signal_return(py_cond(py_truthy(&cell_load(&v_positions, "positions")), { let v_positions = v_positions.clone(); move || py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_any")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matches, "matches")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_any")))) {
            cell_store(&v_parts, v_list(vec![]));
            cell_store(&v_start, v_int(0));
            let t146_iter = py_iterate(&cell_load(&v_matches, "matches"));
            loop {
                let Some(t148_item) = py_iter_next(&t146_iter) else { break; };
                let t149_unpack = py_unpack(&t148_item, 2);
                cell_store(&v_index, t149_unpack[0].clone());
                cell_store(&v_candidate, t149_unpack[1].clone());
                let _ = py_call_method_no_kw(&cell_load(&v_parts, "parts"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_index, "index"), step: v_none() })))]);
                cell_store(&v_start, py_bin_op("+", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_candidate, "candidate")])));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_parts, "parts"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))]);
            signal_return(cell_load(&v_parts, "parts"));
        }
        cell_store(&v_replacement, v_str(""));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_any")))) {
            cell_store(&v_replacement, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        cell_store(&v_result_parts, v_list(vec![]));
        cell_store(&v_result_length, v_int(0));
        cell_store(&v_start, v_int(0));
        let t150_iter = py_iterate(&cell_load(&v_matches, "matches"));
        loop {
            let Some(t152_item) = py_iter_next(&t150_iter) else { break; };
            let t153_unpack = py_unpack(&t152_item, 2);
            cell_store(&v_index, t153_unpack[0].clone());
            cell_store(&v_candidate, t153_unpack[1].clone());
            let _ = py_call_method_no_kw(&cell_load(&v_result_parts, "result_parts"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_index, "index"), step: v_none() })))]);
            let _ = py_call_method_no_kw(&cell_load(&v_result_parts, "result_parts"), "append", &[cell_load(&v_replacement, "replacement")]);
            cell_store(&v_result_length, py_aug_assign("+", &cell_load(&v_result_length, "result_length"), &py_bin_op("+", &py_bin_op("-", &cell_load(&v_index, "index"), &cell_load(&v_start, "start")), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_replacement, "replacement")]))));
            cell_store(&v_start, py_bin_op("+", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_candidate, "candidate")])));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result_parts, "result_parts"), "append", &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))]);
        cell_store(&v_result_length, py_aug_assign("+", &cell_load(&v_result_length, "result_length"), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &cell_load(&v_start, "start"))));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result_parts, "result_parts")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trim_chars"), v_str("trim_left_chars"), v_str("trim_right_chars")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_chars, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_chars, "chars")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_chars")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[cell_load(&v_chars, "chars")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_left_chars")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "lstrip", &[cell_load(&v_chars, "chars")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "rstrip", &[cell_load(&v_chars, "chars")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hiragana_to_katakana"), v_str("katakana_to_hiragana")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, v_list(vec![]));
        let t154_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t156_item) = py_iter_next(&t154_iter) else { break; };
            cell_store(&v_char, t156_item);
            cell_store(&v_code, py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]));
            if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hiragana_to_katakana"))), { let v_code = v_code.clone(); move || py_or(&{
    let t161_cmp = v_int(12353);
    let mut t162_cmp_result = true;
    let t163_cmp = if t162_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t162_cmp_result && !py_compare_op("<=", &t161_cmp, &t163_cmp) { t162_cmp_result = false; }
    let t164_cmp = if t162_cmp_result { v_int(12438) } else { v_none() };
    if t162_cmp_result && !py_compare_op("<=", &t163_cmp, &t164_cmp) { t162_cmp_result = false; }
    v_bool(t162_cmp_result)
}, { let v_code = v_code.clone(); move || {
    let t157_cmp = v_int(12445);
    let mut t158_cmp_result = true;
    let t159_cmp = if t158_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t158_cmp_result && !py_compare_op("<=", &t157_cmp, &t159_cmp) { t158_cmp_result = false; }
    let t160_cmp = if t158_cmp_result { v_int(12447) } else { v_none() };
    if t158_cmp_result && !py_compare_op("<=", &t159_cmp, &t160_cmp) { t158_cmp_result = false; }
    v_bool(t158_cmp_result)
} }) })) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_no_kw(&py_builtin("chr"), &[py_bin_op("+", &cell_load(&v_code, "code"), &v_int(96))])]);
            } else {
                if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("katakana_to_hiragana"))), { let v_code = v_code.clone(); move || py_or(&{
    let t169_cmp = v_int(12449);
    let mut t170_cmp_result = true;
    let t171_cmp = if t170_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t170_cmp_result && !py_compare_op("<=", &t169_cmp, &t171_cmp) { t170_cmp_result = false; }
    let t172_cmp = if t170_cmp_result { v_int(12538) } else { v_none() };
    if t170_cmp_result && !py_compare_op("<=", &t171_cmp, &t172_cmp) { t170_cmp_result = false; }
    v_bool(t170_cmp_result)
}, { let v_code = v_code.clone(); move || {
    let t165_cmp = v_int(12541);
    let mut t166_cmp_result = true;
    let t167_cmp = if t166_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t166_cmp_result && !py_compare_op("<=", &t165_cmp, &t167_cmp) { t166_cmp_result = false; }
    let t168_cmp = if t166_cmp_result { v_int(12543) } else { v_none() };
    if t166_cmp_result && !py_compare_op("<=", &t167_cmp, &t168_cmp) { t166_cmp_result = false; }
    v_bool(t166_cmp_result)
} }) })) {
                    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_no_kw(&py_builtin("chr"), &[py_bin_op("-", &cell_load(&v_code, "code"), &v_int(96))])]);
                } else {
                    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_char, "char")]);
                }
            }
        }
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_hiragana"), v_str("is_katakana")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hiragana")))) {
            signal_return(py_call_no_kw(&py_builtin("all"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t173_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t173_pull = t173_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t174_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t174_item) = t174_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t174_item);
                return Some(py_or(&{
    let t179_cmp = v_int(12353);
    let mut t180_cmp_result = true;
    let t181_cmp = if t180_cmp_result { py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]) } else { v_none() };
    if t180_cmp_result && !py_compare_op("<=", &t179_cmp, &t181_cmp) { t180_cmp_result = false; }
    let t182_cmp = if t180_cmp_result { v_int(12438) } else { v_none() };
    if t180_cmp_result && !py_compare_op("<=", &t181_cmp, &t182_cmp) { t180_cmp_result = false; }
    v_bool(t180_cmp_result)
}, { let v_char = v_char.clone(); move || {
    let t175_cmp = v_int(12445);
    let mut t176_cmp_result = true;
    let t177_cmp = if t176_cmp_result { py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]) } else { v_none() };
    if t176_cmp_result && !py_compare_op("<=", &t175_cmp, &t177_cmp) { t176_cmp_result = false; }
    let t178_cmp = if t176_cmp_result { v_int(12447) } else { v_none() };
    if t176_cmp_result && !py_compare_op("<=", &t177_cmp, &t178_cmp) { t176_cmp_result = false; }
    v_bool(t176_cmp_result)
} }));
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
        signal_return(py_call_no_kw(&py_builtin("all"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t183_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t183_pull = t183_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t184_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t184_item) = t184_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t184_item);
                return Some(py_or(&{
    let t189_cmp = v_int(12449);
    let mut t190_cmp_result = true;
    let t191_cmp = if t190_cmp_result { py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]) } else { v_none() };
    if t190_cmp_result && !py_compare_op("<=", &t189_cmp, &t191_cmp) { t190_cmp_result = false; }
    let t192_cmp = if t190_cmp_result { v_int(12538) } else { v_none() };
    if t190_cmp_result && !py_compare_op("<=", &t191_cmp, &t192_cmp) { t190_cmp_result = false; }
    v_bool(t190_cmp_result)
}, { let v_char = v_char.clone(); move || {
    let t185_cmp = v_int(12541);
    let mut t186_cmp_result = true;
    let t187_cmp = if t186_cmp_result { py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]) } else { v_none() };
    if t186_cmp_result && !py_compare_op("<=", &t185_cmp, &t187_cmp) { t186_cmp_result = false; }
    let t188_cmp = if t186_cmp_result { v_int(12543) } else { v_none() };
    if t186_cmp_result && !py_compare_op("<=", &t187_cmp, &t188_cmp) { t186_cmp_result = false; }
    v_bool(t186_cmp_result)
} }));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_words"), v_str("drop_words"), v_str("take_lines"), v_str("drop_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_words"), v_str("drop_words")]), &cell_load(&v_name, "name")))), move || v_str("単語数"), move || v_str("行数")));
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_label, "label")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_words"), v_str("drop_words")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_words")))) {
                signal_return(py_call_method_no_kw(&v_str(" "), "join", &[py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
            }
            signal_return(py_call_method_no_kw(&v_str(" "), "join", &[py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))]));
        }
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_lines")))) {
            signal_return(py_call_method_no_kw(&v_str("\n"), "join", &[py_subscript(&cell_load(&v_lines, "lines"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
        }
        signal_return(py_call_method_no_kw(&v_str("\n"), "join", &[py_subscript(&cell_load(&v_lines, "lines"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_lines")))) {
        signal_return(py_call_method_no_kw(&v_str("\n"), "join", &[py_call_no_kw(&py_builtin("reversed"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")])])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_chars")))) {
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_text, "text")])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("unique_words"), v_str("unique_chars")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("unique_words")))) {
            cell_store(&v_seen_words, py_call_no_kw(&py_builtin("set"), &[]));
            cell_store(&v_kept_words, v_list(vec![]));
            let t193_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
            loop {
                let Some(t195_item) = py_iter_next(&t193_iter) else { break; };
                cell_store(&v_word, t195_item);
                if py_truthy(&v_bool(!py_contains(&cell_load(&v_seen_words, "seen_words"), &cell_load(&v_word, "word")))) {
                    let _ = py_call_method_no_kw(&cell_load(&v_seen_words, "seen_words"), "add", &[cell_load(&v_word, "word")]);
                    let _ = py_call_method_no_kw(&cell_load(&v_kept_words, "kept_words"), "append", &[cell_load(&v_word, "word")]);
                }
            }
            signal_return(cell_load(&v_kept_words, "kept_words"));
        }
        cell_store(&v_seen_chars, py_call_no_kw(&py_builtin("set"), &[]));
        cell_store(&v_kept_chars, v_list(vec![]));
        let t196_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t198_item) = py_iter_next(&t196_iter) else { break; };
            cell_store(&v_char, t198_item);
            if py_truthy(&v_bool(!py_contains(&cell_load(&v_seen_chars, "seen_chars"), &cell_load(&v_char, "char")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_seen_chars, "seen_chars"), "add", &[cell_load(&v_char, "char")]);
                let _ = py_call_method_no_kw(&cell_load(&v_kept_chars, "kept_chars"), "append", &[cell_load(&v_char, "char")]);
            }
        }
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_kept_chars, "kept_chars")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("longest_line"), v_str("shortest_line")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_line")))) {
            signal_return(py_call(&py_builtin("max"), &[cell_load(&v_lines, "lines")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
        }
        signal_return(py_call(&py_builtin("min"), &[cell_load(&v_lines, "lines")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("line_lengths")))) {
        signal_return({ let v_self = v_self.clone(); let v_text = v_text.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t199_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t200_item) = py_iter_next(&t199_iter) else { break; };
        cell_store(&v_row, t200_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("word_lengths")))) {
        signal_return({ let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t201_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t202_item) = py_iter_next(&t201_iter) else { break; };
        cell_store(&v_word, t202_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_unique_words")))) {
        signal_return(py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("center_chars"), v_str("center_words")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("center_chars")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の文字列のcenter_charsは取り出せません"]))]));
            }
            cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &v_int(2)));
            if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &v_int(2))) {
                signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
            }
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
        }
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 単語の無い文字列のcenter_wordsは取り出せません"]))]));
        }
        cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]), &v_int(2))) {
            signal_return(py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("every_nth_word"), v_str("every_nth_char")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_step, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の間隔は 1 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("every_nth_word")))) {
            signal_return(py_call_method_no_kw(&v_str(" "), "join", &[py_subscript(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: cell_load(&v_step, "step") })))]));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: cell_load(&v_step, "step") }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_at_least_length"), v_str("words_at_most_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("長さ")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長さは 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("words_at_least_length")))) {
            signal_return({ let v_text = v_text.clone(); let v_length = v_length.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t203_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t204_item) = py_iter_next(&t203_iter) else { break; };
        cell_store(&v_word, t204_item);
        if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_length, "length")))) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_text = v_text.clone(); let v_length = v_length.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t205_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t206_item) = py_iter_next(&t205_iter) else { break; };
        cell_store(&v_word, t206_item);
        if py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_length, "length")))) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_range_chars")))) {
        cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
        cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_chars の開始位置は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_chars の開始位置は終了位置以下で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_chars の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), 0, ""), " 個です）"]))]));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_subscript(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) })))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_each_word")))) {
        signal_return(py_call_method_no_kw(&v_str(" "), "join", &[{ let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t207_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t207_pull = t207_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t208_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t208_item) = t208_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t208_item);
                return Some(py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_words_by_length")))) {
        signal_return(py_call(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wrap_words")))) {
        cell_store(&v_prefix, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_suffix, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        cell_store(&v_result_length, py_bin_op("+", &py_call_no_kw(&py_builtin("sum"), &[{ let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t209_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t209_pull = t209_pull.clone(); let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t210_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t210_item) = t210_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t210_item);
                return Some(py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_prefix, "prefix")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")])), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_suffix, "suffix")])));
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
} }]), &py_call_no_kw(&py_builtin("max"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]), &v_int(1)), v_int(0)])));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_words の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        signal_return(py_call_method_no_kw(&v_str(" "), "join", &[{ let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t211_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t211_pull = t211_pull.clone(); let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t212_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t212_item) = t212_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t212_item);
                return Some(py_bin_op("+", &py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_word, "word")), &cell_load(&v_suffix, "suffix")));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_vowels"), v_str("count_consonants")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_vowels, py_call_no_kw(&py_builtin("set"), &[v_str("aeiouAEIOU")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_vowels")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t213_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t213_pull = t213_pull.clone(); let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t214_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t214_item) = t214_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t214_item);
                if !(py_truthy(&v_bool(py_contains(&cell_load(&v_vowels, "vowels"), &cell_load(&v_char, "char"))))) { continue; }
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
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t215_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t215_pull = t215_pull.clone(); let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t216_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t216_item) = t216_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t216_item);
                if !(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isascii", &[]), { let v_char = v_char.clone(); let v_vowels = v_vowels.clone(); move || py_and(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isalpha", &[]), { let v_char = v_char.clone(); let v_vowels = v_vowels.clone(); move || v_bool(!py_contains(&cell_load(&v_vowels, "vowels"), &cell_load(&v_char, "char"))) }) }))) { continue; }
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_all_same_char")))) {
        signal_return(py_and(&py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_text, "text")]), { let v_text = v_text.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_text, "text")])]), &v_int(1))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_chars"), v_str("second_half_chars")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &v_int(1)), &v_int(2)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_half_chars")))) {
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_chars"), v_str("odd_index_chars")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_chars")))), move || v_int(0), move || v_int(1)));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_words"), v_str("odd_index_words")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_words")))), move || v_int(0), move || v_int(1)));
        signal_return(py_subscript(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_shortest_word"), v_str("remove_longest_word")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 単語の無い文字列には ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる単語がありません"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_shortest_word")))) {
            cell_store(&v_index, py_call(&py_builtin("min"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")])])], &py_kwargs(vec![(Some("key"), { let v_words = v_words.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t217_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t217_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))]);
}) })])));
        } else {
            cell_store(&v_index, py_call(&py_builtin("max"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")])])], &py_kwargs(vec![(Some("key"), { let v_words = v_words.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t218_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t218_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))]);
}) })])));
        }
        signal_return(py_call_method_no_kw(&v_str(" "), "join", &[py_bin_op("+", &py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_index, "index"), step: v_none() }))), &py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() }))))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range_chars"), v_str("rotate_range_chars")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
        cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), 0, ""), " 個です）"]))]));
        }
        cell_store(&v_segment, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range_chars")))) {
            cell_store(&v_segment, py_call_method_no_kw(&v_str(""), "join", &[py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_segment, "segment")])]));
        } else {
            cell_store(&v_shift, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]));
            if py_truthy(&cell_load(&v_segment, "segment")) {
                cell_store(&v_shift, py_aug_assign("%", &cell_load(&v_shift, "shift"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_segment, "segment")])));
                cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
            }
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_between_lengths"), v_str("count_words_between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
        cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_low, "low"), &v_int(0))), { let v_high = v_high.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_high, "high"), &v_int(0))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限と上限は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
        }
        cell_store(&v_words, { let v_text = v_text.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t219_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t220_item) = py_iter_next(&t219_iter) else { break; };
        cell_store(&v_word, t220_item);
        if py_truthy(&{
    let t221_cmp = cell_load(&v_low, "low");
    let mut t222_cmp_result = true;
    let t223_cmp = if t222_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]) } else { v_none() };
    if t222_cmp_result && !py_compare_op("<=", &t221_cmp, &t223_cmp) { t222_cmp_result = false; }
    let t224_cmp = if t222_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t222_cmp_result && !py_compare_op("<=", &t223_cmp, &t224_cmp) { t222_cmp_result = false; }
    v_bool(t222_cmp_result)
}) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("words_between_lengths")))) {
            signal_return(cell_load(&v_words, "words"));
        }
        signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_chars"), v_str("middle_third_chars"), v_str("last_third_chars")]), &cell_load(&v_name, "name")))) {
        let t225_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), v_int(3)]), 2);
        cell_store(&v_base, t225_unpack[0].clone());
        cell_store(&v_extra, t225_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t226_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)]));
    loop {
        let Some(t227_item) = py_iter_next(&t226_iter) else { break; };
        cell_store(&v_index, t227_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
        cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_third_chars"), v_str("middle_third_chars"), v_str("last_third_chars")]), "index", &[cell_load(&v_name, "name")]));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_words"), v_str("drop_longest_words"), v_str("keep_shortest_words"), v_str("keep_longest_words")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_words = v_words.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から単語の個数（", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")]), 0, ""), " 個）までで書いてください"]))]));
        }
        cell_store(&v_shortest, v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_words"), v_str("keep_shortest_words")]), &cell_load(&v_name, "name"))));
        cell_store(&v_order, py_call(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_words, "words")])])], &py_kwargs(vec![(Some("key"), { let v_shortest = v_shortest.clone(); let v_words = v_words.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t228_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t228_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_cond(py_truthy(&cell_load(&v_shortest, "shortest")), { let v_words = v_words.clone(); let v_i = v_i.clone(); move || py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))]) }, { let v_words = v_words.clone(); let v_i = v_i.clone(); move || py_unary("-", &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))])) }), cell_load(&v_i, "i")]);
}) })])));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("keep_")])) {
            signal_return(py_call_method_no_kw(&v_str(" "), "join", &[{ let v_order = v_order.clone(); let v_count = v_count.clone(); let v_words = v_words.clone(); {
    let v_i = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t229_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_i = v_i.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t229_pull = t229_pull.clone(); let v_order = v_order.clone(); let v_count = v_count.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t230_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t230_item) = t230_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_i, t230_item);
                return Some(py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i")));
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
        cell_store(&v_removed, py_call_no_kw(&py_builtin("set"), &[py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
        signal_return(py_call_method_no_kw(&v_str(" "), "join", &[{ let v_words = v_words.clone(); let v_removed = v_removed.clone(); {
    let v_index = cell(v_unbound());
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_words, "words")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t231_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t231_pull = t231_pull.clone(); let v_words = v_words.clone(); let v_removed = v_removed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t232_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t232_item) = t232_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t233_unpack = py_unpack(&t232_item, 2);
                cell_store(&v_index, t233_unpack[0].clone());
                cell_store(&v_word, t233_unpack[1].clone());
                if !(py_truthy(&v_bool(!py_contains(&cell_load(&v_removed, "removed"), &cell_load(&v_index, "index"))))) { continue; }
                return Some(cell_load(&v_word, "word"));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_differences")))) {
        cell_store(&v_lengths, { let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t234_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t235_item) = py_iter_next(&t234_iter) else { break; };
        cell_store(&v_word, t235_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]));
    }
    v_list(items)
} });
        signal_return({ let v_lengths = v_lengths.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t236_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lengths, "lengths")]), &v_int(1))]));
    loop {
        let Some(t237_item) = py_iter_next(&t236_iter) else { break; };
        cell_store(&v_index, t237_item);
        items.push(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_subscript(&cell_load(&v_lengths, "lengths"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_index, "index")))]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_chars")))) {
        cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
        cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), 0, ""), " 個です）"]))]));
        }
        cell_store(&v_segment, py_call_method_no_kw(&v_str(""), "join", &[py_call(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))]))]));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_words_longer_than"), v_str("count_words_shorter_than")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words_longer_than")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t238_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t238_pull = t238_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t239_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t239_item) = t239_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t239_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_bound, "bound"))))) { continue; }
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
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t240_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t240_pull = t240_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t241_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t241_item) = t241_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t241_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_bound, "bound"))))) { continue; }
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("chars_between"), v_str("count_chars_between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&py_or(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_low, "low")]), &v_int(1))), { let v_high = v_high.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_high, "high")]), &v_int(1))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限と上限は 1 文字で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
        }
        cell_store(&v_kept, py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t242_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t242_pull = t242_pull.clone(); let v_text = v_text.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t243_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t243_item) = t243_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t243_item);
                if !(py_truthy(&{
    let t244_cmp = cell_load(&v_low, "low");
    let mut t245_cmp_result = true;
    let t246_cmp = if t245_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t245_cmp_result && !py_compare_op("<=", &t244_cmp, &t246_cmp) { t245_cmp_result = false; }
    let t247_cmp = if t245_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t245_cmp_result && !py_compare_op("<=", &t246_cmp, &t247_cmp) { t245_cmp_result = false; }
    v_bool(t245_cmp_result)
})) { continue; }
                return Some(cell_load(&v_char, "char"));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chars_between")))) {
            signal_return(cell_load(&v_kept, "kept"));
        }
        signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kept, "kept")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_chars"), v_str("second_quarter_chars"), v_str("third_quarter_chars"), v_str("fourth_quarter_chars")]), &cell_load(&v_name, "name")))) {
        let t248_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), v_int(4)]), 2);
        cell_store(&v_base, t248_unpack[0].clone());
        cell_store(&v_extra, t248_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t249_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(4)]));
    loop {
        let Some(t250_item) = py_iter_next(&t249_iter) else { break; };
        cell_store(&v_index, t250_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t251_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t253_item) = py_iter_next(&t251_iter) else { break; };
            cell_store(&v_size, t253_item);
            let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
        }
        cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_quarter_chars"), v_str("second_quarter_chars"), v_str("third_quarter_chars"), v_str("fourth_quarter_chars")]), "index", &[cell_load(&v_name, "name")]));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_words_at_least_length"), v_str("count_words_at_most_length"), v_str("words_longer_than"), v_str("words_shorter_than")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))]));
        }
        cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words_at_least_length")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t254_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t254_pull = t254_pull.clone(); let v_words = v_words.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t255_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t255_item) = t255_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t255_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words_at_most_length")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t256_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t256_pull = t256_pull.clone(); let v_words = v_words.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t257_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t257_item) = t257_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t257_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("words_longer_than")))) {
            signal_return({ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t258_iter = py_iterate(&cell_load(&v_words, "words"));
    loop {
        let Some(t259_item) = py_iter_next(&t258_iter) else { break; };
        cell_store(&v_word, t259_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t260_iter = py_iterate(&cell_load(&v_words, "words"));
    loop {
        let Some(t261_item) = py_iter_next(&t260_iter) else { break; };
        cell_store(&v_word, t261_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_word_length_maxima"), v_str("adjacent_word_length_minima"), v_str("adjacent_word_length_averages")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lengths, { let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t262_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t263_item) = py_iter_next(&t262_iter) else { break; };
        cell_store(&v_word, t263_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]));
    }
    v_list(items)
} });
        cell_store(&v_pairs, py_call_no_kw(&py_builtin("list"), &[py_call(&py_builtin("zip"), &[cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_maxima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t264_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t265_item) = py_iter_next(&t264_iter) else { break; };
        let t266_unpack = py_unpack(&t265_item, 2);
        cell_store(&v_before, t266_unpack[0].clone());
        cell_store(&v_after, t266_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("max"), &[cell_load(&v_before, "before"), cell_load(&v_after, "after")]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_minima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t267_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t268_item) = py_iter_next(&t267_iter) else { break; };
        let t269_unpack = py_unpack(&t268_item, 2);
        cell_store(&v_before, t269_unpack[0].clone());
        cell_store(&v_after, t269_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("min"), &[cell_load(&v_before, "before"), cell_load(&v_after, "after")]));
    }
    v_list(items)
} });
        }
        signal_return({ let v_pairs = v_pairs.clone(); let v_self = v_self.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t270_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t271_item) = py_iter_next(&t270_iter) else { break; };
        let t272_unpack = py_unpack(&t271_item, 2);
        cell_store(&v_before, t272_unpack[0].clone());
        cell_store(&v_after, t272_unpack[1].clone());
        items.push(py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[v_list(vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")])]), &v_int(2)));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("chars_above"), v_str("chars_below")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_bound, "bound")]), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 1 文字で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chars_above")))) {
            signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t273_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t273_pull = t273_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t274_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t274_item) = t274_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t274_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_char, "char"), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(cell_load(&v_char, "char"));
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
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t275_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t275_pull = t275_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t276_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t276_item) = t276_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t276_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_char, "char"), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(cell_load(&v_char, "char"));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_fifth_chars"), v_str("second_fifth_chars"), v_str("third_fifth_chars"), v_str("fourth_fifth_chars"), v_str("fifth_fifth_chars")]), &cell_load(&v_name, "name")))) {
        let t277_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), v_int(5)]), 2);
        cell_store(&v_base, t277_unpack[0].clone());
        cell_store(&v_extra, t277_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t278_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(5)]));
    loop {
        let Some(t279_item) = py_iter_next(&t278_iter) else { break; };
        cell_store(&v_index, t279_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t280_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t282_item) = py_iter_next(&t280_iter) else { break; };
            cell_store(&v_size, t282_item);
            let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
        }
        cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_fifth_chars"), v_str("second_fifth_chars"), v_str("third_fifth_chars"), v_str("fourth_fifth_chars"), v_str("fifth_fifth_chars")]), "index", &[cell_load(&v_name, "name")]));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_lines_at_least_length"), v_str("count_lines_at_most_length"), v_str("lines_longer_than"), v_str("lines_shorter_than")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))]));
        }
        cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_lines_at_least_length")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t283_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t283_pull = t283_pull.clone(); let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t284_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t284_item) = t284_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t284_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_lines_at_most_length")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t285_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t285_pull = t285_pull.clone(); let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t286_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t286_item) = t286_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t286_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lines_longer_than")))) {
            signal_return({ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t287_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t288_item) = py_iter_next(&t287_iter) else { break; };
        cell_store(&v_row, t288_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_row, "row"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t289_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t290_item) = py_iter_next(&t289_iter) else { break; };
        cell_store(&v_row, t290_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_row, "row"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_line_length_maxima"), v_str("adjacent_line_length_minima"), v_str("adjacent_line_length_averages")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lengths, { let v_self = v_self.clone(); let v_text = v_text.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t291_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t292_item) = py_iter_next(&t291_iter) else { break; };
        cell_store(&v_row, t292_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]));
    }
    v_list(items)
} });
        cell_store(&v_pairs, py_call_no_kw(&py_builtin("list"), &[py_call(&py_builtin("zip"), &[cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_line_length_maxima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t293_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t294_item) = py_iter_next(&t293_iter) else { break; };
        let t295_unpack = py_unpack(&t294_item, 2);
        cell_store(&v_before, t295_unpack[0].clone());
        cell_store(&v_after, t295_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("max"), &[cell_load(&v_before, "before"), cell_load(&v_after, "after")]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_line_length_minima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t296_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t297_item) = py_iter_next(&t296_iter) else { break; };
        let t298_unpack = py_unpack(&t297_item, 2);
        cell_store(&v_before, t298_unpack[0].clone());
        cell_store(&v_after, t298_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("min"), &[cell_load(&v_before, "before"), cell_load(&v_after, "after")]));
    }
    v_list(items)
} });
        }
        signal_return({ let v_pairs = v_pairs.clone(); let v_self = v_self.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t299_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t300_item) = py_iter_next(&t299_iter) else { break; };
        let t301_unpack = py_unpack(&t300_item, 2);
        cell_store(&v_before, t301_unpack[0].clone());
        cell_store(&v_after, t301_unpack[1].clone());
        items.push(py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[v_list(vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")])]), &v_int(2)));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("chars_at_or_above"), v_str("chars_at_or_below")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_bound, "bound")]), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 1 文字で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chars_at_or_above")))) {
            signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t302_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t302_pull = t302_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t303_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t303_item) = t303_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t303_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_char, "char"), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(cell_load(&v_char, "char"));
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
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t304_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t304_pull = t304_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t305_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t305_item) = t305_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t305_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_char, "char"), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(cell_load(&v_char, "char"));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_sixth_chars"), v_str("second_sixth_chars"), v_str("third_sixth_chars"), v_str("fourth_sixth_chars"), v_str("fifth_sixth_chars"), v_str("sixth_sixth_chars")]), &cell_load(&v_name, "name")))) {
        let t306_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), v_int(6)]), 2);
        cell_store(&v_base, t306_unpack[0].clone());
        cell_store(&v_extra, t306_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t307_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(6)]));
    loop {
        let Some(t308_item) = py_iter_next(&t307_iter) else { break; };
        cell_store(&v_index, t308_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t309_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t311_item) = py_iter_next(&t309_iter) else { break; };
            cell_store(&v_size, t311_item);
            let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
        }
        cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_sixth_chars"), v_str("second_sixth_chars"), v_str("third_sixth_chars"), v_str("fourth_sixth_chars"), v_str("fifth_sixth_chars"), v_str("sixth_sixth_chars")]), "index", &[cell_load(&v_name, "name")]));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_exactly_length"), v_str("count_words_exactly_length"), v_str("lines_exactly_length"), v_str("count_lines_exactly_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_exactly_length"), v_str("count_words_exactly_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        } else {
            cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        }
        cell_store(&v_matched, { let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t312_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t313_item) = py_iter_next(&t312_iter) else { break; };
        cell_store(&v_item, t313_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("count_")])) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]));
        }
        signal_return(cell_load(&v_matched, "matched"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_word_length_sums"), v_str("adjacent_line_length_sums"), v_str("adjacent_line_length_differences")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_sums")))) {
            cell_store(&v_lengths, { let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t314_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t315_item) = py_iter_next(&t314_iter) else { break; };
        cell_store(&v_word, t315_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_lengths, { let v_self = v_self.clone(); let v_text = v_text.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t316_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t317_item) = py_iter_next(&t316_iter) else { break; };
        cell_store(&v_row, t317_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]));
    }
    v_list(items)
} });
        }
        cell_store(&v_pairs, py_call_no_kw(&py_builtin("list"), &[py_call(&py_builtin("zip"), &[cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_line_length_differences")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t318_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t319_item) = py_iter_next(&t318_iter) else { break; };
        let t320_unpack = py_unpack(&t319_item, 2);
        cell_store(&v_before, t320_unpack[0].clone());
        cell_store(&v_after, t320_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_before, "before"), &cell_load(&v_after, "after"))]));
    }
    v_list(items)
} });
        }
        signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t321_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t322_item) = py_iter_next(&t321_iter) else { break; };
        let t323_unpack = py_unpack(&t322_item, 2);
        cell_store(&v_before, t323_unpack[0].clone());
        cell_store(&v_after, t323_unpack[1].clone());
        items.push(py_bin_op("+", &cell_load(&v_before, "before"), &cell_load(&v_after, "after")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_seventh_chars"), v_str("second_seventh_chars"), v_str("third_seventh_chars"), v_str("fourth_seventh_chars"), v_str("fifth_seventh_chars"), v_str("sixth_seventh_chars"), v_str("seventh_seventh_chars")]), &cell_load(&v_name, "name")))) {
        let t324_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), v_int(7)]), 2);
        cell_store(&v_base, t324_unpack[0].clone());
        cell_store(&v_extra, t324_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t325_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(7)]));
    loop {
        let Some(t326_item) = py_iter_next(&t325_iter) else { break; };
        cell_store(&v_index, t326_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t327_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t329_item) = py_iter_next(&t327_iter) else { break; };
            cell_store(&v_size, t329_item);
            let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
        }
        cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_seventh_chars"), v_str("second_seventh_chars"), v_str("third_seventh_chars"), v_str("fourth_seventh_chars"), v_str("fifth_seventh_chars"), v_str("sixth_seventh_chars"), v_str("seventh_seventh_chars")]), "index", &[cell_load(&v_name, "name")]));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_not_exactly_length"), v_str("count_words_not_exactly_length"), v_str("lines_not_exactly_length"), v_str("count_lines_not_exactly_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_not_exactly_length"), v_str("count_words_not_exactly_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
        } else {
            cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        }
        cell_store(&v_matched, { let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t330_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t331_item) = py_iter_next(&t330_iter) else { break; };
        cell_store(&v_item, t331_item);
        if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("count_")])) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]));
        }
        signal_return(cell_load(&v_matched, "matched"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_word_length_products"), v_str("adjacent_line_length_products")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_products")))) {
            cell_store(&v_lengths, { let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t332_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[]));
    loop {
        let Some(t333_item) = py_iter_next(&t332_iter) else { break; };
        cell_store(&v_word, t333_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_lengths, { let v_self = v_self.clone(); let v_text = v_text.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t334_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
    loop {
        let Some(t335_item) = py_iter_next(&t334_iter) else { break; };
        cell_store(&v_row, t335_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]));
    }
    v_list(items)
} });
        }
        cell_store(&v_pairs, py_call_no_kw(&py_builtin("list"), &[py_call(&py_builtin("zip"), &[cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))]));
        signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t336_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t337_item) = py_iter_next(&t336_iter) else { break; };
        let t338_unpack = py_unpack(&t337_item, 2);
        cell_store(&v_before, t338_unpack[0].clone());
        cell_store(&v_after, t338_unpack[1].clone());
        items.push(py_bin_op("*", &cell_load(&v_before, "before"), &cell_load(&v_after, "after")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_distinct_chars")))) {
        signal_return(py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_text, "text")])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_alphanumeric")))) {
        signal_return(py_and(&py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_text, "text")]), { let v_text = v_text.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t339_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t339_pull = t339_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t340_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t340_item) = t340_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t340_item);
                return Some(py_or(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category", &[cell_load(&v_char, "char")]), "startswith", &[v_str("L")]), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category", &[cell_load(&v_char, "char")]), &v_str("Nd"))) }));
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
} }]) }));
    }
    cell_store(&v_separator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_separator, "separator")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split の区切りは空にできません"]))]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[cell_load(&v_separator, "separator")]));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_builtin._BuiltinMixin", t341_class);
}
