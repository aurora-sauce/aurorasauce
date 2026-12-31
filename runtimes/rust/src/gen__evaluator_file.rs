// 📌 生成コード: src/asl/_evaluator_file.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_file() {
    g_set("_evaluator_file.datetime", py_module_of("datetime"));
    g_set("_evaluator_file.os", py_module_of("os"));
    g_set("_evaluator_file.Path", py_attr(&py_module_of("pathlib"), "Path"));
    g_set("_evaluator_file.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_file._path_suffix", py_load_global(&g_get("_evaluator_common._path_suffix"), "_path_suffix"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t245_class = py_make_class("_FileMixin", vec![], vec![("_is_absolute_path_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_is_absolute_path_text", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t2_bound[0].clone());
py_run_func({ let v_text = v_text.clone(); move || {
    signal_return(py_or(&py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_text, "text")], &Vec::new()), "is_absolute"), &Vec::new(), &Vec::new()), { let v_text = v_text.clone(); move || py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![v_tuple(vec![v_str("/"), v_str("\\")])], &Vec::new()) }));
} })
})), ("_normalize_path_result", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t3_bound = py_bind("_normalize_path_result", &["result"], vec![], &[], vec![], args, kwargs);
let v_result = cell(t3_bound[0].clone());
let v_cls = cell(self_value.clone());
py_run_func({ let v_cls = v_cls.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_result, "result"), py_builtin("str")], &Vec::new())) {
        if py_truthy(&v_bool((!py_eq(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "name"), &v_str("nt"))))) {
            signal_return(cell_load(&v_result, "result"));
        }
        signal_return(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_result, "result"), "replace"), &vec![v_str("\\"), v_str("/")], &Vec::new()), "removeprefix"), &vec![v_str("//?/")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_result, "result"), py_builtin("list")], &Vec::new())) {
        signal_return({ let v_result = v_result.clone(); let v_cls = v_cls.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t4_iter = py_iterate(&cell_load(&v_result, "result"));
    loop {
        let Some(t5_item) = py_iter_next(&t4_iter) else { break; };
        cell_store(&v_item, t5_item);
        items.push(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_normalize_path_result"), &vec![cell_load(&v_item, "item")], &Vec::new()));
    }
    v_list(items)
} });
    }
    signal_return(cell_load(&v_result, "result"));
} })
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
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    v_list(items)
} });
        let t9_iter = py_iterate(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t11_item) = py_iter_next(&t9_iter) else { break; };
            cell_store(&v_part, t11_item);
            let t12_code = py_run_loop_body({ let v_self = v_self.clone(); let v_part = v_part.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_part, "part")], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の 2 つ目以降のパスは絶対パスにできません（前の部分が消えてしまうためです）"]))], &Vec::new()));
    }
} });
            if t12_code == 1 { break; }
        }
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_parts, "parts"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))))]), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_name"), v_str("path_folder"), v_str("path_extension"), v_str("path_stem"), v_str("is_absolute_path")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_name")))) {
            signal_return(py_attr(&cell_load(&v_target, "target"), "name"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_folder")))) {
            cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
            signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), move || v_str(""), { let v_parent = v_parent.clone(); move || cell_load(&v_parent, "parent") }));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_extension")))) {
            signal_return(py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()), "removeprefix"), &vec![v_str(".")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_stem")))) {
            if py_truthy(&py_and(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()))), { let v_target = v_target.clone(); move || py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_target = v_target.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name")))) }) })) {
                signal_return(py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
            }
            signal_return(py_attr(&cell_load(&v_target, "target"), "stem"));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_parts"), v_str("normalize_path")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_attr(&py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()), "parts")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_extension")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_replace_extension"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_path")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_relative_path"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_ancestors"), v_str("path_depth"), v_str("path_extensions"), v_str("strip_extensions"), v_str("is_relative_path"), v_str("is_hidden_path"), v_str("has_extension"), v_str("is_same_path"), v_str("is_path_inside"), v_str("common_path"), v_str("with_path_name"), v_str("add_path_suffix")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion3"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("absolute_path"), v_str("split_path"), v_str("with_path_folder"), v_str("add_path_prefix"), v_str("is_path_root")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion4"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sanitize_file_name"), v_str("contract_home_path"), v_str("lower_path_extension"), v_str("upper_path_extension"), v_str("unique_path"), v_str("is_same_entry")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion6"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_extension"), v_str("has_same_folder"), v_str("parent_path"), v_str("insert_path_part"), v_str("remove_path_part"), v_str("replace_path_part")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion7"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_name"), v_str("is_path_ancestor"), v_str("path_part"), v_str("drop_first_path_part"), v_str("drop_last_path_part"), v_str("reverse_path_parts"), v_str("take_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion8"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_stem"), v_str("is_path_descendant"), v_str("take_last_path_parts"), v_str("drop_path_parts"), v_str("drop_last_path_parts"), v_str("slice_path_parts"), v_str("move_path_part"), v_str("swap_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion9"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_path_child"), v_str("is_path_parent"), v_str("is_same_path_depth"), v_str("first_path_part"), v_str("last_path_part"), v_str("center_path_parts"), v_str("duplicate_path_part"), v_str("rotate_path_parts"), v_str("sort_path_parts"), v_str("unique_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion10"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_path_parts"), v_str("second_half_path_parts"), v_str("even_index_path_parts"), v_str("odd_index_path_parts"), v_str("remove_shortest_path_part"), v_str("remove_longest_path_part"), v_str("sort_range_path_parts"), v_str("rotate_range_path_parts"), v_str("path_parts_between_lengths"), v_str("count_path_parts_between"), v_str("count_distinct_path_parts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion11"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_path_parts"), v_str("middle_third_path_parts"), v_str("last_third_path_parts"), v_str("drop_shortest_path_parts"), v_str("drop_longest_path_parts"), v_str("keep_shortest_path_parts"), v_str("keep_longest_path_parts"), v_str("adjacent_path_part_length_differences"), v_str("reverse_sort_range_path_parts"), v_str("count_path_parts_longer_than"), v_str("count_path_parts_shorter_than")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion12"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_path_parts"), v_str("second_quarter_path_parts"), v_str("third_quarter_path_parts"), v_str("fourth_quarter_path_parts"), v_str("count_path_parts_at_least_length"), v_str("count_path_parts_at_most_length"), v_str("path_parts_longer_than"), v_str("path_parts_shorter_than"), v_str("adjacent_path_part_length_maxima"), v_str("adjacent_path_part_length_minima"), v_str("adjacent_path_part_length_averages")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion13"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_fifth_path_parts"), v_str("second_fifth_path_parts"), v_str("third_fifth_path_parts"), v_str("fourth_fifth_path_parts"), v_str("fifth_fifth_path_parts"), v_str("path_parts_at_least_length"), v_str("path_parts_at_most_length"), v_str("path_parts_exactly_length"), v_str("count_path_parts_exactly_length"), v_str("adjacent_path_part_length_sums")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion14"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_sixth_path_parts"), v_str("second_sixth_path_parts"), v_str("third_sixth_path_parts"), v_str("fourth_sixth_path_parts"), v_str("fifth_sixth_path_parts"), v_str("sixth_sixth_path_parts"), v_str("path_parts_not_exactly_length"), v_str("count_path_parts_not_exactly_length"), v_str("shortest_path_part_length"), v_str("longest_path_part_length"), v_str("adjacent_path_part_length_products")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion15"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("current_folder"), v_str("home_folder")]), &cell_load(&v_name, "name")))) {
        let t14_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); move || {
    signal_return(py_call(&py_builtin("str"), &vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("current_folder")))), move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), "cwd"), &Vec::new(), &Vec::new()), move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), "home"), &Vec::new(), &Vec::new()))], &Vec::new()));
} }));
        match t14_result {
            Ok(()) => {}
            Err(t15_exc) => {
                let t15_exc = match t15_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t16_matched = false;
                if !t16_matched && py_exc_matches(&t15_exc, &v_tuple(vec![py_builtin("OSError"), py_builtin("RuntimeError")])) {
                    t16_matched = true;
                    py_current_exc_push(t15_exc.clone());
                    cell_store(&v_error, t15_exc.clone());
                    let t17_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のフォルダを確かめられません (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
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
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_file_name"), v_str("ensure_extension"), v_str("remove_extension"), v_str("with_path_stem"), v_str("expand_home_path")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_path_expansion5"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("list_files"), v_str("list_files_recursive"), v_str("list_folders"), v_str("list_regular_files"), v_str("count_entries"), v_str("list_hidden_entries"), v_str("list_symlinks"), v_str("count_files"), v_str("count_folders"), v_str("extension_counts"), v_str("count_hidden_entries"), v_str("count_symlinks"), v_str("total_file_size"), v_str("list_empty_files"), v_str("count_empty_files"), v_str("average_file_size"), v_str("extension_total_sizes"), v_str("list_nonempty_files"), v_str("count_nonempty_files"), v_str("median_file_size"), v_str("extension_average_sizes")]), &cell_load(&v_name, "name"))), { let v_values = v_values.clone(); move || v_bool(!py_truthy(&cell_load(&v_values, "values"))) })) {
        cell_store(&v_path_text, v_str("."));
    } else {
        cell_store(&v_path_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    cell_store(&v_path, py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_path_text, "path_text")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("file_exists"), v_str("folder_exists")]), &cell_load(&v_name, "name")))) {
        let t19_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); move || {
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("file_exists")))), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new()) }, { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new()) }));
} }));
        match t19_result {
            Ok(()) => {}
            Err(t20_exc) => {
                let t20_exc = match t20_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t21_matched = false;
                if !t21_matched && py_exc_matches(&t20_exc, &py_builtin("OSError")) {
                    t21_matched = true;
                    py_current_exc_push(t20_exc.clone());
                    let t22_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t22_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t21_matched {
                    py_raise_value(t20_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_exists")))) {
        let t24_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) }));
} }));
        match t24_result {
            Ok(()) => {}
            Err(t25_exc) => {
                let t25_exc = match t25_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t26_matched = false;
                if !t26_matched && py_exc_matches(&t25_exc, &py_builtin("OSError")) {
                    t26_matched = true;
                    py_current_exc_push(t25_exc.clone());
                    let t27_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t27_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t26_matched {
                    py_raise_value(t25_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_kind")))) {
        let t29_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new())) {
        signal_return(v_str("リンク"));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new())) {
        signal_return(v_str("ファイル"));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())) {
        signal_return(v_str("フォルダ"));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new())) {
        signal_return(v_str("その他"));
    }
} }));
        match t29_result {
            Ok(()) => {}
            Err(t30_exc) => {
                let t30_exc = match t30_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t31_matched = false;
                if !t31_matched && py_exc_matches(&t30_exc, &py_builtin("OSError")) {
                    t31_matched = true;
                    py_current_exc_push(t30_exc.clone());
                    let t32_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    let _ = ();
}));
                    py_current_exc_pop();
                    if let Err(payload) = t32_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t31_matched {
                    py_raise_value(t30_exc);
                }
            }
        }
        signal_return(v_str("なし"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_folders"), v_str("list_regular_files")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_entries_by_kind"), &vec![cell_load(&v_name, "name"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_readable_path"), v_str("is_writable_path")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "access"), &vec![cell_load(&v_path, "path"), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_readable_path")))), move || py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "R_OK"), move || py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "W_OK"))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_with_extension"), v_str("count_entries")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion5"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_executable_path")))) {
        if py_truthy(&v_bool(py_eq(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "name"), &v_str("nt")))) {
            cell_store(&v_extensions, {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t33_iter = py_iterate(&py_call(&py_attr(&py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "environ"), "get"), &vec![v_str("PATHEXT"), v_str(".COM;.EXE;.BAT;.CMD")], &Vec::new()), "split"), &vec![v_str(";")], &Vec::new()));
    loop {
        let Some(t34_item) = py_iter_next(&t33_iter) else { break; };
        cell_store(&v_item, t34_item);
        items.push(py_call(&py_attr(&cell_load(&v_item, "item"), "lower"), &Vec::new(), &Vec::new()));
    }
    py_to_set(&items)
});
            signal_return(py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); let v_extensions = v_extensions.clone(); move || v_bool(py_contains(&cell_load(&v_extensions, "extensions"), &py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_path, "path")], &Vec::new()), "lower"), &Vec::new(), &Vec::new()))) }));
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "access"), &vec![cell_load(&v_path, "path"), py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "X_OK")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_broken_symlink")))) {
        signal_return(py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_regular_file"), v_str("is_regular_folder"), v_str("is_newer_file"), v_str("is_larger_file"), v_str("count_hidden_entries"), v_str("count_symlinks"), v_str("total_file_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion7"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_older_file"), v_str("is_smaller_file"), v_str("list_empty_files"), v_str("count_empty_files"), v_str("average_file_size"), v_str("extension_total_sizes")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion8"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_size_file"), v_str("is_same_age_file"), v_str("list_nonempty_files"), v_str("count_nonempty_files"), v_str("median_file_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion9"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_larger_files"), v_str("count_larger_files"), v_str("extension_average_sizes")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion10"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_smaller_files"), v_str("count_smaller_files")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion11"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_between_sizes"), v_str("count_files_between_sizes")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion12"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_at_least_size"), v_str("count_files_at_least_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion13"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_at_most_size"), v_str("count_files_at_most_size"), v_str("list_files_exactly_size"), v_str("count_files_exactly_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion14"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_not_exactly_size"), v_str("count_files_not_exactly_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion15"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_hidden_entries"), v_str("list_symlinks"), v_str("count_files"), v_str("count_folders"), v_str("extension_counts")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion6"), &vec![cell_load(&v_name, "name"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_empty_folder"), v_str("is_empty_file"), v_str("is_symlink_path"), v_str("read_link"), v_str("newest_file"), v_str("largest_file"), v_str("oldest_file"), v_str("smallest_file")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_file_expansion4"), &vec![cell_load(&v_name, "name"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_files"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files_recursive")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_files_recursive"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("folder_size")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_folder_size"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("touch_file")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_touch_file"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ensure_folder")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_ensure_folder"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("delete_folder")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_delete_folder"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("file_modified")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_file"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), v_str("更新日時を読めません")], &py_kwargs(vec![(Some("follow_symlink"), v_bool(true))]));
        let t36_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_moment = v_moment.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_moment, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.datetime"), "datetime"), "datetime"), "fromtimestamp"), &vec![py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_mtime")], &Vec::new()));
} }));
        match t36_result {
            Ok(()) => {}
            Err(t37_exc) => {
                let t37_exc = match t37_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t38_matched = false;
                if !t38_matched && py_exc_matches(&t37_exc, &py_builtin("OSError")) {
                    t38_matched = true;
                    py_current_exc_push(t37_exc.clone());
                    cell_store(&v_error, t37_exc.clone());
                    let t39_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![v_str("更新日時を読めません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t39_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t38_matched {
                    py_raise_value(t37_exc);
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_moment, "moment"), "strftime"), &vec![v_str("%Y-%m-%d %H:%M:%S")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("make_folder")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_make_folder"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("delete_file")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_file"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), v_str("削除できません")], &Vec::new());
        let t41_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "unlink"), &Vec::new(), &Vec::new());
} }));
        match t41_result {
            Ok(()) => {}
            Err(t42_exc) => {
                let t42_exc = match t42_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t43_matched = false;
                if !t43_matched && py_exc_matches(&t42_exc, &py_builtin("OSError")) {
                    t43_matched = true;
                    py_current_exc_push(t42_exc.clone());
                    cell_store(&v_error, t42_exc.clone());
                    let t44_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![v_str("削除できません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t44_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t43_matched {
                    py_raise_value(t42_exc);
                }
            }
        }
        signal_return(cell_load(&v_path_text, "path_text"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("file_size")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_file"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), v_str("大きさを読めません")], &py_kwargs(vec![(Some("follow_symlink"), v_bool(true))]));
        let t46_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_size"));
} }));
        match t46_result {
            Ok(()) => {}
            Err(t47_exc) => {
                let t47_exc = match t47_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t48_matched = false;
                if !t48_matched && py_exc_matches(&t47_exc, &py_builtin("OSError")) {
                    t48_matched = true;
                    py_current_exc_push(t47_exc.clone());
                    cell_store(&v_error, t47_exc.clone());
                    let t49_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![v_str("大きさを読めません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t49_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t48_matched {
                    py_raise_value(t47_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rename_file"), v_str("copy_file")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_move_or_copy"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("read_file"), v_str("read_lines")]), &cell_load(&v_name, "name")))) {
        let t51_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_data, py_call(&py_attr(&cell_load(&v_path, "path"), "read_bytes"), &Vec::new(), &Vec::new()));
} }));
        match t51_result {
            Ok(()) => {}
            Err(t52_exc) => {
                let t52_exc = match t52_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t53_matched = false;
                if !t53_matched && py_exc_matches(&t52_exc, &py_builtin("OSError")) {
                    t53_matched = true;
                    py_current_exc_push(t52_exc.clone());
                    cell_store(&v_error, t52_exc.clone());
                    let t54_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![v_str("読めません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t54_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t53_matched {
                    py_raise_value(t52_exc);
                }
            }
        }
        let t56_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_text = v_text.clone(); let v_data = v_data.clone(); move || {
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_data, "data"), "decode"), &vec![v_str("utf-8-sig")], &Vec::new()));
} }));
        match t56_result {
            Ok(()) => {}
            Err(t57_exc) => {
                let t57_exc = match t57_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t58_matched = false;
                if !t58_matched && py_exc_matches(&t57_exc, &py_builtin("UnicodeDecodeError")) {
                    t58_matched = true;
                    py_current_exc_push(t57_exc.clone());
                    let t59_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの文字コードが UTF-8 ではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t59_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t58_matched {
                    py_raise_value(t57_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("read_lines")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_split_lines"), &vec![cell_load(&v_text, "text")], &Vec::new()));
        }
        signal_return(cell_load(&v_text, "text"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("write_lines"), v_str("append_lines"), v_str("append_line")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_write_lines"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_text, "text"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の内容は文字列で書いてください（text(値) で文字列にできます）"]))], &Vec::new()));
    }
    let t61_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_name = v_name.clone(); let v_file = v_file.clone(); let v_text = v_text.clone(); move || {
    let t63_mgr = py_call(&py_attr(&cell_load(&v_path, "path"), "open"), &vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_file")))), move || v_str("ab"), move || v_str("wb"))], &Vec::new());
    let t64_entered = py_with_enter(&t63_mgr);
    cell_store(&v_file, t64_entered);
    let t65_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_file = v_file.clone(); let v_text = v_text.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_file, "file"), "write"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new());
} }));
    match t65_result {
        Ok(()) => { py_with_exit(&t63_mgr, None); }
        Err(t66_payload) => {
            match t66_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t63_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t63_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
} }));
    match t61_result {
        Ok(()) => {}
        Err(t62_exc) => {
            let t62_exc = match t62_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t67_matched = false;
            if !t67_matched && py_exc_matches(&t62_exc, &py_builtin("OSError")) {
                t67_matched = true;
                py_current_exc_push(t62_exc.clone());
                cell_store(&v_error, t62_exc.clone());
                let t68_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![v_str("書けません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t68_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t67_matched {
                py_raise_value(t62_exc);
            }
        }
    }
    signal_return(cell_load(&v_text, "text"));
} })
})), ("_write_lines", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t69_bound = py_bind("_write_lines", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t69_bound[0].clone());
let v_values = cell(t69_bound[1].clone());
let v_path = cell(t69_bound[2].clone());
let v_path_text = cell(t69_bound[3].clone());
let v_line = cell(t69_bound[4].clone());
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
py_run_func({ let v_body = v_body.clone(); let v_error = v_error.clone(); let v_file = v_file.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_raw = v_raw.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_values = v_values.clone(); let v_where = v_where.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_line")))) {
        cell_store(&v_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_text, "text"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の行は文字列で書いてください（text(値) で文字列にできます）"]))], &Vec::new()));
        }
        cell_store(&v_lines, v_list(vec![cell_load(&v_text, "text")]));
    } else {
        cell_store(&v_raw, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_raw, "raw"), py_builtin("list")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の行は文字列のリストで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_lines, v_list(vec![]));
        let t70_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_raw, "raw")], &Vec::new()));
        loop {
            let Some(t72_item) = py_iter_next(&t70_iter) else { break; };
            let t73_unpack = py_unpack(&t72_item, 2);
            cell_store(&v_index, t73_unpack[0].clone());
            cell_store(&v_item, t73_unpack[1].clone());
            let t74_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_lines = v_lines.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), 0, ""), " 行目は文字列で書いてください（text(値) で文字列にできます）"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
} });
            if t74_code == 1 { break; }
        }
    }
    let t75_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_lines, "lines")], &Vec::new()));
    loop {
        let Some(t77_item) = py_iter_next(&t75_iter) else { break; };
        let t78_unpack = py_unpack(&t77_item, 2);
        cell_store(&v_index, t78_unpack[0].clone());
        cell_store(&v_item, t78_unpack[1].clone());
        let t79_code = py_run_loop_body({ let v_item = v_item.clone(); let v_where = v_where.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\n"))), { let v_item = v_item.clone(); move || v_bool(py_contains(&cell_load(&v_item, "item"), &v_str("\r"))) })) {
        cell_store(&v_where, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_line")))), move || v_str("行"), { let v_index = v_index.clone(); move || v_string(py_fstr(&[&py_fstr_value(&py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), 0, ""), " 行目"])) }));
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_where, "where"), 0, ""), "に改行は入れられません（行ごとに分けて渡してください）"]))], &Vec::new()));
    }
} });
        if t79_code == 1 { break; }
    }
    cell_store(&v_body, py_call(&py_attr(&py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_lines = v_lines.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t80_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t80_pull = t80_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t81_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t81_item) = t81_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t81_item);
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
} }], &Vec::new()), "encode"), &vec![v_str("utf-8")], &Vec::new()));
    let t83_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_file = v_file.clone(); let v_body = v_body.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("write_lines")))) {
        let t85_mgr = py_call(&py_attr(&cell_load(&v_path, "path"), "open"), &vec![v_str("wb")], &Vec::new());
        let t86_entered = py_with_enter(&t85_mgr);
        cell_store(&v_file, t86_entered);
        let t87_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_file = v_file.clone(); let v_body = v_body.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_file, "file"), "write"), &vec![cell_load(&v_body, "body")], &Vec::new());
} }));
        match t87_result {
            Ok(()) => { py_with_exit(&t85_mgr, None); }
            Err(t88_payload) => {
                match t88_payload.downcast::<Value>() {
                    Ok(boxed) => {
                        if !py_with_exit(&t85_mgr, Some(&*boxed)) {
                            py_raise_value(*boxed);
                        }
                    }
                    Err(payload) => {
                        py_with_exit(&t85_mgr, None);
                        std::panic::resume_unwind(payload);
                    }
                }
            }
        }
    } else {
        let t89_mgr = py_call(&py_attr(&cell_load(&v_path, "path"), "open"), &vec![v_str("a+b")], &Vec::new());
        let t90_entered = py_with_enter(&t89_mgr);
        cell_store(&v_file, t90_entered);
        let t91_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_body = v_body.clone(); let v_file = v_file.clone(); move || {
    if py_truthy(&cell_load(&v_body, "body")) {
        let _ = py_call(&py_attr(&cell_load(&v_file, "file"), "seek"), &vec![v_int(0), v_int(2)], &Vec::new());
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_attr(&cell_load(&v_file, "file"), "tell"), &Vec::new(), &Vec::new()), &v_int(0)))) {
            let _ = py_call(&py_attr(&cell_load(&v_file, "file"), "seek"), &vec![py_unary("-", &v_int(1)), v_int(2)], &Vec::new());
            if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_bytes(vec![10]), v_bytes(vec![13])]), &py_call(&py_attr(&cell_load(&v_file, "file"), "read"), &vec![v_int(1)], &Vec::new()))))) {
                let _ = py_call(&py_attr(&cell_load(&v_file, "file"), "write"), &vec![v_bytes(vec![10])], &Vec::new());
            }
        }
        let _ = py_call(&py_attr(&cell_load(&v_file, "file"), "write"), &vec![cell_load(&v_body, "body")], &Vec::new());
    }
} }));
        match t91_result {
            Ok(()) => { py_with_exit(&t89_mgr, None); }
            Err(t92_payload) => {
                match t92_payload.downcast::<Value>() {
                    Ok(boxed) => {
                        if !py_with_exit(&t89_mgr, Some(&*boxed)) {
                            py_raise_value(*boxed);
                        }
                    }
                    Err(payload) => {
                        py_with_exit(&t89_mgr, None);
                        std::panic::resume_unwind(payload);
                    }
                }
            }
        }
    }
} }));
    match t83_result {
        Ok(()) => {}
        Err(t84_exc) => {
            let t84_exc = match t84_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t93_matched = false;
            if !t93_matched && py_exc_matches(&t84_exc, &py_builtin("OSError")) {
                t93_matched = true;
                py_current_exc_push(t84_exc.clone());
                cell_store(&v_error, t84_exc.clone());
                let t94_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![v_str("書けません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t94_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t93_matched {
                py_raise_value(t84_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("append_line")))) {
        signal_return(py_subscript(&cell_load(&v_lines, "lines"), &v_int(0)));
    }
    signal_return(py_call(&py_builtin("list"), &vec![cell_load(&v_lines, "lines")], &Vec::new()));
} })
})), ("_list_files", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t95_bound = py_bind("_list_files", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t95_bound[0].clone());
let v_path_text = cell(t95_bound[1].clone());
let v_line = cell(t95_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t97_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_path = v_path.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t99_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t99_pull = t99_pull.clone(); let v_path = v_path.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t100_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t100_item) = t100_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t100_item);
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
} }], &Vec::new()));
} }));
    match t97_result {
        Ok(()) => {}
        Err(t98_exc) => {
            let t98_exc = match t98_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t101_matched = false;
            if !t101_matched && py_exc_matches(&t98_exc, &py_builtin("OSError")) {
                t101_matched = true;
                py_current_exc_push(t98_exc.clone());
                cell_store(&v_error, t98_exc.clone());
                let t102_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t102_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t101_matched {
                py_raise_value(t98_exc);
            }
        }
    }
} })
})), ("_make_folder", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t103_bound = py_bind("_make_folder", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t103_bound[0].clone());
let v_path_text = cell(t103_bound[1].clone());
let v_line = cell(t103_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())) {
        signal_return(cell_load(&v_path_text, "path_text"));
    }
    if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t105_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "mkdir"), &Vec::new(), &Vec::new());
} }));
    match t105_result {
        Ok(()) => {}
        Err(t106_exc) => {
            let t106_exc = match t106_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t107_matched = false;
            if !t107_matched && py_exc_matches(&t106_exc, &py_builtin("FileExistsError")) {
                t107_matched = true;
                py_current_exc_push(t106_exc.clone());
                let t108_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
        signal_return(cell_load(&v_path_text, "path_text"));
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t108_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t107_matched && py_exc_matches(&t106_exc, &py_builtin("OSError")) {
                t107_matched = true;
                py_current_exc_push(t106_exc.clone());
                cell_store(&v_error, t106_exc.clone());
                let t109_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_folder_error"), &vec![cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t109_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t107_matched {
                py_raise_value(t106_exc);
            }
        }
    }
    signal_return(cell_load(&v_path_text, "path_text"));
} })
})), ("_touch_file", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t110_bound = py_bind("_touch_file", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t110_bound[0].clone());
let v_path_text = cell(t110_bound[1].clone());
let v_line = cell(t110_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルを用意できません（フォルダです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルを用意できません（リンク先がありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルを用意できません（ファイルではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t112_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "touch"), &Vec::new(), &py_kwargs(vec![(Some("exist_ok"), v_bool(true))]));
} }));
    match t112_result {
        Ok(()) => {}
        Err(t113_exc) => {
            let t113_exc = match t113_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t114_matched = false;
            if !t114_matched && py_exc_matches(&t113_exc, &py_builtin("OSError")) {
                t114_matched = true;
                py_current_exc_push(t113_exc.clone());
                cell_store(&v_error, t113_exc.clone());
                let t115_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![v_str("用意できません"), cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t115_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t114_matched {
                py_raise_value(t113_exc);
            }
        }
    }
    signal_return(cell_load(&v_path_text, "path_text"));
} })
})), ("_ensure_folder", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t116_bound = py_bind("_ensure_folder", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t116_bound[0].clone());
let v_path_text = cell(t116_bound[1].clone());
let v_line = cell(t116_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())) {
        signal_return(cell_load(&v_path_text, "path_text"));
    }
    if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t118_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "mkdir"), &Vec::new(), &py_kwargs(vec![(Some("parents"), v_bool(true)), (Some("exist_ok"), v_bool(true))]));
} }));
    match t118_result {
        Ok(()) => {}
        Err(t119_exc) => {
            let t119_exc = match t119_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t120_matched = false;
            if !t120_matched && py_exc_matches(&t119_exc, &py_builtin("OSError")) {
                t120_matched = true;
                py_current_exc_push(t119_exc.clone());
                cell_store(&v_error, t119_exc.clone());
                let t121_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_folder_error"), &vec![cell_load(&v_path_text, "path_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t121_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t120_matched {
                py_raise_value(t119_exc);
            }
        }
    }
    signal_return(cell_load(&v_path_text, "path_text"));
} })
})), ("_delete_folder", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t122_bound = py_bind("_delete_folder", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t122_bound[0].clone());
let v_path_text = cell(t122_bound[1].clone());
let v_line = cell(t122_bound[2].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_has_entries = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_has_entries = v_has_entries.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません（リンクです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません（フォルダではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t124_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "rmdir"), &Vec::new(), &Vec::new());
} }));
    match t124_result {
        Ok(()) => {}
        Err(t125_exc) => {
            let t125_exc = match t125_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t126_matched = false;
            if !t126_matched && py_exc_matches(&t125_exc, &py_builtin("OSError")) {
                t126_matched = true;
                py_current_exc_push(t125_exc.clone());
                cell_store(&v_error, t125_exc.clone());
                let t132_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_has_entries = v_has_entries.clone(); let v_path = v_path.clone(); let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    let t128_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_has_entries = v_has_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_has_entries, py_call(&py_builtin("any"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t128_result {
        Ok(()) => {}
        Err(t129_exc) => {
            let t129_exc = match t129_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t130_matched = false;
            if !t130_matched && py_exc_matches(&t129_exc, &py_builtin("OSError")) {
                t130_matched = true;
                py_current_exc_push(t129_exc.clone());
                let t131_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_has_entries = v_has_entries.clone(); move || {
    cell_store(&v_has_entries, v_bool(false));
} }));
                py_current_exc_pop();
                if let Err(payload) = t131_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t130_matched {
                py_raise_value(t129_exc);
            }
        }
    }
    if py_truthy(&cell_load(&v_has_entries, "has_entries")) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません（中身があります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダを削除できません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t132_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t126_matched {
                py_raise_value(t125_exc);
            }
        }
    }
    signal_return(cell_load(&v_path_text, "path_text"));
} })
})), ("_list_files_recursive", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t133_bound = py_bind("_list_files_recursive", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t133_bound[0].clone());
let v_path_text = cell(t133_bound[1].clone());
let v_line = cell(t133_bound[2].clone());
let v_self = cell(self_value.clone());
let v__fail = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_files = cell(v_unbound());
let v_folder = cell(v_unbound());
let v_found = cell(v_unbound());
let v_subfolders = cell(v_unbound());
py_run_func({ let v__fail = v__fail.clone(); let v_entry = v_entry.clone(); let v_files = v_files.clone(); let v_folder = v_folder.clone(); let v_found = v_found.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_subfolders = v_subfolders.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    cell_store(&v_found, v_list(vec![]));
    cell_store(&v__fail, { let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); py_func("_fail", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t134_bound = py_bind("_fail", &["error"], vec![], &[], vec![], args, kwargs);
let v_error = cell(t134_bound[0].clone());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} })
}) });
    let t135_iter = py_iterate(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "walk"), &vec![cell_load(&v_path, "path")], &py_kwargs(vec![(Some("onerror"), cell_load(&v__fail, "_fail")), (Some("followlinks"), v_bool(false))])));
    loop {
        let Some(t137_item) = py_iter_next(&t135_iter) else { break; };
        let t138_unpack = py_unpack(&t137_item, 3);
        cell_store(&v_folder, t138_unpack[0].clone());
        cell_store(&v_subfolders, t138_unpack[1].clone());
        cell_store(&v_files, t138_unpack[2].clone());
        let t139_code = py_run_loop_body({ let v_subfolders = v_subfolders.clone(); let v_entry = v_entry.clone(); let v_files = v_files.clone(); let v_found = v_found.clone(); let v_folder = v_folder.clone(); let v_path = v_path.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_subfolders, "subfolders"), "sort"), &Vec::new(), &Vec::new());
    let t140_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_files, "files")], &Vec::new()));
    loop {
        let Some(t142_item) = py_iter_next(&t140_iter) else { break; };
        cell_store(&v_entry, t142_item);
        let t143_code = py_run_loop_body({ let v_found = v_found.clone(); let v_folder = v_folder.clone(); let v_entry = v_entry.clone(); let v_path = v_path.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_found, "found"), "append"), &vec![py_call(&py_builtin("str"), &vec![py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_folder, "folder"), cell_load(&v_entry, "entry")], &Vec::new()), "relative_to"), &vec![cell_load(&v_path, "path")], &Vec::new())], &Vec::new())], &Vec::new());
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_found, "found")], &Vec::new()), &v_int(1000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": list_files_recursive の結果が多すぎます（1000000 件まで）"]))], &Vec::new()));
    }
} });
        if t143_code == 1 { break; }
    }
} });
        if t139_code == 1 { break; }
    }
    signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_found, "found")], &Vec::new()));
} })
})), ("_folder_size", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t144_bound = py_bind("_folder_size", &["path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t144_bound[0].clone());
let v_path_text = cell(t144_bound[1].clone());
let v_line = cell(t144_bound[2].clone());
let v_self = cell(self_value.clone());
let v__fail = cell(v_unbound());
let v__subfolders = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_folder = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v__fail = v__fail.clone(); let v__subfolders = v__subfolders.clone(); let v_entry = v_entry.clone(); let v_error = v_error.clone(); let v_files = v_files.clone(); let v_folder = v_folder.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    cell_store(&v_total, v_int(0));
    cell_store(&v__fail, { let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); py_func("_fail", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t145_bound = py_bind("_fail", &["error"], vec![], &[], vec![], args, kwargs);
let v_error = cell(t145_bound[0].clone());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの大きさを読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} })
}) });
    let t146_iter = py_iterate(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "walk"), &vec![cell_load(&v_path, "path")], &py_kwargs(vec![(Some("onerror"), cell_load(&v__fail, "_fail")), (Some("followlinks"), v_bool(false))])));
    loop {
        let Some(t148_item) = py_iter_next(&t146_iter) else { break; };
        let t149_unpack = py_unpack(&t148_item, 3);
        cell_store(&v_folder, t149_unpack[0].clone());
        cell_store(&v__subfolders, t149_unpack[1].clone());
        cell_store(&v_files, t149_unpack[2].clone());
        let t150_code = py_run_loop_body({ let v_entry = v_entry.clone(); let v_files = v_files.clone(); let v_target = v_target.clone(); let v_folder = v_folder.clone(); let v_total = v_total.clone(); let v__fail = v__fail.clone(); let v_error = v_error.clone(); move || {
    let t151_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t153_item) = py_iter_next(&t151_iter) else { break; };
        cell_store(&v_entry, t153_item);
        let t154_code = py_run_loop_body({ let v_target = v_target.clone(); let v_folder = v_folder.clone(); let v_entry = v_entry.clone(); let v_total = v_total.clone(); let v__fail = v__fail.clone(); let v_error = v_error.clone(); move || {
    cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_folder, "folder"), cell_load(&v_entry, "entry")], &Vec::new()));
    if py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_symlink"), &Vec::new(), &Vec::new())) {
        signal_continue();
    }
    let t156_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_attr(&py_call(&py_attr(&cell_load(&v_target, "target"), "stat"), &Vec::new(), &Vec::new()), "st_size")));
} }));
    match t156_result {
        Ok(()) => {}
        Err(t157_exc) => {
            let t157_exc = match t157_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t158_matched = false;
            if !t158_matched && py_exc_matches(&t157_exc, &py_builtin("OSError")) {
                t158_matched = true;
                py_current_exc_push(t157_exc.clone());
                cell_store(&v_error, t157_exc.clone());
                let t159_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v__fail = v__fail.clone(); let v_error = v_error.clone(); move || {
    let _ = py_call(&cell_load(&v__fail, "_fail"), &vec![cell_load(&v_error, "error")], &Vec::new());
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t159_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t158_matched {
                py_raise_value(t157_exc);
            }
        }
    }
} });
        if t154_code == 1 { break; }
    }
} });
        if t150_code == 1 { break; }
    }
    signal_return(cell_load(&v_total, "total"));
} })
})), ("_replace_extension", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t160_bound = py_bind("_replace_extension", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t160_bound[0].clone());
let v_line = cell(t160_bound[1].clone());
let v_self = cell(self_value.clone());
let v_extension = cell(v_unbound());
let v_new_name = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_stem = cell(v_unbound());
let v_target = cell(v_unbound());
py_run_func({ let v_extension = v_extension.clone(); let v_line = v_line.clone(); let v_new_name = v_new_name.clone(); let v_parent = v_parent.clone(); let v_self = v_self.clone(); let v_stem = v_stem.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("replace_extension")], &Vec::new())], &Vec::new()));
    cell_store(&v_extension, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_extension, "extension"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_extension の拡張子は文字列で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_extension, py_call(&py_attr(&cell_load(&v_extension, "extension"), "removeprefix"), &vec![v_str(".")], &Vec::new()));
    if py_truthy(&py_or(&v_bool((!py_eq(&cell_load(&v_extension, "extension"), &py_call(&py_attr(&cell_load(&v_extension, "extension"), "strip"), &Vec::new(), &Vec::new())))), { let v_extension = v_extension.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_extension = v_extension.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("./\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t161_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t161_pull = t161_pull.clone(); let v_extension = v_extension.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t162_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t162_item) = t162_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t162_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_extension の拡張子に区切りや点や空白は入れられません"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_extension のパスには名前が必要です"]))], &Vec::new()));
    }
    cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
    if py_truthy(&py_and(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()))), { let v_target = v_target.clone(); move || py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_target = v_target.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name")))) }) })) {
        cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    }
    cell_store(&v_new_name, py_cond(py_truthy(&cell_load(&v_extension, "extension")), { let v_stem = v_stem.clone(); let v_extension = v_extension.clone(); move || v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem, "stem"), 0, ""), ".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])) }, { let v_stem = v_stem.clone(); move || cell_load(&v_stem, "stem") }));
    cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))) {
        signal_return(cell_load(&v_new_name, "new_name"));
    }
    signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")], &Vec::new())], &Vec::new()));
} })
})), ("_relative_path", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t163_bound = py_bind("_relative_path", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t163_bound[0].clone());
let v_line = cell(t163_bound[1].clone());
let v_self = cell(self_value.clone());
let v_start_text = cell(v_unbound());
let v_target_text = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_start_text = v_start_text.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("relative_path")], &Vec::new()));
    cell_store(&v_start_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("relative_path")], &Vec::new()));
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_start_text, "start_text")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": relative_path は絶対パス同士か相対パス同士で書いてください"]))], &Vec::new()));
    }
    let t165_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target_text = v_target_text.clone(); let v_start_text = v_start_text.clone(); move || {
    signal_return(py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "relpath"), &vec![cell_load(&v_target_text, "target_text"), cell_load(&v_start_text, "start_text")], &Vec::new()));
} }));
    match t165_result {
        Ok(()) => {}
        Err(t166_exc) => {
            let t166_exc = match t166_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t167_matched = false;
            if !t167_matched && py_exc_matches(&t166_exc, &py_builtin("ValueError")) {
                t167_matched = true;
                py_current_exc_push(t166_exc.clone());
                let t168_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": relative_path の 2 つのパスは比べられません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t168_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t167_matched {
                py_raise_value(t166_exc);
            }
        }
    }
} })
})), ("_path_expansion3", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t169_bound = py_bind("_path_expansion3", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t169_bound[0].clone());
let v_values = cell(t169_bound[1].clone());
let v_line = cell(t169_bound[2].clone());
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
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_ancestors")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
            signal_return(v_list(vec![]));
        }
        signal_return({ let v_normalized_path = v_normalized_path.clone(); {
    let v_parent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t170_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parents"));
    loop {
        let Some(t171_item) = py_iter_next(&t170_iter) else { break; };
        cell_store(&v_parent, t171_item);
        items.push(py_call(&py_builtin("str"), &vec![cell_load(&v_parent, "parent")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_depth")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
            signal_return(v_int(0));
        }
        signal_return(py_call(&py_builtin("len"), &vec![{ let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t172_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t173_item) = py_iter_next(&t172_iter) else { break; };
        cell_store(&v_part, t173_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_extensions")))) {
        signal_return({ let v_target = v_target.clone(); {
    let v_suffix = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t174_iter = py_iterate(&py_attr(&cell_load(&v_target, "target"), "suffixes"));
    loop {
        let Some(t175_item) = py_iter_next(&t174_iter) else { break; };
        cell_store(&v_suffix, t175_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_suffix, "suffix"), &v_str("."))))) {
            items.push(py_call(&py_attr(&cell_load(&v_suffix, "suffix"), "removeprefix"), &vec![v_str(".")], &Vec::new()));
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
        while py_truthy(&py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new())) {
            let t177_code = py_run_loop_body({ let v_stripped = v_stripped.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "with_suffix"), &vec![v_str("")], &Vec::new()));
} });
            if t177_code == 1 { break; }
        }
        if py_truthy(&py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_stripped, "stripped"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_stripped = v_stripped.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_stripped, "stripped"), "name")))) })) {
            cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "with_name"), &vec![py_subscript(&py_attr(&cell_load(&v_stripped, "stripped"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() })))], &Vec::new()));
        }
        cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_stripped, "stripped"), "parent")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_stripped = v_stripped.clone(); move || py_attr(&cell_load(&v_stripped, "stripped"), "name") }, { let v_parent = v_parent.clone(); let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), py_attr(&cell_load(&v_stripped, "stripped"), "name")], &Vec::new())], &Vec::new()) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_relative_path")))) {
        signal_return(v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hidden_path")))) {
        signal_return(py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_attr(&cell_load(&v_target, "target"), "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t178_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t178_pull = t178_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t179_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t179_item) = t179_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t179_item);
                return Some(py_and(&py_call(&py_attr(&cell_load(&v_part, "part"), "startswith"), &vec![v_str(".")], &Vec::new()), { let v_part = v_part.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_part, "part")))) }));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_extension")))) {
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(1)))) {
            signal_return(py_call(&py_builtin("bool"), &vec![py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
        }
        cell_store(&v_extension, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_extension, "extension"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": has_extension の拡張子は文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_extension, py_call(&py_attr(&cell_load(&v_extension, "extension"), "removeprefix"), &vec![v_str(".")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_extension, "extension"))), { let v_extension = v_extension.clone(); move || py_or(&v_bool((!py_eq(&cell_load(&v_extension, "extension"), &py_call(&py_attr(&cell_load(&v_extension, "extension"), "strip"), &Vec::new(), &Vec::new())))), { let v_extension = v_extension.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_extension = v_extension.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("./\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t180_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t180_pull = t180_pull.clone(); let v_extension = v_extension.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t181_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t181_item) = t181_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t181_item);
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
} }], &Vec::new()) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": has_extension の拡張子に区切りや点や空白は入れられません"]))], &Vec::new()));
        }
        signal_return(v_bool(py_eq(&py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_string(py_fstr(&[".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_path"), v_str("is_path_inside"), v_str("common_path")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_path")))) {
            if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()))))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": common_path は絶対パス同士か相対パス同士で書いてください"]))], &Vec::new()));
            }
            let t183_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_common = v_common.clone(); let v_normalized = v_normalized.clone(); let v_other_normalized = v_other_normalized.clone(); move || {
    cell_store(&v_common, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "commonpath"), &vec![v_list(vec![cell_load(&v_normalized, "normalized"), cell_load(&v_other_normalized, "other_normalized")])], &Vec::new()));
} }));
            match t183_result {
                Ok(()) => {}
                Err(t184_exc) => {
                    let t184_exc = match t184_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t185_matched = false;
                    if !t185_matched && py_exc_matches(&t184_exc, &py_builtin("ValueError")) {
                        t185_matched = true;
                        py_current_exc_push(t184_exc.clone());
                        let t186_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": common_path の 2 つのパスは比べられません"]))], &Vec::new()));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t186_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t185_matched {
                        py_raise_value(t184_exc);
                    }
                }
            }
            signal_return(py_or(&cell_load(&v_common, "common"), move || v_str(".")));
        }
        if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_is_absolute_path_text"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()))))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_path")))) {
            signal_return(v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &cell_load(&v_other_normalized, "other_normalized"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &cell_load(&v_other_normalized, "other_normalized")))) {
            signal_return(v_bool(false));
        }
        let t188_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_common = v_common.clone(); let v_normalized = v_normalized.clone(); let v_other_normalized = v_other_normalized.clone(); move || {
    cell_store(&v_common, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "commonpath"), &vec![v_list(vec![cell_load(&v_normalized, "normalized"), cell_load(&v_other_normalized, "other_normalized")])], &Vec::new()));
} }));
        match t188_result {
            Ok(()) => {}
            Err(t189_exc) => {
                let t189_exc = match t189_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t190_matched = false;
                if !t190_matched && py_exc_matches(&t189_exc, &py_builtin("ValueError")) {
                    t190_matched = true;
                    py_current_exc_push(t189_exc.clone());
                    let t191_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t191_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t190_matched {
                    py_raise_value(t189_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_other_normalized, "other_normalized"), &v_str(".")))) {
            signal_return(py_and(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_normalized, "normalized"), "startswith"), &vec![py_bin_op("+", &v_str(".."), &py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "sep"))], &Vec::new()))), { let v_normalized = v_normalized.clone(); move || v_bool((!py_eq(&cell_load(&v_normalized, "normalized"), &v_str("..")))) }));
        }
        signal_return(v_bool(py_eq(&cell_load(&v_common, "common"), &cell_load(&v_other_normalized, "other_normalized"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("with_path_name")))) {
        cell_store(&v_new_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_new_name, "new_name"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_name の名前は文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_new_name, "new_name"), "strip"), &Vec::new(), &Vec::new()))), { let v_new_name = v_new_name.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_new_name, "new_name"))), { let v_new_name = v_new_name.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_new_name = v_new_name.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t192_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t192_pull = t192_pull.clone(); let v_new_name = v_new_name.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t193_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t193_item) = t193_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t193_item);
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
} }], &Vec::new()) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_name の名前に区切りは入れられません"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_name のパスには名前が必要です"]))], &Vec::new()));
        }
        cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")], &Vec::new())], &Vec::new()) }));
    }
    cell_store(&v_suffix_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_suffix_text, "suffix_text"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_suffix の付け足す部分は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_suffix_text, "suffix_text"))), { let v_suffix_text = v_suffix_text.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_suffix_text = v_suffix_text.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t194_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t194_pull = t194_pull.clone(); let v_suffix_text = v_suffix_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t195_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t195_item) = t195_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t195_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_suffix の付け足す部分に区切りは入れられません"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_suffix のパスには名前が必要です"]))], &Vec::new()));
    }
    cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
    cell_store(&v_extension, py_call(&py_load_global(&g_get("_evaluator_file._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_extension, "extension"))), { let v_target = v_target.clone(); move || py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_target = v_target.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name")))) }) })) {
        cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    }
    cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem, "stem"), 0, ""), &py_fstr_value(&cell_load(&v_suffix_text, "suffix_text"), 0, ""), &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])));
    cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")], &Vec::new())], &Vec::new()) }));
} })
})), ("_path_expansion4", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t196_bound = py_bind("_path_expansion4", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t196_bound[0].clone());
let v_values = cell(t196_bound[1].clone());
let v_line = cell(t196_bound[2].clone());
let v_self = cell(self_value.clone());
let v_folder_text = cell(v_unbound());
let v_new_name = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_prefix_text = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
py_run_func({ let v_folder_text = v_folder_text.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_new_name = v_new_name.clone(); let v_normalized = v_normalized.clone(); let v_parent = v_parent.clone(); let v_prefix_text = v_prefix_text.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("absolute_path")))) {
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_target_text, "target_text"), "startswith"), &vec![v_tuple(vec![v_str("/"), v_str("\\")])], &Vec::new()), { let v_target_text = v_target_text.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()), "is_absolute"), &Vec::new(), &Vec::new()))) })) {
            signal_return(py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "abspath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_path")))) {
        cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
        signal_return(v_list(vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), move || v_str(""), { let v_parent = v_parent.clone(); move || cell_load(&v_parent, "parent") }), py_attr(&cell_load(&v_target, "target"), "name")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_path_root")))) {
        cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
        signal_return(py_or(&v_bool(py_contains(&v_tuple(vec![v_str("/"), v_str("\\")]), &cell_load(&v_normalized, "normalized"))), { let v_target = v_target.clone(); let v_normalized = v_normalized.clone(); move || py_and(&py_call(&py_builtin("bool"), &vec![py_attr(&cell_load(&v_target, "target"), "anchor")], &Vec::new()), { let v_normalized = v_normalized.clone(); let v_target = v_target.clone(); move || v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &py_attr(&cell_load(&v_target, "target"), "anchor"))) }) }));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには名前が必要です"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("with_path_folder")))) {
        cell_store(&v_folder_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_folder_text, "folder_text")], &Vec::new()), &v_str(".")))) {
            signal_return(py_attr(&cell_load(&v_target, "target"), "name"));
        }
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_folder_text, "folder_text"), py_attr(&cell_load(&v_target, "target"), "name")], &Vec::new())], &Vec::new()));
    }
    cell_store(&v_prefix_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_prefix_text, "prefix_text"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_prefix の付け足す部分は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_prefix_text, "prefix_text"))), { let v_prefix_text = v_prefix_text.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_prefix_text = v_prefix_text.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t197_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t197_pull = t197_pull.clone(); let v_prefix_text = v_prefix_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t198_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t198_item) = t198_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t198_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": add_path_prefix の付け足す部分に区切りは入れられません"]))], &Vec::new()));
    }
    cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
    cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix_text, "prefix_text"), 0, ""), &py_fstr_value(&py_attr(&cell_load(&v_target, "target"), "name"), 0, "")])));
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")], &Vec::new())], &Vec::new()) }));
} })
})), ("_list_entries_by_kind", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t199_bound = py_bind("_list_entries_by_kind", &["name", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t199_bound[0].clone());
let v_path = cell(t199_bound[1].clone());
let v_path_text = cell(t199_bound[2].clone());
let v_line = cell(t199_bound[3].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t201_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t201_result {
        Ok(()) => {}
        Err(t202_exc) => {
            let t202_exc = match t202_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t203_matched = false;
            if !t203_matched && py_exc_matches(&t202_exc, &py_builtin("OSError")) {
                t203_matched = true;
                py_current_exc_push(t202_exc.clone());
                cell_store(&v_error, t202_exc.clone());
                let t204_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t204_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t203_matched {
                py_raise_value(t202_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_folders")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t205_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t205_pull = t205_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t206_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t206_item) = t206_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t206_item);
                if !(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_dir"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) }))) { continue; }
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
} }], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t207_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t207_pull = t207_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t208_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t208_item) = t208_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t208_item);
                if !(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) }))) { continue; }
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
} }], &Vec::new()));
} })
})), ("_file_expansion4", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t209_bound = py_bind("_file_expansion4", &["name", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t209_bound[0].clone());
let v_path = cell(t209_bound[1].clone());
let v_path_text = cell(t209_bound[2].clone());
let v_line = cell(t209_bound[3].clone());
let v_self = cell(self_value.clone());
let v_best = cell(v_unbound());
let v_best_size = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_pick = cell(v_unbound());
let v_pick_size = cell(v_unbound());
py_run_func({ let v_best = v_best.clone(); let v_best_size = v_best_size.clone(); let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_pick = v_pick.clone(); let v_pick_size = v_pick_size.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_symlink_path")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_empty_file")))) {
        let t211_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_and(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()))), { let v_path = v_path.clone(); move || v_bool(py_eq(&py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_size"), &v_int(0))) }) }));
} }));
        match t211_result {
            Ok(()) => {}
            Err(t212_exc) => {
                let t212_exc = match t212_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t213_matched = false;
                if !t213_matched && py_exc_matches(&t212_exc, &py_builtin("OSError")) {
                    t213_matched = true;
                    py_current_exc_push(t212_exc.clone());
                    let t214_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t214_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t213_matched {
                    py_raise_value(t212_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_empty_folder")))) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new()))), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()) })) {
            signal_return(v_bool(false));
        }
        let t216_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(v_bool(!py_truthy(&py_call(&py_builtin("any"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()))));
} }));
        match t216_result {
            Ok(()) => {}
            Err(t217_exc) => {
                let t217_exc = match t217_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t218_matched = false;
                if !t218_matched && py_exc_matches(&t217_exc, &py_builtin("OSError")) {
                    t218_matched = true;
                    py_current_exc_push(t217_exc.clone());
                    let t219_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t219_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t218_matched {
                    py_raise_value(t217_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("read_link")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new())))) {
            if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new())) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": リンク先を読めません（リンクではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
            }
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        let t221_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_file.os"), "os"), "readlink"), &vec![cell_load(&v_path, "path")], &Vec::new()));
} }));
        match t221_result {
            Ok(()) => {}
            Err(t222_exc) => {
                let t222_exc = match t222_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t223_matched = false;
                if !t223_matched && py_exc_matches(&t222_exc, &py_builtin("OSError")) {
                    t223_matched = true;
                    py_current_exc_push(t222_exc.clone());
                    cell_store(&v_error, t222_exc.clone());
                    let t224_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": リンク先を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t224_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t223_matched {
                    py_raise_value(t222_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t226_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, { let v_path = v_path.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t228_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t229_item) = py_iter_next(&t228_iter) else { break; };
        cell_store(&v_entry, t229_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(cell_load(&v_entry, "entry"));
        }
    }
    v_list(items)
} });
} }));
    match t226_result {
        Ok(()) => {}
        Err(t227_exc) => {
            let t227_exc = match t227_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t230_matched = false;
            if !t230_matched && py_exc_matches(&t227_exc, &py_builtin("OSError")) {
                t230_matched = true;
                py_current_exc_push(t227_exc.clone());
                cell_store(&v_error, t227_exc.clone());
                let t231_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t231_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t230_matched {
                py_raise_value(t227_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
        signal_return(v_none());
    }
    let t233_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_pick = v_pick.clone(); let v_best = v_best.clone(); let v_entries = v_entries.clone(); let v_pick_size = v_pick_size.clone(); let v_best_size = v_best_size.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("newest_file"), v_str("oldest_file")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("newest_file")))), move || py_builtin("max"), move || py_builtin("min")));
        cell_store(&v_best, py_call(&cell_load(&v_pick, "pick"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t235_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t235_pull = t235_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t236_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t236_item) = t236_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t236_item);
                return Some(py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"));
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
        signal_return(py_call(&py_builtin("min"), &vec![{ let v_entries = v_entries.clone(); let v_best = v_best.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t237_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t237_pull = t237_pull.clone(); let v_entries = v_entries.clone(); let v_best = v_best.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t238_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t238_item) = t238_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t238_item);
                if !(py_truthy(&v_bool(py_eq(&py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"), &cell_load(&v_best, "best"))))) { continue; }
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
} }], &Vec::new()));
    }
    cell_store(&v_pick_size, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("largest_file")))), move || py_builtin("max"), move || py_builtin("min")));
    cell_store(&v_best_size, py_call(&cell_load(&v_pick_size, "pick_size"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t239_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t239_pull = t239_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t240_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t240_item) = t240_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t240_item);
                return Some(py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size"));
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
    signal_return(py_call(&py_builtin("min"), &vec![{ let v_entries = v_entries.clone(); let v_best_size = v_best_size.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t241_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t241_pull = t241_pull.clone(); let v_entries = v_entries.clone(); let v_best_size = v_best_size.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t242_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t242_item) = t242_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t242_item);
                if !(py_truthy(&v_bool(py_eq(&py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size"), &cell_load(&v_best_size, "best_size"))))) { continue; }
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
} }], &Vec::new()));
} }));
    match t233_result {
        Ok(()) => {}
        Err(t234_exc) => {
            let t234_exc = match t234_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t243_matched = false;
            if !t243_matched && py_exc_matches(&t234_exc, &py_builtin("OSError")) {
                t243_matched = true;
                py_current_exc_push(t234_exc.clone());
                cell_store(&v_error, t234_exc.clone());
                let t244_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t244_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t243_matched {
                py_raise_value(t234_exc);
            }
        }
    }
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_file._FileMixin", t245_class);
}
