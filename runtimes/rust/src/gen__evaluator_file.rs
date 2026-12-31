// 📌 生成コード: src/asl/_evaluator_file.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_file() {
    g_set("_evaluator_file.datetime", py_module_of("datetime"));
    g_set("_evaluator_file.os", py_module_of("os"));
    g_set("_evaluator_file.Path", py_attr(&py_module_of("pathlib"), "Path"));
    g_set("_evaluator_file.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_file._path_suffix", py_load_global(&g_get("_evaluator_common._path_suffix"), "_path_suffix"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t237_class = py_make_class("_FileMixin", vec![], vec![("_is_absolute_path_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_is_absolute_path_text", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t2_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_or(&py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_text, "text")]), "is_absolute", &[]), { let v_text = v_text.clone(); move || py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[v_tuple(vec![v_str("/"), v_str("\\")])]) });
})), ("_normalize_path_result", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t3_bound = py_bind("_normalize_path_result", &["result"], vec![], &[], vec![], args, kwargs);
let v_result = cell(t3_bound[0].clone());
let v_cls = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_result, "result"), py_builtin("str")])) {
    if py_truthy(&v_bool(!py_eq(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "name"), &v_str("nt")))) {
        return cell_load(&v_result, "result");
    }
    return py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_result, "result"), "replace", &[v_str("\\"), v_str("/")]), "removeprefix", &[v_str("//?/")]);
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_result, "result"), py_builtin("list")])) {
    return { let v_result = v_result.clone(); let v_cls = v_cls.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t4_iter = py_iterate(&cell_load(&v_result, "result"));
    loop {
        let Some(t5_item) = py_iter_next(&t4_iter) else { break; };
        cell_store(&v_item, t5_item);
        items.push(py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_normalize_path_result", &[cell_load(&v_item, "item")]));
    }
    v_list(items)
} };
}
return cell_load(&v_result, "result");
})), ("_file_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t6_bound = py_bind("_file_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t6_bound[0].clone());
let v_values = cell(t6_bound[1].clone());
let v_line = cell(t6_bound[2].clone());
let v_self = cell(self_value.clone());
let v_data = cell(v_unbound());
let v_error = cell(v_unbound());
let v_extensions = cell(v_unbound());
let v_file = cell(v_unbound());
let v_moment = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_path = cell(v_unbound());
let v_path_text = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_error = v_error.clone(); let v_extensions = v_extensions.clone(); let v_file = v_file.clone(); let v_line = v_line.clone(); let v_moment = v_moment.clone(); let v_name = v_name.clone(); let v_parent = v_parent.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_text = v_text.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("join_path")))) {
        cell_store(&v_parts, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t7_iter = py_iterate(&cell_load(&v_values, "values"));
    loop {
        let Some(t8_item) = py_iter_next(&t7_iter) else { break; };
        cell_store(&v_value, t8_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    v_list(items)
} });
        let t9_iter = py_iterate(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t11_item) = py_iter_next(&t9_iter) else { break; };
            cell_store(&v_part, t11_item);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_part, "part")])) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の 2 つ目以降のパスは絶対パスにできません（前の部分が消えてしまうためです）"]))]));
            }
        }
        signal_return(py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_parts, "parts"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))))]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_name"), v_str("path_folder"), v_str("path_extension"), v_str("path_stem"), v_str("is_absolute_path")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")])]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_name")))) {
            signal_return(py_attr(&cell_load(&v_target, "target"), "name"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_folder")))) {
            cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
            signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), move || v_str(""), { let v_parent = v_parent.clone(); move || cell_load(&v_parent, "parent") }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_extension")))) {
            signal_return(py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]), "removeprefix", &[v_str(".")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_stem")))) {
            if py_truthy(&py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]))), { let v_target = v_target.clone(); move || py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith", &[v_str(".")]), { let v_target = v_target.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) }) })) {
                signal_return(py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
            }
            signal_return(py_attr(&cell_load(&v_target, "target"), "stem"));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_parts"), v_str("normalize_path")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts")))) {
            signal_return(py_call_no_kw(&py_builtin("list"), &[py_attr(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_target_text, "target_text")]), "parts")]));
        }
        signal_return(py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_extension")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_replace_extension", &[cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_path")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_relative_path", &[cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_ancestors"), v_str("path_depth"), v_str("path_extensions"), v_str("strip_extensions"), v_str("is_relative_path"), v_str("is_hidden_path"), v_str("has_extension"), v_str("is_same_path"), v_str("is_path_inside"), v_str("common_path"), v_str("with_path_name"), v_str("add_path_suffix")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion3", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("absolute_path"), v_str("split_path"), v_str("with_path_folder"), v_str("add_path_prefix"), v_str("is_path_root")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion4", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sanitize_file_name"), v_str("contract_home_path"), v_str("lower_path_extension"), v_str("upper_path_extension"), v_str("unique_path"), v_str("is_same_entry")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion6", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_extension"), v_str("has_same_folder"), v_str("parent_path"), v_str("insert_path_part"), v_str("remove_path_part"), v_str("replace_path_part")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion7", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_name"), v_str("is_path_ancestor"), v_str("path_part"), v_str("drop_first_path_part"), v_str("drop_last_path_part"), v_str("reverse_path_parts"), v_str("take_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion8", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_stem"), v_str("is_path_descendant"), v_str("take_last_path_parts"), v_str("drop_path_parts"), v_str("drop_last_path_parts"), v_str("slice_path_parts"), v_str("move_path_part"), v_str("swap_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion9", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_path_child"), v_str("is_path_parent"), v_str("is_same_path_depth"), v_str("first_path_part"), v_str("last_path_part"), v_str("center_path_parts"), v_str("duplicate_path_part"), v_str("rotate_path_parts"), v_str("sort_path_parts"), v_str("unique_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion10", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_path_parts"), v_str("second_half_path_parts"), v_str("even_index_path_parts"), v_str("odd_index_path_parts"), v_str("remove_shortest_path_part"), v_str("remove_longest_path_part"), v_str("sort_range_path_parts"), v_str("rotate_range_path_parts"), v_str("path_parts_between_lengths"), v_str("count_path_parts_between"), v_str("count_distinct_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion11", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_path_parts"), v_str("middle_third_path_parts"), v_str("last_third_path_parts"), v_str("drop_shortest_path_parts"), v_str("drop_longest_path_parts"), v_str("keep_shortest_path_parts"), v_str("keep_longest_path_parts"), v_str("adjacent_path_part_length_differences"), v_str("reverse_sort_range_path_parts"), v_str("count_path_parts_longer_than"), v_str("count_path_parts_shorter_than")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion12", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_path_parts"), v_str("second_quarter_path_parts"), v_str("third_quarter_path_parts"), v_str("fourth_quarter_path_parts"), v_str("count_path_parts_at_least_length"), v_str("count_path_parts_at_most_length"), v_str("path_parts_longer_than"), v_str("path_parts_shorter_than"), v_str("adjacent_path_part_length_maxima"), v_str("adjacent_path_part_length_minima"), v_str("adjacent_path_part_length_averages")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion13", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_fifth_path_parts"), v_str("second_fifth_path_parts"), v_str("third_fifth_path_parts"), v_str("fourth_fifth_path_parts"), v_str("fifth_fifth_path_parts"), v_str("path_parts_at_least_length"), v_str("path_parts_at_most_length"), v_str("path_parts_exactly_length"), v_str("count_path_parts_exactly_length"), v_str("adjacent_path_part_length_sums")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion14", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_sixth_path_parts"), v_str("second_sixth_path_parts"), v_str("third_sixth_path_parts"), v_str("fourth_sixth_path_parts"), v_str("fifth_sixth_path_parts"), v_str("sixth_sixth_path_parts"), v_str("path_parts_not_exactly_length"), v_str("count_path_parts_not_exactly_length"), v_str("shortest_path_part_length"), v_str("longest_path_part_length"), v_str("adjacent_path_part_length_products")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion15", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("current_folder"), v_str("home_folder")]), &cell_load(&v_name, "name")))) {
        let t13_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); move || {
    signal_return(py_call_no_kw(&py_builtin("str"), &[py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("current_folder")))), move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), "cwd", &[]), move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), "home", &[]))]));
} }));
        match t13_result {
            Ok(()) => {}
            Err(t14_exc) => {
                let t14_exc = match t14_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t15_matched = false;
                if !t15_matched && py_exc_matches(&t14_exc, &v_tuple(vec![py_builtin("OSError"), py_builtin("RuntimeError")])) {
                    t15_matched = true;
                    py_current_exc_push(t14_exc.clone());
                    cell_store(&v_error, t14_exc.clone());
                    let t16_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のフォルダを確かめられません (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_file_name"), v_str("ensure_extension"), v_str("remove_extension"), v_str("with_path_stem"), v_str("expand_home_path")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_path_expansion5", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("list_files"), v_str("list_files_recursive"), v_str("list_folders"), v_str("list_regular_files"), v_str("count_entries"), v_str("list_hidden_entries"), v_str("list_symlinks"), v_str("count_files"), v_str("count_folders"), v_str("extension_counts"), v_str("count_hidden_entries"), v_str("count_symlinks"), v_str("total_file_size"), v_str("list_empty_files"), v_str("count_empty_files"), v_str("average_file_size"), v_str("extension_total_sizes"), v_str("list_nonempty_files"), v_str("count_nonempty_files"), v_str("median_file_size"), v_str("extension_average_sizes")]), &cell_load(&v_name, "name"))), { let v_values = v_values.clone(); move || v_bool(!py_truthy(&cell_load(&v_values, "values"))) })) {
        cell_store(&v_path_text, v_str("."));
    } else {
        cell_store(&v_path_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    cell_store(&v_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_path_text, "path_text")]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("file_exists"), v_str("folder_exists")]), &cell_load(&v_name, "name")))) {
        let t18_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); move || {
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("file_exists")))), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[]) }, { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[]) }));
} }));
        match t18_result {
            Ok(()) => {}
            Err(t19_exc) => {
                let t19_exc = match t19_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t20_matched = false;
                if !t20_matched && py_exc_matches(&t19_exc, &py_builtin("OSError")) {
                    t20_matched = true;
                    py_current_exc_push(t19_exc.clone());
                    let t21_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t21_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t20_matched {
                    py_raise_value(t19_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_exists")))) {
        let t23_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) }));
} }));
        match t23_result {
            Ok(()) => {}
            Err(t24_exc) => {
                let t24_exc = match t24_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t25_matched = false;
                if !t25_matched && py_exc_matches(&t24_exc, &py_builtin("OSError")) {
                    t25_matched = true;
                    py_current_exc_push(t24_exc.clone());
                    let t26_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t26_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t25_matched {
                    py_raise_value(t24_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_kind")))) {
        let t28_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[])) {
        signal_return(v_str("リンク"));
    }
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[])) {
        signal_return(v_str("ファイル"));
    }
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])) {
        signal_return(v_str("フォルダ"));
    }
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[])) {
        signal_return(v_str("その他"));
    }
} }));
        match t28_result {
            Ok(()) => {}
            Err(t29_exc) => {
                let t29_exc = match t29_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t30_matched = false;
                if !t30_matched && py_exc_matches(&t29_exc, &py_builtin("OSError")) {
                    t30_matched = true;
                    py_current_exc_push(t29_exc.clone());
                    let t31_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    let _ = ();
}));
                    py_current_exc_pop();
                    if let Err(payload) = t31_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t30_matched {
                    py_raise_value(t29_exc);
                }
            }
        }
        signal_return(v_str("なし"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_folders"), v_str("list_regular_files")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_entries_by_kind", &[cell_load(&v_name, "name"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_readable_path"), v_str("is_writable_path")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file.os"), "os"), "access", &[cell_load(&v_path, "path"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_readable_path")))), move || py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "R_OK"), move || py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "W_OK"))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_with_extension"), v_str("count_entries")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion5", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_executable_path")))) {
        if py_truthy(&v_bool(py_eq(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "name"), &v_str("nt")))) {
            cell_store(&v_extensions, {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t32_iter = py_iterate(&py_call_method_no_kw(&py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "environ"), "get", &[v_str("PATHEXT"), v_str(".COM;.EXE;.BAT;.CMD")]), "split", &[v_str(";")]));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_item, t33_item);
        items.push(py_call_method_no_kw(&cell_load(&v_item, "item"), "lower", &[]));
    }
    py_to_set(&items)
});
            signal_return(py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[]), { let v_path = v_path.clone(); let v_extensions = v_extensions.clone(); move || v_bool(py_contains(&cell_load(&v_extensions, "extensions"), &py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_path, "path")]), "lower", &[]))) }));
        }
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file.os"), "os"), "access", &[cell_load(&v_path, "path"), py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "X_OK")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_broken_symlink")))) {
        signal_return(py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_regular_file"), v_str("is_regular_folder"), v_str("is_newer_file"), v_str("is_larger_file"), v_str("count_hidden_entries"), v_str("count_symlinks"), v_str("total_file_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion7", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_older_file"), v_str("is_smaller_file"), v_str("list_empty_files"), v_str("count_empty_files"), v_str("average_file_size"), v_str("extension_total_sizes")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion8", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_size_file"), v_str("is_same_age_file"), v_str("list_nonempty_files"), v_str("count_nonempty_files"), v_str("median_file_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion9", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_larger_files"), v_str("count_larger_files"), v_str("extension_average_sizes")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion10", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_smaller_files"), v_str("count_smaller_files")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion11", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_between_sizes"), v_str("count_files_between_sizes")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion12", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_at_least_size"), v_str("count_files_at_least_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion13", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_at_most_size"), v_str("count_files_at_most_size"), v_str("list_files_exactly_size"), v_str("count_files_exactly_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion14", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_not_exactly_size"), v_str("count_files_not_exactly_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion15", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_hidden_entries"), v_str("list_symlinks"), v_str("count_files"), v_str("count_folders"), v_str("extension_counts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion6", &[cell_load(&v_name, "name"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_empty_folder"), v_str("is_empty_file"), v_str("is_symlink_path"), v_str("read_link"), v_str("newest_file"), v_str("largest_file"), v_str("oldest_file"), v_str("smallest_file")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_expansion4", &[cell_load(&v_name, "name"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_files", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files_recursive")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_files_recursive", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("folder_size")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_folder_size", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("touch_file")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_touch_file", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ensure_folder")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_ensure_folder", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("delete_folder")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_delete_folder", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("file_modified")))) {
        let _ = py_call_method(&cell_load(&v_self, "self"), "_require_file", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), v_str("更新日時を読めません")], &py_kwargs(vec![(Some("follow_symlink"), v_bool(true))]));
        let t35_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_moment = v_moment.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_moment, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.datetime"), "datetime"), "datetime"), "fromtimestamp", &[py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_mtime")]));
} }));
        match t35_result {
            Ok(()) => {}
            Err(t36_exc) => {
                let t36_exc = match t36_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t37_matched = false;
                if !t37_matched && py_exc_matches(&t36_exc, &py_builtin("OSError")) {
                    t37_matched = true;
                    py_current_exc_push(t36_exc.clone());
                    cell_store(&v_error, t36_exc.clone());
                    let t38_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[v_str("更新日時を読めません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t38_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t37_matched {
                    py_raise_value(t36_exc);
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_moment, "moment"), "strftime", &[v_str("%Y-%m-%d %H:%M:%S")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("make_folder")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_make_folder", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("delete_file")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_file", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), v_str("削除できません")]);
        let t40_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_path, "path"), "unlink", &[]);
} }));
        match t40_result {
            Ok(()) => {}
            Err(t41_exc) => {
                let t41_exc = match t41_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t42_matched = false;
                if !t42_matched && py_exc_matches(&t41_exc, &py_builtin("OSError")) {
                    t42_matched = true;
                    py_current_exc_push(t41_exc.clone());
                    cell_store(&v_error, t41_exc.clone());
                    let t43_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[v_str("削除できません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t43_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t42_matched {
                    py_raise_value(t41_exc);
                }
            }
        }
        signal_return(cell_load(&v_path_text, "path_text"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("file_size")))) {
        let _ = py_call_method(&cell_load(&v_self, "self"), "_require_file", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), v_str("大きさを読めません")], &py_kwargs(vec![(Some("follow_symlink"), v_bool(true))]));
        let t45_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_size"));
} }));
        match t45_result {
            Ok(()) => {}
            Err(t46_exc) => {
                let t46_exc = match t46_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t47_matched = false;
                if !t47_matched && py_exc_matches(&t46_exc, &py_builtin("OSError")) {
                    t47_matched = true;
                    py_current_exc_push(t46_exc.clone());
                    cell_store(&v_error, t46_exc.clone());
                    let t48_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[v_str("大きさを読めません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t48_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t47_matched {
                    py_raise_value(t46_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rename_file"), v_str("copy_file")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_move_or_copy", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("read_file"), v_str("read_lines")]), &cell_load(&v_name, "name")))) {
        let t50_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_data, py_call_method_no_kw(&cell_load(&v_path, "path"), "read_bytes", &[]));
} }));
        match t50_result {
            Ok(()) => {}
            Err(t51_exc) => {
                let t51_exc = match t51_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t52_matched = false;
                if !t52_matched && py_exc_matches(&t51_exc, &py_builtin("OSError")) {
                    t52_matched = true;
                    py_current_exc_push(t51_exc.clone());
                    cell_store(&v_error, t51_exc.clone());
                    let t53_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[v_str("読めません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t53_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t52_matched {
                    py_raise_value(t51_exc);
                }
            }
        }
        let t55_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_text = v_text.clone(); let v_data = v_data.clone(); move || {
    cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_data, "data"), "decode", &[v_str("utf-8-sig")]));
} }));
        match t55_result {
            Ok(()) => {}
            Err(t56_exc) => {
                let t56_exc = match t56_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t57_matched = false;
                if !t57_matched && py_exc_matches(&t56_exc, &py_builtin("UnicodeDecodeError")) {
                    t57_matched = true;
                    py_current_exc_push(t56_exc.clone());
                    let t58_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの文字コードが UTF-8 ではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t58_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t57_matched {
                    py_raise_value(t56_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("read_lines")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_split_lines", &[cell_load(&v_text, "text")]));
        }
        signal_return(cell_load(&v_text, "text"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("write_lines"), v_str("append_lines"), v_str("append_line")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_write_lines", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")]));
    }
    cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_text, "text"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の内容は文字列で書いてください（text(値) で文字列にできます）"]))]));
    }
    let t60_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_name = v_name.clone(); let v_file = v_file.clone(); let v_text = v_text.clone(); move || {
    let t62_mgr = py_call_method_no_kw(&cell_load(&v_path, "path"), "open", &[py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_file")))), move || v_str("ab"), move || v_str("wb"))]);
    let t63_entered = py_with_enter(&t62_mgr);
    cell_store(&v_file, t63_entered);
    let t64_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_file = v_file.clone(); let v_text = v_text.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_file, "file"), "write", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]);
} }));
    match t64_result {
        Ok(()) => { py_with_exit(&t62_mgr, None); }
        Err(t65_payload) => {
            match t65_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t62_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t62_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
} }));
    match t60_result {
        Ok(()) => {}
        Err(t61_exc) => {
            let t61_exc = match t61_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t66_matched = false;
            if !t66_matched && py_exc_matches(&t61_exc, &py_builtin("OSError")) {
                t66_matched = true;
                py_current_exc_push(t61_exc.clone());
                cell_store(&v_error, t61_exc.clone());
                let t67_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[v_str("書けません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t67_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t66_matched {
                py_raise_value(t61_exc);
            }
        }
    }
    signal_return(cell_load(&v_text, "text"));
} })
})), ("_write_lines", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t68_bound = py_bind("_write_lines", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t68_bound[0].clone());
let v_values = cell(t68_bound[1].clone());
let v_path = cell(t68_bound[2].clone());
let v_path_text = cell(t68_bound[3].clone());
let v_line = cell(t68_bound[4].clone());
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_error = cell(v_unbound());
let v_file = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_raw = cell(v_unbound());
let v_text = cell(v_unbound());
let v_where = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_line")))) {
    cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_text, "text"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の行は文字列で書いてください（text(値) で文字列にできます）"]))]));
    }
    cell_store(&v_lines, v_list(vec![cell_load(&v_text, "text")]));
} else {
    cell_store(&v_raw, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_raw, "raw"), py_builtin("list")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の行は文字列のリストで書いてください"]))]));
    }
    cell_store(&v_lines, v_list(vec![]));
    let t69_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_raw, "raw")]));
    loop {
        let Some(t71_item) = py_iter_next(&t69_iter) else { break; };
        let t72_unpack = py_unpack(&t71_item, 2);
        cell_store(&v_index, t72_unpack[0].clone());
        cell_store(&v_item, t72_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), 0, ""), " 行目は文字列で書いてください（text(値) で文字列にできます）"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[cell_load(&v_item, "item")]);
    }
}
let t73_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_lines, "lines")]));
loop {
    let Some(t75_item) = py_iter_next(&t73_iter) else { break; };
    let t76_unpack = py_unpack(&t75_item, 2);
    cell_store(&v_index, t76_unpack[0].clone());
    cell_store(&v_item, t76_unpack[1].clone());
    if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\n"))), { let v_item = v_item.clone(); move || v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\r"))) })) {
        cell_store(&v_where, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_line")))), move || v_str("行"), { let v_index = v_index.clone(); move || v_string(py_fstr(&[&py_fstr_value(&py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), 0, ""), " 行目"])) }));
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_where, "where"), 0, ""), "に改行は入れられません（行ごとに分けて渡してください）"]))]));
    }
}
cell_store(&v_body, py_call_method_no_kw(&py_call_method_no_kw(&v_str(""), "join", &[{ let v_lines = v_lines.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t77_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t77_pull = t77_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t78_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t78_item) = t78_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t78_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_item, "item"), 0, ""), "\n"])));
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
} }]), "encode", &[v_str("utf-8")]));
let t80_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_file = v_file.clone(); let v_body = v_body.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("write_lines")))) {
        let t82_mgr = py_call_method_no_kw(&cell_load(&v_path, "path"), "open", &[v_str("wb")]);
        let t83_entered = py_with_enter(&t82_mgr);
        cell_store(&v_file, t83_entered);
        let t84_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_file = v_file.clone(); let v_body = v_body.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_file, "file"), "write", &[cell_load(&v_body, "body")]);
} }));
        match t84_result {
            Ok(()) => { py_with_exit(&t82_mgr, None); }
            Err(t85_payload) => {
                match t85_payload.downcast::<Value>() {
                    Ok(boxed) => {
                        if !py_with_exit(&t82_mgr, Some(&*boxed)) {
                            py_raise_value(*boxed);
                        }
                    }
                    Err(payload) => {
                        py_with_exit(&t82_mgr, None);
                        std::panic::resume_unwind(payload);
                    }
                }
            }
        }
    } else {
        let t86_mgr = py_call_method_no_kw(&cell_load(&v_path, "path"), "open", &[v_str("a+b")]);
        let t87_entered = py_with_enter(&t86_mgr);
        cell_store(&v_file, t87_entered);
        let t88_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_body = v_body.clone(); let v_file = v_file.clone(); move || {
    if py_truthy(&cell_load(&v_body, "body")) {
        let _ = py_call_method_no_kw(&cell_load(&v_file, "file"), "seek", &[v_int(0), v_int(2)]);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_method_no_kw(&cell_load(&v_file, "file"), "tell", &[]), &v_int(0)))) {
            let _ = py_call_method_no_kw(&cell_load(&v_file, "file"), "seek", &[py_unary("-", &v_int(1)), v_int(2)]);
            if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_bytes(vec![10]), v_bytes(vec![13])]), &py_call_method_no_kw(&cell_load(&v_file, "file"), "read", &[v_int(1)])))) {
                let _ = py_call_method_no_kw(&cell_load(&v_file, "file"), "write", &[v_bytes(vec![10])]);
            }
        }
        let _ = py_call_method_no_kw(&cell_load(&v_file, "file"), "write", &[cell_load(&v_body, "body")]);
    }
} }));
        match t88_result {
            Ok(()) => { py_with_exit(&t86_mgr, None); }
            Err(t89_payload) => {
                match t89_payload.downcast::<Value>() {
                    Ok(boxed) => {
                        if !py_with_exit(&t86_mgr, Some(&*boxed)) {
                            py_raise_value(*boxed);
                        }
                    }
                    Err(payload) => {
                        py_with_exit(&t86_mgr, None);
                        std::panic::resume_unwind(payload);
                    }
                }
            }
        }
    }
} }));
match t80_result {
    Ok(()) => {}
    Err(t81_exc) => {
        let t81_exc = match t81_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t90_matched = false;
        if !t90_matched && py_exc_matches(&t81_exc, &py_builtin("OSError")) {
            t90_matched = true;
            py_current_exc_push(t81_exc.clone());
            cell_store(&v_error, t81_exc.clone());
            let t91_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[v_str("書けません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t91_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t90_matched {
            py_raise_value(t81_exc);
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_line")))) {
    return py_subscript(&cell_load(&v_lines, "lines"), &v_int(0));
}
return py_call_no_kw(&py_builtin("list"), &[cell_load(&v_lines, "lines")]);
})), ("_list_files", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t92_bound = py_bind("_list_files", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t92_bound[0].clone());
let v_path_text = cell(t92_bound[1].clone());
let v_line = cell(t92_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
        if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    let t94_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_call_no_kw(&py_builtin("sorted"), &[{ let v_path = v_path.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t96_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t96_pull = t96_pull.clone(); let v_path = v_path.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t97_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t97_item) = t97_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t97_item);
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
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
} }));
    match t94_result {
        Ok(()) => {}
        Err(t95_exc) => {
            let t95_exc = match t95_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t98_matched = false;
            if !t98_matched && py_exc_matches(&t95_exc, &py_builtin("OSError")) {
                t98_matched = true;
                py_current_exc_push(t95_exc.clone());
                cell_store(&v_error, t95_exc.clone());
                let t99_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t99_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t98_matched {
                py_raise_value(t95_exc);
            }
        }
    }
} })
})), ("_make_folder", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t100_bound = py_bind("_make_folder", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t100_bound[0].clone());
let v_path_text = cell(t100_bound[1].clone());
let v_line = cell(t100_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])) {
        signal_return(cell_load(&v_path_text, "path_text"));
    }
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    let t102_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_path, "path"), "mkdir", &[]);
} }));
    match t102_result {
        Ok(()) => {}
        Err(t103_exc) => {
            let t103_exc = match t103_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t104_matched = false;
            if !t104_matched && py_exc_matches(&t103_exc, &py_builtin("FileExistsError")) {
                t104_matched = true;
                py_current_exc_push(t103_exc.clone());
                let t105_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[]), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]))) })) {
        signal_return(cell_load(&v_path_text, "path_text"));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t105_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t104_matched && py_exc_matches(&t103_exc, &py_builtin("OSError")) {
                t104_matched = true;
                py_current_exc_push(t103_exc.clone());
                cell_store(&v_error, t103_exc.clone());
                let t106_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_folder_error", &[cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t106_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t104_matched {
                py_raise_value(t103_exc);
            }
        }
    }
    signal_return(cell_load(&v_path_text, "path_text"));
} })
})), ("_touch_file", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("_touch_file", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t107_bound[0].clone());
let v_path_text = cell(t107_bound[1].clone());
let v_line = cell(t107_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[]), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルを用意できません（フォルダです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルを用意できません（リンク先がありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルを用意できません（ファイルではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t109_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call_method(&cell_load(&v_path, "path"), "touch", &[], &py_kwargs(vec![(Some("exist_ok"), v_bool(true))]));
} }));
match t109_result {
    Ok(()) => {}
    Err(t110_exc) => {
        let t110_exc = match t110_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t111_matched = false;
        if !t111_matched && py_exc_matches(&t110_exc, &py_builtin("OSError")) {
            t111_matched = true;
            py_current_exc_push(t110_exc.clone());
            cell_store(&v_error, t110_exc.clone());
            let t112_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[v_str("用意できません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t112_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t111_matched {
            py_raise_value(t110_exc);
        }
    }
}
return cell_load(&v_path_text, "path_text");
})), ("_ensure_folder", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t113_bound = py_bind("_ensure_folder", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t113_bound[0].clone());
let v_path_text = cell(t113_bound[1].clone());
let v_line = cell(t113_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])) {
    return cell_load(&v_path_text, "path_text");
}
if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t115_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call_method(&cell_load(&v_path, "path"), "mkdir", &[], &py_kwargs(vec![(Some("parents"), v_bool(true)), (Some("exist_ok"), v_bool(true))]));
} }));
match t115_result {
    Ok(()) => {}
    Err(t116_exc) => {
        let t116_exc = match t116_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t117_matched = false;
        if !t117_matched && py_exc_matches(&t116_exc, &py_builtin("OSError")) {
            t117_matched = true;
            py_current_exc_push(t116_exc.clone());
            cell_store(&v_error, t116_exc.clone());
            let t118_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_folder_error", &[cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t118_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t117_matched {
            py_raise_value(t116_exc);
        }
    }
}
return cell_load(&v_path_text, "path_text");
})), ("_delete_folder", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t119_bound = py_bind("_delete_folder", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t119_bound[0].clone());
let v_path_text = cell(t119_bound[1].clone());
let v_line = cell(t119_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_has_entries = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません（リンクです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません（フォルダではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t121_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_path, "path"), "rmdir", &[]);
} }));
match t121_result {
    Ok(()) => {}
    Err(t122_exc) => {
        let t122_exc = match t122_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t123_matched = false;
        if !t123_matched && py_exc_matches(&t122_exc, &py_builtin("OSError")) {
            t123_matched = true;
            py_current_exc_push(t122_exc.clone());
            cell_store(&v_error, t122_exc.clone());
            let t129_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_has_entries = v_has_entries.clone(); let v_path = v_path.clone(); let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    let t125_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_has_entries = v_has_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_has_entries, py_call_no_kw(&py_builtin("any"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
    match t125_result {
        Ok(()) => {}
        Err(t126_exc) => {
            let t126_exc = match t126_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t127_matched = false;
            if !t127_matched && py_exc_matches(&t126_exc, &py_builtin("OSError")) {
                t127_matched = true;
                py_current_exc_push(t126_exc.clone());
                let t128_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_has_entries = v_has_entries.clone(); move || {
    cell_store(&v_has_entries, v_bool(false));
} }));
                py_current_exc_pop();
                if let Err(payload) = t128_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t127_matched {
                py_raise_value(t126_exc);
            }
        }
    }
    if py_truthy(&cell_load(&v_has_entries, "has_entries")) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません（中身があります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t129_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t123_matched {
            py_raise_value(t122_exc);
        }
    }
}
return cell_load(&v_path_text, "path_text");
})), ("_list_files_recursive", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t130_bound = py_bind("_list_files_recursive", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t130_bound[0].clone());
let v_path_text = cell(t130_bound[1].clone());
let v_line = cell(t130_bound[2].clone());
let v_self = cell(self_value.clone());
let v__fail = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_files = cell(v_unbound());
let v_folder = cell(v_unbound());
let v_found = cell(v_unbound());
let v_subfolders = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
cell_store(&v_found, v_list(vec![]));
cell_store(&v__fail, { let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); py_func("_fail", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t131_bound = py_bind("_fail", &["error"], vec![], &[], vec![], args, kwargs);
let v_error = cell(t131_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
}) });
let t132_iter = py_iterate(&py_call_method(&py_load_global(&g_get("_evaluator_file.os"), "os"), "walk", &[cell_load(&v_path, "path")], &py_kwargs(vec![(Some("onerror"), cell_load(&v__fail, "_fail")), (Some("followlinks"), v_bool(false))])));
loop {
    let Some(t134_item) = py_iter_next(&t132_iter) else { break; };
    let t135_unpack = py_unpack(&t134_item, 3);
    cell_store(&v_folder, t135_unpack[0].clone());
    cell_store(&v_subfolders, t135_unpack[1].clone());
    cell_store(&v_files, t135_unpack[2].clone());
    let _ = py_call_method_no_kw(&cell_load(&v_subfolders, "subfolders"), "sort", &[]);
    let t136_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_files, "files")]));
    loop {
        let Some(t138_item) = py_iter_next(&t136_iter) else { break; };
        cell_store(&v_entry, t138_item);
        let _ = py_call_method_no_kw(&cell_load(&v_found, "found"), "append", &[py_call_no_kw(&py_builtin("str"), &[py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_folder, "folder"), cell_load(&v_entry, "entry")]), "relative_to", &[cell_load(&v_path, "path")])])]);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_found, "found")]), &v_int(1000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": list_files_recursive の結果が多すぎます（1000000 件まで）"]))]));
        }
    }
}
return py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_found, "found")]);
})), ("_folder_size", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t139_bound = py_bind("_folder_size", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t139_bound[0].clone());
let v_path_text = cell(t139_bound[1].clone());
let v_line = cell(t139_bound[2].clone());
let v_self = cell(self_value.clone());
let v__fail = cell(v_unbound());
let v__subfolders = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_folder = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
cell_store(&v_total, v_int(0));
cell_store(&v__fail, { let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); py_func("_fail", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t140_bound = py_bind("_fail", &["error"], vec![], &[], vec![], args, kwargs);
let v_error = cell(t140_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの大きさを読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
}) });
let t141_iter = py_iterate(&py_call_method(&py_load_global(&g_get("_evaluator_file.os"), "os"), "walk", &[cell_load(&v_path, "path")], &py_kwargs(vec![(Some("onerror"), cell_load(&v__fail, "_fail")), (Some("followlinks"), v_bool(false))])));
loop {
    let Some(t143_item) = py_iter_next(&t141_iter) else { break; };
    let t144_unpack = py_unpack(&t143_item, 3);
    cell_store(&v_folder, t144_unpack[0].clone());
    cell_store(&v__subfolders, t144_unpack[1].clone());
    cell_store(&v_files, t144_unpack[2].clone());
    let t145_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t147_item) = py_iter_next(&t145_iter) else { break; };
        cell_store(&v_entry, t147_item);
        cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_folder, "folder"), cell_load(&v_entry, "entry")]));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_symlink", &[])) {
            continue;
        }
        let t149_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_attr(&py_call_method_no_kw(&cell_load(&v_target, "target"), "stat", &[]), "st_size")));
} }));
        match t149_result {
            Ok(()) => {}
            Err(t150_exc) => {
                let t150_exc = match t150_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t151_matched = false;
                if !t151_matched && py_exc_matches(&t150_exc, &py_builtin("OSError")) {
                    t151_matched = true;
                    py_current_exc_push(t150_exc.clone());
                    cell_store(&v_error, t150_exc.clone());
                    let t152_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v__fail = v__fail.clone(); let v_error = v_error.clone(); move || {
    let _ = py_call_no_kw(&cell_load(&v__fail, "_fail"), &[cell_load(&v_error, "error")]);
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t152_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t151_matched {
                    py_raise_value(t150_exc);
                }
            }
        }
    }
}
return cell_load(&v_total, "total");
})), ("_replace_extension", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t153_bound = py_bind("_replace_extension", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t153_bound[0].clone());
let v_line = cell(t153_bound[1].clone());
let v_self = cell(self_value.clone());
let v_extension = cell(v_unbound());
let v_new_name = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_stem = cell(v_unbound());
let v_target = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("replace_extension")])]));
cell_store(&v_extension, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_extension, "extension"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_extension の拡張子は文字列で書いてください"]))]));
}
cell_store(&v_extension, py_call_method_no_kw(&cell_load(&v_extension, "extension"), "removeprefix", &[v_str(".")]));
if py_truthy(&py_or(&v_bool(!py_eq(&cell_load(&v_extension, "extension"), &py_call_method_no_kw(&cell_load(&v_extension, "extension"), "strip", &[]))), { let v_extension = v_extension.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_extension = v_extension.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("./\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t154_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t154_pull = t154_pull.clone(); let v_extension = v_extension.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t155_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t155_item) = t155_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t155_item);
                return Some(v_bool(py_contains(&cell_load(&v_extension, "extension"), &cell_load(&v_mark, "mark"))));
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
} }]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_extension の拡張子に区切りや点や空白は入れられません"]))]));
}
if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_extension のパスには名前が必要です"]))]));
}
cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
if py_truthy(&py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]))), { let v_target = v_target.clone(); move || py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith", &[v_str(".")]), { let v_target = v_target.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) }) })) {
    cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
}
cell_store(&v_new_name, py_cond(py_truthy(&cell_load(&v_extension, "extension")), { let v_stem = v_stem.clone(); let v_extension = v_extension.clone(); move || v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem, "stem"), 0, ""), ".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])) }, { let v_stem = v_stem.clone(); move || cell_load(&v_stem, "stem") }));
cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))) {
    return cell_load(&v_new_name, "new_name");
}
return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")])]);
})), ("_relative_path", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t156_bound = py_bind("_relative_path", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t156_bound[0].clone());
let v_line = cell(t156_bound[1].clone());
let v_self = cell(self_value.clone());
let v_start_text = cell(v_unbound());
let v_target_text = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_start_text = v_start_text.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("relative_path")]));
    cell_store(&v_start_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("relative_path")]));
    if py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_target_text, "target_text")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_start_text, "start_text")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": relative_path は絶対パス同士か相対パス同士で書いてください"]))]));
    }
    let t158_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target_text = v_target_text.clone(); let v_start_text = v_start_text.clone(); move || {
    signal_return(py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "relpath", &[cell_load(&v_target_text, "target_text"), cell_load(&v_start_text, "start_text")]));
} }));
    match t158_result {
        Ok(()) => {}
        Err(t159_exc) => {
            let t159_exc = match t159_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t160_matched = false;
            if !t160_matched && py_exc_matches(&t159_exc, &py_builtin("ValueError")) {
                t160_matched = true;
                py_current_exc_push(t159_exc.clone());
                let t161_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": relative_path の 2 つのパスは比べられません"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t161_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t160_matched {
                py_raise_value(t159_exc);
            }
        }
    }
} })
})), ("_path_expansion3", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t162_bound = py_bind("_path_expansion3", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t162_bound[0].clone());
let v_values = cell(t162_bound[1].clone());
let v_line = cell(t162_bound[2].clone());
let v_self = cell(self_value.clone());
let v_common = cell(v_unbound());
let v_extension = cell(v_unbound());
let v_new_name = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_other_normalized = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_stem = cell(v_unbound());
let v_stripped = cell(v_unbound());
let v_suffix_text = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
py_run_func({ let v_common = v_common.clone(); let v_extension = v_extension.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_new_name = v_new_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_other_normalized = v_other_normalized.clone(); let v_other_text = v_other_text.clone(); let v_parent = v_parent.clone(); let v_self = v_self.clone(); let v_stem = v_stem.clone(); let v_stripped = v_stripped.clone(); let v_suffix_text = v_suffix_text.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_target_text, "target_text")]));
    cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
    cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_ancestors")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
            signal_return(v_list(vec![]));
        }
        signal_return({ let v_normalized_path = v_normalized_path.clone(); {
    let v_parent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t163_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parents"));
    loop {
        let Some(t164_item) = py_iter_next(&t163_iter) else { break; };
        cell_store(&v_parent, t164_item);
        items.push(py_call_no_kw(&py_builtin("str"), &[cell_load(&v_parent, "parent")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_depth")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
            signal_return(v_int(0));
        }
        signal_return(py_call_no_kw(&py_builtin("len"), &[{ let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t165_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t166_item) = py_iter_next(&t165_iter) else { break; };
        cell_store(&v_part, t166_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} }]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_extensions")))) {
        signal_return({ let v_target = v_target.clone(); {
    let v_suffix = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t167_iter = py_iterate(&py_attr(&cell_load(&v_target, "target"), "suffixes"));
    loop {
        let Some(t168_item) = py_iter_next(&t167_iter) else { break; };
        cell_store(&v_suffix, t168_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_suffix, "suffix"), &v_str(".")))) {
            items.push(py_call_method_no_kw(&cell_load(&v_suffix, "suffix"), "removeprefix", &[v_str(".")]));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("strip_extensions")))) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
            signal_return(cell_load(&v_target_text, "target_text"));
        }
        cell_store(&v_stripped, cell_load(&v_target, "target"));
        while py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_stripped, "stripped")])) {
            cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "with_suffix", &[v_str("")]));
        }
        if py_truthy(&py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_stripped, "stripped"), "name"), "endswith", &[v_str(".")]), { let v_stripped = v_stripped.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_stripped, "stripped"), "name"))) })) {
            cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "with_name", &[py_subscript(&py_attr(&cell_load(&v_stripped, "stripped"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() })))]));
        }
        cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_stripped, "stripped"), "parent")]));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_stripped = v_stripped.clone(); move || py_attr(&cell_load(&v_stripped, "stripped"), "name") }, { let v_parent = v_parent.clone(); let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_parent, "parent"), py_attr(&cell_load(&v_stripped, "stripped"), "name")])]) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_relative_path")))) {
        signal_return(v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_target_text, "target_text")]))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hidden_path")))) {
        signal_return(py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_attr(&cell_load(&v_target, "target"), "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t170_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t170_pull = t170_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t171_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t171_item) = t171_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t171_item);
                return Some(py_and(&py_call_method_no_kw(&cell_load(&v_part, "part"), "startswith", &[v_str(".")]), { let v_part = v_part.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_part, "part"))) }));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_extension")))) {
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(1)))) {
            signal_return(py_call_no_kw(&py_builtin("bool"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")])]));
        }
        cell_store(&v_extension, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_extension, "extension"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": has_extension の拡張子は文字列で書いてください"]))]));
        }
        cell_store(&v_extension, py_call_method_no_kw(&cell_load(&v_extension, "extension"), "removeprefix", &[v_str(".")]));
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_extension, "extension"))), { let v_extension = v_extension.clone(); move || py_or(&v_bool(!py_eq(&cell_load(&v_extension, "extension"), &py_call_method_no_kw(&cell_load(&v_extension, "extension"), "strip", &[]))), { let v_extension = v_extension.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_extension = v_extension.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("./\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t172_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t172_pull = t172_pull.clone(); let v_extension = v_extension.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t173_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t173_item) = t173_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t173_item);
                return Some(v_bool(py_contains(&cell_load(&v_extension, "extension"), &cell_load(&v_mark, "mark"))));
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
} }]) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": has_extension の拡張子に区切りや点や空白は入れられません"]))]));
        }
        signal_return(v_bool(py_eq(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]), &v_string(py_fstr(&[".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_path"), v_str("is_path_inside"), v_str("common_path")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_other_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath", &[cell_load(&v_other_text, "other_text")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_path")))) {
            if py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_target_text, "target_text")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_other_text, "other_text")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": common_path は絶対パス同士か相対パス同士で書いてください"]))]));
            }
            let t175_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_common = v_common.clone(); let v_normalized = v_normalized.clone(); let v_other_normalized = v_other_normalized.clone(); move || {
    cell_store(&v_common, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "commonpath", &[v_list(vec![cell_load(&v_normalized, "normalized"), cell_load(&v_other_normalized, "other_normalized")])]));
} }));
            match t175_result {
                Ok(()) => {}
                Err(t176_exc) => {
                    let t176_exc = match t176_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t177_matched = false;
                    if !t177_matched && py_exc_matches(&t176_exc, &py_builtin("ValueError")) {
                        t177_matched = true;
                        py_current_exc_push(t176_exc.clone());
                        let t178_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": common_path の 2 つのパスは比べられません"]))]));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t178_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t177_matched {
                        py_raise_value(t176_exc);
                    }
                }
            }
            signal_return(py_or(&cell_load(&v_common, "common"), move || v_str(".")));
        }
        if py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_target_text, "target_text")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_absolute_path_text", &[cell_load(&v_other_text, "other_text")])))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_path")))) {
            signal_return(v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &cell_load(&v_other_normalized, "other_normalized"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &cell_load(&v_other_normalized, "other_normalized")))) {
            signal_return(v_bool(false));
        }
        let t180_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_common = v_common.clone(); let v_normalized = v_normalized.clone(); let v_other_normalized = v_other_normalized.clone(); move || {
    cell_store(&v_common, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "commonpath", &[v_list(vec![cell_load(&v_normalized, "normalized"), cell_load(&v_other_normalized, "other_normalized")])]));
} }));
        match t180_result {
            Ok(()) => {}
            Err(t181_exc) => {
                let t181_exc = match t181_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t182_matched = false;
                if !t182_matched && py_exc_matches(&t181_exc, &py_builtin("ValueError")) {
                    t182_matched = true;
                    py_current_exc_push(t181_exc.clone());
                    let t183_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t183_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t182_matched {
                    py_raise_value(t181_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_other_normalized, "other_normalized"), &v_str(".")))) {
            signal_return(py_and(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_normalized, "normalized"), "startswith", &[py_bin_op("+", &v_str(".."), &py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "sep"))]))), { let v_normalized = v_normalized.clone(); move || v_bool(!py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".."))) }));
        }
        signal_return(v_bool(py_eq(&cell_load(&v_common, "common"), &cell_load(&v_other_normalized, "other_normalized"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("with_path_name")))) {
        cell_store(&v_new_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_new_name, "new_name"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_name の名前は文字列で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_new_name, "new_name"), "strip", &[]))), { let v_new_name = v_new_name.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_new_name, "new_name"))), { let v_new_name = v_new_name.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_new_name = v_new_name.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t184_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t184_pull = t184_pull.clone(); let v_new_name = v_new_name.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t185_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t185_item) = t185_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t185_item);
                return Some(v_bool(py_contains(&cell_load(&v_new_name, "new_name"), &cell_load(&v_mark, "mark"))));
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
} }]) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_name の名前に区切りは入れられません"]))]));
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_name のパスには名前が必要です"]))]));
        }
        cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")])]) }));
    }
    cell_store(&v_suffix_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_suffix_text, "suffix_text"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_suffix の付け足す部分は文字列で書いてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_suffix_text, "suffix_text"))), { let v_suffix_text = v_suffix_text.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_suffix_text = v_suffix_text.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t186_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t186_pull = t186_pull.clone(); let v_suffix_text = v_suffix_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t187_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t187_item) = t187_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t187_item);
                return Some(v_bool(py_contains(&cell_load(&v_suffix_text, "suffix_text"), &cell_load(&v_mark, "mark"))));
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
} }]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_suffix の付け足す部分に区切りは入れられません"]))]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_suffix のパスには名前が必要です"]))]));
    }
    cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
    cell_store(&v_extension, py_call_no_kw(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]));
    if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_extension, "extension"))), { let v_target = v_target.clone(); move || py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith", &[v_str(".")]), { let v_target = v_target.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) }) })) {
        cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    }
    cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem, "stem"), 0, ""), &py_fstr_value(&cell_load(&v_suffix_text, "suffix_text"), 0, ""), &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])));
    cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")])]) }));
} })
})), ("_path_expansion4", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t188_bound = py_bind("_path_expansion4", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t188_bound[0].clone());
let v_values = cell(t188_bound[1].clone());
let v_line = cell(t188_bound[2].clone());
let v_self = cell(self_value.clone());
let v_folder_text = cell(v_unbound());
let v_new_name = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_prefix_text = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_target_text, "target_text")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("absolute_path")))) {
    if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_target_text, "target_text"), "startswith", &[v_tuple(vec![v_str("/"), v_str("\\")])]), { let v_target_text = v_target_text.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_target_text, "target_text")]), "is_absolute", &[]))) })) {
        return py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]);
    }
    return py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "abspath", &[cell_load(&v_target_text, "target_text")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_path")))) {
    cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
    return v_list(vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), move || v_str(""), { let v_parent = v_parent.clone(); move || cell_load(&v_parent, "parent") }), py_attr(&cell_load(&v_target, "target"), "name")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_path_root")))) {
    cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
    return py_or(&v_bool(py_contains(&v_tuple(vec![v_str("/"), v_str("\\")]), &cell_load(&v_normalized, "normalized"))), { let v_target = v_target.clone(); let v_normalized = v_normalized.clone(); move || py_and(&py_call_no_kw(&py_builtin("bool"), &[py_attr(&cell_load(&v_target, "target"), "anchor")]), { let v_normalized = v_normalized.clone(); let v_target = v_target.clone(); move || v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &py_attr(&cell_load(&v_target, "target"), "anchor"))) }) });
}
if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには名前が必要です"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("with_path_folder")))) {
    cell_store(&v_folder_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath", &[cell_load(&v_folder_text, "folder_text")]), &v_str(".")))) {
        return py_attr(&cell_load(&v_target, "target"), "name");
    }
    return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_folder_text, "folder_text"), py_attr(&cell_load(&v_target, "target"), "name")])]);
}
cell_store(&v_prefix_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_prefix_text, "prefix_text"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_prefix の付け足す部分は文字列で書いてください"]))]));
}
if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_prefix_text, "prefix_text"))), { let v_prefix_text = v_prefix_text.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_prefix_text = v_prefix_text.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t189_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t189_pull = t189_pull.clone(); let v_prefix_text = v_prefix_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t190_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t190_item) = t190_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t190_item);
                return Some(v_bool(py_contains(&cell_load(&v_prefix_text, "prefix_text"), &cell_load(&v_mark, "mark"))));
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
} }]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_prefix の付け足す部分に区切りは入れられません"]))]));
}
cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix_text, "prefix_text"), 0, ""), &py_fstr_value(&py_attr(&cell_load(&v_target, "target"), "name"), 0, "")])));
return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")])]) });
})), ("_list_entries_by_kind", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t191_bound = py_bind("_list_entries_by_kind", &["name", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t191_bound[0].clone());
let v_path = cell(t191_bound[1].clone());
let v_path_text = cell(t191_bound[2].clone());
let v_line = cell(t191_bound[3].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t193_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t193_result {
    Ok(()) => {}
    Err(t194_exc) => {
        let t194_exc = match t194_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t195_matched = false;
        if !t195_matched && py_exc_matches(&t194_exc, &py_builtin("OSError")) {
            t195_matched = true;
            py_current_exc_push(t194_exc.clone());
            cell_store(&v_error, t194_exc.clone());
            let t196_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t196_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t195_matched {
            py_raise_value(t194_exc);
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_folders")))) {
    return py_call_no_kw(&py_builtin("sorted"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t197_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t197_pull = t197_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t198_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t198_item) = t198_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t198_item);
                if !(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_dir", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) }))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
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
}
return py_call_no_kw(&py_builtin("sorted"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t199_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t199_pull = t199_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t200_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t200_item) = t200_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t200_item);
                if !(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) }))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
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
})), ("_file_expansion4", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t201_bound = py_bind("_file_expansion4", &["name", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t201_bound[0].clone());
let v_path = cell(t201_bound[1].clone());
let v_path_text = cell(t201_bound[2].clone());
let v_line = cell(t201_bound[3].clone());
let v_self = cell(self_value.clone());
let v_best = cell(v_unbound());
let v_best_size = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_pick = cell(v_unbound());
let v_pick_size = cell(v_unbound());
py_run_func({ let v_best = v_best.clone(); let v_best_size = v_best_size.clone(); let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_pick = v_pick.clone(); let v_pick_size = v_pick_size.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_symlink_path")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_empty_file")))) {
        let t203_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[]), { let v_path = v_path.clone(); move || py_and(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]))), { let v_path = v_path.clone(); move || v_bool(py_eq(&py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_size"), &v_int(0))) }) }));
} }));
        match t203_result {
            Ok(()) => {}
            Err(t204_exc) => {
                let t204_exc = match t204_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t205_matched = false;
                if !t205_matched && py_exc_matches(&t204_exc, &py_builtin("OSError")) {
                    t205_matched = true;
                    py_current_exc_push(t204_exc.clone());
                    let t206_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t206_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t205_matched {
                    py_raise_value(t204_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_empty_folder")))) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[]))), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]) })) {
            signal_return(v_bool(false));
        }
        let t208_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(v_bool(!py_truthy(&py_call_no_kw(&py_builtin("any"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]))));
} }));
        match t208_result {
            Ok(()) => {}
            Err(t209_exc) => {
                let t209_exc = match t209_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t210_matched = false;
                if !t210_matched && py_exc_matches(&t209_exc, &py_builtin("OSError")) {
                    t210_matched = true;
                    py_current_exc_push(t209_exc.clone());
                    let t211_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t211_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t210_matched {
                    py_raise_value(t209_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("read_link")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[])))) {
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[])) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": リンク先を読めません（リンクではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
            }
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
        }
        let t213_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file.os"), "os"), "readlink", &[cell_load(&v_path, "path")]));
} }));
        match t213_result {
            Ok(()) => {}
            Err(t214_exc) => {
                let t214_exc = match t214_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t215_matched = false;
                if !t215_matched && py_exc_matches(&t214_exc, &py_builtin("OSError")) {
                    t215_matched = true;
                    py_current_exc_push(t214_exc.clone());
                    cell_store(&v_error, t214_exc.clone());
                    let t216_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": リンク先を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t216_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t215_matched {
                    py_raise_value(t214_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
        if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    let t218_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, { let v_path = v_path.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t220_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[]));
    loop {
        let Some(t221_item) = py_iter_next(&t220_iter) else { break; };
        cell_store(&v_entry, t221_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(cell_load(&v_entry, "entry"));
        }
    }
    v_list(items)
} });
} }));
    match t218_result {
        Ok(()) => {}
        Err(t219_exc) => {
            let t219_exc = match t219_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t222_matched = false;
            if !t222_matched && py_exc_matches(&t219_exc, &py_builtin("OSError")) {
                t222_matched = true;
                py_current_exc_push(t219_exc.clone());
                cell_store(&v_error, t219_exc.clone());
                let t223_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t223_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t222_matched {
                py_raise_value(t219_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
        signal_return(v_none());
    }
    let t225_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_pick = v_pick.clone(); let v_best = v_best.clone(); let v_entries = v_entries.clone(); let v_pick_size = v_pick_size.clone(); let v_best_size = v_best_size.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("newest_file"), v_str("oldest_file")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("newest_file")))), move || py_builtin("max"), move || py_builtin("min")));
        cell_store(&v_best, py_call_no_kw(&cell_load(&v_pick, "pick"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t227_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t227_pull = t227_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t228_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t228_item) = t228_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t228_item);
                return Some(py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_mtime"));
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
        signal_return(py_call_no_kw(&py_builtin("min"), &[{ let v_entries = v_entries.clone(); let v_best = v_best.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t229_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t229_pull = t229_pull.clone(); let v_entries = v_entries.clone(); let v_best = v_best.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t230_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t230_item) = t230_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t230_item);
                if !(py_truthy(&v_bool(py_eq(&py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_mtime"), &cell_load(&v_best, "best"))))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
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
    cell_store(&v_pick_size, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("largest_file")))), move || py_builtin("max"), move || py_builtin("min")));
    cell_store(&v_best_size, py_call_no_kw(&cell_load(&v_pick_size, "pick_size"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t231_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t231_pull = t231_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t232_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t232_item) = t232_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t232_item);
                return Some(py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size"));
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
    signal_return(py_call_no_kw(&py_builtin("min"), &[{ let v_entries = v_entries.clone(); let v_best_size = v_best_size.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t233_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t233_pull = t233_pull.clone(); let v_entries = v_entries.clone(); let v_best_size = v_best_size.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t234_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t234_item) = t234_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t234_item);
                if !(py_truthy(&v_bool(py_eq(&py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size"), &cell_load(&v_best_size, "best_size"))))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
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
} }));
    match t225_result {
        Ok(()) => {}
        Err(t226_exc) => {
            let t226_exc = match t226_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t235_matched = false;
            if !t235_matched && py_exc_matches(&t226_exc, &py_builtin("OSError")) {
                t235_matched = true;
                py_current_exc_push(t226_exc.clone());
                cell_store(&v_error, t226_exc.clone());
                let t236_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t236_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t235_matched {
                py_raise_value(t226_exc);
            }
        }
    }
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_file._FileMixin", t237_class);
}
