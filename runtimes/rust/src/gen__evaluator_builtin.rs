// 📌 生成コード: src/asl/_evaluator_builtin.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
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
    let t365_class = py_make_class("_BuiltinMixin", vec![], vec![("_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_arity, "arity"), py_builtin("str")], &Vec::new()), { let v_arity = v_arity.clone(); move || py_call(&py_attr(&cell_load(&v_arity, "arity"), "endswith"), &vec![v_str("+")], &Vec::new()) })) {
        cell_store(&v_minimum, py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_arity, "arity"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() })))], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_call, "call"), "arguments")], &Vec::new()), &cell_load(&v_minimum, "minimum")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), " の引数は ", &py_fstr_value(&cell_load(&v_minimum, "minimum"), 0, ""), " 個以上ですが、", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_call, "call"), "arguments")], &Vec::new()), 0, ""), " 個渡されています"]))], &Vec::new()));
        }
    } else {
        cell_store(&v_allowed, py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_arity, "arity"), py_builtin("tuple")], &Vec::new())), { let v_arity = v_arity.clone(); move || cell_load(&v_arity, "arity") }, { let v_arity = v_arity.clone(); move || v_tuple(vec![cell_load(&v_arity, "arity")]) }));
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_allowed, "allowed"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_call, "call"), "arguments")], &Vec::new()))))) {
            cell_store(&v_expected, py_call(&py_attr(&v_str(" 個か "), "join"), &vec![{ let v_allowed = v_allowed.clone(); {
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
                return Some(py_call(&py_builtin("str"), &vec![cell_load(&v_count, "count")], &Vec::new()));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), " の引数は ", &py_fstr_value(&cell_load(&v_expected, "expected"), 0, ""), " 個ですが、", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_call, "call"), "arguments")], &Vec::new()), 0, ""), " 個渡されています"]))], &Vec::new()));
        }
    }
    cell_store(&v_values, { let v_call = v_call.clone(); let v_self = v_self.clone(); let v_env = v_env.clone(); {
    let v_argument = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t5_iter = py_iterate(&py_attr(&cell_load(&v_call, "call"), "arguments"));
    loop {
        let Some(t6_item) = py_iter_next(&t5_iter) else { break; };
        cell_store(&v_argument, t6_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![cell_load(&v_argument, "argument"), cell_load(&v_env, "env")], &Vec::new()));
    }
    v_list(items)
} });
    cell_store(&v_line, py_attr(&cell_load(&v_call, "call"), "line"));
    cell_store(&v_name, py_attr(&cell_load(&v_call, "call"), "name"));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("args")))) {
        signal_return(py_call(&py_builtin("list"), &vec![py_attr(&cell_load(&v_self, "self"), "_arguments")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("env"), v_str("has_env")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_env_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wait")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_wait_builtin"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._TYPE_BUILTINS"), "_TYPE_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_type_builtin"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(0))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_format_builtin"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count")))) {
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), v_tuple(vec![py_builtin("list"), py_builtin("str"), py_builtin("dict")])], &Vec::new())) {
            signal_return(py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count に渡せるのはリストか文字列か辞書だけです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys"), v_str("values"), v_str("has"), v_str("remove")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "keys"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("values")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has")))) {
            signal_return(v_bool(py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))));
        }
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_builtin._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_target, "target")], &Vec::new()), 0, "")]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_target, "target"), "pop"), &vec![cell_load(&v_key, "key")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("push"), v_str("pop")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("push")))) {
            let _ = py_call(&py_attr(&cell_load(&v_target, "target"), "append"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1))], &Vec::new());
            signal_return(cell_load(&v_target, "target"));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストから pop はできません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_target, "target"), "pop"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._FILE_BUILTINS"), "_FILE_BUILTINS"), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_file_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("read_file"), v_str("read_lines"), v_str("write_file"), v_str("append_file"), v_str("write_lines"), v_str("append_lines"), v_str("append_line")]), &cell_load(&v_name, "name")))) {
            signal_return(cell_load(&v_result, "result"));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_normalize_path_result"), &vec![cell_load(&v_result, "result")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._LIST_BUILTINS"), "_LIST_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._STATISTICS_BUILTINS"), "_STATISTICS_BUILTINS"), &cell_load(&v_name, "name")))) {
        let t8_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_statistics_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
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
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_collection_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("parse_json"), v_str("to_json"), v_str("is_valid_json"), v_str("format_json"), v_str("minify_json"), v_str("to_json_pretty"), v_str("parse_json_lines"), v_str("to_json_lines"), v_str("is_valid_json_lines"), v_str("sort_json"), v_str("to_json_sorted"), v_str("json_keys")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_json_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("parse_csv"), v_str("to_csv"), v_str("parse_csv_records"), v_str("to_csv_records"), v_str("is_valid_csv"), v_str("csv_header"), v_str("csv_shape")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_json"), v_str("json_to_csv"), v_str("parse_query_string"), v_str("to_query_string"), v_str("parse_key_values"), v_str("to_key_values"), v_str("parse_markdown_table"), v_str("to_markdown_table"), v_str("is_valid_query_string"), v_str("is_valid_key_values"), v_str("is_valid_markdown_table"), v_str("parse_ini"), v_str("to_ini"), v_str("is_valid_ini"), v_str("json_lines_to_json"), v_str("json_to_json_lines"), v_str("csv_to_markdown_table"), v_str("markdown_table_to_csv"), v_str("format_csv"), v_str("sort_csv"), v_str("json_depth"), v_str("parse_toml"), v_str("to_toml"), v_str("is_valid_toml"), v_str("ini_to_json"), v_str("json_to_ini"), v_str("key_values_to_json"), v_str("json_to_key_values"), v_str("format_ini"), v_str("sort_ini"), v_str("sort_key_values"), v_str("format_query_string"), v_str("csv_column"), v_str("markdown_table_shape"), v_str("toml_to_json"), v_str("json_to_toml"), v_str("format_toml"), v_str("sort_toml"), v_str("query_string_to_json"), v_str("json_to_query_string"), v_str("markdown_table_to_json"), v_str("json_to_markdown_table"), v_str("format_markdown_table"), v_str("sort_markdown_table"), v_str("markdown_table_column"), v_str("transpose_csv"), v_str("reverse_csv_rows"), v_str("ini_to_toml"), v_str("toml_to_ini"), v_str("query_string_to_key_values"), v_str("key_values_to_query_string"), v_str("format_key_values"), v_str("format_json_lines"), v_str("sort_json_lines"), v_str("transpose_markdown_table"), v_str("reverse_markdown_table_rows"), v_str("reverse_csv_columns"), v_str("count_csv_rows"), v_str("count_markdown_table_rows"), v_str("ini_sections"), v_str("csv_to_json_lines"), v_str("json_lines_to_csv"), v_str("markdown_table_to_json_lines"), v_str("json_lines_to_markdown_table"), v_str("ini_to_csv"), v_str("csv_to_ini"), v_str("reverse_json_lines"), v_str("reverse_key_values"), v_str("reverse_query_string"), v_str("count_json_lines"), v_str("count_ini_keys"), v_str("ini_key_counts"), v_str("toml_keys"), v_str("key_values_to_csv"), v_str("csv_to_key_values"), v_str("query_string_to_csv"), v_str("csv_to_query_string"), v_str("ini_to_json_lines"), v_str("json_lines_to_ini"), v_str("json_lines_keys"), v_str("markdown_table_header"), v_str("count_csv_columns"), v_str("count_markdown_table_columns"), v_str("count_ini_sections"), v_str("count_toml_keys"), v_str("toml_sections"), v_str("key_values_to_json_lines"), v_str("json_lines_to_key_values"), v_str("query_string_to_json_lines"), v_str("json_lines_to_query_string"), v_str("toml_to_csv"), v_str("csv_to_toml"), v_str("query_string_keys"), v_str("key_values_keys"), v_str("toml_section_keys"), v_str("json_lines_values"), v_str("count_query_string_pairs"), v_str("count_key_values"), v_str("count_toml_sections"), v_str("ini_to_markdown_table"), v_str("markdown_table_to_ini"), v_str("toml_to_markdown_table"), v_str("markdown_table_to_toml"), v_str("key_values_to_markdown_table"), v_str("markdown_table_to_key_values"), v_str("query_string_to_markdown_table"), v_str("markdown_table_to_query_string"), v_str("toml_to_json_lines"), v_str("json_lines_to_toml"), v_str("ini_section_keys"), v_str("toml_key_counts"), v_str("count_toml_entries"), v_str("key_values_to_toml"), v_str("toml_to_key_values"), v_str("query_string_to_toml"), v_str("toml_to_query_string"), v_str("ini_section_values"), v_str("toml_section_values"), v_str("query_string_values"), v_str("key_values_values"), v_str("first_third_json_lines"), v_str("middle_third_json_lines"), v_str("last_third_json_lines"), v_str("reverse_sort_range_json_lines"), v_str("adjacent_json_line_length_differences")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_data_format_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._PATTERN_BUILTINS"), "_PATTERN_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pattern_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._ENCODING_BUILTINS"), "_ENCODING_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_encoding_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._DATE_BUILTINS"), "_DATE_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_date_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("floor"), v_str("ceil"), v_str("trunc"), v_str("round"), v_str("abs"), v_str("min"), v_str("max"), v_str("sqrt"), v_str("power"), v_str("divide_trunc"), v_str("sign"), v_str("clamp"), v_str("between"), v_str("lerp"), v_str("inverse_lerp"), v_str("map_range"), v_str("gcd"), v_str("lcm"), v_str("is_even"), v_str("is_odd"), v_str("round_to"), v_str("factorial"), v_str("is_prime"), v_str("divisors"), v_str("prime_factors"), v_str("digit_sum"), v_str("digit_count"), v_str("is_multiple_of"), v_str("is_coprime"), v_str("percent_of"), v_str("percent_change"), v_str("increase_by_percent"), v_str("decrease_by_percent"), v_str("is_perfect_square"), v_str("is_perfect_cube"), v_str("integer_sqrt"), v_str("next_prime"), v_str("prev_prime"), v_str("prime_count"), v_str("to_base"), v_str("from_base"), v_str("digits_of"), v_str("from_digits"), v_str("simplify_fraction"), v_str("percent_to_fraction"), v_str("compound_percent"), v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference"), v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum"), v_str("mobius_function"), v_str("liouville_function"), v_str("integer_log2"), v_str("bit_count"), v_str("bit_length"), v_str("trailing_zeros"), v_str("one_bit_ratio"), v_str("percent_point_change"), v_str("percent_to_ratio"), v_str("remaining_percent"), v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions"), v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion"), v_str("is_heptadecagonal_number"), v_str("is_octadecagonal_number"), v_str("is_composite_number"), v_str("heptadecagonal_number"), v_str("octadecagonal_number"), v_str("octagonal_pyramidal_number"), v_str("narayana_number"), v_str("recaman_number"), v_str("ratio_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_ratio"), v_str("percent_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_percent"), v_str("fraction_to_parts_per_quadrillion"), v_str("is_nonadecagonal_number"), v_str("is_icosagonal_number"), v_str("is_powerful_number"), v_str("nonadecagonal_number"), v_str("icosagonal_number"), v_str("nonagonal_pyramidal_number"), v_str("hofstadter_q_number"), v_str("integer_partition_number"), v_str("ratio_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_ratio"), v_str("percent_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_percent"), v_str("fraction_to_parts_per_quintillion"), v_str("is_henicosagonal_number"), v_str("is_docosagonal_number"), v_str("is_kaprekar_number"), v_str("henicosagonal_number"), v_str("docosagonal_number"), v_str("decagonal_pyramidal_number"), v_str("derangement_number"), v_str("euler_up_down_number"), v_str("ratio_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_ratio"), v_str("percent_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_percent"), v_str("fraction_to_parts_per_sextillion"), v_str("pi"), v_str("e"), v_str("tau"), v_str("sin"), v_str("cos"), v_str("tan"), v_str("asin"), v_str("acos"), v_str("atan"), v_str("atan2"), v_str("hypot"), v_str("degrees"), v_str("radians"), v_str("exp"), v_str("log"), v_str("log10"), v_str("log2")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_builtin._RANDOM_BUILTINS"), "_RANDOM_BUILTINS"), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("number")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("text")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("join")))) {
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_separator, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_separator, "separator"), "join"), &vec![{ let v_items = v_items.clone(); let v_self = v_self.clone(); {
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
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("join_lines")))) {
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t14_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_items, "items")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t16_item) = py_iter_next(&t14_iter) else { break; };
            let t17_unpack = py_unpack(&t16_item, 2);
            cell_store(&v_index, t17_unpack[0].clone());
            cell_store(&v_item, t17_unpack[1].clone());
            let t18_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": join_lines の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\n"))), { let v_item = v_item.clone(); move || v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\r"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": join_lines の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目に改行は入れられません"]))], &Vec::new()));
    }
} });
            if t18_code == 1 { break; }
        }
        cell_store(&v_result, py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": join_lines の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains"))), { let v_values = v_values.clone(); move || py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("list")], &Vec::new()) })) {
        signal_return(py_call(&py_builtin("any"), &vec![{ let v_values = v_values.clone(); let v_self = v_self.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_values, "values"), &v_int(0))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t19_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t19_pull = t19_pull.clone(); let v_values = v_values.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t20_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t20_item) = t20_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t20_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains"))), { let v_values = v_values.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), py_builtin("str")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": contains に渡せるのは文字列かリストだけです"]))], &Vec::new()));
    }
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("upper")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "upper"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lower")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "lower"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains")))) {
        cell_store(&v_part, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(v_bool(py_contains(&cell_load(&v_text, "text"), &cell_load(&v_part, "part"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace")))) {
        cell_store(&v_old, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_new, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_old, "old")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace の探す文字列は空にできません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "replace"), &vec![cell_load(&v_old, "old"), cell_load(&v_new, "new")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_slice_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_slice_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), 0, ""), " 文字です）"]))], &Vec::new()));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("repeat_text")))) {
        cell_store(&v_times, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_times, "times"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_text の回数は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&cell_load(&v_text, "text"), { let v_times = v_times.clone(); let v_text = v_text.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_times, "times"), &py_bin_op("//", &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_text の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(py_bin_op("*", &cell_load(&v_text, "text"), &cell_load(&v_times, "times")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pad_left"), v_str("pad_right"), v_str("pad_center")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_width, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("幅")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_width, "width"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の幅は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_width, "width"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の幅は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))], &Vec::new()));
        }
        cell_store(&v_fill, v_str(" "));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))) {
            if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_builtin("str")], &Vec::new())))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の埋める文字は文字列で書いてください"]))], &Vec::new()));
            }
            cell_store(&v_fill, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_fill, "fill")], &Vec::new()), &v_int(1))))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の埋める文字は 1 文字で書いてください"]))], &Vec::new()));
            }
        }
        cell_store(&v_padding, py_bin_op("-", &cell_load(&v_width, "width"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())));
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
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("starts_with"), v_str("ends_with")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("starts_with")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![cell_load(&v_part, "part")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "endswith"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_text"), v_str("find_text")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_part, "part")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の探す文字列は空にできません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_text")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "count"), &vec![cell_load(&v_part, "part")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "find"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_text"), v_str("drop_text")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("文字数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字数は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_text")))) {
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_words")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wrap_text")))) {
        cell_store(&v_width, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("幅")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_width, "width"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_text の幅は 1 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_width, "width"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_text の幅は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_wrap_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_width, "width")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_lines")))) {
        signal_return(py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words")))) {
        signal_return(py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("find_last_text")))) {
        cell_store(&v_part, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_part, "part")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": find_last_text の探す文字列は空にできません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "rfind"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_times")))) {
        cell_store(&v_old, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_new, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_times, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_old, "old")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_times の探す文字列は空にできません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_times, "times"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_times の回数は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_replaced, py_call(&py_builtin("min"), &vec![cell_load(&v_times, "times"), py_call(&py_attr(&cell_load(&v_text, "text"), "count"), &vec![cell_load(&v_old, "old")], &Vec::new())], &Vec::new()));
        cell_store(&v_result_length, py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_bin_op("*", &cell_load(&v_replaced, "replaced"), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_new, "new")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_old, "old")], &Vec::new())))));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_times の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "replace"), &vec![cell_load(&v_old, "old"), cell_load(&v_new, "new"), cell_load(&v_times, "times")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_prefix"), v_str("remove_suffix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_prefix")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "removeprefix"), &vec![cell_load(&v_part, "part")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "removesuffix"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_left")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "lstrip"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_right")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "rstrip"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indent_lines")))) {
        cell_store(&v_prefix, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_prefix, "prefix"), &v_str("\n"))), { let v_prefix = v_prefix.clone(); move || v_bool(py_contains(&cell_load(&v_prefix, "prefix"), &v_str("\r"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": indent_lines の行頭に付ける文字列に改行は入れられません"]))], &Vec::new()));
        }
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        cell_store(&v_result, py_call(&py_attr(&v_str("\n"), "join"), &vec![{ let v_lines = v_lines.clone(); let v_prefix = v_prefix.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t21_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t21_pull = t21_pull.clone(); let v_lines = v_lines.clone(); let v_prefix = v_prefix.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t22_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t22_item) = t22_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t22_item);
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
} }], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": indent_lines の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dedent_lines")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dedent_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("number_lines")))) {
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        cell_store(&v_result, py_call(&py_attr(&v_str("\n"), "join"), &vec![{ let v_lines = v_lines.clone(); {
    let v_entry = cell(v_unbound());
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_lines, "lines")], &py_kwargs(vec![(Some("start"), v_int(1))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t23_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t23_pull = t23_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t24_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t24_item) = t24_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t25_unpack = py_unpack(&t24_item, 2);
                cell_store(&v_index, t25_unpack[0].clone());
                cell_store(&v_entry, t25_unpack[1].clone());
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
} }], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": number_lines の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_blank"), v_str("is_digits"), v_str("is_letters"), v_str("is_palindrome")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_blank")))) {
            signal_return(v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_digits")))) {
            signal_return(py_and(&py_call(&py_builtin("bool"), &vec![cell_load(&v_text, "text")], &Vec::new()), { let v_text = v_text.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t26_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t26_pull = t26_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t27_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t27_item) = t27_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t27_item);
                return Some(v_bool(py_eq(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_str("Nd"))));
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
} }], &Vec::new()) }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_letters")))) {
            signal_return(py_and(&py_call(&py_builtin("bool"), &vec![cell_load(&v_text, "text")], &Vec::new()), { let v_text = v_text.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t28_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t28_pull = t28_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t29_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t29_item) = t29_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t29_item);
                return Some(py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_char, "char")], &Vec::new()), "startswith"), &vec![v_str("L")], &Vec::new()));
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
} }], &Vec::new()) }));
        }
        signal_return(v_bool(py_eq(&cell_load(&v_text, "text"), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("capitalize_text")))) {
        signal_return(py_bin_op("+", &py_call(&py_attr(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper"), &Vec::new(), &Vec::new()), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("title_case")))) {
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.re"), "re"), "split"), &vec![v_str("(\\s+)"), cell_load(&v_text, "text")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t30_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t30_pull = t30_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t31_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t31_item) = t31_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t31_item);
                return Some(py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_part, "part"), "isspace"), &Vec::new(), &Vec::new())), { let v_part = v_part.clone(); move || cell_load(&v_part, "part") }, { let v_part = v_part.clone(); move || py_bin_op("+", &py_call(&py_attr(&py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower"), &Vec::new(), &Vec::new())) }));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_case")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "swapcase"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_text")))) {
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("collapse_spaces")))) {
        signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("truncate_text")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("文字数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": truncate_text の文字数は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_length, "length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": truncate_text の文字数は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))], &Vec::new()));
        }
        cell_store(&v_marker, v_str("…"));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))) {
            cell_store(&v_marker, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &cell_load(&v_length, "length")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &py_call(&py_builtin("len"), &vec![cell_load(&v_marker, "marker")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": truncate_text の文字数は省略記号の長さ以上で書いてください"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("-", &cell_load(&v_length, "length"), &py_call(&py_builtin("len"), &vec![cell_load(&v_marker, "marker")], &Vec::new())), step: v_none() }))), &cell_load(&v_marker, "marker")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ensure_prefix"), v_str("ensure_suffix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_part, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ensure_prefix")))) {
            cell_store(&v_result, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![cell_load(&v_part, "part")], &Vec::new())), { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }, { let v_part = v_part.clone(); let v_text = v_text.clone(); move || py_bin_op("+", &cell_load(&v_part, "part"), &cell_load(&v_text, "text")) }));
        } else {
            cell_store(&v_result, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "endswith"), &vec![cell_load(&v_part, "part")], &Vec::new())), { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }, { let v_text = v_text.clone(); let v_part = v_part.clone(); move || py_bin_op("+", &cell_load(&v_text, "text"), &cell_load(&v_part, "part")) }));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("snake_case"), v_str("camel_case"), v_str("kebab_case")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_self, "self"), "_case_words"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("snake_case")))) {
            signal_return(py_call(&py_attr(&v_str("_"), "join"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t32_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t32_pull = t32_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t33_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t33_item) = t33_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t33_item);
                return Some(py_call(&py_attr(&cell_load(&v_word, "word"), "lower"), &Vec::new(), &Vec::new()));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kebab_case")))) {
            signal_return(py_call(&py_attr(&v_str("-"), "join"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t34_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t34_pull = t34_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t35_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t35_item) = t35_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t35_item);
                return Some(py_call(&py_attr(&cell_load(&v_word, "word"), "lower"), &Vec::new(), &Vec::new()));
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
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            signal_return(v_str(""));
        }
        signal_return(py_bin_op("+", &py_call(&py_attr(&py_subscript(&cell_load(&v_words, "words"), &v_int(0)), "lower"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t36_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t36_pull = t36_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t37_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t37_item) = t37_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t37_item);
                return Some(py_bin_op("+", &py_call(&py_attr(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower"), &Vec::new(), &Vec::new())));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("normalize_text")))) {
        cell_store(&v_form, v_str("NFC"));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_form, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("NFC"), v_str("NFD"), v_str("NFKC"), v_str("NFKD")]), &cell_load(&v_form, "form"))))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": normalize_text の形式は \"NFC\" / \"NFD\" / \"NFKC\" / \"NFKD\" のどれかで書いてください"]))], &Vec::new()));
            }
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "normalize"), &vec![cell_load(&v_form, "form"), cell_load(&v_text, "text")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("strip_accents")))) {
        cell_store(&v_decomposed, py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "normalize"), &vec![v_str("NFKD"), cell_load(&v_text, "text")], &Vec::new()));
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "normalize"), &vec![v_str("NFC"), py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_decomposed = v_decomposed.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_decomposed, "decomposed")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t38_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t38_pull = t38_pull.clone(); let v_decomposed = v_decomposed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t39_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t39_item) = t39_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t39_item);
                if !(py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_str("Mn")))))) { continue; }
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
} }], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("squeeze_chars")))) {
        cell_store(&v_targets, v_none());
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_targets, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_targets, "targets")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": squeeze_chars の対象文字は空にできません"]))], &Vec::new()));
            }
        }
        cell_store(&v_squeezed, v_list(vec![]));
        let t40_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t42_item) = py_iter_next(&t40_iter) else { break; };
            cell_store(&v_char, t42_item);
            let t43_code = py_run_loop_body({ let v_squeezed = v_squeezed.clone(); let v_char = v_char.clone(); let v_targets = v_targets.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_squeezed, "squeezed"), { let v_squeezed = v_squeezed.clone(); let v_char = v_char.clone(); let v_targets = v_targets.clone(); move || py_and(&v_bool(py_eq(&py_subscript(&cell_load(&v_squeezed, "squeezed"), &py_unary("-", &v_int(1))), &cell_load(&v_char, "char"))), { let v_targets = v_targets.clone(); let v_char = v_char.clone(); move || py_or(&v_bool(py_is(&cell_load(&v_targets, "targets"), &v_none())), { let v_char = v_char.clone(); let v_targets = v_targets.clone(); move || v_bool(py_contains(&cell_load(&v_targets, "targets"), &cell_load(&v_char, "char"))) }) }) })) {
        signal_continue();
    }
    let _ = py_call(&py_attr(&cell_load(&v_squeezed, "squeezed"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
} });
            if t43_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_squeezed, "squeezed")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate_text")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回す文字数")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        cell_store(&v_shift, py_bin_op("%", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())));
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_chunks")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("塊の文字数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_chunks の塊の文字数は 1 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_chunks の塊の文字数は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までです"]))], &Vec::new()));
        }
        signal_return({ let v_text = v_text.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t44_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), cell_load(&v_size, "size")], &Vec::new()));
    loop {
        let Some(t45_item) = py_iter_next(&t44_iter) else { break; };
        cell_store(&v_start, t45_item);
        items.push(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() }))));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_sentences")))) {
        cell_store(&v_sentences, v_list(vec![]));
        cell_store(&v_start, v_int(0));
        let t46_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        loop {
            let Some(t48_item) = py_iter_next(&t46_iter) else { break; };
            let t49_unpack = py_unpack(&t48_item, 2);
            cell_store(&v_index, t49_unpack[0].clone());
            cell_store(&v_char, t49_unpack[1].clone());
            let t50_code = py_run_loop_body({ let v_char = v_char.clone(); let v_index = v_index.clone(); let v_text = v_text.clone(); let v_sentence = v_sentence.clone(); let v_start = v_start.clone(); let v_sentences = v_sentences.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&v_str("。！？.!?"), &cell_load(&v_char, "char"))))) {
        signal_continue();
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("."))), { let v_index = v_index.clone(); let v_text = v_text.clone(); move || py_and(&{
    let t51_cmp = v_int(0);
    let mut t52_cmp_result = true;
    let t53_cmp = if t52_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t52_cmp_result && !py_compare_op("<", &t51_cmp, &t53_cmp) { t52_cmp_result = false; }
    let t54_cmp = if t52_cmp_result { py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_int(1)) } else { v_none() };
    if t52_cmp_result && !py_compare_op("<", &t53_cmp, &t54_cmp) { t52_cmp_result = false; }
    v_bool(t52_cmp_result)
}, { let v_text = v_text.clone(); let v_index = v_index.clone(); move || py_and(&py_call(&py_attr(&py_subscript(&cell_load(&v_text, "text"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), "isdigit"), &Vec::new(), &Vec::new()), { let v_text = v_text.clone(); let v_index = v_index.clone(); move || py_call(&py_attr(&py_subscript(&cell_load(&v_text, "text"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), "isdigit"), &Vec::new(), &Vec::new()) }) }) })) {
        signal_continue();
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("。"), v_str("！"), v_str("？"), v_str("."), v_str("!"), v_str("?")]), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(2)), step: v_none() })))))) {
        signal_continue();
    }
    cell_store(&v_sentence, py_call(&py_attr(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), step: v_none() }))), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&cell_load(&v_sentence, "sentence")) {
        let _ = py_call(&py_attr(&cell_load(&v_sentences, "sentences"), "append"), &vec![cell_load(&v_sentence, "sentence")], &Vec::new());
    }
    cell_store(&v_start, py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)));
} });
            if t50_code == 1 { break; }
        }
        cell_store(&v_tail, py_call(&py_attr(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() }))), "strip"), &Vec::new(), &Vec::new()));
        if py_truthy(&cell_load(&v_tail, "tail")) {
            let _ = py_call(&py_attr(&cell_load(&v_sentences, "sentences"), "append"), &vec![cell_load(&v_tail, "tail")], &Vec::new());
        }
        signal_return(cell_load(&v_sentences, "sentences"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("partition_text"), v_str("rpartition_text")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_separator, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_separator, "separator")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切りは空にできません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("partition_text")))) {
            let t55_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_text, "text"), "partition"), &vec![cell_load(&v_separator, "separator")], &Vec::new()), 3);
            cell_store(&v_before, t55_unpack[0].clone());
            cell_store(&v_found, t55_unpack[1].clone());
            cell_store(&v_after, t55_unpack[2].clone());
        } else {
            let t56_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_text, "text"), "rpartition"), &vec![cell_load(&v_separator, "separator")], &Vec::new()), 3);
            cell_store(&v_before, t56_unpack[0].clone());
            cell_store(&v_found, t56_unpack[1].clone());
            cell_store(&v_after, t56_unpack[2].clone());
        }
        signal_return(v_list(vec![cell_load(&v_before, "before"), cell_load(&v_found, "found"), cell_load(&v_after, "after")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_ascii")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "isascii"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pascal_case"), v_str("constant_case")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_self, "self"), "_case_words"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("constant_case")))) {
            signal_return(py_call(&py_attr(&v_str("_"), "join"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t57_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t57_pull = t57_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t58_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t58_item) = t58_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t58_item);
                return Some(py_call(&py_attr(&cell_load(&v_word, "word"), "upper"), &Vec::new(), &Vec::new()));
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
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t59_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t59_pull = t59_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t60_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t60_item) = t60_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t60_item);
                return Some(py_bin_op("+", &py_call(&py_attr(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower"), &Vec::new(), &Vec::new())));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sentence_case")))) {
        cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_stripped, "stripped")))) {
            signal_return(v_str(""));
        }
        signal_return(py_bin_op("+", &py_call(&py_attr(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower"), &Vec::new(), &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("initials")))) {
        cell_store(&v_separator, v_str(""));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_separator, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_separator, "separator"), "join"), &vec![{ let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t61_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t61_pull = t61_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t62_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t62_item) = t62_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t62_item);
                return Some(py_call(&py_attr(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper"), &Vec::new(), &Vec::new()));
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
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": initials の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_word"), v_str("last_word"), v_str("longest_word"), v_str("shortest_word")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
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
            signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_words, "words")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
        }
        signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_words, "words")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("char_counts")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t63_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t65_item) = py_iter_next(&t63_iter) else { break; };
            cell_store(&v_char, t65_item);
            let t66_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_char = v_char.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_char, "char"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t66_code == 1 { break; }
        }
        signal_return(cell_load(&v_counts, "counts"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("most_common_char")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": most_common_char は空の文字列には使えません"]))], &Vec::new()));
        }
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t67_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
            cell_store(&v_char, t69_item);
            let t70_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_char = v_char.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_char, "char"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t70_code == 1 { break; }
        }
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_counts, "counts")], &py_kwargs(vec![(Some("key"), { let v_counts = v_counts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t71_bound = py_bind("<lambda>", &["char"], vec![], &[], vec![], args, kwargs);
let v_char = cell(t71_bound[0].clone());
py_run_func({ let v_char = v_char.clone(); let v_counts = v_counts.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char")));
} })
}) })])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("edit_distance")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": edit_distance は長さの積が ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " までの文字列に使えます"]))], &Vec::new()));
        }
        cell_store(&v_previous, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), &v_int(1))], &Vec::new())], &Vec::new()));
        let t72_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_text, "text")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t74_item) = py_iter_next(&t72_iter) else { break; };
            let t75_unpack = py_unpack(&t74_item, 2);
            cell_store(&v_index, t75_unpack[0].clone());
            cell_store(&v_char, t75_unpack[1].clone());
            let t76_code = py_run_loop_body({ let v_current = v_current.clone(); let v_index = v_index.clone(); let v_position = v_position.clone(); let v_other_char = v_other_char.clone(); let v_other = v_other.clone(); let v_previous = v_previous.clone(); let v_char = v_char.clone(); move || {
    cell_store(&v_current, v_list(vec![cell_load(&v_index, "index")]));
    let t77_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_other, "other")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t79_item) = py_iter_next(&t77_iter) else { break; };
        let t80_unpack = py_unpack(&t79_item, 2);
        cell_store(&v_position, t80_unpack[0].clone());
        cell_store(&v_other_char, t80_unpack[1].clone());
        let t81_code = py_run_loop_body({ let v_current = v_current.clone(); let v_previous = v_previous.clone(); let v_position = v_position.clone(); let v_char = v_char.clone(); let v_other_char = v_other_char.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_current, "current"), "append"), &vec![py_call(&py_builtin("min"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_previous, "previous"), &cell_load(&v_position, "position")), &v_int(1)), py_bin_op("+", &py_subscript(&cell_load(&v_current, "current"), &py_bin_op("-", &cell_load(&v_position, "position"), &v_int(1))), &v_int(1)), py_bin_op("+", &py_subscript(&cell_load(&v_previous, "previous"), &py_bin_op("-", &cell_load(&v_position, "position"), &v_int(1))), &v_bool((!py_eq(&cell_load(&v_char, "char"), &cell_load(&v_other_char, "other_char")))))], &Vec::new())], &Vec::new());
} });
        if t81_code == 1 { break; }
    }
    cell_store(&v_previous, cell_load(&v_current, "current"));
} });
            if t76_code == 1 { break; }
        }
        signal_return(py_subscript(&cell_load(&v_previous, "previous"), &py_unary("-", &v_int(1))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("contains_any"), v_str("contains_all")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_parts, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_checked, v_list(vec![]));
        let t82_iter = py_iterate(&cell_load(&v_parts, "parts"));
        loop {
            let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
            cell_store(&v_part, t84_item);
            let t85_code = py_run_loop_body({ let v_part = v_part.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_checked = v_checked.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_part, "part"), py_builtin("str")], &Vec::new()))), { let v_part = v_part.clone(); move || v_bool(!py_truthy(&cell_load(&v_part, "part"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_checked, "checked"), "append"), &vec![cell_load(&v_part, "part")], &Vec::new());
} });
            if t85_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contains_any")))) {
            signal_return(py_call(&py_builtin("any"), &vec![{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t86_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t86_pull = t86_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t87_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t87_item) = t87_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t87_item);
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("all"), &vec![{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t88_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t88_pull = t88_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t89_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t89_item) = t89_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t89_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("dot_case"), v_str("train_case")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_self, "self"), "_case_words"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dot_case")))) {
            signal_return(py_call(&py_attr(&v_str("."), "join"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t90_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t90_pull = t90_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t91_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t91_item) = t91_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t91_item);
                return Some(py_call(&py_attr(&cell_load(&v_word, "word"), "lower"), &Vec::new(), &Vec::new()));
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
        signal_return(py_call(&py_attr(&v_str("-"), "join"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t92_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t92_pull = t92_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t93_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t93_item) = t93_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t93_item);
                return Some(py_bin_op("+", &py_call(&py_attr(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), "upper"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), "lower"), &Vec::new(), &Vec::new())));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_words"), v_str("sort_words")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_words")))) {
            signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_words, "words")], &Vec::new())], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_words, "words")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nth_word")))) {
        cell_store(&v_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("何番目か")], &Vec::new()));
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t94_cmp = v_int(1);
    let mut t95_cmp_result = true;
    let t96_cmp = if t95_cmp_result { cell_load(&v_number, "number") } else { v_none() };
    if t95_cmp_result && !py_compare_op("<=", &t94_cmp, &t96_cmp) { t95_cmp_result = false; }
    let t97_cmp = if t95_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()) } else { v_none() };
    if t95_cmp_result && !py_compare_op("<=", &t96_cmp, &t97_cmp) { t95_cmp_result = false; }
    v_bool(t95_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_word の何番目かは 1 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        signal_return(py_subscript(&cell_load(&v_words, "words"), &py_bin_op("-", &cell_load(&v_number, "number"), &v_int(1))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_line"), v_str("last_line")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
            signal_return(v_str(""));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_line")))), { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &v_int(0)) }, { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("word_counts"), v_str("most_common_word")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t98_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t100_item) = py_iter_next(&t98_iter) else { break; };
            cell_store(&v_word, t100_item);
            let t101_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_word = v_word.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_word, "word"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_word, "word"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t101_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("word_counts")))) {
            signal_return(cell_load(&v_counts, "counts"));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_counts, "counts")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": most_common_word は単語の無い文字列には使えません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_counts, "counts")], &py_kwargs(vec![(Some("key"), { let v_counts = v_counts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t102_bound = py_bind("<lambda>", &["word"], vec![], &[], vec![], args, kwargs);
