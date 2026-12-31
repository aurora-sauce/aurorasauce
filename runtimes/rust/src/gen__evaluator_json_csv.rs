// 📌 生成コード: src/asl/_evaluator_json_csv.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_json_csv() {
    g_set("_evaluator_json_csv.csv", py_module_of("csv"));
    g_set("_evaluator_json_csv.io", py_module_of("io"));
    g_set("_evaluator_json_csv.json", py_module_of("json"));
    g_set("_evaluator_json_csv.math", py_module_of("math"));
    g_set("_evaluator_json_csv.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_json_csv._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t127_class = py_make_class("_JsonCsvMixin", vec![], vec![("_json_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_json_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_indent = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_items = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_indent = v_indent.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_items = v_items.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_json"), v_str("is_valid_json_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        let t4_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_json")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]);
    } else {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]);
    }
} }));
        match t4_result {
            Ok(()) => {}
            Err(t5_exc) => {
                let t5_exc = match t5_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t6_matched = false;
                if !t6_matched && py_exc_matches(&t5_exc, &py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError")) {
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("parse_json"), v_str("format_json"), v_str("minify_json"), v_str("sort_json"), v_str("json_keys")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_json")))) {
            signal_return(cell_load(&v_value, "value"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_keys")))) {
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_keys に渡せるのは辞書の JSON だけです"]))]));
            }
            signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_value, "value"), "keys", &[])]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minify_json")))) {
            signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("compact"), v_bool(true))])));
        }
        cell_store(&v_indent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_indent", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent")), (Some("sort_keys"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_json"))))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_json_lines")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_json_lines")))) {
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_lines, v_list(vec![]));
        let t8_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_items, "items")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
            let t11_unpack = py_unpack(&t10_item, 2);
            cell_store(&v_index, t11_unpack[0].clone());
            cell_store(&v_item, t11_unpack[1].clone());
            let t13_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")])]);
} }));
            match t13_result {
                Ok(()) => {}
                Err(t14_exc) => {
                    let t14_exc = match t14_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t15_matched = false;
                    if !t15_matched && py_exc_matches(&t14_exc, &py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError")) {
                        t15_matched = true;
                        py_current_exc_push(t14_exc.clone());
                        cell_store(&v_error, t14_exc.clone());
                        let t16_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_error = v_error.clone(); let v_index = v_index.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_error, "error"), 0, ""), "（", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目の要素）"]))]));
} }));
                        py_current_exc_pop();
                        cell_store(&v_error, v_unbound());
                        if let Err(payload) = t16_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t15_matched {
                        py_raise_value(t14_exc);
                    }
                }
            }
        }
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_lines = v_lines.clone(); {
    let v_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t17_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_text = v_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t17_pull = t17_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t18_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t18_item) = t18_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_text, t18_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_text, "text"), 0, ""), "\n"])));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("to_json_pretty"), v_str("to_json_sorted")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_indent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_indent", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent")), (Some("sort_keys"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_json_sorted"))))])));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")]));
} })
})), ("_parse_json_lines_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("_parse_json_lines_text", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t19_bound[0].clone());
let v_line = cell(t19_bound[1].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_number = cell(v_unbound());
let v_result = cell(v_unbound());
let v_row = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, v_list(vec![]));
let t20_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "splitlines", &[])], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t22_item) = py_iter_next(&t20_iter) else { break; };
    let t23_unpack = py_unpack(&t22_item, 2);
    cell_store(&v_number, t23_unpack[0].clone());
    cell_store(&v_row, t23_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_row, "row"), "strip", &[])))) {
        continue;
    }
    let t25_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_self = v_self.clone(); let v_row = v_row.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_row, "row"), cell_load(&v_line, "line")])]);
} }));
    match t25_result {
        Ok(()) => {}
        Err(t26_exc) => {
            let t26_exc = match t26_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t27_matched = false;
            if !t27_matched && py_exc_matches(&t26_exc, &py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError")) {
                t27_matched = true;
                py_current_exc_push(t26_exc.clone());
                cell_store(&v_error, t26_exc.clone());
                let t28_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_error = v_error.clone(); let v_number = v_number.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_error, "error"), 0, ""), "（JSON Lines の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t28_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t27_matched {
                py_raise_value(t26_exc);
            }
        }
    }
}
return cell_load(&v_result, "result");
})), ("_parse_json_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t29_bound = py_bind("_parse_json_text", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t29_bound[0].clone());
let v_line = cell(t29_bound[1].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t31_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_value, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "loads", &[cell_load(&v_text, "text")]));
} }));
match t31_result {
    Ok(()) => {}
    Err(t32_exc) => {
        let t32_exc = match t32_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t33_matched = false;
        if !t33_matched && py_exc_matches(&t32_exc, &py_attr(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "JSONDecodeError")) {
            t33_matched = true;
            py_current_exc_push(t32_exc.clone());
            cell_store(&v_error, t32_exc.clone());
            let t34_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON として読めません（JSON の ", &py_fstr_value(&py_attr(&cell_load(&v_error, "error"), "lineno"), 0, ""), " 行目 ", &py_fstr_value(&py_attr(&cell_load(&v_error, "error"), "colno"), 0, ""), " 列目付近）"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t34_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t33_matched && py_exc_matches(&t32_exc, &py_builtin("ValueError")) {
            t33_matched = true;
            py_current_exc_push(t32_exc.clone());
            let t35_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON の数値が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t35_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t33_matched && py_exc_matches(&t32_exc, &py_builtin("RecursionError")) {
            t33_matched = true;
            py_current_exc_push(t32_exc.clone());
            let t36_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON の入れ子が深すぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t36_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t33_matched {
            py_raise_value(t32_exc);
        }
    }
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_json_value", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]);
return cell_load(&v_value, "value");
})), ("_dump_json", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t37_bound = py_bind("_dump_json", &["value", "line"], vec![], &["indent", "compact", "sort_keys"], vec![v_none(), v_bool(false), v_bool(false)], args, kwargs);
let v_value = cell(t37_bound[0].clone());
let v_line = cell(t37_bound[1].clone());
let v_indent = cell(t37_bound[2].clone());
let v_compact = cell(t37_bound[3].clone());
let v_sort_keys = cell(t37_bound[4].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_compact = v_compact.clone(); let v_indent = v_indent.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); let v_sort_keys = v_sort_keys.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call_method(&cell_load(&v_self, "self"), "_check_json_value", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("for_write"), v_bool(true))]));
    let t39_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_compact = v_compact.clone(); let v_value = v_value.clone(); let v_sort_keys = v_sort_keys.clone(); let v_indent = v_indent.clone(); move || {
    if py_truthy(&cell_load(&v_compact, "compact")) {
        signal_return(py_call_method(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "dumps", &[cell_load(&v_value, "value")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false)), (Some("separators"), v_tuple(vec![v_str(","), v_str(":")])), (Some("sort_keys"), cell_load(&v_sort_keys, "sort_keys"))])));
    }
    signal_return(py_call_method(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "dumps", &[cell_load(&v_value, "value")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false)), (Some("indent"), cell_load(&v_indent, "indent")), (Some("sort_keys"), cell_load(&v_sort_keys, "sort_keys"))])));
} }));
    match t39_result {
        Ok(()) => {}
        Err(t40_exc) => {
            let t40_exc = match t40_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t41_matched = false;
            if !t41_matched && py_exc_matches(&t40_exc, &py_builtin("ValueError")) {
                t41_matched = true;
                py_current_exc_push(t40_exc.clone());
                let t42_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎて JSON にできません"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t42_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t41_matched && py_exc_matches(&t40_exc, &py_builtin("RecursionError")) {
                t41_matched = true;
                py_current_exc_push(t40_exc.clone());
                let t43_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 入れ子が深すぎて JSON にできません"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t43_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t41_matched {
                py_raise_value(t40_exc);
            }
        }
    }
} })
})), ("_json_indent", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t44_bound = py_bind("_json_indent", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t44_bound[0].clone());
let v_values = cell(t44_bound[1].clone());
let v_line = cell(t44_bound[2].clone());
let v_width = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
    return v_int(2);
}
cell_store(&v_width, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv._is_number"), "_is_number"), &[cell_load(&v_width, "width")]))), { let v_width = v_width.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_width, "width"), py_builtin("float")]), { let v_width = v_width.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_width, "width"), "is_integer", &[]))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の字下げの幅は整数で書いてください"]))]));
}
if py_truthy(&v_bool(!py_truthy(&{
    let t45_cmp = v_int(0);
    let mut t46_cmp_result = true;
    let t47_cmp = if t46_cmp_result { py_call_no_kw(&py_builtin("int"), &[cell_load(&v_width, "width")]) } else { v_none() };
    if t46_cmp_result && !py_compare_op("<=", &t45_cmp, &t47_cmp) { t46_cmp_result = false; }
    let t48_cmp = if t46_cmp_result { v_int(8) } else { v_none() };
    if t46_cmp_result && !py_compare_op("<=", &t47_cmp, &t48_cmp) { t46_cmp_result = false; }
    v_bool(t46_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の字下げの幅は0 から 8 までです"]))]));
}
return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_width, "width")]);
})), ("_check_json_value", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t49_bound = py_bind("_check_json_value", &["value", "line"], vec![], &["for_write"], vec![v_bool(false)], args, kwargs);
let v_value = cell(t49_bound[0].clone());
let v_line = cell(t49_bound[1].clone());
let v_for_write = cell(t49_bound[2].clone());
let v_cls = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
let _ = py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_check_json_inner", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_for_write, "for_write"), py_call_no_kw(&py_builtin("set"), &[])]);
v_none()
})), ("_check_json_inner", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t50_bound = py_bind("_check_json_inner", &["value", "line", "for_write", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t50_bound[0].clone());
let v_line = cell(t50_bound[1].clone());
let v_for_write = cell(t50_bound[2].clone());
let v_seen = cell(t50_bound[3].clone());
let v_cls = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_items = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_is(&cell_load(&v_value, "value"), &v_none()))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON の null はこの言語の値にできません"]))]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_json_csv.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
    if py_truthy(&cell_load(&v_for_write, "for_write")) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 大きすぎる数値は JSON にできません"]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON として読めません（数値が大きすぎます）"]))]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])])) {
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 自分自身を含む値は JSON にできません"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
    let t59_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_item = v_item.clone(); let v_cls = v_cls.clone(); let v_line = v_line.clone(); let v_for_write = v_for_write.clone(); let v_seen = v_seen.clone(); move || {
    let t52_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_item = v_item.clone(); let v_cls = v_cls.clone(); let v_line = v_line.clone(); let v_for_write = v_for_write.clone(); let v_seen = v_seen.clone(); move || {
    cell_store(&v_items, py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])), { let v_value = v_value.clone(); move || py_call_method_no_kw(&cell_load(&v_value, "value"), "values", &[]) }, { let v_value = v_value.clone(); move || cell_load(&v_value, "value") }));
    let t54_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t56_item) = py_iter_next(&t54_iter) else { break; };
        cell_store(&v_item, t56_item);
        let _ = py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_check_json_inner", &[cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_for_write, "for_write"), cell_load(&v_seen, "seen")]);
    }
} }));
    match t52_result {
        Ok(()) => {}
        Err(t53_exc) => {
            let t53_exc = match t53_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t57_matched = false;
            if !t57_matched && py_exc_matches(&t53_exc, &py_builtin("RecursionError")) {
                t57_matched = true;
                py_current_exc_push(t53_exc.clone());
                let t58_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 入れ子が深すぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t58_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t57_matched {
                py_raise_value(t53_exc);
            }
        }
    }
} }));
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "discard", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
    if let Err(payload) = t59_result {
        std::panic::resume_unwind(payload);
    }
}
v_none()
})), ("_csv_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t60_bound = py_bind("_csv_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t60_bound[0].clone());
let v_values = cell(t60_bound[1].clone());
let v_line = cell(t60_bound[2].clone());
let v_self = cell(self_value.clone());
let v_delimiter = cell(v_unbound());
let v_records = cell(v_unbound());
let v_rows = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_delimiter = v_delimiter.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_records = v_records.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("parse_csv"), v_str("parse_csv_records"), v_str("is_valid_csv"), v_str("csv_header"), v_str("csv_shape")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_text, "text"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_csv")))) {
            let t62_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]);
} }));
            match t62_result {
                Ok(()) => {}
                Err(t63_exc) => {
                    let t63_exc = match t63_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t64_matched = false;
                    if !t64_matched && py_exc_matches(&t63_exc, &py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError")) {
                        t64_matched = true;
                        py_current_exc_push(t63_exc.clone());
                        let t65_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                        py_current_exc_pop();
                        if let Err(payload) = t65_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t64_matched {
                        py_raise_value(t63_exc);
                    }
                }
            }
            signal_return(v_bool(true));
        }
        cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_csv")))) {
            signal_return({ let v_rows = v_rows.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t66_iter = py_iterate(&cell_load(&v_rows, "rows"));
    loop {
        let Some(t67_item) = py_iter_next(&t66_iter) else { break; };
        let t68_unpack = py_unpack(&t67_item, 2);
        cell_store(&v_row, t68_unpack[0].clone());
        cell_store(&v__, t68_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_header")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_rows, "rows")), { let v_rows = v_rows.clone(); move || py_call_no_kw(&py_builtin("list"), &[py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))]) }, move || v_list(vec![])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_shape")))) {
            signal_return(py_dict_literal(vec![(Some(v_str("rows")), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_rows, "rows")])), (Some(v_str("columns")), py_cond(py_truthy(&cell_load(&v_rows, "rows")), { let v_rows = v_rows.clone(); move || py_call_no_kw(&py_builtin("len"), &[py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))]) }, move || v_int(0)))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_records", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_csv")))) {
        cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_csv_text", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")]));
    }
    cell_store(&v_records, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_csv_records_text", &[cell_load(&v_records, "records"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")]));
} })
})), ("_csv_delimiter", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t69_bound = py_bind("_csv_delimiter", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t69_bound[0].clone());
let v_values = cell(t69_bound[1].clone());
let v_line = cell(t69_bound[2].clone());
let v_delimiter = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
    return v_str(",");
}
cell_store(&v_delimiter, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&v_bool(py_eq(&cell_load(&v_delimiter, "delimiter"), &v_str("tab")))) {
    return v_str("\t");
}
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_delimiter, "delimiter"), py_builtin("str")]))), { let v_delimiter = v_delimiter.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_delimiter, "delimiter")]), &v_int(1))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切り文字は1 文字の文字列か \"tab\" で書いてください"]))]));
}
if py_truthy(&v_bool(py_contains(&v_str("\"\r\n\u{feff}\u{0}"), &cell_load(&v_delimiter, "delimiter")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切り文字にその文字は使えません"]))]));
}
return cell_load(&v_delimiter, "delimiter");
})), ("_parse_csv_rows", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t70_bound = py_bind("_parse_csv_rows", &["text", "line", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_text = cell(t70_bound[0].clone());
let v_line = cell(t70_bound[1].clone());
let v_delimiter = cell(t70_bound[2].clone());
let v_reader = cell(v_unbound());
let v_row = cell(v_unbound());
let v_rows = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[v_str("\u{feff}")])) {
    cell_store(&v_text, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
}
cell_store(&v_reader, py_call_method(&py_load_global(&g_get("_evaluator_json_csv.csv"), "csv"), "reader", &[py_call_method(&py_load_global(&g_get("_evaluator_json_csv.io"), "io"), "StringIO", &[cell_load(&v_text, "text")], &py_kwargs(vec![(Some("newline"), v_str(""))]))], &py_kwargs(vec![(Some("delimiter"), cell_load(&v_delimiter, "delimiter")), (Some("strict"), v_bool(true))])));
cell_store(&v_rows, v_list(vec![]));
let t72_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_row = v_row.clone(); let v_reader = v_reader.clone(); let v_rows = v_rows.clone(); let v_line = v_line.clone(); move || {
    let t74_iter = py_iterate(&cell_load(&v_reader, "reader"));
    loop {
        let Some(t76_item) = py_iter_next(&t74_iter) else { break; };
        cell_store(&v_row, t76_item);
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_row, "row")))) {
            continue;
        }
        if py_truthy(&py_and(&cell_load(&v_rows, "rows"), { let v_row = v_row.clone(); let v_rows = v_rows.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &py_call_no_kw(&py_builtin("len"), &[py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": CSV として読めません（CSV の ", &py_fstr_value(&py_attr(&cell_load(&v_reader, "reader"), "line_num"), 0, ""), " 行目は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))]), 0, ""), " 列です）"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_rows, "rows"), "append", &[v_tuple(vec![cell_load(&v_row, "row"), py_attr(&cell_load(&v_reader, "reader"), "line_num")])]);
    }
} }));
match t72_result {
    Ok(()) => {}
    Err(t73_exc) => {
        let t73_exc = match t73_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t77_matched = false;
        if !t77_matched && py_exc_matches(&t73_exc, &py_attr(&py_load_global(&g_get("_evaluator_json_csv.csv"), "csv"), "Error")) {
            t77_matched = true;
            py_current_exc_push(t73_exc.clone());
            let t78_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_reader = v_reader.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": CSV として読めません（CSV の ", &py_fstr_value(&py_call_no_kw(&py_builtin("max"), &[py_attr(&cell_load(&v_reader, "reader"), "line_num"), v_int(1)]), 0, ""), " 行目付近）"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t78_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t77_matched {
            py_raise_value(t73_exc);
        }
    }
}
return cell_load(&v_rows, "rows");
})), ("_csv_records", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t79_bound = py_bind("_csv_records", &["rows", "line", "label"], vec![v_str("CSV")], &[], vec![], args, kwargs);
let v_rows = cell(t79_bound[0].clone());
let v_line = cell(t79_bound[1].clone());
let v_label = cell(t79_bound[2].clone());
let v_header = cell(v_unbound());
let v_header_line = cell(v_unbound());
let v_key = cell(v_unbound());
let v_seen = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_rows, "rows")))) {
    return v_list(vec![]);
}
let t80_unpack = py_unpack(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), 2);
cell_store(&v_header, t80_unpack[0].clone());
cell_store(&v_header_line, t80_unpack[1].clone());
cell_store(&v_seen, py_call_no_kw(&py_builtin("set"), &[]));
let t81_iter = py_iterate(&cell_load(&v_header, "header"));
loop {
    let Some(t83_item) = py_iter_next(&t81_iter) else { break; };
    cell_store(&v_key, t83_item);
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の見出しは空にできません（", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_header_line, "header_line"), 0, ""), " 行目）"]))]));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の見出し '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_header_line, "header_line"), 0, ""), " 行目）"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_key, "key")]);
}
return { let v_rows = v_rows.clone(); let v_header = v_header.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t84_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t85_item) = py_iter_next(&t84_iter) else { break; };
        let t86_unpack = py_unpack(&t85_item, 2);
        cell_store(&v_row, t86_unpack[0].clone());
        cell_store(&v__, t86_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("dict"), &[py_call(&py_builtin("zip"), &[cell_load(&v_header, "header"), cell_load(&v_row, "row")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))]));
    }
    v_list(items)
} };
})), ("_to_csv_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t87_bound = py_bind("_to_csv_text", &["rows", "line", "name", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_rows = cell(t87_bound[0].clone());
let v_line = cell(t87_bound[1].clone());
let v_name = cell(t87_bound[2].clone());
let v_delimiter = cell(t87_bound[3].clone());
let v_self = cell(self_value.clone());
let v_fields = cell(v_unbound());
let v_index = cell(v_unbound());
let v_row = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_fields, v_list(vec![]));
let t88_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_rows, "rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t90_item) = py_iter_next(&t88_iter) else { break; };
    let t91_unpack = py_unpack(&t90_item, 2);
    cell_store(&v_index, t91_unpack[0].clone());
    cell_store(&v_row, t91_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_row, "row"), py_builtin("list")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目はリストで書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_row, "row")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は空のリストにできません"]))]));
    }
    if py_truthy(&py_and(&cell_load(&v_fields, "fields"), { let v_row = v_row.clone(); let v_fields = v_fields.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))]), 0, ""), " 列です"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "append", &[{ let v_row = v_row.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); {
    let v_column = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t92_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_row, "row")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t93_item) = py_iter_next(&t92_iter) else { break; };
        let t94_unpack = py_unpack(&t93_item, 2);
        cell_store(&v_column, t94_unpack[0].clone());
        cell_store(&v_value, t94_unpack[1].clone());
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_field", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_index, "index"), cell_load(&v_column, "column")]));
    }
    v_list(items)
} }]);
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")]);
})), ("_to_csv_records_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t95_bound = py_bind("_to_csv_records_text", &["records", "line", "name", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_records = cell(t95_bound[0].clone());
let v_line = cell(t95_bound[1].clone());
let v_name = cell(t95_bound[2].clone());
let v_delimiter = cell(t95_bound[3].clone());
let v_self = cell(self_value.clone());
let v_fields = cell(v_unbound());
let v_header = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_record = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_records, "records")))) {
    return v_str("");
}
cell_store(&v_header, v_list(vec![]));
let t96_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_records, "records")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t98_item) = py_iter_next(&t96_iter) else { break; };
    let t99_unpack = py_unpack(&t98_item, 2);
    cell_store(&v_index, t99_unpack[0].clone());
    cell_store(&v_record, t99_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_record, "record"), py_builtin("dict")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は辞書で書いてください"]))]));
    }
    let t100_iter = py_iterate(&cell_load(&v_record, "record"));
    loop {
        let Some(t102_item) = py_iter_next(&t100_iter) else { break; };
        cell_store(&v_key, t102_item);
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しになるキーは空にできません"]))]));
        }
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_key, "key")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_header, "header"), "append", &[cell_load(&v_key, "key")]);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_header, "header")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には見出しになるキーがありません"]))]));
}
cell_store(&v_fields, v_list(vec![cell_load(&v_header, "header")]));
let t103_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_records, "records")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t105_item) = py_iter_next(&t103_iter) else { break; };
    let t106_unpack = py_unpack(&t105_item, 2);
    cell_store(&v_index, t106_unpack[0].clone());
    cell_store(&v_record, t106_unpack[1].clone());
    py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_record, "record"), py_builtin("dict")])), &v_none());
    let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "append", &[{ let v_header = v_header.clone(); let v_self = v_self.clone(); let v_record = v_record.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); {
    let v_column = cell(v_unbound());
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t107_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_header, "header")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t108_item) = py_iter_next(&t107_iter) else { break; };
        let t109_unpack = py_unpack(&t108_item, 2);
        cell_store(&v_column, t109_unpack[0].clone());
        cell_store(&v_key, t109_unpack[1].clone());
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_field", &[py_call_method_no_kw(&cell_load(&v_record, "record"), "get", &[cell_load(&v_key, "key"), v_str("")]), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_index, "index"), cell_load(&v_column, "column")]));
    }
    v_list(items)
} }]);
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")]);
})), ("_csv_field", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t110_bound = py_bind("_csv_field", &["value", "line", "name", "row", "column"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t110_bound[0].clone());
let v_line = cell(t110_bound[1].clone());
let v_name = cell(t110_bound[2].clone());
let v_row = cell(t110_bound[3].clone());
let v_column = cell(t110_bound[4].clone());
let v_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
    cell_store(&v_text, cell_load(&v_value, "value"));
} else {
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("bool")])) {
        cell_store(&v_text, py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false")));
    } else {
        if py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv._is_number"), "_is_number"), &[cell_load(&v_value, "value")])) {
            if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_json_csv.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目の数値が大きすぎて CSV にできません"]))]));
            }
            let t112_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_text, py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")]));
} }));
            match t112_result {
                Ok(()) => {}
                Err(t113_exc) => {
                    let t113_exc = match t113_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t114_matched = false;
                    if !t114_matched && py_exc_matches(&t113_exc, &py_builtin("ValueError")) {
                        t114_matched = true;
                        py_current_exc_push(t113_exc.clone());
                        let t115_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_row = v_row.clone(); let v_column = v_column.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目の数値が大きすぎて CSV にできません"]))]));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t115_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t114_matched {
                        py_raise_value(t113_exc);
                    }
                }
            }
        } else {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目に書けるのは文字列か数値か真偽値だけです"]))]));
        }
    }
}
if py_truthy(&v_bool(py_contains(&cell_load(&v_text, "text"), &v_str("\u{0}")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目に書けない文字が含まれています"]))]));
}
return cell_load(&v_text, "text");
})), ("_csv_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t116_bound = py_bind("_csv_text", &["fields", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_fields = cell(t116_bound[0].clone());
let v_delimiter = cell(t116_bound[1].clone());
let v_cells = cell(v_unbound());
let v_field = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_row = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, v_list(vec![]));
let t117_iter = py_iterate(&cell_load(&v_fields, "fields"));
loop {
    let Some(t119_item) = py_iter_next(&t117_iter) else { break; };
    cell_store(&v_row, t119_item);
    cell_store(&v_cells, v_list(vec![]));
    let t120_iter = py_iterate(&cell_load(&v_row, "row"));
    loop {
        let Some(t122_item) = py_iter_next(&t120_iter) else { break; };
        cell_store(&v_field, t122_item);
        if py_truthy(&py_or(&v_bool(!py_eq(&cell_load(&v_field, "field"), &py_call_method_no_kw(&cell_load(&v_field, "field"), "strip", &[]))), { let v_delimiter = v_delimiter.clone(); let v_field = v_field.clone(); let v_row = v_row.clone(); move || py_or(&py_call_no_kw(&py_builtin("any"), &[{ let v_delimiter = v_delimiter.clone(); let v_field = v_field.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_bin_op("+", &cell_load(&v_delimiter, "delimiter"), &v_str("\"\r\n"))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t123_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t123_pull = t123_pull.clone(); let v_delimiter = v_delimiter.clone(); let v_field = v_field.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t124_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t124_item) = t124_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t124_item);
                return Some(v_bool(py_contains(&cell_load(&v_field, "field"), &cell_load(&v_char, "char"))));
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
} }]), { let v_field = v_field.clone(); let v_row = v_row.clone(); move || py_or(&py_call_method_no_kw(&cell_load(&v_field, "field"), "startswith", &[v_str("\u{feff}")]), { let v_row = v_row.clone(); let v_field = v_field.clone(); move || py_and(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &v_int(1))), { let v_field = v_field.clone(); move || v_bool(!py_truthy(&cell_load(&v_field, "field"))) }) }) }) })) {
            let _ = py_call_method_no_kw(&cell_load(&v_cells, "cells"), "append", &[py_bin_op("+", &py_bin_op("+", &v_str("\""), &py_call_method_no_kw(&cell_load(&v_field, "field"), "replace", &[v_str("\""), v_str("\"\"")])), &v_str("\""))]);
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_cells, "cells"), "append", &[cell_load(&v_field, "field")]);
        }
    }
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[py_call_method_no_kw(&cell_load(&v_delimiter, "delimiter"), "join", &[cell_load(&v_cells, "cells")])]);
}
return py_call_method_no_kw(&v_str(""), "join", &[{ let v_lines = v_lines.clone(); {
    let v_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t125_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_text = v_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t125_pull = t125_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t126_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t126_item) = t126_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_text, t126_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_text, "text"), 0, ""), "\n"])));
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
}))], t1_class_vars.clone());
    g_set("_evaluator_json_csv._JsonCsvMixin", t127_class);
}
