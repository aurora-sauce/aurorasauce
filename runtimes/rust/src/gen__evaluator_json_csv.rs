// 📌 生成コード: src/asl/_evaluator_json_csv.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_json_csv() {
    g_set("_evaluator_json_csv.csv", py_module_of("csv"));
    g_set("_evaluator_json_csv.io", py_module_of("io"));
    g_set("_evaluator_json_csv.json", py_module_of("json"));
    g_set("_evaluator_json_csv.math", py_module_of("math"));
    g_set("_evaluator_json_csv.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_json_csv._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t138_class = py_make_class("_JsonCsvMixin", vec![], vec![("_json_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t4_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_json")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new());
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
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_json")))) {
            signal_return(cell_load(&v_value, "value"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_keys")))) {
            if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_keys に渡せるのは辞書の JSON だけです"]))], &Vec::new()));
            }
            signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_value, "value"), "keys"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minify_json")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("compact"), v_bool(true))])));
        }
        cell_store(&v_indent, py_call(&py_attr(&cell_load(&v_self, "self"), "_json_indent"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent")), (Some("sort_keys"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_json"))))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_json_lines")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_json_lines")))) {
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_lines, v_list(vec![]));
        let t8_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_items, "items")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
            let t11_unpack = py_unpack(&t10_item, 2);
            cell_store(&v_index, t11_unpack[0].clone());
            cell_store(&v_item, t11_unpack[1].clone());
            let t12_code = py_run_loop_body({ let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_error = v_error.clone(); let v_index = v_index.clone(); move || {
    let t14_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} }));
    match t14_result {
        Ok(()) => {}
        Err(t15_exc) => {
            let t15_exc = match t15_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t16_matched = false;
            if !t16_matched && py_exc_matches(&t15_exc, &py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError")) {
                t16_matched = true;
                py_current_exc_push(t15_exc.clone());
                cell_store(&v_error, t15_exc.clone());
                let t17_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_error = v_error.clone(); let v_index = v_index.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_error, "error"), 0, ""), "（", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目の要素）"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t17_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t16_matched {
                py_raise_value(t15_exc);
            }
        }
    }
} });
            if t12_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_lines = v_lines.clone(); {
    let v_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t18_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_text = v_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t18_pull = t18_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t19_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t19_item) = t19_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_text, t19_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("to_json_pretty"), v_str("to_json_sorted")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_indent, py_call(&py_attr(&cell_load(&v_self, "self"), "_json_indent"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent")), (Some("sort_keys"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_json_sorted"))))])));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")], &Vec::new()));
} })
})), ("_parse_json_lines_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t20_bound = py_bind("_parse_json_lines_text", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t20_bound[0].clone());
let v_line = cell(t20_bound[1].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_number = cell(v_unbound());
let v_result = cell(v_unbound());
let v_row = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_number = v_number.clone(); let v_result = v_result.clone(); let v_row = v_row.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t21_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "splitlines"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t23_item) = py_iter_next(&t21_iter) else { break; };
        let t24_unpack = py_unpack(&t23_item, 2);
        cell_store(&v_number, t24_unpack[0].clone());
        cell_store(&v_row, t24_unpack[1].clone());
        let t25_code = py_run_loop_body({ let v_row = v_row.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_error = v_error.clone(); let v_number = v_number.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_row, "row"), "strip"), &Vec::new(), &Vec::new())))) {
        signal_continue();
    }
    let t27_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_self = v_self.clone(); let v_row = v_row.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_row, "row"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} }));
    match t27_result {
        Ok(()) => {}
        Err(t28_exc) => {
            let t28_exc = match t28_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t29_matched = false;
            if !t29_matched && py_exc_matches(&t28_exc, &py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError")) {
                t29_matched = true;
                py_current_exc_push(t28_exc.clone());
                cell_store(&v_error, t28_exc.clone());
                let t30_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_error = v_error.clone(); let v_number = v_number.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_error, "error"), 0, ""), "（JSON Lines の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t30_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t29_matched {
                py_raise_value(t28_exc);
            }
        }
    }
} });
        if t25_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_parse_json_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t31_bound = py_bind("_parse_json_text", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t31_bound[0].clone());
