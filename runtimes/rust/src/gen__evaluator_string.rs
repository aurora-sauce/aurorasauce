// 📌 生成コード: src/asl/_evaluator_string.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_string() {
    g_set("_evaluator_string.unicodedata", py_module_of("unicodedata"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t38_class = py_make_class("_StringMixin", vec![], vec![("_case_words", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_case_words", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t2_bound[0].clone());
let v_category = cell(v_unbound());
let v_char = cell(v_unbound());
let v_current = cell(v_unbound());
let v_following = cell(v_unbound());
let v_index = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_words = cell(v_unbound());
py_run_func({ let v_category = v_category.clone(); let v_char = v_char.clone(); let v_current = v_current.clone(); let v_following = v_following.clone(); let v_index = v_index.clone(); let v_previous = v_previous.clone(); let v_text = v_text.clone(); let v_words = v_words.clone(); move || {
    cell_store(&v_words, v_list(vec![]));
    cell_store(&v_current, v_list(vec![]));
    let t3_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
        let t6_unpack = py_unpack(&t5_item, 2);
        cell_store(&v_index, t6_unpack[0].clone());
        cell_store(&v_char, t6_unpack[1].clone());
        let t7_code = py_run_loop_body({ let v_category = v_category.clone(); let v_char = v_char.clone(); let v_current = v_current.clone(); let v_words = v_words.clone(); let v_previous = v_previous.clone(); let v_following = v_following.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); move || {
    cell_store(&v_category, py_call(&py_attr(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_char, "char")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_category, "category"), "startswith"), &vec![v_str("L")], &Vec::new()), { let v_category = v_category.clone(); move || v_bool(py_eq(&cell_load(&v_category, "category"), &v_str("Nd"))) })))) {
        if py_truthy(&cell_load(&v_current, "current")) {
            let _ = py_call(&py_attr(&cell_load(&v_words, "words"), "append"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_current, "current")], &Vec::new())], &Vec::new());
            cell_store(&v_current, v_list(vec![]));
        }
        signal_continue();
    }
    if py_truthy(&py_and(&cell_load(&v_current, "current"), { let v_category = v_category.clone(); move || py_call(&py_attr(&cell_load(&v_category, "category"), "startswith"), &vec![v_str("Lu")], &Vec::new()) })) {
        cell_store(&v_previous, py_subscript(&cell_load(&v_current, "current"), &py_unary("-", &v_int(1))));
        cell_store(&v_following, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(2)), step: v_none() }))));
        if py_truthy(&py_or(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_previous, "previous")], &Vec::new()), "startswith"), &vec![v_str("Ll")], &Vec::new()), { let v_previous = v_previous.clone(); let v_following = v_following.clone(); move || py_or(&v_bool(py_eq(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_previous, "previous")], &Vec::new()), &v_str("Nd"))), { let v_previous = v_previous.clone(); let v_following = v_following.clone(); move || py_and(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_previous, "previous")], &Vec::new()), "startswith"), &vec![v_str("Lu")], &Vec::new()), { let v_following = v_following.clone(); move || py_and(&cell_load(&v_following, "following"), { let v_following = v_following.clone(); move || py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category"), &vec![cell_load(&v_following, "following")], &Vec::new()), "startswith"), &vec![v_str("Ll")], &Vec::new()) }) }) }) })) {
            let _ = py_call(&py_attr(&cell_load(&v_words, "words"), "append"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_current, "current")], &Vec::new())], &Vec::new());
            cell_store(&v_current, v_list(vec![]));
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_current, "current"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
} });
        if t7_code == 1 { break; }
    }
    if py_truthy(&cell_load(&v_current, "current")) {
        let _ = py_call(&py_attr(&cell_load(&v_words, "words"), "append"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_current, "current")], &Vec::new())], &Vec::new());
    }
    signal_return(cell_load(&v_words, "words"));
} })
})), ("_split_lines", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("_split_lines", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t8_bound[0].clone());
let v_lines = cell(v_unbound());
let v_normalized = cell(v_unbound());
py_run_func({ let v_lines = v_lines.clone(); let v_normalized = v_normalized.clone(); let v_text = v_text.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
        signal_return(v_list(vec![]));
    }
    cell_store(&v_normalized, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "replace"), &vec![v_str("\r\n"), v_str("\n")], &Vec::new()), "replace"), &vec![v_str("\r"), v_str("\n")], &Vec::new()));
    cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_normalized, "normalized"), "split"), &vec![v_str("\n")], &Vec::new()));
    if py_truthy(&py_call(&py_attr(&cell_load(&v_normalized, "normalized"), "endswith"), &vec![v_str("\n")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "pop"), &Vec::new(), &Vec::new());
    }
    signal_return(cell_load(&v_lines, "lines"));
} })
})), ("_dedent_lines", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("_dedent_lines", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t9_bound[0].clone());
let v_cls = cell(self_value.clone());
let v_common = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_indent = cell(v_unbound());
let v_indents = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_cls = v_cls.clone(); let v_common = v_common.clone(); let v_entry = v_entry.clone(); let v_indent = v_indent.clone(); let v_indents = v_indents.clone(); let v_lines = v_lines.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_cls, "cls"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    cell_store(&v_indents, v_list(vec![]));
    let t10_iter = py_iterate(&cell_load(&v_lines, "lines"));
    loop {
        let Some(t12_item) = py_iter_next(&t10_iter) else { break; };
        cell_store(&v_entry, t12_item);
        let t13_code = py_run_loop_body({ let v_entry = v_entry.clone(); let v_stripped = v_stripped.clone(); let v_indents = v_indents.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "strip"), &Vec::new(), &Vec::new())))) {
        signal_continue();
    }
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_entry, "entry"), "lstrip"), &vec![v_str(" \t　")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_indents, "indents"), "append"), &vec![py_subscript(&cell_load(&v_entry, "entry"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_entry, "entry")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new())), step: v_none() })))], &Vec::new());
} });
        if t13_code == 1 { break; }
    }
    cell_store(&v_common, v_str(""));
    if py_truthy(&cell_load(&v_indents, "indents")) {
        cell_store(&v_common, py_subscript(&cell_load(&v_indents, "indents"), &v_int(0)));
        let t14_iter = py_iterate(&py_subscript(&cell_load(&v_indents, "indents"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t16_item) = py_iter_next(&t14_iter) else { break; };
            cell_store(&v_indent, t16_item);
            let t17_code = py_run_loop_body({ let v_indent = v_indent.clone(); let v_common = v_common.clone(); move || {
    while py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_indent, "indent"), "startswith"), &vec![cell_load(&v_common, "common")], &Vec::new())))) {
        let t19_code = py_run_loop_body({ let v_common = v_common.clone(); move || {
    cell_store(&v_common, py_subscript(&cell_load(&v_common, "common"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
} });
        if t19_code == 1 { break; }
    }
} });
            if t17_code == 1 { break; }
        }
    }
    signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![{ let v_lines = v_lines.clone(); let v_common = v_common.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t20_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t20_pull = t20_pull.clone(); let v_lines = v_lines.clone(); let v_common = v_common.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t21_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t21_item) = t21_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t21_item);
                return Some(py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "strip"), &Vec::new(), &Vec::new())), { let v_entry = v_entry.clone(); let v_common = v_common.clone(); move || py_subscript(&cell_load(&v_entry, "entry"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_builtin("len"), &vec![cell_load(&v_common, "common")], &Vec::new()), stop: v_none(), step: v_none() }))) }, move || v_str("")));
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
})), ("_wrap_text", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t22_bound = py_bind("_wrap_text", &["text", "width"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t22_bound[0].clone());
let v_width = cell(t22_bound[1].clone());
let v_cls = cell(self_value.clone());
let v_current = cell(v_unbound());
let v_paragraph = cell(v_unbound());
let v_word = cell(v_unbound());
let v_words = cell(v_unbound());
let v_wrapped = cell(v_unbound());
py_run_func({ let v_cls = v_cls.clone(); let v_current = v_current.clone(); let v_paragraph = v_paragraph.clone(); let v_text = v_text.clone(); let v_width = v_width.clone(); let v_word = v_word.clone(); let v_words = v_words.clone(); let v_wrapped = v_wrapped.clone(); move || {
    cell_store(&v_wrapped, v_list(vec![]));
    let t23_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_cls, "cls"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    loop {
        let Some(t25_item) = py_iter_next(&t23_iter) else { break; };
        cell_store(&v_paragraph, t25_item);
        let t26_code = py_run_loop_body({ let v_words = v_words.clone(); let v_paragraph = v_paragraph.clone(); let v_wrapped = v_wrapped.clone(); let v_current = v_current.clone(); let v_word = v_word.clone(); let v_width = v_width.clone(); move || {
    cell_store(&v_words, py_call(&py_attr(&cell_load(&v_paragraph, "paragraph"), "split"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
        let _ = py_call(&py_attr(&cell_load(&v_wrapped, "wrapped"), "append"), &vec![v_str("")], &Vec::new());
        signal_continue();
    }
    cell_store(&v_current, v_str(""));
    let t27_iter = py_iterate(&cell_load(&v_words, "words"));
    loop {
        let Some(t29_item) = py_iter_next(&t27_iter) else { break; };
        cell_store(&v_word, t29_item);
        let t30_code = py_run_loop_body({ let v_word = v_word.clone(); let v_width = v_width.clone(); let v_current = v_current.clone(); let v_wrapped = v_wrapped.clone(); move || {
    while py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new()), &cell_load(&v_width, "width")))) {
        let t32_code = py_run_loop_body({ let v_current = v_current.clone(); let v_wrapped = v_wrapped.clone(); let v_word = v_word.clone(); let v_width = v_width.clone(); move || {
    if py_truthy(&cell_load(&v_current, "current")) {
        let _ = py_call(&py_attr(&cell_load(&v_wrapped, "wrapped"), "append"), &vec![cell_load(&v_current, "current")], &Vec::new());
        cell_store(&v_current, v_str(""));
    }
    let _ = py_call(&py_attr(&cell_load(&v_wrapped, "wrapped"), "append"), &vec![py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_width, "width"), step: v_none() })))], &Vec::new());
    cell_store(&v_word, py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_width, "width"), stop: v_none(), step: v_none() }))));
} });
        if t32_code == 1 { break; }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_current, "current")))) {
        cell_store(&v_current, cell_load(&v_word, "word"));
    } else {
        if py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_current, "current")], &Vec::new()), &v_int(1)), &py_call(&py_builtin("len"), &vec![cell_load(&v_word, "word")], &Vec::new())), &cell_load(&v_width, "width")))) {
            cell_store(&v_current, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_current, "current"), 0, ""), " ", &py_fstr_value(&cell_load(&v_word, "word"), 0, "")])));
        } else {
            let _ = py_call(&py_attr(&cell_load(&v_wrapped, "wrapped"), "append"), &vec![cell_load(&v_current, "current")], &Vec::new());
            cell_store(&v_current, cell_load(&v_word, "word"));
        }
    }
} });
        if t30_code == 1 { break; }
    }
    if py_truthy(&cell_load(&v_current, "current")) {
        let _ = py_call(&py_attr(&cell_load(&v_wrapped, "wrapped"), "append"), &vec![cell_load(&v_current, "current")], &Vec::new());
    }
} });
        if t26_code == 1 { break; }
    }
    signal_return(cell_load(&v_wrapped, "wrapped"));
} })
})), ("_find_any_matches", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t33_bound = py_bind("_find_any_matches", &["text", "candidates"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t33_bound[0].clone());
let v_candidates = cell(t33_bound[1].clone());
let v_candidate = cell(v_unbound());
let v_index = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_matches = cell(v_unbound());
py_run_func({ let v_candidate = v_candidate.clone(); let v_candidates = v_candidates.clone(); let v_index = v_index.clone(); let v_matched = v_matched.clone(); let v_matches = v_matches.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_matches, v_list(vec![]));
    cell_store(&v_index, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
        let t35_code = py_run_loop_body({ let v_matched = v_matched.clone(); let v_candidates = v_candidates.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); let v_candidate = v_candidate.clone(); let v_matches = v_matches.clone(); move || {
    cell_store(&v_matched, { let v_candidates = v_candidates.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); {
    let v_candidate = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t36_iter = py_iterate(&cell_load(&v_candidates, "candidates"));
    loop {
        let Some(t37_item) = py_iter_next(&t36_iter) else { break; };
        cell_store(&v_candidate, t37_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![cell_load(&v_candidate, "candidate"), cell_load(&v_index, "index")], &Vec::new())) {
            items.push(cell_load(&v_candidate, "candidate"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matched, "matched")))) {
        cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
        signal_continue();
    }
    cell_store(&v_candidate, py_call(&py_builtin("max"), &vec![cell_load(&v_matched, "matched")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    let _ = py_call(&py_attr(&cell_load(&v_matches, "matches"), "append"), &vec![v_tuple(vec![cell_load(&v_index, "index"), cell_load(&v_candidate, "candidate")])], &Vec::new());
    cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new())));
} });
        if t35_code == 1 { break; }
    }
    signal_return(cell_load(&v_matches, "matches"));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_string._StringMixin", t38_class);
}
