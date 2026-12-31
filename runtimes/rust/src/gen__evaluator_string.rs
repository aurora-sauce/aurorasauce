// 📌 生成コード: src/asl/_evaluator_string.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_string() {
    g_set("_evaluator_string.unicodedata", py_module_of("unicodedata"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t30_class = py_make_class("_StringMixin", vec![], vec![("_case_words", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_case_words", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t2_bound[0].clone());
let v_category = cell(v_unbound());
let v_char = cell(v_unbound());
let v_current = cell(v_unbound());
let v_following = cell(v_unbound());
let v_index = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_words = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_words, v_list(vec![]));
cell_store(&v_current, v_list(vec![]));
let t3_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_text, "text")]));
loop {
    let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
    let t6_unpack = py_unpack(&t5_item, 2);
    cell_store(&v_index, t6_unpack[0].clone());
    cell_store(&v_char, t6_unpack[1].clone());
    cell_store(&v_category, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category", &[cell_load(&v_char, "char")]));
    if py_truthy(&v_bool(!py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_category, "category"), "startswith", &[v_str("L")]), { let v_category = v_category.clone(); move || v_bool(py_eq(&cell_load(&v_category, "category"), &v_str("Nd"))) })))) {
        if py_truthy(&cell_load(&v_current, "current")) {
            let _ = py_call_method_no_kw(&cell_load(&v_words, "words"), "append", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_current, "current")])]);
            cell_store(&v_current, v_list(vec![]));
        }
        continue;
    }
    if py_truthy(&py_and(&cell_load(&v_current, "current"), { let v_category = v_category.clone(); move || py_call_method_no_kw(&cell_load(&v_category, "category"), "startswith", &[v_str("Lu")]) })) {
        cell_store(&v_previous, py_subscript(&cell_load(&v_current, "current"), &py_unary("-", &v_int(1))));
        cell_store(&v_following, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(2)), step: v_none() }))));
        if py_truthy(&py_or(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category", &[cell_load(&v_previous, "previous")]), "startswith", &[v_str("Ll")]), { let v_previous = v_previous.clone(); let v_following = v_following.clone(); move || py_or(&v_bool(py_eq(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category", &[cell_load(&v_previous, "previous")]), &v_str("Nd"))), { let v_previous = v_previous.clone(); let v_following = v_following.clone(); move || py_and(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category", &[cell_load(&v_previous, "previous")]), "startswith", &[v_str("Lu")]), { let v_following = v_following.clone(); move || py_and(&cell_load(&v_following, "following"), { let v_following = v_following.clone(); move || py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_string.unicodedata"), "unicodedata"), "category", &[cell_load(&v_following, "following")]), "startswith", &[v_str("Ll")]) }) }) }) })) {
            let _ = py_call_method_no_kw(&cell_load(&v_words, "words"), "append", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_current, "current")])]);
            cell_store(&v_current, v_list(vec![]));
        }
    }
    let _ = py_call_method_no_kw(&cell_load(&v_current, "current"), "append", &[cell_load(&v_char, "char")]);
}
if py_truthy(&cell_load(&v_current, "current")) {
    let _ = py_call_method_no_kw(&cell_load(&v_words, "words"), "append", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_current, "current")])]);
}
return cell_load(&v_words, "words");
})), ("_split_lines", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("_split_lines", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t7_bound[0].clone());
let v_lines = cell(v_unbound());
let v_normalized = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
    return v_list(vec![]);
}
cell_store(&v_normalized, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "replace", &[v_str("\r\n"), v_str("\n")]), "replace", &[v_str("\r"), v_str("\n")]));
cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_normalized, "normalized"), "split", &[v_str("\n")]));
if py_truthy(&py_call_method_no_kw(&cell_load(&v_normalized, "normalized"), "endswith", &[v_str("\n")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "pop", &[]);
}
return cell_load(&v_lines, "lines");
})), ("_dedent_lines", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("_dedent_lines", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t8_bound[0].clone());
let v_cls = cell(self_value.clone());
let v_common = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_indent = cell(v_unbound());
let v_indents = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_split_lines", &[cell_load(&v_text, "text")]));
cell_store(&v_indents, v_list(vec![]));
let t9_iter = py_iterate(&cell_load(&v_lines, "lines"));
loop {
    let Some(t11_item) = py_iter_next(&t9_iter) else { break; };
    cell_store(&v_entry, t11_item);
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "strip", &[])))) {
        continue;
    }
    cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_entry, "entry"), "lstrip", &[v_str(" \t　")]));
    let _ = py_call_method_no_kw(&cell_load(&v_indents, "indents"), "append", &[py_subscript(&cell_load(&v_entry, "entry"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entry, "entry")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")])), step: v_none() })))]);
}
cell_store(&v_common, v_str(""));
if py_truthy(&cell_load(&v_indents, "indents")) {
    cell_store(&v_common, py_subscript(&cell_load(&v_indents, "indents"), &v_int(0)));
    let t12_iter = py_iterate(&py_subscript(&cell_load(&v_indents, "indents"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t14_item) = py_iter_next(&t12_iter) else { break; };
        cell_store(&v_indent, t14_item);
        while py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_indent, "indent"), "startswith", &[cell_load(&v_common, "common")])))) {
            cell_store(&v_common, py_subscript(&cell_load(&v_common, "common"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        }
    }
}
return py_call_method_no_kw(&v_str("\n"), "join", &[{ let v_lines = v_lines.clone(); let v_common = v_common.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t16_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t16_pull = t16_pull.clone(); let v_lines = v_lines.clone(); let v_common = v_common.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t17_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t17_item) = t17_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t17_item);
                return Some(py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "strip", &[])), { let v_entry = v_entry.clone(); let v_common = v_common.clone(); move || py_subscript(&cell_load(&v_entry, "entry"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_no_kw(&py_builtin("len"), &[cell_load(&v_common, "common")]), stop: v_none(), step: v_none() }))) }, move || v_str("")));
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
})), ("_wrap_text", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t18_bound = py_bind("_wrap_text", &["text", "width"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t18_bound[0].clone());
let v_width = cell(t18_bound[1].clone());
let v_cls = cell(self_value.clone());
let v_current = cell(v_unbound());
let v_paragraph = cell(v_unbound());
let v_word = cell(v_unbound());
let v_words = cell(v_unbound());
let v_wrapped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_wrapped, v_list(vec![]));
let t19_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_split_lines", &[cell_load(&v_text, "text")]));
loop {
    let Some(t21_item) = py_iter_next(&t19_iter) else { break; };
    cell_store(&v_paragraph, t21_item);
    cell_store(&v_words, py_call_method_no_kw(&cell_load(&v_paragraph, "paragraph"), "split", &[]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_words, "words")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_wrapped, "wrapped"), "append", &[v_str("")]);
        continue;
    }
    cell_store(&v_current, v_str(""));
    let t22_iter = py_iterate(&cell_load(&v_words, "words"));
    loop {
        let Some(t24_item) = py_iter_next(&t22_iter) else { break; };
        cell_store(&v_word, t24_item);
        while py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")]), &cell_load(&v_width, "width")))) {
            if py_truthy(&cell_load(&v_current, "current")) {
                let _ = py_call_method_no_kw(&cell_load(&v_wrapped, "wrapped"), "append", &[cell_load(&v_current, "current")]);
                cell_store(&v_current, v_str(""));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_wrapped, "wrapped"), "append", &[py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_width, "width"), step: v_none() })))]);
            cell_store(&v_word, py_subscript(&cell_load(&v_word, "word"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_width, "width"), stop: v_none(), step: v_none() }))));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_current, "current")))) {
            cell_store(&v_current, cell_load(&v_word, "word"));
        } else {
            if py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_current, "current")]), &v_int(1)), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_word, "word")])), &cell_load(&v_width, "width")))) {
                cell_store(&v_current, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_current, "current"), 0, ""), " ", &py_fstr_value(&cell_load(&v_word, "word"), 0, "")])));
            } else {
                let _ = py_call_method_no_kw(&cell_load(&v_wrapped, "wrapped"), "append", &[cell_load(&v_current, "current")]);
                cell_store(&v_current, cell_load(&v_word, "word"));
            }
        }
    }
    if py_truthy(&cell_load(&v_current, "current")) {
        let _ = py_call_method_no_kw(&cell_load(&v_wrapped, "wrapped"), "append", &[cell_load(&v_current, "current")]);
    }
}
return cell_load(&v_wrapped, "wrapped");
})), ("_find_any_matches", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t26_bound = py_bind("_find_any_matches", &["text", "candidates"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t26_bound[0].clone());
let v_candidates = cell(t26_bound[1].clone());
let v_candidate = cell(v_unbound());
let v_index = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_matches = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_matches, v_list(vec![]));
cell_store(&v_index, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
    cell_store(&v_matched, { let v_candidates = v_candidates.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); {
    let v_candidate = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t28_iter = py_iterate(&cell_load(&v_candidates, "candidates"));
    loop {
        let Some(t29_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_candidate, t29_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[cell_load(&v_candidate, "candidate"), cell_load(&v_index, "index")])) {
            items.push(cell_load(&v_candidate, "candidate"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matched, "matched")))) {
        cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
        continue;
    }
    cell_store(&v_candidate, py_call(&py_builtin("max"), &[cell_load(&v_matched, "matched")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    let _ = py_call_method_no_kw(&cell_load(&v_matches, "matches"), "append", &[v_tuple(vec![cell_load(&v_index, "index"), cell_load(&v_candidate, "candidate")])]);
    cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_candidate, "candidate")])));
}
return cell_load(&v_matches, "matches");
}))], t1_class_vars.clone());
    g_set("_evaluator_string._StringMixin", t30_class);
}