let v_line = cell(t31_bound[1].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    let t33_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "loads"), &vec![cell_load(&v_text, "text")], &Vec::new()));
} }));
    match t33_result {
        Ok(()) => {}
        Err(t34_exc) => {
            let t34_exc = match t34_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t35_matched = false;
            if !t35_matched && py_exc_matches(&t34_exc, &py_attr(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "JSONDecodeError")) {
                t35_matched = true;
                py_current_exc_push(t34_exc.clone());
                cell_store(&v_error, t34_exc.clone());
                let t36_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON として読めません（JSON の ", &py_fstr_value(&py_attr(&cell_load(&v_error, "error"), "lineno"), 0, ""), " 行目 ", &py_fstr_value(&py_attr(&cell_load(&v_error, "error"), "colno"), 0, ""), " 列目付近）"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t36_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t35_matched && py_exc_matches(&t34_exc, &py_builtin("ValueError")) {
                t35_matched = true;
                py_current_exc_push(t34_exc.clone());
                let t37_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON の数値が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t37_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t35_matched && py_exc_matches(&t34_exc, &py_builtin("RecursionError")) {
                t35_matched = true;
                py_current_exc_push(t34_exc.clone());
                let t38_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON の入れ子が深すぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t38_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t35_matched {
                py_raise_value(t34_exc);
            }
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_json_value"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new());
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_dump_json", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t39_bound = py_bind("_dump_json", &["value", "line"], vec![], &["indent", "compact", "sort_keys"], vec![v_none(), v_bool(false), v_bool(false)], args, kwargs);
let v_value = cell(t39_bound[0].clone());
let v_line = cell(t39_bound[1].clone());
let v_indent = cell(t39_bound[2].clone());
let v_compact = cell(t39_bound[3].clone());
let v_sort_keys = cell(t39_bound[4].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_compact = v_compact.clone(); let v_indent = v_indent.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); let v_sort_keys = v_sort_keys.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_json_value"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("for_write"), v_bool(true))]));
    let t41_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_compact = v_compact.clone(); let v_value = v_value.clone(); let v_sort_keys = v_sort_keys.clone(); let v_indent = v_indent.clone(); move || {
    if py_truthy(&cell_load(&v_compact, "compact")) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "dumps"), &vec![cell_load(&v_value, "value")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false)), (Some("separators"), v_tuple(vec![v_str(","), v_str(":")])), (Some("sort_keys"), cell_load(&v_sort_keys, "sort_keys"))])));
    }
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_json_csv.json"), "json"), "dumps"), &vec![cell_load(&v_value, "value")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false)), (Some("indent"), cell_load(&v_indent, "indent")), (Some("sort_keys"), cell_load(&v_sort_keys, "sort_keys"))])));
} }));
    match t41_result {
        Ok(()) => {}
        Err(t42_exc) => {
            let t42_exc = match t42_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t43_matched = false;
            if !t43_matched && py_exc_matches(&t42_exc, &py_builtin("ValueError")) {
                t43_matched = true;
                py_current_exc_push(t42_exc.clone());
                let t44_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎて JSON にできません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t44_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t43_matched && py_exc_matches(&t42_exc, &py_builtin("RecursionError")) {
                t43_matched = true;
                py_current_exc_push(t42_exc.clone());
                let t45_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 入れ子が深すぎて JSON にできません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t45_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t43_matched {
                py_raise_value(t42_exc);
            }
        }
    }
} })
})), ("_json_indent", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t46_bound = py_bind("_json_indent", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t46_bound[0].clone());
let v_values = cell(t46_bound[1].clone());
let v_line = cell(t46_bound[2].clone());
let v_width = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); let v_width = v_width.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
        signal_return(v_int(2));
    }
    cell_store(&v_width, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_json_csv._is_number"), "_is_number"), &vec![cell_load(&v_width, "width")], &Vec::new()))), { let v_width = v_width.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_width, "width"), py_builtin("float")], &Vec::new()), { let v_width = v_width.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_width, "width"), "is_integer"), &Vec::new(), &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の字下げの幅は整数で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&{
    let t47_cmp = v_int(0);
    let mut t48_cmp_result = true;
    let t49_cmp = if t48_cmp_result { py_call(&py_builtin("int"), &vec![cell_load(&v_width, "width")], &Vec::new()) } else { v_none() };
    if t48_cmp_result && !py_compare_op("<=", &t47_cmp, &t49_cmp) { t48_cmp_result = false; }
    let t50_cmp = if t48_cmp_result { v_int(8) } else { v_none() };
    if t48_cmp_result && !py_compare_op("<=", &t49_cmp, &t50_cmp) { t48_cmp_result = false; }
    v_bool(t48_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の字下げの幅は0 から 8 までです"]))], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_width, "width")], &Vec::new()));
} })
})), ("_check_json_value", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t51_bound = py_bind("_check_json_value", &["value", "line"], vec![], &["for_write"], vec![v_bool(false)], args, kwargs);
let v_value = cell(t51_bound[0].clone());
let v_line = cell(t51_bound[1].clone());
let v_for_write = cell(t51_bound[2].clone());
let v_cls = cell(self_value.clone());
py_run_func({ let v_cls = v_cls.clone(); let v_for_write = v_for_write.clone(); let v_line = v_line.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_cls, "cls"), "_check_json_inner"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_for_write, "for_write"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new());
} })
})), ("_check_json_inner", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t52_bound = py_bind("_check_json_inner", &["value", "line", "for_write", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t52_bound[0].clone());
let v_line = cell(t52_bound[1].clone());
let v_for_write = cell(t52_bound[2].clone());
let v_seen = cell(t52_bound[3].clone());
let v_cls = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_items = cell(v_unbound());
py_run_func({ let v_cls = v_cls.clone(); let v_for_write = v_for_write.clone(); let v_item = v_item.clone(); let v_items = v_items.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_is(&cell_load(&v_value, "value"), &v_none()))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON の null はこの言語の値にできません"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_json_csv.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        if py_truthy(&cell_load(&v_for_write, "for_write")) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 大きすぎる数値は JSON にできません"]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": JSON として読めません（数値が大きすぎます）"]))], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new())) {
        if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 自分自身を含む値は JSON にできません"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        let t62_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_item = v_item.clone(); let v_cls = v_cls.clone(); let v_line = v_line.clone(); let v_for_write = v_for_write.clone(); let v_seen = v_seen.clone(); move || {
    let t54_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_item = v_item.clone(); let v_cls = v_cls.clone(); let v_line = v_line.clone(); let v_for_write = v_for_write.clone(); let v_seen = v_seen.clone(); move || {
    cell_store(&v_items, py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())), { let v_value = v_value.clone(); move || py_call(&py_attr(&cell_load(&v_value, "value"), "values"), &Vec::new(), &Vec::new()) }, { let v_value = v_value.clone(); move || cell_load(&v_value, "value") }));
    let t56_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t58_item) = py_iter_next(&t56_iter) else { break; };
        cell_store(&v_item, t58_item);
        let t59_code = py_run_loop_body({ let v_cls = v_cls.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_for_write = v_for_write.clone(); let v_seen = v_seen.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_cls, "cls"), "_check_json_inner"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_for_write, "for_write"), cell_load(&v_seen, "seen")], &Vec::new());
} });
        if t59_code == 1 { break; }
    }
} }));
    match t54_result {
        Ok(()) => {}
        Err(t55_exc) => {
            let t55_exc = match t55_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t60_matched = false;
            if !t60_matched && py_exc_matches(&t55_exc, &py_builtin("RecursionError")) {
                t60_matched = true;
                py_current_exc_push(t55_exc.clone());
                let t61_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 入れ子が深すぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t61_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t60_matched {
                py_raise_value(t55_exc);
            }
        }
    }
} }));
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "discard"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        if let Err(payload) = t62_result {
            std::panic::resume_unwind(payload);
        }
    }
} })
})), ("_csv_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t63_bound = py_bind("_csv_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t63_bound[0].clone());
let v_values = cell(t63_bound[1].clone());
let v_line = cell(t63_bound[2].clone());
let v_self = cell(self_value.clone());
let v_delimiter = cell(v_unbound());
let v_records = cell(v_unbound());
let v_rows = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_delimiter = v_delimiter.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_records = v_records.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("parse_csv"), v_str("parse_csv_records"), v_str("is_valid_csv"), v_str("csv_header"), v_str("csv_shape")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_text, "text"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_csv")))) {
            let t65_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new());
} }));
            match t65_result {
                Ok(()) => {}
                Err(t66_exc) => {
                    let t66_exc = match t66_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t67_matched = false;
                    if !t67_matched && py_exc_matches(&t66_exc, &py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError")) {
                        t67_matched = true;
                        py_current_exc_push(t66_exc.clone());
                        let t68_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                        py_current_exc_pop();
                        if let Err(payload) = t68_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t67_matched {
                        py_raise_value(t66_exc);
                    }
                }
            }
            signal_return(v_bool(true));
        }
        cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_csv")))) {
            signal_return({ let v_rows = v_rows.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t69_iter = py_iterate(&cell_load(&v_rows, "rows"));
    loop {
        let Some(t70_item) = py_iter_next(&t69_iter) else { break; };
        let t71_unpack = py_unpack(&t70_item, 2);
        cell_store(&v_row, t71_unpack[0].clone());
        cell_store(&v__, t71_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_header")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_rows, "rows")), { let v_rows = v_rows.clone(); move || py_call(&py_builtin("list"), &vec![py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))], &Vec::new()) }, move || v_list(vec![])));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_shape")))) {
            signal_return(py_dict_literal(vec![(Some(v_str("rows")), py_call(&py_builtin("len"), &vec![cell_load(&v_rows, "rows")], &Vec::new())), (Some(v_str("columns")), py_cond(py_truthy(&cell_load(&v_rows, "rows")), { let v_rows = v_rows.clone(); move || py_call(&py_builtin("len"), &vec![py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))], &Vec::new()) }, move || v_int(0)))]));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_records"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_csv")))) {
        cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_csv_text"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    }
    cell_store(&v_records, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_csv_records_text"), &vec![cell_load(&v_records, "records"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
} })
})), ("_csv_delimiter", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t72_bound = py_bind("_csv_delimiter", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t72_bound[0].clone());
let v_values = cell(t72_bound[1].clone());
let v_line = cell(t72_bound[2].clone());
let v_delimiter = cell(v_unbound());
py_run_func({ let v_delimiter = v_delimiter.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
        signal_return(v_str(","));
    }
    cell_store(&v_delimiter, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_delimiter, "delimiter"), &v_str("tab")))) {
        signal_return(v_str("\t"));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_delimiter, "delimiter"), py_builtin("str")], &Vec::new()))), { let v_delimiter = v_delimiter.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_delimiter, "delimiter")], &Vec::new()), &v_int(1)))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切り文字は1 文字の文字列か \"tab\" で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_str("\"\r\n\u{feff}\u{0}"), &cell_load(&v_delimiter, "delimiter")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の区切り文字にその文字は使えません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_delimiter, "delimiter"));
} })
})), ("_parse_csv_rows", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t73_bound = py_bind("_parse_csv_rows", &["text", "line", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_text = cell(t73_bound[0].clone());
let v_line = cell(t73_bound[1].clone());
let v_delimiter = cell(t73_bound[2].clone());
let v_reader = cell(v_unbound());
let v_row = cell(v_unbound());
let v_rows = cell(v_unbound());
py_run_func({ let v_delimiter = v_delimiter.clone(); let v_line = v_line.clone(); let v_reader = v_reader.clone(); let v_row = v_row.clone(); let v_rows = v_rows.clone(); let v_text = v_text.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![v_str("\u{feff}")], &Vec::new())) {
        cell_store(&v_text, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    }
    cell_store(&v_reader, py_call(&py_attr(&py_load_global(&g_get("_evaluator_json_csv.csv"), "csv"), "reader"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_json_csv.io"), "io"), "StringIO"), &vec![cell_load(&v_text, "text")], &py_kwargs(vec![(Some("newline"), v_str(""))]))], &py_kwargs(vec![(Some("delimiter"), cell_load(&v_delimiter, "delimiter")), (Some("strict"), v_bool(true))])));
    cell_store(&v_rows, v_list(vec![]));
    let t75_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_row = v_row.clone(); let v_reader = v_reader.clone(); let v_rows = v_rows.clone(); let v_line = v_line.clone(); move || {
    let t77_iter = py_iterate(&cell_load(&v_reader, "reader"));
    loop {
        let Some(t79_item) = py_iter_next(&t77_iter) else { break; };
        cell_store(&v_row, t79_item);
        let t80_code = py_run_loop_body({ let v_row = v_row.clone(); let v_rows = v_rows.clone(); let v_line = v_line.clone(); let v_reader = v_reader.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_row, "row")))) {
        signal_continue();
    }
    if py_truthy(&py_and(&cell_load(&v_rows, "rows"), { let v_row = v_row.clone(); let v_rows = v_rows.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))], &Vec::new())))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": CSV として読めません（CSV の ", &py_fstr_value(&py_attr(&cell_load(&v_reader, "reader"), "line_num"), 0, ""), " 行目は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))], &Vec::new()), 0, ""), " 列です）"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_rows, "rows"), "append"), &vec![v_tuple(vec![cell_load(&v_row, "row"), py_attr(&cell_load(&v_reader, "reader"), "line_num")])], &Vec::new());
} });
        if t80_code == 1 { break; }
    }
} }));
    match t75_result {
        Ok(()) => {}
        Err(t76_exc) => {
            let t76_exc = match t76_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t81_matched = false;
            if !t81_matched && py_exc_matches(&t76_exc, &py_attr(&py_load_global(&g_get("_evaluator_json_csv.csv"), "csv"), "Error")) {
                t81_matched = true;
                py_current_exc_push(t76_exc.clone());
                let t82_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_reader = v_reader.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": CSV として読めません（CSV の ", &py_fstr_value(&py_call(&py_builtin("max"), &vec![py_attr(&cell_load(&v_reader, "reader"), "line_num"), v_int(1)], &Vec::new()), 0, ""), " 行目付近）"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t82_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t81_matched {
                py_raise_value(t76_exc);
            }
        }
    }
    signal_return(cell_load(&v_rows, "rows"));
} })
})), ("_csv_records", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t83_bound = py_bind("_csv_records", &["rows", "line", "label"], vec![v_str("CSV")], &[], vec![], args, kwargs);
let v_rows = cell(t83_bound[0].clone());
let v_line = cell(t83_bound[1].clone());
let v_label = cell(t83_bound[2].clone());
let v_header = cell(v_unbound());
let v_header_line = cell(v_unbound());
let v_key = cell(v_unbound());
let v_seen = cell(v_unbound());
py_run_func({ let v_header = v_header.clone(); let v_header_line = v_header_line.clone(); let v_key = v_key.clone(); let v_label = v_label.clone(); let v_line = v_line.clone(); let v_rows = v_rows.clone(); let v_seen = v_seen.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_rows, "rows")))) {
        signal_return(v_list(vec![]));
    }
    let t84_unpack = py_unpack(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), 2);
    cell_store(&v_header, t84_unpack[0].clone());
    cell_store(&v_header_line, t84_unpack[1].clone());
    cell_store(&v_seen, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
    let t85_iter = py_iterate(&cell_load(&v_header, "header"));
    loop {
        let Some(t87_item) = py_iter_next(&t85_iter) else { break; };
        cell_store(&v_key, t87_item);
        let t88_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_label = v_label.clone(); let v_header_line = v_header_line.clone(); let v_seen = v_seen.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の見出しは空にできません（", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_header_line, "header_line"), 0, ""), " 行目）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の見出し '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_header_line, "header_line"), 0, ""), " 行目）"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_key, "key")], &Vec::new());
} });
        if t88_code == 1 { break; }
    }
    signal_return({ let v_rows = v_rows.clone(); let v_header = v_header.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t89_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t90_item) = py_iter_next(&t89_iter) else { break; };
        let t91_unpack = py_unpack(&t90_item, 2);
        cell_store(&v_row, t91_unpack[0].clone());
        cell_store(&v__, t91_unpack[1].clone());
        items.push(py_call(&py_builtin("dict"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_header, "header"), cell_load(&v_row, "row")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))], &Vec::new()));
    }
    v_list(items)
} });
} })
})), ("_to_csv_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t92_bound = py_bind("_to_csv_text", &["rows", "line", "name", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_rows = cell(t92_bound[0].clone());
let v_line = cell(t92_bound[1].clone());
let v_name = cell(t92_bound[2].clone());
let v_delimiter = cell(t92_bound[3].clone());
let v_self = cell(self_value.clone());
let v_fields = cell(v_unbound());
let v_index = cell(v_unbound());
let v_row = cell(v_unbound());
py_run_func({ let v_delimiter = v_delimiter.clone(); let v_fields = v_fields.clone(); let v_index = v_index.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_row = v_row.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_fields, v_list(vec![]));
    let t93_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_rows, "rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t95_item) = py_iter_next(&t93_iter) else { break; };
        let t96_unpack = py_unpack(&t95_item, 2);
        cell_store(&v_index, t96_unpack[0].clone());
        cell_store(&v_row, t96_unpack[1].clone());
        let t97_code = py_run_loop_body({ let v_row = v_row.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_fields = v_fields.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_row, "row"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目はリストで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_row, "row")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は空のリストにできません"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&cell_load(&v_fields, "fields"), { let v_row = v_row.clone(); let v_fields = v_fields.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))], &Vec::new())))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))], &Vec::new()), 0, ""), " 列です"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "append"), &vec![{ let v_row = v_row.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); {
    let v_column = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t98_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_row, "row")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t99_item) = py_iter_next(&t98_iter) else { break; };
        let t100_unpack = py_unpack(&t99_item, 2);
        cell_store(&v_column, t100_unpack[0].clone());
        cell_store(&v_value, t100_unpack[1].clone());
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_field"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_index, "index"), cell_load(&v_column, "column")], &Vec::new()));
    }
    v_list(items)
} }], &Vec::new());
} });
        if t97_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
} })
})), ("_to_csv_records_text", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t101_bound = py_bind("_to_csv_records_text", &["records", "line", "name", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_records = cell(t101_bound[0].clone());
let v_line = cell(t101_bound[1].clone());
let v_name = cell(t101_bound[2].clone());
let v_delimiter = cell(t101_bound[3].clone());
let v_self = cell(self_value.clone());
let v_fields = cell(v_unbound());
let v_header = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_record = cell(v_unbound());
py_run_func({ let v_delimiter = v_delimiter.clone(); let v_fields = v_fields.clone(); let v_header = v_header.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_record = v_record.clone(); let v_records = v_records.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_records, "records")))) {
        signal_return(v_str(""));
    }
    cell_store(&v_header, v_list(vec![]));
    let t102_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_records, "records")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t104_item) = py_iter_next(&t102_iter) else { break; };
        let t105_unpack = py_unpack(&t104_item, 2);
        cell_store(&v_index, t105_unpack[0].clone());
        cell_store(&v_record, t105_unpack[1].clone());
        let t106_code = py_run_loop_body({ let v_record = v_record.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_header = v_header.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_record, "record"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は辞書で書いてください"]))], &Vec::new()));
    }
    let t107_iter = py_iterate(&cell_load(&v_record, "record"));
    loop {
        let Some(t109_item) = py_iter_next(&t107_iter) else { break; };
        cell_store(&v_key, t109_item);
        let t110_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_header = v_header.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しになるキーは空にできません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_key, "key"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_header, "header"), "append"), &vec![cell_load(&v_key, "key")], &Vec::new());
    }
} });
        if t110_code == 1 { break; }
    }
} });
        if t106_code == 1 { break; }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_header, "header")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には見出しになるキーがありません"]))], &Vec::new()));
    }
    cell_store(&v_fields, v_list(vec![cell_load(&v_header, "header")]));
    let t111_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_records, "records")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t113_item) = py_iter_next(&t111_iter) else { break; };
        let t114_unpack = py_unpack(&t113_item, 2);
        cell_store(&v_index, t114_unpack[0].clone());
        cell_store(&v_record, t114_unpack[1].clone());
        let t115_code = py_run_loop_body({ let v_record = v_record.clone(); let v_fields = v_fields.clone(); let v_header = v_header.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); move || {
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_record, "record"), py_builtin("dict")], &Vec::new())), &v_none());
    let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "append"), &vec![{ let v_header = v_header.clone(); let v_self = v_self.clone(); let v_record = v_record.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); {
    let v_column = cell(v_unbound());
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t116_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_header, "header")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t117_item) = py_iter_next(&t116_iter) else { break; };
        let t118_unpack = py_unpack(&t117_item, 2);
        cell_store(&v_column, t118_unpack[0].clone());
        cell_store(&v_key, t118_unpack[1].clone());
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_field"), &vec![py_call(&py_attr(&cell_load(&v_record, "record"), "get"), &vec![cell_load(&v_key, "key"), v_str("")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_index, "index"), cell_load(&v_column, "column")], &Vec::new()));
    }
    v_list(items)
} }], &Vec::new());
} });
        if t115_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
} })
})), ("_csv_field", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t119_bound = py_bind("_csv_field", &["value", "line", "name", "row", "column"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t119_bound[0].clone());
let v_line = cell(t119_bound[1].clone());
let v_name = cell(t119_bound[2].clone());
let v_row = cell(t119_bound[3].clone());
let v_column = cell(t119_bound[4].clone());
let v_text = cell(v_unbound());
py_run_func({ let v_column = v_column.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_row = v_row.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
        cell_store(&v_text, cell_load(&v_value, "value"));
    } else {
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("bool")], &Vec::new())) {
            cell_store(&v_text, py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false")));
        } else {
            if py_truthy(&py_call(&py_load_global(&g_get("_evaluator_json_csv._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())) {
                if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_json_csv.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目の数値が大きすぎて CSV にできません"]))], &Vec::new()));
                }
                let t121_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_text, py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} }));
                match t121_result {
                    Ok(()) => {}
                    Err(t122_exc) => {
                        let t122_exc = match t122_exc.downcast::<Value>() {
                            Ok(boxed) => *boxed,
                            Err(payload) => std::panic::resume_unwind(payload),
                        };
                        let mut t123_matched = false;
                        if !t123_matched && py_exc_matches(&t122_exc, &py_builtin("ValueError")) {
                            t123_matched = true;
                            py_current_exc_push(t122_exc.clone());
                            let t124_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_row = v_row.clone(); let v_column = v_column.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目の数値が大きすぎて CSV にできません"]))], &Vec::new()));
} }));
                            py_current_exc_pop();
                            if let Err(payload) = t124_hresult {
                                std::panic::resume_unwind(payload);
                            }
                        }
                        if !t123_matched {
                            py_raise_value(t122_exc);
                        }
                    }
                }
            } else {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目に書けるのは文字列か数値か真偽値だけです"]))], &Vec::new()));
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_text, "text"), &v_str("\u{0}")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_json_csv.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_row, "row"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目に書けない文字が含まれています"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_text, "text"));
} })
})), ("_csv_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t125_bound = py_bind("_csv_text", &["fields", "delimiter"], vec![v_str(",")], &[], vec![], args, kwargs);
let v_fields = cell(t125_bound[0].clone());
let v_delimiter = cell(t125_bound[1].clone());
let v_cells = cell(v_unbound());
let v_field = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_row = cell(v_unbound());
py_run_func({ let v_cells = v_cells.clone(); let v_delimiter = v_delimiter.clone(); let v_field = v_field.clone(); let v_fields = v_fields.clone(); let v_lines = v_lines.clone(); let v_row = v_row.clone(); move || {
    cell_store(&v_lines, v_list(vec![]));
    let t126_iter = py_iterate(&cell_load(&v_fields, "fields"));
    loop {
        let Some(t128_item) = py_iter_next(&t126_iter) else { break; };
        cell_store(&v_row, t128_item);
        let t129_code = py_run_loop_body({ let v_cells = v_cells.clone(); let v_field = v_field.clone(); let v_row = v_row.clone(); let v_delimiter = v_delimiter.clone(); let v_lines = v_lines.clone(); move || {
    cell_store(&v_cells, v_list(vec![]));
    let t130_iter = py_iterate(&cell_load(&v_row, "row"));
    loop {
        let Some(t132_item) = py_iter_next(&t130_iter) else { break; };
        cell_store(&v_field, t132_item);
        let t133_code = py_run_loop_body({ let v_field = v_field.clone(); let v_delimiter = v_delimiter.clone(); let v_row = v_row.clone(); let v_cells = v_cells.clone(); move || {
    if py_truthy(&py_or(&v_bool((!py_eq(&cell_load(&v_field, "field"), &py_call(&py_attr(&cell_load(&v_field, "field"), "strip"), &Vec::new(), &Vec::new())))), { let v_delimiter = v_delimiter.clone(); let v_field = v_field.clone(); let v_row = v_row.clone(); move || py_or(&py_call(&py_builtin("any"), &vec![{ let v_delimiter = v_delimiter.clone(); let v_field = v_field.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_bin_op("+", &cell_load(&v_delimiter, "delimiter"), &v_str("\"\r\n"))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t134_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t134_pull = t134_pull.clone(); let v_delimiter = v_delimiter.clone(); let v_field = v_field.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t135_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t135_item) = t135_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t135_item);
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
} }], &Vec::new()), { let v_field = v_field.clone(); let v_row = v_row.clone(); move || py_or(&py_call(&py_attr(&cell_load(&v_field, "field"), "startswith"), &vec![v_str("\u{feff}")], &Vec::new()), { let v_row = v_row.clone(); let v_field = v_field.clone(); move || py_and(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &v_int(1))), { let v_field = v_field.clone(); move || v_bool(!py_truthy(&cell_load(&v_field, "field"))) }) }) }) })) {
        let _ = py_call(&py_attr(&cell_load(&v_cells, "cells"), "append"), &vec![py_bin_op("+", &py_bin_op("+", &v_str("\""), &py_call(&py_attr(&cell_load(&v_field, "field"), "replace"), &vec![v_str("\""), v_str("\"\"")], &Vec::new())), &v_str("\""))], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_cells, "cells"), "append"), &vec![cell_load(&v_field, "field")], &Vec::new());
    }
} });
        if t133_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![py_call(&py_attr(&cell_load(&v_delimiter, "delimiter"), "join"), &vec![cell_load(&v_cells, "cells")], &Vec::new())], &Vec::new());
} });
        if t129_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_lines = v_lines.clone(); {
    let v_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t136_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_text = v_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t136_pull = t136_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t137_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t137_item) = t137_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_text, t137_item);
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
} }], &Vec::new()));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_json_csv._JsonCsvMixin", t138_class);
}