let v_word = cell(t102_bound[0].clone());
py_run_func({ let v_word = v_word.clone(); let v_counts = v_counts.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_word, "word")));
} })
}) })])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("least_common_char")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": least_common_char は空の文字列には使えません"]))], &Vec::new()));
        }
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t103_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t105_item) = py_iter_next(&t103_iter) else { break; };
            cell_store(&v_char, t105_item);
            let t106_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_char = v_char.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_char, "char"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t106_code == 1 { break; }
        }
        signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_counts, "counts")], &py_kwargs(vec![(Some("key"), { let v_counts = v_counts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("<lambda>", &["char"], vec![], &[], vec![], args, kwargs);
let v_char = cell(t107_bound[0].clone());
py_run_func({ let v_char = v_char.clone(); let v_counts = v_counts.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char")));
} })
}) })])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_word_length")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": average_word_length は単語の無い文字列には使えません"]))], &Vec::new()));
        }
        signal_return(py_bin_op("/", &py_call(&py_builtin("sum"), &vec![{ let v_words = v_words.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t108_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t108_pull = t108_pull.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t109_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t109_item) = t109_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t109_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_anagram")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(v_bool(py_eq(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_call(&py_builtin("sorted"), &vec![cell_load(&v_other, "other")], &Vec::new()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hamming_distance")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hamming_distance は同じ文字数の文字列同士で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_text = v_text.clone(); let v_other = v_other.clone(); {
    let v_char = cell(v_unbound());
    let v_other_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_text, "text"), cell_load(&v_other, "other")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t110_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let v_other_char = v_other_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t110_pull = t110_pull.clone(); let v_text = v_text.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t111_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t111_item) = t111_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t112_unpack = py_unpack(&t111_item, 2);
                cell_store(&v_char, t112_unpack[0].clone());
                cell_store(&v_other_char, t112_unpack[1].clone());
                if !(py_truthy(&v_bool((!py_eq(&cell_load(&v_char, "char"), &cell_load(&v_other_char, "other_char")))))) { continue; }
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("starts_with_any"), v_str("ends_with_any")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_parts, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_checked, v_list(vec![]));
        let t113_iter = py_iterate(&cell_load(&v_parts, "parts"));
        loop {
            let Some(t115_item) = py_iter_next(&t113_iter) else { break; };
            cell_store(&v_part, t115_item);
            let t116_code = py_run_loop_body({ let v_part = v_part.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_checked = v_checked.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_part, "part"), py_builtin("str")], &Vec::new()))), { let v_part = v_part.clone(); move || v_bool(!py_truthy(&cell_load(&v_part, "part"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_checked, "checked"), "append"), &vec![cell_load(&v_part, "part")], &Vec::new());
} });
            if t116_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("starts_with_any")))) {
            signal_return(py_call(&py_builtin("any"), &vec![{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t117_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t117_pull = t117_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t118_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t118_item) = t118_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t118_item);
                return Some(py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![cell_load(&v_part, "part")], &Vec::new()));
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
        signal_return(py_call(&py_builtin("any"), &vec![{ let v_checked = v_checked.clone(); let v_text = v_text.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t119_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t119_pull = t119_pull.clone(); let v_checked = v_checked.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t120_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t120_item) = t120_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t120_item);
                return Some(py_call(&py_attr(&cell_load(&v_text, "text"), "endswith"), &vec![cell_load(&v_part, "part")], &Vec::new()));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_unique_char"), v_str("last_unique_char")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t121_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
            cell_store(&v_char, t123_item);
            let t124_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_char = v_char.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_char, "char"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_char, "char"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t124_code == 1 { break; }
        }
        cell_store(&v_unique, { let v_text = v_text.clone(); let v_counts = v_counts.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t125_iter = py_iterate(&cell_load(&v_text, "text"));
    loop {
        let Some(t126_item) = py_iter_next(&t125_iter) else { break; };
        cell_store(&v_char, t126_item);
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
        let t127_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t129_item) = py_iter_next(&t127_iter) else { break; };
            cell_store(&v_char, t129_item);
            let t130_code = py_run_loop_body({ let v_char = v_char.clone(); let v_result = v_result.clone(); let v_upper_next = v_upper_next.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_char, "char"), "isalpha"), &Vec::new(), &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_cond(py_truthy(&cell_load(&v_upper_next, "upper_next")), { let v_char = v_char.clone(); move || py_call(&py_attr(&cell_load(&v_char, "char"), "upper"), &Vec::new(), &Vec::new()) }, { let v_char = v_char.clone(); move || py_call(&py_attr(&cell_load(&v_char, "char"), "lower"), &Vec::new(), &Vec::new()) })], &Vec::new());
        cell_store(&v_upper_next, v_bool(!py_truthy(&cell_load(&v_upper_next, "upper_next"))));
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
    }
} });
            if t130_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rot13_text"), v_str("caesar_shift")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_shift, v_int(13));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("caesar_shift")))) {
            cell_store(&v_shift, py_bin_op("%", &py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()), &v_int(26)));
        }
        cell_store(&v_result, v_list(vec![]));
        let t131_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t133_item) = py_iter_next(&t131_iter) else { break; };
            cell_store(&v_char, t133_item);
            let t134_code = py_run_loop_body({ let v_char = v_char.clone(); let v_result = v_result.clone(); let v_shift = v_shift.clone(); move || {
    if py_truthy(&{
    let t135_cmp = v_str("a");
    let mut t136_cmp_result = true;
    let t137_cmp = if t136_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t136_cmp_result && !py_compare_op("<=", &t135_cmp, &t137_cmp) { t136_cmp_result = false; }
    let t138_cmp = if t136_cmp_result { v_str("z") } else { v_none() };
    if t136_cmp_result && !py_compare_op("<=", &t137_cmp, &t138_cmp) { t136_cmp_result = false; }
    v_bool(t136_cmp_result)
}) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_builtin("chr"), &vec![py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &py_call(&py_builtin("ord"), &vec![v_str("a")], &Vec::new())), &cell_load(&v_shift, "shift")), &v_int(26)), &py_call(&py_builtin("ord"), &vec![v_str("a")], &Vec::new()))], &Vec::new())], &Vec::new());
    } else {
        if py_truthy(&{
    let t139_cmp = v_str("A");
    let mut t140_cmp_result = true;
    let t141_cmp = if t140_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t140_cmp_result && !py_compare_op("<=", &t139_cmp, &t141_cmp) { t140_cmp_result = false; }
    let t142_cmp = if t140_cmp_result { v_str("Z") } else { v_none() };
    if t140_cmp_result && !py_compare_op("<=", &t141_cmp, &t142_cmp) { t140_cmp_result = false; }
    v_bool(t140_cmp_result)
}) {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_builtin("chr"), &vec![py_bin_op("+", &py_bin_op("%", &py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &py_call(&py_builtin("ord"), &vec![v_str("A")], &Vec::new())), &cell_load(&v_shift, "shift")), &v_int(26)), &py_call(&py_builtin("ord"), &vec![v_str("A")], &Vec::new()))], &Vec::new())], &Vec::new());
        } else {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
        }
    }
} });
            if t134_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mask_text")))) {
        cell_store(&v_keep, v_int(1));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_keep, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("残す文字数")], &Vec::new()));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_keep, "keep"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": mask_text の残す文字数は 0 以上で書いてください"]))], &Vec::new()));
            }
        }
        if py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_bin_op("*", &cell_load(&v_keep, "keep"), &v_int(2))))) {
            signal_return(py_bin_op("*", &v_str("*"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_keep, "keep"), &v_int(0)))) {
            signal_return(py_bin_op("*", &v_str("*"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_keep, "keep"), step: v_none() }))), &py_bin_op("*", &v_str("*"), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_bin_op("*", &cell_load(&v_keep, "keep"), &v_int(2))))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_keep, "keep")), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_empty_lines"), v_str("sort_lines"), v_str("unique_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_empty_lines")))) {
            cell_store(&v_lines, { let v_lines = v_lines.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t143_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t144_item) = py_iter_next(&t143_iter) else { break; };
        cell_store(&v_row, t144_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_row, "row"), "strip"), &Vec::new(), &Vec::new())) {
            items.push(cell_load(&v_row, "row"));
        }
    }
    v_list(items)
} });
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_lines")))) {
                cell_store(&v_lines, py_call(&py_builtin("sorted"), &vec![cell_load(&v_lines, "lines")], &Vec::new()));
            } else {
                cell_store(&v_seen, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
                cell_store(&v_kept, v_list(vec![]));
                let t145_iter = py_iterate(&cell_load(&v_lines, "lines"));
                loop {
                    let Some(t147_item) = py_iter_next(&t145_iter) else { break; };
                    cell_store(&v_row, t147_item);
                    let t148_code = py_run_loop_body({ let v_row = v_row.clone(); let v_seen = v_seen.clone(); let v_kept = v_kept.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_row, "row"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_row, "row")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_kept, "kept"), "append"), &vec![cell_load(&v_row, "row")], &Vec::new());
    }
} });
                    if t148_code == 1 { break; }
                }
                cell_store(&v_lines, cell_load(&v_kept, "kept"));
            }
        }
        signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_lines, "lines")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pangram")))) {
        cell_store(&v_letters, { let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t149_iter = py_iterate(&cell_load(&v_text, "text"));
    loop {
        let Some(t150_item) = py_iter_next(&t149_iter) else { break; };
        cell_store(&v_char, t150_item);
        if py_truthy(&py_and(&{
    let t151_cmp = v_str("a");
    let mut t152_cmp_result = true;
    let t153_cmp = if t152_cmp_result { py_call(&py_attr(&cell_load(&v_char, "char"), "lower"), &Vec::new(), &Vec::new()) } else { v_none() };
    if t152_cmp_result && !py_compare_op("<=", &t151_cmp, &t153_cmp) { t152_cmp_result = false; }
    let t154_cmp = if t152_cmp_result { v_str("z") } else { v_none() };
    if t152_cmp_result && !py_compare_op("<=", &t153_cmp, &t154_cmp) { t152_cmp_result = false; }
    v_bool(t152_cmp_result)
}, { let v_char = v_char.clone(); move || py_call(&py_attr(&cell_load(&v_char, "char"), "isascii"), &Vec::new(), &Vec::new()) })) {
            items.push(py_call(&py_attr(&cell_load(&v_char, "char"), "lower"), &Vec::new(), &Vec::new()));
        }
    }
    py_to_set(&items)
} });
        signal_return(v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_letters, "letters")], &Vec::new()), &v_int(26))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_isogram")))) {
        cell_store(&v_letters, { let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t155_iter = py_iterate(&cell_load(&v_text, "text"));
    loop {
        let Some(t156_item) = py_iter_next(&t155_iter) else { break; };
        cell_store(&v_char, t156_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_char, "char"), "isalpha"), &Vec::new(), &Vec::new())) {
            items.push(py_call(&py_attr(&cell_load(&v_char, "char"), "lower"), &Vec::new(), &Vec::new()));
        }
    }
    v_list(items)
} });
        signal_return(v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_letters, "letters")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_letters, "letters")], &Vec::new())], &Vec::new()))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("find_any"), v_str("find_last_any"), v_str("count_any"), v_str("replace_any"), v_str("remove_any"), v_str("split_any")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_candidates, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_candidates"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_matches, py_call(&py_attr(&cell_load(&v_self, "self"), "_find_any_matches"), &vec![cell_load(&v_text, "text"), cell_load(&v_candidates, "candidates")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("find_any")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_matches, "matches")), { let v_matches = v_matches.clone(); move || py_subscript(&py_subscript(&cell_load(&v_matches, "matches"), &v_int(0)), &v_int(0)) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("find_last_any")))) {
            cell_store(&v_positions, { let v_text = v_text.clone(); let v_candidates = v_candidates.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t157_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t158_item) = py_iter_next(&t157_iter) else { break; };
        cell_store(&v_index, t158_item);
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_candidates = v_candidates.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); {
    let v_candidate = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_candidates, "candidates")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t159_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_candidate = v_candidate.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t159_pull = t159_pull.clone(); let v_candidates = v_candidates.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t160_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t160_item) = t160_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_candidate, t160_item);
                return Some(py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![cell_load(&v_candidate, "candidate"), cell_load(&v_index, "index")], &Vec::new()));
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
} }], &Vec::new())) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} });
            signal_return(py_cond(py_truthy(&cell_load(&v_positions, "positions")), { let v_positions = v_positions.clone(); move || py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_any")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matches, "matches")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_any")))) {
            cell_store(&v_parts, v_list(vec![]));
            cell_store(&v_start, v_int(0));
            let t161_iter = py_iterate(&cell_load(&v_matches, "matches"));
            loop {
                let Some(t163_item) = py_iter_next(&t161_iter) else { break; };
                let t164_unpack = py_unpack(&t163_item, 2);
                cell_store(&v_index, t164_unpack[0].clone());
                cell_store(&v_candidate, t164_unpack[1].clone());
                let t165_code = py_run_loop_body({ let v_parts = v_parts.clone(); let v_text = v_text.clone(); let v_start = v_start.clone(); let v_index = v_index.clone(); let v_candidate = v_candidate.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_parts, "parts"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_index, "index"), step: v_none() })))], &Vec::new());
    cell_store(&v_start, py_bin_op("+", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new())));
} });
                if t165_code == 1 { break; }
            }
            let _ = py_call(&py_attr(&cell_load(&v_parts, "parts"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))], &Vec::new());
            signal_return(cell_load(&v_parts, "parts"));
        }
        cell_store(&v_replacement, v_str(""));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_any")))) {
            cell_store(&v_replacement, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        cell_store(&v_result_parts, v_list(vec![]));
        cell_store(&v_result_length, v_int(0));
        cell_store(&v_start, v_int(0));
        let t166_iter = py_iterate(&cell_load(&v_matches, "matches"));
        loop {
            let Some(t168_item) = py_iter_next(&t166_iter) else { break; };
            let t169_unpack = py_unpack(&t168_item, 2);
            cell_store(&v_index, t169_unpack[0].clone());
            cell_store(&v_candidate, t169_unpack[1].clone());
            let t170_code = py_run_loop_body({ let v_result_parts = v_result_parts.clone(); let v_text = v_text.clone(); let v_start = v_start.clone(); let v_index = v_index.clone(); let v_replacement = v_replacement.clone(); let v_result_length = v_result_length.clone(); let v_candidate = v_candidate.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result_parts, "result_parts"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_index, "index"), step: v_none() })))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_result_parts, "result_parts"), "append"), &vec![cell_load(&v_replacement, "replacement")], &Vec::new());
    cell_store(&v_result_length, py_aug_assign("+", &cell_load(&v_result_length, "result_length"), &py_bin_op("+", &py_bin_op("-", &cell_load(&v_index, "index"), &cell_load(&v_start, "start")), &py_call(&py_builtin("len"), &vec![cell_load(&v_replacement, "replacement")], &Vec::new()))));
    cell_store(&v_start, py_bin_op("+", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new())));
} });
            if t170_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_result_parts, "result_parts"), "append"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))], &Vec::new());
        cell_store(&v_result_length, py_aug_assign("+", &cell_load(&v_result_length, "result_length"), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &cell_load(&v_start, "start"))));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result_parts, "result_parts")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trim_chars"), v_str("trim_left_chars"), v_str("trim_right_chars")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_chars, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_chars, "chars")))) {
            signal_return(cell_load(&v_text, "text"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_chars")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &vec![cell_load(&v_chars, "chars")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_left_chars")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "lstrip"), &vec![cell_load(&v_chars, "chars")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "rstrip"), &vec![cell_load(&v_chars, "chars")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hiragana_to_katakana"), v_str("katakana_to_hiragana")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, v_list(vec![]));
        let t171_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t173_item) = py_iter_next(&t171_iter) else { break; };
            cell_store(&v_char, t173_item);
            let t174_code = py_run_loop_body({ let v_code = v_code.clone(); let v_char = v_char.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_code, py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()));
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hiragana_to_katakana"))), { let v_code = v_code.clone(); move || py_or(&{
    let t179_cmp = v_int(12353);
    let mut t180_cmp_result = true;
    let t181_cmp = if t180_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t180_cmp_result && !py_compare_op("<=", &t179_cmp, &t181_cmp) { t180_cmp_result = false; }
    let t182_cmp = if t180_cmp_result { v_int(12438) } else { v_none() };
    if t180_cmp_result && !py_compare_op("<=", &t181_cmp, &t182_cmp) { t180_cmp_result = false; }
    v_bool(t180_cmp_result)
}, { let v_code = v_code.clone(); move || {
    let t175_cmp = v_int(12445);
    let mut t176_cmp_result = true;
    let t177_cmp = if t176_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t176_cmp_result && !py_compare_op("<=", &t175_cmp, &t177_cmp) { t176_cmp_result = false; }
    let t178_cmp = if t176_cmp_result { v_int(12447) } else { v_none() };
    if t176_cmp_result && !py_compare_op("<=", &t177_cmp, &t178_cmp) { t176_cmp_result = false; }
    v_bool(t176_cmp_result)
} }) })) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_builtin("chr"), &vec![py_bin_op("+", &cell_load(&v_code, "code"), &v_int(96))], &Vec::new())], &Vec::new());
    } else {
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("katakana_to_hiragana"))), { let v_code = v_code.clone(); move || py_or(&{
    let t187_cmp = v_int(12449);
    let mut t188_cmp_result = true;
    let t189_cmp = if t188_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t188_cmp_result && !py_compare_op("<=", &t187_cmp, &t189_cmp) { t188_cmp_result = false; }
    let t190_cmp = if t188_cmp_result { v_int(12538) } else { v_none() };
    if t188_cmp_result && !py_compare_op("<=", &t189_cmp, &t190_cmp) { t188_cmp_result = false; }
    v_bool(t188_cmp_result)
}, { let v_code = v_code.clone(); move || {
    let t183_cmp = v_int(12541);
    let mut t184_cmp_result = true;
    let t185_cmp = if t184_cmp_result { cell_load(&v_code, "code") } else { v_none() };
    if t184_cmp_result && !py_compare_op("<=", &t183_cmp, &t185_cmp) { t184_cmp_result = false; }
    let t186_cmp = if t184_cmp_result { v_int(12543) } else { v_none() };
    if t184_cmp_result && !py_compare_op("<=", &t185_cmp, &t186_cmp) { t184_cmp_result = false; }
    v_bool(t184_cmp_result)
} }) })) {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_builtin("chr"), &vec![py_bin_op("-", &cell_load(&v_code, "code"), &v_int(96))], &Vec::new())], &Vec::new());
        } else {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
        }
    }
} });
            if t174_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_hiragana"), v_str("is_katakana")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hiragana")))) {
            signal_return(py_call(&py_builtin("all"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t191_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t191_pull = t191_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t192_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t192_item) = t192_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t192_item);
                return Some(py_or(&{
    let t197_cmp = v_int(12353);
    let mut t198_cmp_result = true;
    let t199_cmp = if t198_cmp_result { py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()) } else { v_none() };
    if t198_cmp_result && !py_compare_op("<=", &t197_cmp, &t199_cmp) { t198_cmp_result = false; }
    let t200_cmp = if t198_cmp_result { v_int(12438) } else { v_none() };
    if t198_cmp_result && !py_compare_op("<=", &t199_cmp, &t200_cmp) { t198_cmp_result = false; }
    v_bool(t198_cmp_result)
}, { let v_char = v_char.clone(); move || {
    let t193_cmp = v_int(12445);
    let mut t194_cmp_result = true;
    let t195_cmp = if t194_cmp_result { py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()) } else { v_none() };
    if t194_cmp_result && !py_compare_op("<=", &t193_cmp, &t195_cmp) { t194_cmp_result = false; }
    let t196_cmp = if t194_cmp_result { v_int(12447) } else { v_none() };
    if t194_cmp_result && !py_compare_op("<=", &t195_cmp, &t196_cmp) { t194_cmp_result = false; }
    v_bool(t194_cmp_result)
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("all"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t201_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t201_pull = t201_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t202_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t202_item) = t202_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t202_item);
                return Some(py_or(&{
    let t207_cmp = v_int(12449);
    let mut t208_cmp_result = true;
    let t209_cmp = if t208_cmp_result { py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()) } else { v_none() };
    if t208_cmp_result && !py_compare_op("<=", &t207_cmp, &t209_cmp) { t208_cmp_result = false; }
    let t210_cmp = if t208_cmp_result { v_int(12538) } else { v_none() };
    if t208_cmp_result && !py_compare_op("<=", &t209_cmp, &t210_cmp) { t208_cmp_result = false; }
    v_bool(t208_cmp_result)
}, { let v_char = v_char.clone(); move || {
    let t203_cmp = v_int(12541);
    let mut t204_cmp_result = true;
    let t205_cmp = if t204_cmp_result { py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()) } else { v_none() };
    if t204_cmp_result && !py_compare_op("<=", &t203_cmp, &t205_cmp) { t204_cmp_result = false; }
    let t206_cmp = if t204_cmp_result { v_int(12543) } else { v_none() };
    if t204_cmp_result && !py_compare_op("<=", &t205_cmp, &t206_cmp) { t204_cmp_result = false; }
    v_bool(t204_cmp_result)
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_words"), v_str("drop_words"), v_str("take_lines"), v_str("drop_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_words"), v_str("drop_words")]), &cell_load(&v_name, "name")))), move || v_str("単語数"), move || v_str("行数")));
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_label, "label")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_words"), v_str("drop_words")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_words")))) {
                signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))], &Vec::new()));
        }
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_lines")))) {
            signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![py_subscript(&cell_load(&v_lines, "lines"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![py_subscript(&cell_load(&v_lines, "lines"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_lines")))) {
        signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![py_call(&py_builtin("reversed"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_chars")))) {
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![py_call(&py_builtin("sorted"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("unique_words"), v_str("unique_chars")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("unique_words")))) {
            cell_store(&v_seen_words, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
            cell_store(&v_kept_words, v_list(vec![]));
            let t211_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
            loop {
                let Some(t213_item) = py_iter_next(&t211_iter) else { break; };
                cell_store(&v_word, t213_item);
                let t214_code = py_run_loop_body({ let v_word = v_word.clone(); let v_seen_words = v_seen_words.clone(); let v_kept_words = v_kept_words.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_seen_words, "seen_words"), &cell_load(&v_word, "word"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_seen_words, "seen_words"), "add"), &vec![cell_load(&v_word, "word")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_kept_words, "kept_words"), "append"), &vec![cell_load(&v_word, "word")], &Vec::new());
    }
} });
                if t214_code == 1 { break; }
            }
            signal_return(cell_load(&v_kept_words, "kept_words"));
        }
        cell_store(&v_seen_chars, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
        cell_store(&v_kept_chars, v_list(vec![]));
        let t215_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t217_item) = py_iter_next(&t215_iter) else { break; };
            cell_store(&v_char, t217_item);
            let t218_code = py_run_loop_body({ let v_char = v_char.clone(); let v_seen_chars = v_seen_chars.clone(); let v_kept_chars = v_kept_chars.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_seen_chars, "seen_chars"), &cell_load(&v_char, "char"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_seen_chars, "seen_chars"), "add"), &vec![cell_load(&v_char, "char")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_kept_chars, "kept_chars"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
    }
} });
            if t218_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_kept_chars, "kept_chars")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("longest_line"), v_str("shortest_line")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_line")))) {
            signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_lines, "lines")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
        }
        signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_lines, "lines")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("line_lengths")))) {
        signal_return({ let v_self = v_self.clone(); let v_text = v_text.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t219_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t220_item) = py_iter_next(&t219_iter) else { break; };
        cell_store(&v_row, t220_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("word_lengths")))) {
        signal_return({ let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t221_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t222_item) = py_iter_next(&t221_iter) else { break; };
        cell_store(&v_word, t222_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_unique_words")))) {
        signal_return(py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("center_chars"), v_str("center_words")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("center_chars")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の文字列のcenter_charsは取り出せません"]))], &Vec::new()));
            }
            cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_int(2)));
            if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_int(2))) {
                signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
            }
            signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
        }
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 単語の無い文字列のcenter_wordsは取り出せません"]))], &Vec::new()));
        }
        cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()), &v_int(2))) {
            signal_return(py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("every_nth_word"), v_str("every_nth_char")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_step, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の間隔は 1 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("every_nth_word")))) {
            signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![py_subscript(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: cell_load(&v_step, "step") })))], &Vec::new()));
        }
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: cell_load(&v_step, "step") }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_at_least_length"), v_str("words_at_most_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("長さ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長さは 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("words_at_least_length")))) {
            signal_return({ let v_text = v_text.clone(); let v_length = v_length.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t223_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t224_item) = py_iter_next(&t223_iter) else { break; };
        cell_store(&v_word, t224_item);
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_length, "length")))) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_text = v_text.clone(); let v_length = v_length.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t225_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t226_item) = py_iter_next(&t225_iter) else { break; };
        cell_store(&v_word, t226_item);
        if py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_length, "length")))) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_range_chars")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_chars の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_chars の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_chars の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_subscript(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) })))), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_each_word")))) {
        signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![{ let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t227_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t227_pull = t227_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t228_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t228_item) = t228_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t228_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_words_by_length")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wrap_words")))) {
        cell_store(&v_prefix, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_suffix, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        cell_store(&v_result_length, py_bin_op("+", &py_call(&py_builtin("sum"), &vec![{ let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t229_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t229_pull = t229_pull.clone(); let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t230_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t230_item) = t230_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t230_item);
                return Some(py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_prefix, "prefix")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new())), &py_call(&py_builtin("len"), &vec![cell_load(&v_suffix, "suffix")], &Vec::new())));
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
} }], &Vec::new()), &py_call(&py_builtin("max"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()), &v_int(1)), v_int(0)], &Vec::new())));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_words の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_builtin._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![{ let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t231_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t231_pull = t231_pull.clone(); let v_words = v_words.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t232_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t232_item) = t232_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t232_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_vowels"), v_str("count_consonants")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_vowels, py_call(&py_builtin("set"), &vec![v_str("aeiouAEIOU")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_vowels")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t233_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t233_pull = t233_pull.clone(); let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t234_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t234_item) = t234_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t234_item);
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t235_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t235_pull = t235_pull.clone(); let v_text = v_text.clone(); let v_vowels = v_vowels.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t236_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t236_item) = t236_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t236_item);
                if !(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_char, "char"), "isascii"), &Vec::new(), &Vec::new()), { let v_char = v_char.clone(); let v_vowels = v_vowels.clone(); move || py_and(&py_call(&py_attr(&cell_load(&v_char, "char"), "isalpha"), &Vec::new(), &Vec::new()), { let v_char = v_char.clone(); let v_vowels = v_vowels.clone(); move || v_bool((!py_contains(&cell_load(&v_vowels, "vowels"), &cell_load(&v_char, "char")))) }) }))) { continue; }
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_all_same_char")))) {
        signal_return(py_and(&py_call(&py_builtin("bool"), &vec![cell_load(&v_text, "text")], &Vec::new()), { let v_text = v_text.clone(); move || v_bool(py_eq(&py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()), &v_int(1))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_chars"), v_str("second_half_chars")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_int(1)), &v_int(2)));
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
        signal_return(py_subscript(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_shortest_word"), v_str("remove_longest_word")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 単語の無い文字列には ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる単語がありません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_shortest_word")))) {
            cell_store(&v_index, py_call(&py_builtin("min"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_words = v_words.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t237_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t237_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_words = v_words.clone(); move || {
    signal_return(py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))], &Vec::new()));
} })
}) })])));
        } else {
            cell_store(&v_index, py_call(&py_builtin("max"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_words = v_words.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t238_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t238_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_words = v_words.clone(); move || {
    signal_return(py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))], &Vec::new()));
} })
}) })])));
        }
        signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_index, "index"), step: v_none() }))), &py_subscript(&cell_load(&v_words, "words"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() }))))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range_chars"), v_str("rotate_range_chars")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        cell_store(&v_segment, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range_chars")))) {
            cell_store(&v_segment, py_call(&py_attr(&v_str(""), "join"), &vec![py_call(&py_builtin("sorted"), &vec![cell_load(&v_segment, "segment")], &Vec::new())], &Vec::new()));
        } else {
            cell_store(&v_shift, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()));
            if py_truthy(&cell_load(&v_segment, "segment")) {
                cell_store(&v_shift, py_aug_assign("%", &cell_load(&v_shift, "shift"), &py_call(&py_builtin("len"), &vec![cell_load(&v_segment, "segment")], &Vec::new())));
                cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
            }
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_between_lengths"), v_str("count_words_between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_low, "low"), &v_int(0))), { let v_high = v_high.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_high, "high"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限と上限は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_words, { let v_text = v_text.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t239_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t240_item) = py_iter_next(&t239_iter) else { break; };
        cell_store(&v_word, t240_item);
        if py_truthy(&{
    let t241_cmp = cell_load(&v_low, "low");
    let mut t242_cmp_result = true;
    let t243_cmp = if t242_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()) } else { v_none() };
    if t242_cmp_result && !py_compare_op("<=", &t241_cmp, &t243_cmp) { t242_cmp_result = false; }
    let t244_cmp = if t242_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t242_cmp_result && !py_compare_op("<=", &t243_cmp, &t244_cmp) { t242_cmp_result = false; }
    v_bool(t242_cmp_result)
}) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("words_between_lengths")))) {
            signal_return(cell_load(&v_words, "words"));
        }
        signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_chars"), v_str("middle_third_chars"), v_str("last_third_chars")]), &cell_load(&v_name, "name")))) {
        let t245_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), v_int(3)], &Vec::new()), 2);
        cell_store(&v_base, t245_unpack[0].clone());
        cell_store(&v_extra, t245_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t246_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new()));
    loop {
        let Some(t247_item) = py_iter_next(&t246_iter) else { break; };
        cell_store(&v_index, t247_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_third_chars"), v_str("middle_third_chars"), v_str("last_third_chars")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_words"), v_str("drop_longest_words"), v_str("keep_shortest_words"), v_str("keep_longest_words")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_words = v_words.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から単語の個数（", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new()), 0, ""), " 個）までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_shortest, v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_words"), v_str("keep_shortest_words")]), &cell_load(&v_name, "name"))));
        cell_store(&v_order, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_words, "words")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_shortest = v_shortest.clone(); let v_words = v_words.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t248_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t248_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_shortest = v_shortest.clone(); let v_words = v_words.clone(); move || {
    signal_return(v_tuple(vec![py_cond(py_truthy(&cell_load(&v_shortest, "shortest")), { let v_words = v_words.clone(); let v_i = v_i.clone(); move || py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))], &Vec::new()) }, { let v_words = v_words.clone(); let v_i = v_i.clone(); move || py_unary("-", &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_words, "words"), &cell_load(&v_i, "i"))], &Vec::new())) }), cell_load(&v_i, "i")]));
} })
}) })])));
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("keep_")], &Vec::new())) {
            signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![{ let v_order = v_order.clone(); let v_count = v_count.clone(); let v_words = v_words.clone(); {
    let v_i = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t249_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_i = v_i.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t249_pull = t249_pull.clone(); let v_order = v_order.clone(); let v_count = v_count.clone(); let v_words = v_words.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t250_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t250_item) = t250_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_i, t250_item);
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
} }], &Vec::new()));
        }
        cell_store(&v_removed, py_call(&py_builtin("set"), &vec![py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        signal_return(py_call(&py_attr(&v_str(" "), "join"), &vec![{ let v_words = v_words.clone(); let v_removed = v_removed.clone(); {
    let v_index = cell(v_unbound());
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_words, "words")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t251_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t251_pull = t251_pull.clone(); let v_words = v_words.clone(); let v_removed = v_removed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t252_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t252_item) = t252_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t253_unpack = py_unpack(&t252_item, 2);
                cell_store(&v_index, t253_unpack[0].clone());
                cell_store(&v_word, t253_unpack[1].clone());
                if !(py_truthy(&v_bool((!py_contains(&cell_load(&v_removed, "removed"), &cell_load(&v_index, "index")))))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_differences")))) {
        cell_store(&v_lengths, { let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t254_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t255_item) = py_iter_next(&t254_iter) else { break; };
        cell_store(&v_word, t255_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()));
    }
    v_list(items)
} });
        signal_return({ let v_lengths = v_lengths.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t256_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t257_item) = py_iter_next(&t256_iter) else { break; };
        cell_store(&v_index, t257_item);
        items.push(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_subscript(&cell_load(&v_lengths, "lengths"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_index, "index")))], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_chars")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（文字は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        cell_store(&v_segment, py_call(&py_attr(&v_str(""), "join"), &vec![py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))]))], &Vec::new()));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_words_longer_than"), v_str("count_words_shorter_than")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words_longer_than")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t258_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t258_pull = t258_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t259_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t259_item) = t259_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t259_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t260_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t260_pull = t260_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t261_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t261_item) = t261_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t261_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("chars_between"), v_str("count_chars_between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_low, "low")], &Vec::new()), &v_int(1)))), { let v_high = v_high.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_high, "high")], &Vec::new()), &v_int(1)))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限と上限は 1 文字で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_kept, py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t262_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t262_pull = t262_pull.clone(); let v_text = v_text.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t263_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t263_item) = t263_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t263_item);
                if !(py_truthy(&{
    let t264_cmp = cell_load(&v_low, "low");
    let mut t265_cmp_result = true;
    let t266_cmp = if t265_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t265_cmp_result && !py_compare_op("<=", &t264_cmp, &t266_cmp) { t265_cmp_result = false; }
    let t267_cmp = if t265_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t265_cmp_result && !py_compare_op("<=", &t266_cmp, &t267_cmp) { t265_cmp_result = false; }
    v_bool(t265_cmp_result)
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
} }], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chars_between")))) {
            signal_return(cell_load(&v_kept, "kept"));
        }
        signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_kept, "kept")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_chars"), v_str("second_quarter_chars"), v_str("third_quarter_chars"), v_str("fourth_quarter_chars")]), &cell_load(&v_name, "name")))) {
        let t268_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), v_int(4)], &Vec::new()), 2);
        cell_store(&v_base, t268_unpack[0].clone());
        cell_store(&v_extra, t268_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t269_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(4)], &Vec::new()));
    loop {
        let Some(t270_item) = py_iter_next(&t269_iter) else { break; };
        cell_store(&v_index, t270_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t271_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t273_item) = py_iter_next(&t271_iter) else { break; };
            cell_store(&v_size, t273_item);
            let t274_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t274_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_quarter_chars"), v_str("second_quarter_chars"), v_str("third_quarter_chars"), v_str("fourth_quarter_chars")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_words_at_least_length"), v_str("count_words_at_most_length"), v_str("words_longer_than"), v_str("words_shorter_than")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_words, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words_at_least_length")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t275_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t275_pull = t275_pull.clone(); let v_words = v_words.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t276_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t276_item) = t276_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t276_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_words_at_most_length")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_words, "words")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t277_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_word = v_word.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t277_pull = t277_pull.clone(); let v_words = v_words.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t278_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t278_item) = t278_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_word, t278_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("words_longer_than")))) {
            signal_return({ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t279_iter = py_iterate(&cell_load(&v_words, "words"));
    loop {
        let Some(t280_item) = py_iter_next(&t279_iter) else { break; };
        cell_store(&v_word, t280_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_word, "word"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_words = v_words.clone(); let v_bound = v_bound.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t281_iter = py_iterate(&cell_load(&v_words, "words"));
    loop {
        let Some(t282_item) = py_iter_next(&t281_iter) else { break; };
        cell_store(&v_word, t282_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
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
    let t283_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t284_item) = py_iter_next(&t283_iter) else { break; };
        cell_store(&v_word, t284_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()));
    }
    v_list(items)
} });
        cell_store(&v_pairs, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_maxima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t285_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t286_item) = py_iter_next(&t285_iter) else { break; };
        let t287_unpack = py_unpack(&t286_item, 2);
        cell_store(&v_before, t287_unpack[0].clone());
        cell_store(&v_after, t287_unpack[1].clone());
        items.push(py_call(&py_builtin("max"), &vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_minima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t288_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t289_item) = py_iter_next(&t288_iter) else { break; };
        let t290_unpack = py_unpack(&t289_item, 2);
        cell_store(&v_before, t290_unpack[0].clone());
        cell_store(&v_after, t290_unpack[1].clone());
        items.push(py_call(&py_builtin("min"), &vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")], &Vec::new()));
    }
    v_list(items)
} });
        }
        signal_return({ let v_pairs = v_pairs.clone(); let v_self = v_self.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t291_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t292_item) = py_iter_next(&t291_iter) else { break; };
        let t293_unpack = py_unpack(&t292_item, 2);
        cell_store(&v_before, t293_unpack[0].clone());
        cell_store(&v_after, t293_unpack[1].clone());
        items.push(py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![v_list(vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")])], &Vec::new()), &v_int(2)));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("chars_above"), v_str("chars_below")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), &v_int(1))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 1 文字で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chars_above")))) {
            signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t294_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t294_pull = t294_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t295_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t295_item) = t295_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t295_item);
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t296_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t296_pull = t296_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t297_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t297_item) = t297_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t297_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_fifth_chars"), v_str("second_fifth_chars"), v_str("third_fifth_chars"), v_str("fourth_fifth_chars"), v_str("fifth_fifth_chars")]), &cell_load(&v_name, "name")))) {
        let t298_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), v_int(5)], &Vec::new()), 2);
        cell_store(&v_base, t298_unpack[0].clone());
        cell_store(&v_extra, t298_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t299_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(5)], &Vec::new()));
    loop {
        let Some(t300_item) = py_iter_next(&t299_iter) else { break; };
        cell_store(&v_index, t300_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t301_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t303_item) = py_iter_next(&t301_iter) else { break; };
            cell_store(&v_size, t303_item);
            let t304_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t304_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_fifth_chars"), v_str("second_fifth_chars"), v_str("third_fifth_chars"), v_str("fourth_fifth_chars"), v_str("fifth_fifth_chars")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_lines_at_least_length"), v_str("count_lines_at_most_length"), v_str("lines_longer_than"), v_str("lines_shorter_than")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_lines_at_least_length")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t305_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t305_pull = t305_pull.clone(); let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t306_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t306_item) = t306_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t306_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_lines_at_most_length")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t307_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t307_pull = t307_pull.clone(); let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t308_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t308_item) = t308_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t308_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lines_longer_than")))) {
            signal_return({ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t309_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t310_item) = py_iter_next(&t309_iter) else { break; };
        cell_store(&v_row, t310_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_row, "row"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_lines = v_lines.clone(); let v_bound = v_bound.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t311_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t312_item) = py_iter_next(&t311_iter) else { break; };
        cell_store(&v_row, t312_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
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
    let t313_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t314_item) = py_iter_next(&t313_iter) else { break; };
        cell_store(&v_row, t314_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()));
    }
    v_list(items)
} });
        cell_store(&v_pairs, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_line_length_maxima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t315_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t316_item) = py_iter_next(&t315_iter) else { break; };
        let t317_unpack = py_unpack(&t316_item, 2);
        cell_store(&v_before, t317_unpack[0].clone());
        cell_store(&v_after, t317_unpack[1].clone());
        items.push(py_call(&py_builtin("max"), &vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_line_length_minima")))) {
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
        items.push(py_call(&py_builtin("min"), &vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")], &Vec::new()));
    }
    v_list(items)
} });
        }
        signal_return({ let v_pairs = v_pairs.clone(); let v_self = v_self.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t321_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t322_item) = py_iter_next(&t321_iter) else { break; };
        let t323_unpack = py_unpack(&t322_item, 2);
        cell_store(&v_before, t323_unpack[0].clone());
        cell_store(&v_after, t323_unpack[1].clone());
        items.push(py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![v_list(vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")])], &Vec::new()), &v_int(2)));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("chars_at_or_above"), v_str("chars_at_or_below")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), &v_int(1))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 1 文字で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chars_at_or_above")))) {
            signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t324_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t324_pull = t324_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t325_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t325_item) = t325_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t325_item);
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); let v_bound = v_bound.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t326_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t326_pull = t326_pull.clone(); let v_text = v_text.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t327_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t327_item) = t327_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t327_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_sixth_chars"), v_str("second_sixth_chars"), v_str("third_sixth_chars"), v_str("fourth_sixth_chars"), v_str("fifth_sixth_chars"), v_str("sixth_sixth_chars")]), &cell_load(&v_name, "name")))) {
        let t328_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), v_int(6)], &Vec::new()), 2);
        cell_store(&v_base, t328_unpack[0].clone());
        cell_store(&v_extra, t328_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t329_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(6)], &Vec::new()));
    loop {
        let Some(t330_item) = py_iter_next(&t329_iter) else { break; };
        cell_store(&v_index, t330_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t331_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t333_item) = py_iter_next(&t331_iter) else { break; };
            cell_store(&v_size, t333_item);
            let t334_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t334_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_sixth_chars"), v_str("second_sixth_chars"), v_str("third_sixth_chars"), v_str("fourth_sixth_chars"), v_str("fifth_sixth_chars"), v_str("sixth_sixth_chars")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_exactly_length"), v_str("count_words_exactly_length"), v_str("lines_exactly_length"), v_str("count_lines_exactly_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_exactly_length"), v_str("count_words_exactly_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_items, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        } else {
            cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        }
        cell_store(&v_matched, { let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t335_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t336_item) = py_iter_next(&t335_iter) else { break; };
        cell_store(&v_item, t336_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("count_")], &Vec::new())) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
        }
        signal_return(cell_load(&v_matched, "matched"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_word_length_sums"), v_str("adjacent_line_length_sums"), v_str("adjacent_line_length_differences")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_sums")))) {
            cell_store(&v_lengths, { let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t337_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t338_item) = py_iter_next(&t337_iter) else { break; };
        cell_store(&v_word, t338_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_lengths, { let v_self = v_self.clone(); let v_text = v_text.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t339_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t340_item) = py_iter_next(&t339_iter) else { break; };
        cell_store(&v_row, t340_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()));
    }
    v_list(items)
} });
        }
        cell_store(&v_pairs, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_line_length_differences")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t341_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t342_item) = py_iter_next(&t341_iter) else { break; };
        let t343_unpack = py_unpack(&t342_item, 2);
        cell_store(&v_before, t343_unpack[0].clone());
        cell_store(&v_after, t343_unpack[1].clone());
        items.push(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_before, "before"), &cell_load(&v_after, "after"))], &Vec::new()));
    }
    v_list(items)
} });
        }
        signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t344_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t345_item) = py_iter_next(&t344_iter) else { break; };
        let t346_unpack = py_unpack(&t345_item, 2);
        cell_store(&v_before, t346_unpack[0].clone());
        cell_store(&v_after, t346_unpack[1].clone());
        items.push(py_bin_op("+", &cell_load(&v_before, "before"), &cell_load(&v_after, "after")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_seventh_chars"), v_str("second_seventh_chars"), v_str("third_seventh_chars"), v_str("fourth_seventh_chars"), v_str("fifth_seventh_chars"), v_str("sixth_seventh_chars"), v_str("seventh_seventh_chars")]), &cell_load(&v_name, "name")))) {
        let t347_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), v_int(7)], &Vec::new()), 2);
        cell_store(&v_base, t347_unpack[0].clone());
        cell_store(&v_extra, t347_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t348_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(7)], &Vec::new()));
    loop {
        let Some(t349_item) = py_iter_next(&t348_iter) else { break; };
        cell_store(&v_index, t349_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t350_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t352_item) = py_iter_next(&t350_iter) else { break; };
            cell_store(&v_size, t352_item);
            let t353_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t353_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_seventh_chars"), v_str("second_seventh_chars"), v_str("third_seventh_chars"), v_str("fourth_seventh_chars"), v_str("fifth_seventh_chars"), v_str("sixth_seventh_chars"), v_str("seventh_seventh_chars")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_not_exactly_length"), v_str("count_words_not_exactly_length"), v_str("lines_not_exactly_length"), v_str("count_lines_not_exactly_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("words_not_exactly_length"), v_str("count_words_not_exactly_length")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_items, py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
        } else {
            cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        }
        cell_store(&v_matched, { let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t354_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t355_item) = py_iter_next(&t354_iter) else { break; };
        cell_store(&v_item, t355_item);
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()), &cell_load(&v_bound, "bound"))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("count_")], &Vec::new())) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
        }
        signal_return(cell_load(&v_matched, "matched"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_word_length_products"), v_str("adjacent_line_length_products")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_word_length_products")))) {
            cell_store(&v_lengths, { let v_text = v_text.clone(); {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t356_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t357_item) = py_iter_next(&t356_iter) else { break; };
        cell_store(&v_word, t357_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_lengths, { let v_self = v_self.clone(); let v_text = v_text.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t358_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t359_item) = py_iter_next(&t358_iter) else { break; };
        cell_store(&v_row, t359_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()));
    }
    v_list(items)
} });
        }
        cell_store(&v_pairs, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new())], &Vec::new()));
        signal_return({ let v_pairs = v_pairs.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t360_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t361_item) = py_iter_next(&t360_iter) else { break; };
        let t362_unpack = py_unpack(&t361_item, 2);
        cell_store(&v_before, t362_unpack[0].clone());
        cell_store(&v_after, t362_unpack[1].clone());
        items.push(py_bin_op("*", &cell_load(&v_before, "before"), &cell_load(&v_after, "after")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_distinct_chars")))) {
        signal_return(py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_text, "text")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_alphanumeric")))) {
        signal_return(py_and(&py_call(&py_builtin("bool"), &vec![cell_load(&v_text, "text")], &Vec::new()), { let v_text = v_text.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t363_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t363_pull = t363_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t364_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t364_item) = t364_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t364_item);
                return Some(py_or(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_char, "char")], &Vec::new()), "startswith"), &vec![v_str("L")], &Vec::new()), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_builtin.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_str("Nd"))) }));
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
} }], &Vec::new()) }));
    }
    cell_store(&v_separator, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_separator, "separator")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_builtin.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split の区切りは空にできません"]))], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &vec![cell_load(&v_separator, "separator")], &Vec::new()));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_builtin._BuiltinMixin", t365_class);
}
