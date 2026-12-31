// 📌 生成コード: src/asl/suggestions.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, non_snake_case, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init_suggestions() {
    g_set("suggestions.difflib", py_module_of("difflib"));
    g_set("suggestions.Iterable", v_none());
    g_set("suggestions.KEYWORDS", v_tuple(vec![v_str("say"), v_str("add"), v_str("if"), v_str("else"), v_str("repeat"), v_str("recipe"), v_str("serve"), v_str("ask"), v_str("try"), v_str("rescue"), v_str("while"), v_str("break"), v_str("continue"), v_str("import"), v_str("true"), v_str("false")]));
    g_set("suggestions._normalize", py_func("_normalize", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t1_bound = py_bind("_normalize", &["name"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t1_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_name, "name"), "lower", &[]), "replace", &[v_str("_"), v_str("")]);
}));
    g_set("suggestions._distance", py_func("_distance", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_distance", &["left", "right"], vec![], &[], vec![], args, kwargs);
let v_left = cell(t2_bound[0].clone());
let v_right = cell(t2_bound[1].clone());
let v_a = cell(v_unbound());
let v_b = cell(v_unbound());
let v_before_previous = cell(v_unbound());
let v_best = cell(v_unbound());
let v_current = cell(v_unbound());
let v_i = cell(v_unbound());
let v_j = cell(v_unbound());
let v_previous = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_previous, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_right, "right")]), &v_int(1))])]));
cell_store(&v_before_previous, v_list(vec![]));
let t3_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_left, "left"), v_int(1)]));
loop {
    let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
    let t6_unpack = py_unpack(&t5_item, 2);
    cell_store(&v_i, t6_unpack[0].clone());
    cell_store(&v_a, t6_unpack[1].clone());
    cell_store(&v_current, v_list(vec![cell_load(&v_i, "i")]));
    let t7_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_right, "right"), v_int(1)]));
    loop {
        let Some(t9_item) = py_iter_next(&t7_iter) else { break; };
        let t10_unpack = py_unpack(&t9_item, 2);
        cell_store(&v_j, t10_unpack[0].clone());
        cell_store(&v_b, t10_unpack[1].clone());
        cell_store(&v_best, py_call_no_kw(&py_builtin("min"), &[py_bin_op("+", &py_subscript(&cell_load(&v_previous, "previous"), &cell_load(&v_j, "j")), &v_int(1)), py_bin_op("+", &py_subscript(&cell_load(&v_current, "current"), &py_bin_op("-", &cell_load(&v_j, "j"), &v_int(1))), &v_int(1)), py_bin_op("+", &py_subscript(&cell_load(&v_previous, "previous"), &py_bin_op("-", &cell_load(&v_j, "j"), &v_int(1))), &v_bool(!py_eq(&cell_load(&v_a, "a"), &cell_load(&v_b, "b"))))]));
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_i, "i"), &v_int(1))), { let v_j = v_j.clone(); let v_a = v_a.clone(); let v_b = v_b.clone(); let v_i = v_i.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); move || py_and(&v_bool(py_compare_op(">", &cell_load(&v_j, "j"), &v_int(1))), { let v_a = v_a.clone(); let v_right = v_right.clone(); let v_j = v_j.clone(); let v_b = v_b.clone(); let v_i = v_i.clone(); let v_left = v_left.clone(); move || py_and(&v_bool(py_eq(&cell_load(&v_a, "a"), &py_subscript(&cell_load(&v_right, "right"), &py_bin_op("-", &cell_load(&v_j, "j"), &v_int(2))))), { let v_left = v_left.clone(); let v_i = v_i.clone(); let v_b = v_b.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_left, "left"), &py_bin_op("-", &cell_load(&v_i, "i"), &v_int(2))), &cell_load(&v_b, "b"))) }) }) })) {
            cell_store(&v_best, py_call_no_kw(&py_builtin("min"), &[cell_load(&v_best, "best"), py_bin_op("+", &py_subscript(&cell_load(&v_before_previous, "before_previous"), &py_bin_op("-", &cell_load(&v_j, "j"), &v_int(2))), &v_int(1))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_current, "current"), "append", &[cell_load(&v_best, "best")]);
    }
    let t11_unpack = py_unpack(&v_tuple(vec![cell_load(&v_previous, "previous"), cell_load(&v_current, "current")]), 2);
    cell_store(&v_before_previous, t11_unpack[0].clone());
    cell_store(&v_previous, t11_unpack[1].clone());
}
return py_subscript(&cell_load(&v_previous, "previous"), &py_unary("-", &v_int(1)));
}));
    g_set("suggestions.close_names", py_func("close_names", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t12_bound = py_bind("close_names", &["name", "candidates", "limit"], vec![v_int(3)], &[], vec![], args, kwargs);
let v_name = cell(t12_bound[0].clone());
let v_candidates = cell(t12_bound[1].clone());
let v_limit = cell(t12_bound[2].clone());
let v_candidate = cell(v_unbound());
let v_distance = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_pool = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_ratio = cell(v_unbound());
let v_scored = cell(v_unbound());
let v_target = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_pool, py_call_no_kw(&py_builtin("sorted"), &[{ let v_candidates = v_candidates.clone(); let v_name = v_name.clone(); {
    let v_c = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t13_iter = py_iterate(&cell_load(&v_candidates, "candidates"));
    loop {
        let Some(t14_item) = py_iter_next(&t13_iter) else { break; };
        cell_store(&v_c, t14_item);
        if py_truthy(&py_and(&cell_load(&v_c, "c"), { let v_c = v_c.clone(); let v_name = v_name.clone(); move || v_bool(!py_eq(&cell_load(&v_c, "c"), &cell_load(&v_name, "name"))) })) {
            items.push(cell_load(&v_c, "c"));
        }
    }
    py_to_set(&items)
} }]));
cell_store(&v_scored, v_list(vec![]));
cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("suggestions._normalize"), "_normalize"), &[cell_load(&v_name, "name")]));
let t15_iter = py_iterate(&cell_load(&v_pool, "pool"));
loop {
    let Some(t17_item) = py_iter_next(&t15_iter) else { break; };
    cell_store(&v_candidate, t17_item);
    cell_store(&v_normalized, py_call_no_kw(&py_load_global(&g_get("suggestions._normalize"), "_normalize"), &[cell_load(&v_candidate, "candidate")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &cell_load(&v_target, "target")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_scored, "scored"), "append", &[v_tuple(vec![v_int(0), v_float(1.0), cell_load(&v_candidate, "candidate")])]);
        continue;
    }
    cell_store(&v_distance, py_call_no_kw(&py_load_global(&g_get("suggestions._distance"), "_distance"), &[cell_load(&v_target, "target"), cell_load(&v_normalized, "normalized")]));
    cell_store(&v_ratio, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("suggestions.difflib"), "difflib"), "SequenceMatcher", &[v_none(), cell_load(&v_target, "target"), cell_load(&v_normalized, "normalized")]), "ratio", &[]));
    cell_store(&v_prefix, py_or(&py_call_method_no_kw(&cell_load(&v_normalized, "normalized"), "startswith", &[cell_load(&v_target, "target")]), { let v_target = v_target.clone(); let v_normalized = v_normalized.clone(); move || py_call_method_no_kw(&cell_load(&v_target, "target"), "startswith", &[cell_load(&v_normalized, "normalized")]) }));
    cell_store(&v_limit, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("min"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_normalized, "normalized")])]), &v_int(3)))), move || v_int(1), move || v_int(2)));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_distance, "distance"), &cell_load(&v_limit, "limit"))), { let v_prefix = v_prefix.clone(); let v_target = v_target.clone(); let v_normalized = v_normalized.clone(); let v_ratio = v_ratio.clone(); move || py_or(&py_and(&cell_load(&v_prefix, "prefix"), { let v_target = v_target.clone(); let v_normalized = v_normalized.clone(); move || v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("min"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_normalized, "normalized")])]), &v_int(3))) }), { let v_ratio = v_ratio.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_ratio, "ratio"), &v_float(0.72))) }) })) {
        let _ = py_call_method_no_kw(&cell_load(&v_scored, "scored"), "append", &[v_tuple(vec![cell_load(&v_distance, "distance"), py_unary("-", &cell_load(&v_ratio, "ratio")), cell_load(&v_candidate, "candidate")])]);
    }
}
let _ = py_call_method(&cell_load(&v_scored, "scored"), "sort", &[], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t18_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t18_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_subscript(&cell_load(&v_item, "item"), &v_int(0)), py_subscript(&cell_load(&v_item, "item"), &v_int(1)), py_subscript(&cell_load(&v_item, "item"), &v_int(2))]);
}))]));
return { let v_scored = v_scored.clone(); let v_limit = v_limit.clone(); {
    let v__ = cell(v_unbound());
    let v_candidate = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t19_iter = py_iterate(&py_subscript(&cell_load(&v_scored, "scored"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_limit, "limit"), step: v_none() }))));
    loop {
        let Some(t20_item) = py_iter_next(&t19_iter) else { break; };
        let t21_unpack = py_unpack(&t20_item, 3);
        cell_store(&v__, t21_unpack[0].clone());
        cell_store(&v__, t21_unpack[1].clone());
        cell_store(&v_candidate, t21_unpack[2].clone());
        items.push(cell_load(&v_candidate, "candidate"));
    }
    v_list(items)
} };
}));
    g_set("suggestions.suggestion", py_func("suggestion", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t22_bound = py_bind("suggestion", &["name", "candidates"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t22_bound[0].clone());
let v_candidates = cell(t22_bound[1].clone());
let v_close = cell(v_unbound());
let v_joined = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_close, py_call_no_kw(&py_load_global(&g_get("suggestions.close_names"), "close_names"), &[cell_load(&v_name, "name"), cell_load(&v_candidates, "candidates")]));
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_close, "close")))) {
    return v_str("");
}
cell_store(&v_joined, py_call_method_no_kw(&v_str("、"), "join", &[{ let v_close = v_close.clone(); {
    let v_candidate = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_close, "close")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t23_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_candidate = v_candidate.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t23_pull = t23_pull.clone(); let v_close = v_close.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t24_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t24_item) = t24_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_candidate, t24_item);
                return Some(v_string(py_fstr(&["'", &py_fstr_value(&cell_load(&v_candidate, "candidate"), 0, ""), "'"])));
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
return v_string(py_fstr(&["（もしかして ", &py_fstr_value(&cell_load(&v_joined, "joined"), 0, ""), " ですか）"]));
}));
}
