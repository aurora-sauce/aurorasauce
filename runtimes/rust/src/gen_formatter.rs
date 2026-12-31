// 📌 生成コード: src/asl/formatter.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, non_snake_case, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, v_list(vec![]));
cell_store(&v_depth, v_int(0));
let t2_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_source, "source"), "splitlines", &[]));
loop {
    let Some(t4_item) = py_iter_next(&t2_iter) else { break; };
    cell_store(&v_raw, t4_item);
    cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_raw, "raw"), "strip", &[]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
        if py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || v_bool(!py_eq(&py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))), &v_str(""))) })) {
            let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_str("")]);
        }
        continue;
    }
    cell_store(&v_level, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[v_str("}")])), { let v_depth = v_depth.clone(); move || py_bin_op("-", &cell_load(&v_depth, "depth"), &v_int(1)) }, { let v_depth = v_depth.clone(); move || cell_load(&v_depth, "depth") }));
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[py_bin_op("+", &py_bin_op("*", &v_str("  "), &py_call_no_kw(&py_builtin("max"), &[cell_load(&v_level, "level"), v_int(0)])), &cell_load(&v_text, "text"))]);
    cell_store(&v_code, py_call_no_kw(&py_load_global(&g_get("formatter._strip_strings_and_comment"), "_strip_strings_and_comment"), &[cell_load(&v_text, "text")]));
    cell_store(&v_depth, py_call_no_kw(&py_builtin("max"), &[py_bin_op("-", &py_bin_op("+", &cell_load(&v_depth, "depth"), &py_call_method_no_kw(&cell_load(&v_code, "code"), "count", &[v_str("{")])), &py_call_method_no_kw(&cell_load(&v_code, "code"), "count", &[v_str("}")])), v_int(0)]));
}
while py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))), &v_str(""))) })) {
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "pop", &[]);
}
return py_bin_op("+", &py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_lines, "lines")]), &py_cond(py_truthy(&cell_load(&v_lines, "lines")), move || v_str("\n"), move || v_str("")));
}));
    g_set("formatter._strip_strings_and_comment", py_func("_strip_strings_and_comment", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t6_bound = py_bind("_strip_strings_and_comment", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t6_bound[0].clone());
let v_char = cell(v_unbound());
let v_escaped = cell(v_unbound());
let v_in_string = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, v_list(vec![]));
cell_store(&v_in_string, v_bool(false));
cell_store(&v_escaped, v_bool(false));
let t7_iter = py_iterate(&cell_load(&v_text, "text"));
loop {
    let Some(t9_item) = py_iter_next(&t7_iter) else { break; };
    cell_store(&v_char, t9_item);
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
        continue;
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\"")))) {
        cell_store(&v_in_string, v_bool(true));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("#")))) {
            break;
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_char, "char")]);
        }
    }
}
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]);
}));
}
