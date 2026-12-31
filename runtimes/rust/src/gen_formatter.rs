// 📌 生成コード: src/asl/formatter.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init_formatter() {
    g_set("formatter.format_source", py_func("format_source", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t1_bound = py_bind("format_source", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t1_bound[0].clone());
let v_code = cell(v_unbound());
let v_depth = cell(v_unbound());
let v_level = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_raw = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_code = v_code.clone(); let v_depth = v_depth.clone(); let v_level = v_level.clone(); let v_lines = v_lines.clone(); let v_raw = v_raw.clone(); let v_source = v_source.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_lines, v_list(vec![]));
    cell_store(&v_depth, v_int(0));
    let t2_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_source, "source"), "splitlines"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t4_item) = py_iter_next(&t2_iter) else { break; };
        cell_store(&v_raw, t4_item);
        let t5_code = py_run_loop_body({ let v_text = v_text.clone(); let v_raw = v_raw.clone(); let v_lines = v_lines.clone(); let v_level = v_level.clone(); let v_depth = v_depth.clone(); let v_code = v_code.clone(); move || {
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_raw, "raw"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
        if py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || v_bool((!py_eq(&py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))), &v_str("")))) })) {
            let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_str("")], &Vec::new());
        }
        signal_continue();
    }
    cell_store(&v_level, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![v_str("}")], &Vec::new())), { let v_depth = v_depth.clone(); move || py_bin_op("-", &cell_load(&v_depth, "depth"), &v_int(1)) }, { let v_depth = v_depth.clone(); move || cell_load(&v_depth, "depth") }));
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![py_bin_op("+", &py_bin_op("*", &v_str("  "), &py_call(&py_builtin("max"), &vec![cell_load(&v_level, "level"), v_int(0)], &Vec::new())), &cell_load(&v_text, "text"))], &Vec::new());
    cell_store(&v_code, py_call(&py_load_global(&g_get("formatter._strip_strings_and_comment"), "_strip_strings_and_comment"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    cell_store(&v_depth, py_call(&py_builtin("max"), &vec![py_bin_op("-", &py_bin_op("+", &cell_load(&v_depth, "depth"), &py_call(&py_attr(&cell_load(&v_code, "code"), "count"), &vec![v_str("{")], &Vec::new())), &py_call(&py_attr(&cell_load(&v_code, "code"), "count"), &vec![v_str("}")], &Vec::new())), v_int(0)], &Vec::new()));
} });
        if t5_code == 1 { break; }
    }
    while py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))), &v_str(""))) })) {
        let t7_code = py_run_loop_body({ let v_lines = v_lines.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "pop"), &Vec::new(), &Vec::new());
} });
        if t7_code == 1 { break; }
    }
    signal_return(py_bin_op("+", &py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_lines, "lines")], &Vec::new()), &py_cond(py_truthy(&cell_load(&v_lines, "lines")), move || v_str("\n"), move || v_str(""))));
} })
}));
    g_set("formatter._strip_strings_and_comment", py_func("_strip_strings_and_comment", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("_strip_strings_and_comment", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t8_bound[0].clone());
let v_char = cell(v_unbound());
let v_escaped = cell(v_unbound());
let v_in_string = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_escaped = v_escaped.clone(); let v_in_string = v_in_string.clone(); let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_in_string, v_bool(false));
    cell_store(&v_escaped, v_bool(false));
    let t9_iter = py_iterate(&cell_load(&v_text, "text"));
    loop {
        let Some(t11_item) = py_iter_next(&t9_iter) else { break; };
        cell_store(&v_char, t11_item);
        let t12_code = py_run_loop_body({ let v_in_string = v_in_string.clone(); let v_escaped = v_escaped.clone(); let v_char = v_char.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&cell_load(&v_in_string, "in_string")) {
        if py_truthy(&cell_load(&v_escaped, "escaped")) {
            cell_store(&v_escaped, v_bool(false));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\\")))) {
                cell_store(&v_escaped, v_bool(true));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\"")))) {
                    cell_store(&v_in_string, v_bool(false));
                }
            }
        }
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\"")))) {
        cell_store(&v_in_string, v_bool(true));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("#")))) {
            signal_break();
        } else {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
        }
    }
} });
        if t12_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
} })
}));
}
