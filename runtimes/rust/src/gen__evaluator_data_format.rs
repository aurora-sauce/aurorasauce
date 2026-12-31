// 📌 生成コード: src/asl/_evaluator_data_format.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_data_format() {
    g_set("_evaluator_data_format.datetime", py_module_of("datetime"));
    g_set("_evaluator_data_format.json", py_module_of("json"));
    g_set("_evaluator_data_format.math", py_module_of("math"));
    g_set("_evaluator_data_format.re", py_module_of("re"));
    g_set("_evaluator_data_format.tomllib", py_module_of("tomllib"));
    g_set("_evaluator_data_format.quote_plus", py_attr(&py_module_of("urllib.parse"), "quote_plus"));
    g_set("_evaluator_data_format.unquote_plus", py_attr(&py_module_of("urllib.parse"), "unquote_plus"));
    g_set("_evaluator_data_format._TEXT_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"));
    g_set("_evaluator_data_format.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_data_format._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t442_class = py_make_class("_DataFormatMixin", vec![], vec![("_data_format_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_data_format_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_body = cell(v_unbound());
let v_chosen = cell(v_unbound());
let v_converted = cell(v_unbound());
let v_converted_ini = cell(v_unbound());
let v_converted_kv = cell(v_unbound());
let v_converted_pair_map = cell(v_unbound());
let v_converted_pairs = cell(v_unbound());
let v_converted_sections = cell(v_unbound());
let v_converted_toml = cell(v_unbound());
let v_converted_toml_map = cell(v_unbound());
let v_delimiter = cell(v_unbound());
let v_dumped = cell(v_unbound());
let v_end = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_extracted = cell(v_unbound());
let v_fields = cell(v_unbound());
let v_flat_pairs = cell(v_unbound());
let v_flat_toml = cell(v_unbound());
let v_header = cell(v_unbound());
let v_indent = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_key_counts = cell(v_unbound());
let v_keys = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_pair_rows = cell(v_unbound());
let v_parsed = cell(v_unbound());
let v_parsed_ini = cell(v_unbound());
let v_parsed_ini_map = cell(v_unbound());
let v_parsed_kv = cell(v_unbound());
let v_parsed_pair_map = cell(v_unbound());
let v_parsed_pairs = cell(v_unbound());
let v_parsed_qs = cell(v_unbound());
let v_parsed_rows = cell(v_unbound());
let v_parsed_sections = cell(v_unbound());
let v_parsed_toml = cell(v_unbound());
let v_parsed_toml_map = cell(v_unbound());
let v_parsed_value = cell(v_unbound());
let v_records = cell(v_unbound());
let v_rows = cell(v_unbound());
let v_section = cell(v_unbound());
let v_section_records = cell(v_unbound());
let v_section_rows = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_sorted_toml = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_table_rows = cell(v_unbound());
let v_target = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_base = v_base.clone(); let v_body = v_body.clone(); let v_chosen = v_chosen.clone(); let v_converted = v_converted.clone(); let v_converted_ini = v_converted_ini.clone(); let v_converted_kv = v_converted_kv.clone(); let v_converted_pair_map = v_converted_pair_map.clone(); let v_converted_pairs = v_converted_pairs.clone(); let v_converted_sections = v_converted_sections.clone(); let v_converted_toml = v_converted_toml.clone(); let v_converted_toml_map = v_converted_toml_map.clone(); let v_delimiter = v_delimiter.clone(); let v_dumped = v_dumped.clone(); let v_end = v_end.clone(); let v_entries = v_entries.clone(); let v_extra = v_extra.clone(); let v_extracted = v_extracted.clone(); let v_fields = v_fields.clone(); let v_flat_pairs = v_flat_pairs.clone(); let v_flat_toml = v_flat_toml.clone(); let v_header = v_header.clone(); let v_indent = v_indent.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_key_counts = v_key_counts.clone(); let v_keys = v_keys.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_name = v_name.clone(); let v_pair_rows = v_pair_rows.clone(); let v_parsed = v_parsed.clone(); let v_parsed_ini = v_parsed_ini.clone(); let v_parsed_ini_map = v_parsed_ini_map.clone(); let v_parsed_kv = v_parsed_kv.clone(); let v_parsed_pair_map = v_parsed_pair_map.clone(); let v_parsed_pairs = v_parsed_pairs.clone(); let v_parsed_qs = v_parsed_qs.clone(); let v_parsed_rows = v_parsed_rows.clone(); let v_parsed_sections = v_parsed_sections.clone(); let v_parsed_toml = v_parsed_toml.clone(); let v_parsed_toml_map = v_parsed_toml_map.clone(); let v_parsed_value = v_parsed_value.clone(); let v_records = v_records.clone(); let v_rows = v_rows.clone(); let v_section = v_section.clone(); let v_section_records = v_section_records.clone(); let v_section_rows = v_section_rows.clone(); let v_segment = v_segment.clone(); let v_self = v_self.clone(); let v_sizes = v_sizes.clone(); let v_sorted_toml = v_sorted_toml.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_table_rows = v_table_rows.clone(); let v_target = v_target.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_toml"), v_str("query_string_to_toml"), v_str("query_string_values"), v_str("key_values_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_flat_pairs, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_toml"), v_str("key_values_values")]), &cell_load(&v_name, "name")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("query_string_values"), v_str("key_values_values")]), &cell_load(&v_name, "name")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_flat_pairs, "flat_pairs"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![py_call(&py_builtin("dict"), &vec![cell_load(&v_flat_pairs, "flat_pairs")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_to_key_values"), v_str("toml_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_flat_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        let t3_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_flat_toml, "flat_toml"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
            let t6_unpack = py_unpack(&t5_item, 2);
            cell_store(&v_key, t6_unpack[0].clone());
            cell_store(&v_value, t6_unpack[1].clone());
            let t7_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))], &Vec::new()));
    }
} });
            if t7_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_key_values")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![cell_load(&v_flat_toml, "flat_toml"), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![cell_load(&v_flat_toml, "flat_toml"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_section_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_section, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_ini, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_parsed_ini, "parsed_ini"), &cell_load(&v_section, "section"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ini_section_values のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&py_subscript(&cell_load(&v_parsed_ini, "parsed_ini"), &cell_load(&v_section, "section")), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_section_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_section, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_parsed_toml, "parsed_toml"), "get"), &vec![cell_load(&v_section, "section")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entries, "entries"), py_builtin("dict")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_section_values の表 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_entries, "entries"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_json_lines"), v_str("middle_third_json_lines"), v_str("last_third_json_lines"), v_str("reverse_sort_range_json_lines"), v_str("adjacent_json_line_length_differences")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_dumped, { let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t8_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t9_item) = py_iter_next(&t8_iter) else { break; };
        cell_store(&v_item, t9_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_json_line_length_differences")))) {
            signal_return({ let v_dumped = v_dumped.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t10_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_dumped, "dumped"), py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t11_item) = py_iter_next(&t10_iter) else { break; };
        let t12_unpack = py_unpack(&t11_item, 2);
        cell_store(&v_left, t12_unpack[0].clone());
        cell_store(&v_right, t12_unpack[1].clone());
        items.push(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_right, "right")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_left, "left")], &Vec::new()))], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_json_lines")))) {
            cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
            cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))], &Vec::new()));
            }
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
            }
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_dumped, "dumped")], &Vec::new())))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（件は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_dumped, "dumped")], &Vec::new()), 0, ""), " 件です）"]))], &Vec::new()));
            }
            cell_store(&v_segment, py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))])));
            cell_store(&v_chosen, py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
        } else {
            let t13_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_dumped, "dumped")], &Vec::new()), v_int(3)], &Vec::new()), 2);
            cell_store(&v_base, t13_unpack[0].clone());
            cell_store(&v_extra, t13_unpack[1].clone());
            cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t14_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new()));
    loop {
        let Some(t15_item) = py_iter_next(&t14_iter) else { break; };
        cell_store(&v_index, t15_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
            cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
            cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_third_json_lines"), v_str("middle_third_json_lines"), v_str("last_third_json_lines")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
            cell_store(&v_chosen, py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_chosen = v_chosen.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_chosen, "chosen")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t16_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t16_pull = t16_pull.clone(); let v_chosen = v_chosen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t17_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t17_item) = t17_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t17_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_row, "row"), 0, ""), "\n"])));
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ini_to_markdown_table"), v_str("toml_to_markdown_table"), v_str("toml_to_json_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_sections, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_markdown_table")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }));
        cell_store(&v_section_rows, v_list(vec![v_list(vec![v_str("section"), v_str("key"), v_str("value")])]));
        cell_store(&v_section_records, v_list(vec![]));
        let t18_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_sections, "parsed_sections"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t20_item) = py_iter_next(&t18_iter) else { break; };
            let t21_unpack = py_unpack(&t20_item, 2);
            cell_store(&v_section, t21_unpack[0].clone());
            cell_store(&v_entries, t21_unpack[1].clone());
            let t22_code = py_run_loop_body({ let v_entries = v_entries.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_section = v_section.clone(); let v_section_rows = v_section_rows.clone(); let v_section_records = v_section_records.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entries, "entries"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は表（辞書）で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
        let _ = py_call(&py_attr(&cell_load(&v_section_rows, "section_rows"), "append"), &vec![v_list(vec![cell_load(&v_section, "section"), v_str(""), v_str("")])], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_section_records, "section_records"), "append"), &vec![py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), v_str("")), (Some(v_str("value")), v_str(""))])], &Vec::new());
    }
    let t23_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_entries, "entries"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t25_item) = py_iter_next(&t23_iter) else { break; };
        let t26_unpack = py_unpack(&t25_item, 2);
        cell_store(&v_key, t26_unpack[0].clone());
        cell_store(&v_value, t26_unpack[1].clone());
        let t27_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_section_rows = v_section_rows.clone(); let v_section_records = v_section_records.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_section_rows, "section_rows"), "append"), &vec![v_list(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), cell_load(&v_value, "value")])], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_section_records, "section_records"), "append"), &vec![py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))])], &Vec::new());
} });
        if t27_code == 1 { break; }
    }
} });
            if t22_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_json_lines")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_section_records = v_section_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_section_records, "section_records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t28_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t28_pull = t28_pull.clone(); let v_section_records = v_section_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t29_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t29_item) = t29_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t29_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_record, "record"), cell_load(&v_line, "line")], &Vec::new()), 0, ""), "\n"])));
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_section_rows, "section_rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("markdown_table_to_ini"), v_str("markdown_table_to_toml")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_table_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0)), &v_list(vec![v_str("section"), v_str("key"), v_str("value")]))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しは section,key,value で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_converted_sections, py_dict_literal(vec![]));
        let t30_iter = py_iterate(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t32_item) = py_iter_next(&t30_iter) else { break; };
            let t33_unpack = py_unpack(&t32_item, 3);
            cell_store(&v_section, t33_unpack[0].clone());
            cell_store(&v_key, t33_unpack[1].clone());
            cell_store(&v_value, t33_unpack[2].clone());
            let t34_code = py_run_loop_body({ let v_self = v_self.clone(); let v_section = v_section.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_entries = v_entries.clone(); let v_converted_sections = v_converted_sections.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_ini_section"), &vec![cell_load(&v_section, "section")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_converted_sections, "converted_sections"), "setdefault"), &vec![cell_load(&v_section, "section"), py_dict_literal(vec![])], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        if py_truthy(&cell_load(&v_value, "value")) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーが空の行は値も空にしてください"]))], &Vec::new()));
        }
        signal_continue();
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t34_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_ini")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_ini"), &vec![cell_load(&v_converted_sections, "converted_sections"), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![cell_load(&v_converted_sections, "converted_sections"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_markdown_table"), v_str("query_string_to_markdown_table")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_pair_map, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_values_to_markdown_table")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }));
        cell_store(&v_pair_rows, v_list(vec![v_list(vec![v_str("key"), v_str("value")])]));
        let _ = py_call(&py_attr(&cell_load(&v_pair_rows, "pair_rows"), "extend"), &vec![{ let v_parsed_pair_map = v_parsed_pair_map.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_pair_map, "parsed_pair_map"), "items"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t35_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t35_pull = t35_pull.clone(); let v_parsed_pair_map = v_parsed_pair_map.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t36_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t36_item) = t36_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t37_unpack = py_unpack(&t36_item, 2);
                cell_store(&v_key, t37_unpack[0].clone());
                cell_store(&v_value, t37_unpack[1].clone());
                return Some(v_list(vec![cell_load(&v_key, "key"), cell_load(&v_value, "value")]));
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
} }], &Vec::new());
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_pair_rows, "pair_rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("markdown_table_to_key_values"), v_str("markdown_table_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_table_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0)), &v_list(vec![v_str("key"), v_str("value")]))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しは key,value で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_converted_pair_map, py_dict_literal(vec![]));
        let t38_iter = py_iterate(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t40_item) = py_iter_next(&t38_iter) else { break; };
            let t41_unpack = py_unpack(&t40_item, 2);
            cell_store(&v_key, t41_unpack[0].clone());
            cell_store(&v_value, t41_unpack[1].clone());
            let t42_code = py_run_loop_body({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_converted_pair_map = v_converted_pair_map.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_key_values")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
        }
    } else {
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t43_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t43_pull = t43_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t44_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t44_item) = t44_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t44_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは空や書けない文字にできません"]))], &Vec::new()));
        }
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_converted_pair_map, "converted_pair_map"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_converted_pair_map, "converted_pair_map"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t42_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_key_values")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![cell_load(&v_converted_pair_map, "converted_pair_map"), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![cell_load(&v_converted_pair_map, "converted_pair_map"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_toml")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_converted_toml_map, py_dict_literal(vec![]));
        let t45_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new())], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t47_item) = py_iter_next(&t45_iter) else { break; };
            let t48_unpack = py_unpack(&t47_item, 2);
            cell_store(&v_index, t48_unpack[0].clone());
            cell_store(&v_item, t48_unpack[1].clone());
            let t49_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_entries = v_entries.clone(); let v_converted_toml_map = v_converted_toml_map.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()))), { let v_item = v_item.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("set"), &vec![cell_load(&v_item, "item")], &Vec::new()), &py_set_literal(vec![v_str("section"), v_str("key"), v_str("value")])))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は section・key・value の辞書で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_section, py_subscript(&cell_load(&v_item, "item"), &v_str("section")));
    cell_store(&v_key, py_subscript(&cell_load(&v_item, "item"), &v_str("key")));
    cell_store(&v_value, py_subscript(&cell_load(&v_item, "item"), &v_str("value")));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_section, "section"), py_builtin("str")], &Vec::new()))), { let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目の section・key は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_section, "section"))), { let v_section = v_section.clone(); let v_key = v_key.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_section = v_section.clone(); let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_bin_op("+", &cell_load(&v_section, "section"), &cell_load(&v_key, "key"))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t50_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t50_pull = t50_pull.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t51_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t51_item) = t51_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t51_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目の section・key は空や書けない文字にできません"]))], &Vec::new()));
    }
    cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_converted_toml_map, "converted_toml_map"), "setdefault"), &vec![cell_load(&v_section, "section"), py_dict_literal(vec![])], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_value, "value"), &v_str(""))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml のキーが空の件は値も空の文字列にしてください"]))], &Vec::new()));
        }
        signal_continue();
    }
    if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(py_is(&cell_load(&v_value, "value"), &v_none())) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t49_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![cell_load(&v_converted_toml_map, "converted_toml_map"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_section_keys")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_section, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_ini_map, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_parsed_ini_map, "parsed_ini_map"), &cell_load(&v_section, "section"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ini_section_keys のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&py_subscript(&cell_load(&v_parsed_ini_map, "parsed_ini_map"), &cell_load(&v_section, "section")), "keys"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_key_counts"), v_str("count_toml_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_toml_map, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_key_counts, { let v_parsed_toml_map = v_parsed_toml_map.clone(); {
    let v_entries = cell(v_unbound());
    let v_section = cell(v_unbound());
    let result = v_dict();
    let t52_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_toml_map, "parsed_toml_map"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t53_item) = py_iter_next(&t52_iter) else { break; };
        let t54_unpack = py_unpack(&t53_item, 2);
        cell_store(&v_section, t54_unpack[0].clone());
        cell_store(&v_entries, t54_unpack[1].clone());
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entries, "entries"), py_builtin("dict")], &Vec::new())) {
            py_dict_set(&result, &cell_load(&v_section, "section"), &py_call(&py_builtin("len"), &vec![cell_load(&v_entries, "entries")], &Vec::new()));
        }
    }
    result
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_key_counts")))) {
            signal_return(cell_load(&v_key_counts, "key_counts"));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![py_call(&py_attr(&cell_load(&v_key_counts, "key_counts"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_json_lines"), v_str("query_string_to_json_lines"), v_str("query_string_keys"), v_str("key_values_keys"), v_str("count_query_string_pairs"), v_str("count_key_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_pairs, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_json_lines"), v_str("key_values_keys"), v_str("count_key_values")]), &cell_load(&v_name, "name")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("query_string_keys"), v_str("key_values_keys")]), &cell_load(&v_name, "name")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_parsed_pairs, "parsed_pairs"), "keys"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_query_string_pairs"), v_str("count_key_values")]), &cell_load(&v_name, "name")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_parsed_pairs, "parsed_pairs")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_parsed_pairs = v_parsed_pairs.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&{ let v_parsed_pairs = v_parsed_pairs.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_pairs, "parsed_pairs"), "items"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t55_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t55_pull = t55_pull.clone(); let v_parsed_pairs = v_parsed_pairs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t56_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t56_item) = t56_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t57_unpack = py_unpack(&t56_item, 2);
                cell_store(&v_key, t57_unpack[0].clone());
                cell_store(&v_value, t57_unpack[1].clone());
                return Some(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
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
} }));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t58_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t58_pull = t58_pull.clone(); let v_parsed_pairs = v_parsed_pairs.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t59_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t59_item) = t59_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t59_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_record, "record"), cell_load(&v_line, "line")], &Vec::new()), 0, ""), "\n"])));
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("json_lines_to_key_values"), v_str("json_lines_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_converted_pairs, py_dict_literal(vec![]));
        let t60_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new())], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t62_item) = py_iter_next(&t60_iter) else { break; };
            let t63_unpack = py_unpack(&t62_item, 2);
            cell_store(&v_index, t63_unpack[0].clone());
            cell_store(&v_item, t63_unpack[1].clone());
            let t64_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_converted_pairs = v_converted_pairs.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()))), { let v_item = v_item.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("set"), &vec![cell_load(&v_item, "item")], &Vec::new()), &py_set_literal(vec![v_str("key"), v_str("value")])))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目はkey・value の辞書で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_key, py_subscript(&cell_load(&v_item, "item"), &v_str("key")));
    cell_store(&v_value, py_subscript(&cell_load(&v_item, "item"), &v_str("value")));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new()))), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目のkey・value は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_key_values")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_value, "value"), &py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))], &Vec::new()));
        }
    } else {
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t65_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t65_pull = t65_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t66_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t66_item) = t66_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t66_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは空や書けない文字にできません"]))], &Vec::new()));
        }
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_converted_pairs, "converted_pairs"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_converted_pairs, "converted_pairs"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t64_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_key_values")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![cell_load(&v_converted_pairs, "converted_pairs"), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![cell_load(&v_converted_pairs, "converted_pairs"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_to_csv"), v_str("csv_to_toml")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_csv")))) {
            cell_store(&v_parsed_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_fields, v_list(vec![v_list(vec![v_str("section"), v_str("key"), v_str("value")])]));
            let t67_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_toml, "parsed_toml"), "items"), &Vec::new(), &Vec::new()));
            loop {
                let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
                let t70_unpack = py_unpack(&t69_item, 2);
                cell_store(&v_section, t70_unpack[0].clone());
                cell_store(&v_entries, t70_unpack[1].clone());
                let t71_code = py_run_loop_body({ let v_entries = v_entries.clone(); let v_line = v_line.clone(); let v_section = v_section.clone(); let v_fields = v_fields.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entries, "entries"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_csv の '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は表（辞書）で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
        let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "append"), &vec![v_list(vec![cell_load(&v_section, "section"), v_str(""), v_str("")])], &Vec::new());
    }
    let t72_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_entries, "entries"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t74_item) = py_iter_next(&t72_iter) else { break; };
        let t75_unpack = py_unpack(&t74_item, 2);
        cell_store(&v_key, t75_unpack[0].clone());
        cell_store(&v_value, t75_unpack[1].clone());
        let t76_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_fields = v_fields.clone(); let v_self = v_self.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_csv のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "append"), &vec![v_list(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_field"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_fields, "fields")], &Vec::new()), &v_int(1)), v_int(3)], &Vec::new())])], &Vec::new());
} });
        if t76_code == 1 { break; }
    }
} });
                if t71_code == 1 { break; }
            }
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        cell_store(&v_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t77_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    loop {
        let Some(t78_item) = py_iter_next(&t77_iter) else { break; };
        let t79_unpack = py_unpack(&t78_item, 2);
        cell_store(&v_row, t79_unpack[0].clone());
        cell_store(&v__, t79_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_rows = v_rows.clone(); move || v_bool((!py_eq(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_list(vec![v_str("section"), v_str("key"), v_str("value")])))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml の見出しはsection,key,value で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_converted_toml, py_dict_literal(vec![]));
        let t80_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t82_item) = py_iter_next(&t80_iter) else { break; };
            let t83_unpack = py_unpack(&t82_item, 3);
            cell_store(&v_section, t83_unpack[0].clone());
            cell_store(&v_key, t83_unpack[1].clone());
            cell_store(&v_value, t83_unpack[2].clone());
            let t84_code = py_run_loop_body({ let v_self = v_self.clone(); let v_section = v_section.clone(); let v_line = v_line.clone(); let v_entries = v_entries.clone(); let v_converted_toml = v_converted_toml.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_ini_section"), &vec![cell_load(&v_section, "section")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_converted_toml, "converted_toml"), "setdefault"), &vec![cell_load(&v_section, "section"), py_dict_literal(vec![])], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        if py_truthy(&cell_load(&v_value, "value")) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のキーが空の行は値も空にしてください"]))], &Vec::new()));
        }
        signal_continue();
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t84_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![cell_load(&v_converted_toml, "converted_toml"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_section_keys")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_section, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_parsed_toml, "parsed_toml"), "get"), &vec![cell_load(&v_section, "section")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entries, "entries"), py_builtin("dict")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_section_keys の表 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_entries, "entries"), "keys"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_values のキーは空にできません"]))], &Vec::new()));
        }
        cell_store(&v_extracted, v_list(vec![]));
        let t85_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new())], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t87_item) = py_iter_next(&t85_iter) else { break; };
            let t88_unpack = py_unpack(&t87_item, 2);
            cell_store(&v_index, t88_unpack[0].clone());
            cell_store(&v_item, t88_unpack[1].clone());
            let t89_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_extracted = v_extracted.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_values の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は辞書で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_values の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目にキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' はありません"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_extracted, "extracted"), "append"), &vec![py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))], &Vec::new());
} });
            if t89_code == 1 { break; }
        }
        signal_return(cell_load(&v_extracted, "extracted"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_toml_sections")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t90_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t90_pull = t90_pull.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t91_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t91_item) = t91_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t91_item);
                if !(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new()))) { continue; }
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_csv"), v_str("csv_to_key_values"), v_str("query_string_to_csv"), v_str("csv_to_query_string"), v_str("count_csv_columns")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_csv_columns")))) {
            cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
            signal_return(py_cond(py_truthy(&cell_load(&v_rows, "rows")), { let v_rows = v_rows.clone(); move || py_call(&py_builtin("len"), &vec![py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))], &Vec::new()) }, move || v_int(0)));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_csv"), v_str("query_string_to_csv")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_parsed, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_values_to_csv")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }));
            cell_store(&v_fields, v_list(vec![v_list(vec![v_str("key"), v_str("value")])]));
            let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "extend"), &vec![{ let v_parsed = v_parsed.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_parsed, "parsed"), "items"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t92_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t92_pull = t92_pull.clone(); let v_parsed = v_parsed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t93_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t93_item) = t93_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t94_unpack = py_unpack(&t93_item, 2);
                cell_store(&v_key, t94_unpack[0].clone());
                cell_store(&v_value, t94_unpack[1].clone());
                return Some(v_list(vec![cell_load(&v_key, "key"), cell_load(&v_value, "value")]));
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
} }], &Vec::new());
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        cell_store(&v_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t95_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    loop {
        let Some(t96_item) = py_iter_next(&t95_iter) else { break; };
        let t97_unpack = py_unpack(&t96_item, 2);
        cell_store(&v_row, t97_unpack[0].clone());
        cell_store(&v__, t97_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_rows = v_rows.clone(); move || v_bool((!py_eq(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_list(vec![v_str("key"), v_str("value")])))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しはkey,value で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_converted_kv, py_dict_literal(vec![]));
        let t98_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t100_item) = py_iter_next(&t98_iter) else { break; };
            let t101_unpack = py_unpack(&t100_item, 2);
            cell_store(&v_key, t101_unpack[0].clone());
            cell_store(&v_value, t101_unpack[1].clone());
            let t102_code = py_run_loop_body({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_value = v_value.clone(); let v_converted_kv = v_converted_kv.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_key_values")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_value, "value"), &py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))], &Vec::new()));
        }
    } else {
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t103_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t103_pull = t103_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t104_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t104_item) = t104_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t104_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_query_string のキーは空や書けない文字にできません"]))], &Vec::new()));
        }
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_converted_kv, "converted_kv"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_converted_kv, "converted_kv"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t102_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_key_values")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![cell_load(&v_converted_kv, "converted_kv"), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![cell_load(&v_converted_kv, "converted_kv"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_json_lines")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_records, v_list(vec![]));
        let t105_iter = py_iterate(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t107_item) = py_iter_next(&t105_iter) else { break; };
            let t108_unpack = py_unpack(&t107_item, 2);
            cell_store(&v_section, t108_unpack[0].clone());
            cell_store(&v_entries, t108_unpack[1].clone());
            let t109_code = py_run_loop_body({ let v_entries = v_entries.clone(); let v_records = v_records.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
        let _ = py_call(&py_attr(&cell_load(&v_records, "records"), "append"), &vec![py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), v_str("")), (Some(v_str("value")), v_str(""))])], &Vec::new());
    }
    let t110_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_entries, "entries"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t112_item) = py_iter_next(&t110_iter) else { break; };
        let t113_unpack = py_unpack(&t112_item, 2);
        cell_store(&v_key, t113_unpack[0].clone());
        cell_store(&v_value, t113_unpack[1].clone());
        let t114_code = py_run_loop_body({ let v_records = v_records.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_records, "records"), "append"), &vec![py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))])], &Vec::new());
} });
        if t114_code == 1 { break; }
    }
} });
            if t109_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_records, "records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t115_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t115_pull = t115_pull.clone(); let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t116_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t116_item) = t116_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t116_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_record, "record"), cell_load(&v_line, "line")], &Vec::new()), 0, ""), "\n"])));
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_ini")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_converted_ini, py_dict_literal(vec![]));
        let t117_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_items, "items")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t119_item) = py_iter_next(&t117_iter) else { break; };
            let t120_unpack = py_unpack(&t119_item, 2);
            cell_store(&v_index, t120_unpack[0].clone());
            cell_store(&v_item, t120_unpack[1].clone());
            let t121_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_entries = v_entries.clone(); let v_converted_ini = v_converted_ini.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()))), { let v_item = v_item.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("set"), &vec![cell_load(&v_item, "item")], &Vec::new()), &py_set_literal(vec![v_str("section"), v_str("key"), v_str("value")])))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は section・key・value の辞書で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_section, py_subscript(&cell_load(&v_item, "item"), &v_str("section")));
    cell_store(&v_key, py_subscript(&cell_load(&v_item, "item"), &v_str("key")));
    cell_store(&v_value, py_subscript(&cell_load(&v_item, "item"), &v_str("value")));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), cell_load(&v_value, "value")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t122_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t122_pull = t122_pull.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t123_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t123_item) = t123_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t123_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_part, "part"), py_builtin("str")], &Vec::new()));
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
} }], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目の section・key・value は文字列で書いてください"]))], &Vec::new()));
    }
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_section, "section"), py_builtin("str")], &Vec::new())), &v_none());
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())), &v_none());
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())), &v_none());
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_ini_section"), &vec![cell_load(&v_section, "section")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_converted_ini, "converted_ini"), "setdefault"), &vec![cell_load(&v_section, "section"), py_dict_literal(vec![])], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        if py_truthy(&cell_load(&v_value, "value")) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のキーが空の件は値も空にしてください"]))], &Vec::new()));
        }
        signal_continue();
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_value, "value"), &py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t121_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_ini"), &vec![cell_load(&v_converted_ini, "converted_ini"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_keys")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_keys, v_list(vec![]));
        let t124_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new())], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t126_item) = py_iter_next(&t124_iter) else { break; };
            let t127_unpack = py_unpack(&t126_item, 2);
            cell_store(&v_index, t127_unpack[0].clone());
            cell_store(&v_item, t127_unpack[1].clone());
            let t128_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_keys の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は辞書で書いてください"]))], &Vec::new()));
    }
    let t129_iter = py_iterate(&cell_load(&v_item, "item"));
    loop {
        let Some(t131_item) = py_iter_next(&t129_iter) else { break; };
        cell_store(&v_key, t131_item);
        let t132_code = py_run_loop_body({ let v_key = v_key.clone(); let v_keys = v_keys.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_keys, "keys"), &cell_load(&v_key, "key"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_keys, "keys"), "append"), &vec![cell_load(&v_key, "key")], &Vec::new());
    }
} });
        if t132_code == 1 { break; }
    }
} });
            if t128_code == 1 { break; }
        }
        signal_return(cell_load(&v_keys, "keys"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("markdown_table_header"), v_str("count_markdown_table_columns")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_header, py_subscript(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), &v_int(0)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_header")))) {
            signal_return(cell_load(&v_header, "header"));
        }
        signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_header, "header")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_ini_sections")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_toml_keys"), v_str("toml_sections")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_toml_keys")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_parsed_toml, "parsed_toml")], &Vec::new()));
        }
        signal_return({ let v_parsed_toml = v_parsed_toml.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t133_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_toml, "parsed_toml"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t134_item) = py_iter_next(&t133_iter) else { break; };
        let t135_unpack = py_unpack(&t134_item, 2);
        cell_store(&v_key, t135_unpack[0].clone());
        cell_store(&v_value, t135_unpack[1].clone());
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_json_lines"), v_str("json_lines_to_csv"), v_str("ini_to_csv"), v_str("csv_to_ini")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_json_lines")))) {
            cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
            cell_store(&v_records, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_records"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line")], &Vec::new()));
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_records, "records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t136_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t136_pull = t136_pull.clone(); let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t137_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t137_item) = t137_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t137_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_record, "record"), cell_load(&v_line, "line")], &Vec::new()), 0, ""), "\n"])));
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_csv")))) {
            cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
                signal_return(v_str(""));
            }
            if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t138_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t138_pull = t138_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t139_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t139_item) = t139_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t139_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()));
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
                signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_csv_records_text"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
            }
            if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t140_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t140_pull = t140_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t141_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t141_item) = t141_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t141_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new()));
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
                signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_csv_text"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
            }
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_csv の要素は辞書だけかリストだけにそろえてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_csv")))) {
            cell_store(&v_parsed_ini, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_fields, v_list(vec![v_list(vec![v_str("section"), v_str("key"), v_str("value")])]));
            let t142_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_ini, "parsed_ini"), "items"), &Vec::new(), &Vec::new()));
            loop {
                let Some(t144_item) = py_iter_next(&t142_iter) else { break; };
                let t145_unpack = py_unpack(&t144_item, 2);
                cell_store(&v_section, t145_unpack[0].clone());
                cell_store(&v_entries, t145_unpack[1].clone());
                let t146_code = py_run_loop_body({ let v_entries = v_entries.clone(); let v_fields = v_fields.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
        let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "append"), &vec![v_list(vec![cell_load(&v_section, "section"), v_str(""), v_str("")])], &Vec::new());
    }
    let t147_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_entries, "entries"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t149_item) = py_iter_next(&t147_iter) else { break; };
        let t150_unpack = py_unpack(&t149_item, 2);
        cell_store(&v_key, t150_unpack[0].clone());
        cell_store(&v_value, t150_unpack[1].clone());
        let t151_code = py_run_loop_body({ let v_fields = v_fields.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "append"), &vec![v_list(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), cell_load(&v_value, "value")])], &Vec::new());
} });
        if t151_code == 1 { break; }
    }
} });
                if t146_code == 1 { break; }
            }
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
        }
        cell_store(&v_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t152_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    loop {
        let Some(t153_item) = py_iter_next(&t152_iter) else { break; };
        let t154_unpack = py_unpack(&t153_item, 2);
        cell_store(&v_row, t154_unpack[0].clone());
        cell_store(&v__, t154_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_rows = v_rows.clone(); move || v_bool((!py_eq(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_list(vec![v_str("section"), v_str("key"), v_str("value")])))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini の見出しはsection,key,value で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_converted, py_dict_literal(vec![]));
        let t155_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t157_item) = py_iter_next(&t155_iter) else { break; };
            let t158_unpack = py_unpack(&t157_item, 3);
            cell_store(&v_section, t158_unpack[0].clone());
            cell_store(&v_key, t158_unpack[1].clone());
            cell_store(&v_value, t158_unpack[2].clone());
            let t159_code = py_run_loop_body({ let v_self = v_self.clone(); let v_section = v_section.clone(); let v_line = v_line.clone(); let v_entries = v_entries.clone(); let v_converted = v_converted.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_ini_section"), &vec![cell_load(&v_section, "section")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_converted, "converted"), "setdefault"), &vec![cell_load(&v_section, "section"), py_dict_literal(vec![])], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        if py_truthy(&cell_load(&v_value, "value")) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のキーが空の行は値も空にしてください"]))], &Vec::new()));
        }
        signal_continue();
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_value, "value"), &py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
            if t159_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_ini"), &vec![cell_load(&v_converted, "converted"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_json_lines")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_table_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_records, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_records"), &vec![{ let v_table_rows = v_table_rows.clone(); {
    let v_number = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t160_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_table_rows, "table_rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t161_item) = py_iter_next(&t160_iter) else { break; };
        let t162_unpack = py_unpack(&t161_item, 2);
        cell_store(&v_number, t162_unpack[0].clone());
        cell_store(&v_row, t162_unpack[1].clone());
        items.push(v_tuple(vec![cell_load(&v_row, "row"), cell_load(&v_number, "number")]));
    }
    v_list(items)
} }, cell_load(&v_line, "line")], &py_kwargs(vec![(Some("label"), v_str("Markdown 表"))])));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_records, "records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t163_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t163_pull = t163_pull.clone(); let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t164_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t164_item) = t164_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t164_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_record, "record"), cell_load(&v_line, "line")], &Vec::new()), 0, ""), "\n"])));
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_markdown_table")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t165_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t165_pull = t165_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t166_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t166_item) = t166_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t166_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_records_to_markdown_table"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
        }
        if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t167_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t167_pull = t167_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t168_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t168_item) = t168_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t168_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new()));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_markdown_table の要素は辞書だけかリストだけにそろえてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_json_lines"), v_str("count_json_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_json_lines")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("reversed"), &vec![cell_load(&v_items, "items")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t169_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t169_pull = t169_pull.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t170_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t170_item) = t170_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t170_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()), 0, ""), "\n"])));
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_key_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_kv, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![py_call(&py_builtin("dict"), &vec![py_call(&py_builtin("reversed"), &vec![py_call(&py_attr(&cell_load(&v_parsed_kv, "parsed_kv"), "items"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_query_string")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_qs, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![py_call(&py_builtin("dict"), &vec![py_call(&py_builtin("reversed"), &vec![py_call(&py_attr(&cell_load(&v_parsed_qs, "parsed_qs"), "items"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_ini_keys"), v_str("ini_key_counts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_ini, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_ini_keys")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_parsed_ini = v_parsed_ini.clone(); {
    let v_entries = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_ini, "parsed_ini"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t171_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entries = v_entries.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t171_pull = t171_pull.clone(); let v_parsed_ini = v_parsed_ini.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t172_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t172_item) = t172_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entries, t172_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_entries, "entries")], &Vec::new()));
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
        signal_return({ let v_parsed_ini = v_parsed_ini.clone(); {
    let v_entries = cell(v_unbound());
    let v_section = cell(v_unbound());
    let result = v_dict();
    let t173_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_ini, "parsed_ini"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t174_item) = py_iter_next(&t173_iter) else { break; };
        let t175_unpack = py_unpack(&t174_item, 2);
        cell_store(&v_section, t175_unpack[0].clone());
        cell_store(&v_entries, t175_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_section, "section"), &py_call(&py_builtin("len"), &vec![cell_load(&v_entries, "entries")], &Vec::new()));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_keys")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), "keys"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_toml")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_ini")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        let t176_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_toml, "parsed_toml"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t178_item) = py_iter_next(&t176_iter) else { break; };
            let t179_unpack = py_unpack(&t178_item, 2);
            cell_store(&v_section, t179_unpack[0].clone());
            cell_store(&v_entries, t179_unpack[1].clone());
            let t180_code = py_run_loop_body({ let v_entries = v_entries.clone(); let v_line = v_line.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entries, "entries"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_ini の '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は表（辞書）で書いてください"]))], &Vec::new()));
    }
    let t181_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_entries, "entries"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t183_item) = py_iter_next(&t181_iter) else { break; };
        let t184_unpack = py_unpack(&t183_item, 2);
        cell_store(&v_key, t184_unpack[0].clone());
        cell_store(&v_value, t184_unpack[1].clone());
        let t185_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))], &Vec::new()));
    }
} });
        if t185_code == 1 { break; }
    }
} });
            if t180_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_ini"), &vec![cell_load(&v_parsed_toml, "parsed_toml"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("query_string_to_key_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_qs, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        let t186_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_parsed_qs, "parsed_qs"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t188_item) = py_iter_next(&t186_iter) else { break; };
            let t189_unpack = py_unpack(&t188_item, 2);
            cell_store(&v_key, t189_unpack[0].clone());
            cell_store(&v_value, t189_unpack[1].clone());
            let t190_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_value, "value"), &py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": query_string_to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))], &Vec::new()));
    }
} });
            if t190_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![cell_load(&v_parsed_qs, "parsed_qs"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_values_to_query_string")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_key_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("format_json_lines"), v_str("sort_json_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_lines, { let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t191_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t192_item) = py_iter_next(&t191_iter) else { break; };
        cell_store(&v_item, t192_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_json_lines")))) {
            let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "sort"), &Vec::new(), &Vec::new());
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_lines = v_lines.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t193_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t193_pull = t193_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t194_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t194_item) = t194_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t194_item);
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("transpose_markdown_table"), v_str("reverse_markdown_table_rows"), v_str("count_markdown_table_rows")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_table_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_markdown_table_rows")))) {
            signal_return(py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_table_rows, "table_rows")], &Vec::new()), &v_int(1)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("transpose_markdown_table")))) {
            cell_store(&v_table_rows, { let v_table_rows = v_table_rows.clone(); {
    let v_column = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t195_iter = py_iterate(&py_call(&py_builtin("zip"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_table_rows, "table_rows"))]), &Vec::new()));
    loop {
        let Some(t196_item) = py_iter_next(&t195_iter) else { break; };
        cell_store(&v_column, t196_item);
        items.push(py_call(&py_builtin("list"), &vec![cell_load(&v_column, "column")], &Vec::new()));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_table_rows, v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0))), ArgPart::Star(py_call(&py_builtin("reversed"), &vec![py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new()))])));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_table_rows, "table_rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_csv_columns"), v_str("count_csv_rows")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t197_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    loop {
        let Some(t198_item) = py_iter_next(&t197_iter) else { break; };
        let t199_unpack = py_unpack(&t198_item, 2);
        cell_store(&v_row, t199_unpack[0].clone());
        cell_store(&v__, t199_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_csv_rows")))) {
            signal_return(py_call(&py_builtin("max"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parsed_rows, "parsed_rows")], &Vec::new()), &v_int(1)), v_int(0)], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parsed_rows, "parsed_rows")))) {
            signal_return(v_str(""));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![{ let v_parsed_rows = v_parsed_rows.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t200_iter = py_iterate(&cell_load(&v_parsed_rows, "parsed_rows"));
    loop {
        let Some(t201_item) = py_iter_next(&t200_iter) else { break; };
        cell_store(&v_row, t201_item);
        items.push(py_call(&py_builtin("list"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_row, "row")], &Vec::new())], &Vec::new()));
    }
    v_list(items)
} }, cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_sections")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), "keys"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_to_json"), v_str("query_string_to_json")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_indent, py_call(&py_attr(&cell_load(&v_self, "self"), "_json_indent"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_parsed_value, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_json")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_parsed_value, "parsed_value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("json_to_toml"), v_str("json_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは辞書の JSON だけです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_toml")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("format_toml"), v_str("sort_toml")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_toml")))) {
            cell_store(&v_sorted_toml, py_call(&py_attr(&cell_load(&v_self, "self"), "_sorted_data_value"), &vec![cell_load(&v_parsed_toml, "parsed_toml")], &Vec::new()));
            py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_sorted_toml, "sorted_toml"), py_builtin("dict")], &Vec::new())), &v_none());
            cell_store(&v_parsed_toml, cell_load(&v_sorted_toml, "sorted_toml"));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![cell_load(&v_parsed_toml, "parsed_toml"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_json")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_indent, py_call(&py_attr(&cell_load(&v_self, "self"), "_json_indent"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_table_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_records, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_records"), &vec![{ let v_table_rows = v_table_rows.clone(); {
    let v_number = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t202_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_table_rows, "table_rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t203_item) = py_iter_next(&t202_iter) else { break; };
        let t204_unpack = py_unpack(&t203_item, 2);
        cell_store(&v_number, t204_unpack[0].clone());
        cell_store(&v_row, t204_unpack[1].clone());
        items.push(v_tuple(vec![cell_load(&v_row, "row"), cell_load(&v_number, "number")]));
    }
    v_list(items)
} }, cell_load(&v_line, "line")], &py_kwargs(vec![(Some("label"), v_str("Markdown 表"))])));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_records, "records"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_markdown_table")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_markdown_table に渡せるのはリストの JSON だけです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t205_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t205_pull = t205_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t206_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t206_item) = t206_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t206_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_records_to_markdown_table"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t207_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t207_pull = t207_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t208_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t208_item) = t208_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t208_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new()));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), v_str("json_to_markdown_table"))])));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_markdown_table の要素は辞書だけかリストだけにそろえてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_markdown_table")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_markdown_table"), v_str("markdown_table_column")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_table_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_table_column_index"), &vec![py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_column")))) {
            signal_return({ let v_table_rows = v_table_rows.clone(); let v_index = v_index.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t209_iter = py_iterate(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t210_item) = py_iter_next(&t209_iter) else { break; };
        cell_store(&v_row, t210_item);
        items.push(py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index")));
    }
    v_list(items)
} });
        }
        cell_store(&v_body, py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("key"), { let v_index = v_index.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t211_bound = py_bind("<lambda>", &["row"], vec![], &[], vec![], args, kwargs);
let v_row = cell(t211_bound[0].clone());
py_run_func({ let v_row = v_row.clone(); let v_index = v_index.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index")));
} })
}) })])));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0))), ArgPart::Star(cell_load(&v_body, "body"))])), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("transpose_csv"), v_str("reverse_csv_rows")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t212_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    loop {
        let Some(t213_item) = py_iter_next(&t212_iter) else { break; };
        let t214_unpack = py_unpack(&t213_item, 2);
        cell_store(&v_row, t214_unpack[0].clone());
        cell_store(&v__, t214_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parsed_rows, "parsed_rows")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("transpose_csv")))) {
            cell_store(&v_parsed_rows, { let v_parsed_rows = v_parsed_rows.clone(); {
    let v_column = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t215_iter = py_iterate(&py_call(&py_builtin("zip"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_parsed_rows, "parsed_rows"))]), &Vec::new()));
    loop {
        let Some(t216_item) = py_iter_next(&t215_iter) else { break; };
        cell_store(&v_column, t216_item);
        items.push(py_call(&py_builtin("list"), &vec![cell_load(&v_column, "column")], &Vec::new()));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_parsed_rows, v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_parsed_rows, "parsed_rows"), &v_int(0))), ArgPart::Star(py_call(&py_builtin("reversed"), &vec![py_subscript(&cell_load(&v_parsed_rows, "parsed_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new()))])));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![cell_load(&v_parsed_rows, "parsed_rows"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_toml")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t218_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new());
} }));
        match t218_result {
            Ok(()) => {}
            Err(t219_exc) => {
                let t219_exc = match t219_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t220_matched = false;
                if !t220_matched && py_exc_matches(&t219_exc, &py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError")) {
                    t220_matched = true;
                    py_current_exc_push(t219_exc.clone());
                    let t221_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t221_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t220_matched {
                    py_raise_value(t219_exc);
                }
            }
        }
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_toml")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_toml"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_toml")))) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_toml"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ini_to_json"), v_str("key_values_to_json")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_indent, py_call(&py_attr(&cell_load(&v_self, "self"), "_json_indent"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_parsed, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_json")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()) }));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_parsed, "parsed"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("json_to_ini"), v_str("json_to_key_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは辞書の JSON だけです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_ini")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_ini"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("format_ini"), v_str("sort_ini")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_ini, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_ini")))) {
            cell_store(&v_parsed_ini, { let v_parsed_ini = v_parsed_ini.clone(); {
    let v_entries = cell(v_unbound());
    let v_section = cell(v_unbound());
    let result = v_dict();
    let t222_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_parsed_ini, "parsed_ini"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
    loop {
        let Some(t223_item) = py_iter_next(&t222_iter) else { break; };
        let t224_unpack = py_unpack(&t223_item, 2);
        cell_store(&v_section, t224_unpack[0].clone());
        cell_store(&v_entries, t224_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_section, "section"), &py_call(&py_builtin("dict"), &vec![py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_entries, "entries"), "items"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new()));
    }
    result
} });
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_ini"), &vec![cell_load(&v_parsed_ini, "parsed_ini"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_key_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_kv, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![py_call(&py_builtin("dict"), &vec![py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_parsed_kv, "parsed_kv"), "items"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_query_string")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_parsed_qs, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![py_call(&py_builtin("dict"), &vec![py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_parsed_qs, "parsed_qs"), "items"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_column")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_column"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_shape")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_dict_literal(vec![(Some(v_str("rows")), py_call(&py_builtin("len"), &vec![cell_load(&v_rows, "rows")], &Vec::new())), (Some(v_str("columns")), py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_rows, "rows"), &v_int(0))], &Vec::new()))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_query_string"), v_str("is_valid_key_values"), v_str("is_valid_markdown_table"), v_str("is_valid_ini")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t226_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_query_string")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new());
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_key_values")))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new());
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_markdown_table")))) {
                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new());
            } else {
                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new());
            }
        }
    }
} }));
        match t226_result {
            Ok(()) => {}
            Err(t227_exc) => {
                let t227_exc = match t227_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t228_matched = false;
                if !t228_matched && py_exc_matches(&t227_exc, &py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError")) {
                    t228_matched = true;
                    py_current_exc_push(t227_exc.clone());
                    let t229_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t229_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t228_matched {
                    py_raise_value(t227_exc);
                }
            }
        }
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_ini")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_ini"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_ini")))) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_ini"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_json")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_lines_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_indent, py_call(&py_attr(&cell_load(&v_self, "self"), "_json_indent"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_json_lines")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_json_lines に渡せるのはリストの JSON だけです"]))], &Vec::new()));
        }
        cell_store(&v_lines, { let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t230_iter = py_iterate(&cell_load(&v_value, "value"));
    loop {
        let Some(t231_item) = py_iter_next(&t230_iter) else { break; };
        cell_store(&v_item, t231_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
        signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_lines = v_lines.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t232_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t232_pull = t232_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t233_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t233_item) = t233_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t233_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_depth")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_json_depth"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_markdown_table"), v_str("markdown_table_to_csv"), v_str("format_csv")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_csv")))) {
            cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_csv_text"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
        }
        cell_store(&v_parsed, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
        cell_store(&v_rows, { let v_parsed = v_parsed.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t234_iter = py_iterate(&cell_load(&v_parsed, "parsed"));
    loop {
        let Some(t235_item) = py_iter_next(&t234_iter) else { break; };
        let t236_unpack = py_unpack(&t235_item, 2);
        cell_store(&v_row, t236_unpack[0].clone());
        cell_store(&v__, t236_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_csv")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_csv")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_sort_csv"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_json"), v_str("json_to_csv")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_json")))) {
            cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
            cell_store(&v_records, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_records"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line")], &Vec::new()));
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dump_json"), &vec![cell_load(&v_records, "records"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), v_int(2))])));
        }
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_json_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_csv に渡せるのはリストの JSON だけです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t237_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t237_pull = t237_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t238_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t238_item) = t238_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t238_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_csv_records_text"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
        }
        if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t239_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t239_pull = t239_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t240_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t240_item) = t240_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t240_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new()));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_csv_text"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_csv の要素は辞書だけかリストだけにそろえてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_query_string")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_query_string"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_query_string")))) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_query_string"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_key_values")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_key_values"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_key_values")))) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_key_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_markdown_table")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_markdown_table"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line")], &Vec::new()));
} })
})), ("_check_data_text_result", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t241_bound = py_bind("_check_data_text_result", &["text", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t241_bound[0].clone());
let v_line = cell(t241_bound[1].clone());
let v_name = cell(t241_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_text = v_text.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_load_global(&g_get("_evaluator_data_format._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_data_format._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_text, "text"));
} })
})), ("_sorted_data_value", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t242_bound = py_bind("_sorted_data_value", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t242_bound[0].clone());
let v_cls = cell(self_value.clone());
py_run_func({ let v_cls = v_cls.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())) {
        signal_return({ let v_value = v_value.clone(); let v_cls = v_cls.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t243_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    loop {
        let Some(t244_item) = py_iter_next(&t243_iter) else { break; };
        cell_store(&v_key, t244_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_cls, "cls"), "_sorted_data_value"), &vec![py_subscript(&cell_load(&v_value, "value"), &cell_load(&v_key, "key"))], &Vec::new()));
    }
    result
} });
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())) {
        signal_return({ let v_value = v_value.clone(); let v_cls = v_cls.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t245_iter = py_iterate(&cell_load(&v_value, "value"));
    loop {
        let Some(t246_item) = py_iter_next(&t245_iter) else { break; };
        cell_store(&v_item, t246_item);
        items.push(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_sorted_data_value"), &vec![cell_load(&v_item, "item")], &Vec::new()));
    }
    v_list(items)
} });
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_table_column_index", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t247_bound = py_bind("_table_column_index", &["header", "column", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_header = cell(t247_bound[0].clone());
let v_column = cell(t247_bound[1].clone());
let v_line = cell(t247_bound[2].clone());
let v_name = cell(t247_bound[3].clone());
let v_index = cell(v_unbound());
py_run_func({ let v_column = v_column.clone(); let v_header = v_header.clone(); let v_index = v_index.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("str")], &Vec::new())) {
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_column, "column"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の列 '", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), "' は見出しにありません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_header, "header"), "index"), &vec![cell_load(&v_column, "column")], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &vec![cell_load(&v_column, "column")], &Vec::new()), { let v_column = v_column.clone(); move || py_and(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("bool")], &Vec::new()))), { let v_column = v_column.clone(); move || py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("float")], &Vec::new()))), { let v_column = v_column.clone(); move || py_call(&py_attr(&cell_load(&v_column, "column"), "is_integer"), &Vec::new(), &Vec::new()) }) }) })) {
        cell_store(&v_index, py_call(&py_builtin("int"), &vec![cell_load(&v_column, "column")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t248_cmp = v_int(0);
    let mut t249_cmp_result = true;
    let t250_cmp = if t249_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t249_cmp_result && !py_compare_op("<=", &t248_cmp, &t250_cmp) { t249_cmp_result = false; }
    let t251_cmp = if t249_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_header, "header")], &Vec::new()) } else { v_none() };
    if t249_cmp_result && !py_compare_op("<", &t250_cmp, &t251_cmp) { t249_cmp_result = false; }
    v_bool(t249_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の列の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_header, "header")], &Vec::new()), &v_int(1)), 0, ""), " までです"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_index, "index"));
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の列は見出しの名前か0 始まりの位置で書いてください"]))], &Vec::new()));
} })
})), ("_records_to_markdown_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t252_bound = py_bind("_records_to_markdown_table", &["records", "line", "name"], vec![v_str("json_to_markdown_table")], &[], vec![], args, kwargs);
let v_records = cell(t252_bound[0].clone());
let v_line = cell(t252_bound[1].clone());
let v_name = cell(t252_bound[2].clone());
let v_self = cell(self_value.clone());
let v_header = cell(v_unbound());
let v_key = cell(v_unbound());
let v_record = cell(v_unbound());
let v_rows = cell(v_unbound());
py_run_func({ let v_header = v_header.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_record = v_record.clone(); let v_records = v_records.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_header, v_list(vec![]));
    let t253_iter = py_iterate(&cell_load(&v_records, "records"));
    loop {
        let Some(t255_item) = py_iter_next(&t253_iter) else { break; };
        cell_store(&v_record, t255_item);
        let t256_code = py_run_loop_body({ let v_record = v_record.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_header = v_header.clone(); move || {
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_record, "record"), py_builtin("dict")], &Vec::new())), &v_none());
    let t257_iter = py_iterate(&cell_load(&v_record, "record"));
    loop {
        let Some(t259_item) = py_iter_next(&t257_iter) else { break; };
        cell_store(&v_key, t259_item);
        let t260_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_header = v_header.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しになるキーは空にできません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_key, "key"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_header, "header"), "append"), &vec![cell_load(&v_key, "key")], &Vec::new());
    }
} });
        if t260_code == 1 { break; }
    }
} });
        if t256_code == 1 { break; }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_header, "header")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には見出しになるキーがありません"]))], &Vec::new()));
    }
    cell_store(&v_rows, v_list(vec![cell_load(&v_header, "header")]));
    let t261_iter = py_iterate(&cell_load(&v_records, "records"));
    loop {
        let Some(t263_item) = py_iter_next(&t261_iter) else { break; };
        cell_store(&v_record, t263_item);
        let t264_code = py_run_loop_body({ let v_record = v_record.clone(); let v_rows = v_rows.clone(); let v_header = v_header.clone(); move || {
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_record, "record"), py_builtin("dict")], &Vec::new())), &v_none());
    let _ = py_call(&py_attr(&cell_load(&v_rows, "rows"), "append"), &vec![{ let v_header = v_header.clone(); let v_record = v_record.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t265_iter = py_iterate(&cell_load(&v_header, "header"));
    loop {
        let Some(t266_item) = py_iter_next(&t265_iter) else { break; };
        cell_store(&v_key, t266_item);
        items.push(py_call(&py_attr(&cell_load(&v_record, "record"), "get"), &vec![cell_load(&v_key, "key"), v_str("")], &Vec::new()));
    }
    v_list(items)
} }], &Vec::new());
} });
        if t264_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_to_markdown_table"), &vec![cell_load(&v_rows, "rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
} })
})), ("_data_scalar_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t267_bound = py_bind("_data_scalar_text", &["value", "line", "name", "place"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t267_bound[0].clone());
let v_line = cell(t267_bound[1].clone());
let v_name = cell(t267_bound[2].clone());
let v_place = cell(t267_bound[3].clone());
let v_text = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_place = v_place.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
        cell_store(&v_text, cell_load(&v_value, "value"));
    } else {
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("bool")], &Vec::new())) {
            cell_store(&v_text, py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false")));
        } else {
            if py_truthy(&py_call(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())) {
                if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "の数値が大きすぎます"]))], &Vec::new()));
                }
                let t269_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_text, py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} }));
                match t269_result {
                    Ok(()) => {}
                    Err(t270_exc) => {
                        let t270_exc = match t270_exc.downcast::<Value>() {
                            Ok(boxed) => *boxed,
                            Err(payload) => std::panic::resume_unwind(payload),
                        };
                        let mut t271_matched = false;
                        if !t271_matched && py_exc_matches(&t270_exc, &py_builtin("ValueError")) {
                            t271_matched = true;
                            py_current_exc_push(t270_exc.clone());
                            let t272_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_place = v_place.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "の数値が大きすぎます"]))], &Vec::new()));
} }));
                            py_current_exc_pop();
                            if let Err(payload) = t272_hresult {
                                std::panic::resume_unwind(payload);
                            }
                        }
                        if !t271_matched {
                            py_raise_value(t270_exc);
                        }
                    }
                }
            } else {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "に書けるのは文字列か数値か真偽値だけです"]))], &Vec::new()));
            }
        }
    }
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t273_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t273_pull = t273_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t274_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t274_item) = t274_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t274_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "に書けない文字が含まれています"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_text, "text"));
} })
})), ("_parse_query_string", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t275_bound = py_bind("_parse_query_string", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t275_bound[0].clone());
let v_line = cell(t275_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_part = cell(v_unbound());
let v_raw_key = cell(v_unbound());
let v_raw_value = cell(v_unbound());
let v_result = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_part = v_part.clone(); let v_raw_key = v_raw_key.clone(); let v_raw_value = v_raw_value.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_separator = v_separator.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![v_str("?")], &Vec::new())) {
        cell_store(&v_text, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
        signal_return(py_dict_literal(vec![]));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_text, "text"), &v_str("#")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string に # は入れられません"]))], &Vec::new()));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t276_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &vec![v_str("&")], &Vec::new()));
    loop {
        let Some(t278_item) = py_iter_next(&t276_iter) else { break; };
        cell_store(&v_part, t278_item);
        let t279_code = py_run_loop_body({ let v_part = v_part.clone(); let v_line = v_line.clone(); let v_raw_key = v_raw_key.clone(); let v_separator = v_separator.clone(); let v_raw_value = v_raw_value.clone(); let v_key = v_key.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_part, "part")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string の組は空にできません"]))], &Vec::new()));
    }
    let t280_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_part, "part"), "partition"), &vec![v_str("=")], &Vec::new()), 3);
    cell_store(&v_raw_key, t280_unpack[0].clone());
    cell_store(&v_separator, t280_unpack[1].clone());
    cell_store(&v_raw_value, t280_unpack[2].clone());
    cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_query_part"), &vec![cell_load(&v_raw_key, "raw_key"), cell_load(&v_line, "line")], &Vec::new()));
    cell_store(&v_value, py_cond(py_truthy(&cell_load(&v_separator, "separator")), { let v_self = v_self.clone(); let v_raw_value = v_raw_value.clone(); let v_line = v_line.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_query_part"), &vec![cell_load(&v_raw_value, "raw_value"), cell_load(&v_line, "line")], &Vec::new()) }, move || v_str("")));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string のキーは空にできません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
        if t279_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_decode_query_part", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t281_bound = py_bind("_decode_query_part", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t281_bound[0].clone());
let v_line = cell(t281_bound[1].clone());
let v_decoded = cell(v_unbound());
py_run_func({ let v_decoded = v_decoded.clone(); let v_line = v_line.clone(); let v_text = v_text.clone(); move || {
    if py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "search"), &vec![v_str("%(?![0-9A-Fa-f]{2})"), cell_load(&v_text, "text")], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string の % の形が違います"]))], &Vec::new()));
    }
    let t283_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_decoded = v_decoded.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_decoded, py_call(&py_load_global(&g_get("_evaluator_data_format.unquote_plus"), "unquote_plus"), &vec![cell_load(&v_text, "text")], &py_kwargs(vec![(Some("errors"), v_str("strict"))])));
} }));
    match t283_result {
        Ok(()) => {}
        Err(t284_exc) => {
            let t284_exc = match t284_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t285_matched = false;
            if !t285_matched && py_exc_matches(&t284_exc, &py_builtin("UnicodeDecodeError")) {
                t285_matched = true;
                py_current_exc_push(t284_exc.clone());
                let t286_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string を UTF-8 として読めません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t286_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t285_matched {
                py_raise_value(t284_exc);
            }
        }
    }
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_decoded = v_decoded.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_decoded, "decoded")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t287_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t287_pull = t287_pull.clone(); let v_decoded = v_decoded.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t288_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t288_item) = t288_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t288_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string に書けない文字が含まれています"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_decoded, "decoded"));
} })
})), ("_to_query_string", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t289_bound = py_bind("_to_query_string", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t289_bound[0].clone());
let v_line = cell(t289_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_parts = v_parts.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_parts, v_list(vec![]));
    let t290_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t292_item) = py_iter_next(&t290_iter) else { break; };
        let t293_unpack = py_unpack(&t292_item, 2);
        cell_store(&v_key, t293_unpack[0].clone());
        cell_store(&v_value, t293_unpack[1].clone());
        let t294_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_text = v_text.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_parts = v_parts.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t295_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t295_pull = t295_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t296_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t296_item) = t296_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t296_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_query_string のキーは空や書けない文字にできません"]))], &Vec::new()));
    }
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_data_scalar_text"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("to_query_string"), v_string(py_fstr(&["キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値"]))], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_parts, "parts"), "append"), &vec![v_string(py_fstr(&[&py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_data_format.quote_plus"), "quote_plus"), &vec![cell_load(&v_key, "key")], &py_kwargs(vec![(Some("safe"), v_str(""))])), 0, ""), "=", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_data_format.quote_plus"), "quote_plus"), &vec![cell_load(&v_text, "text")], &py_kwargs(vec![(Some("safe"), v_str(""))])), 0, "")]))], &Vec::new());
} });
        if t294_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str("&"), "join"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), cell_load(&v_line, "line"), v_str("to_query_string")], &Vec::new()));
} })
})), ("_parse_key_values", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t297_bound = py_bind("_parse_key_values", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t297_bound[0].clone());
let v_line = cell(t297_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_number = cell(v_unbound());
let v_raw_key = cell(v_unbound());
let v_raw_value = cell(v_unbound());
let v_result = cell(v_unbound());
let v_row = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_number = v_number.clone(); let v_raw_key = v_raw_key.clone(); let v_raw_value = v_raw_value.clone(); let v_result = v_result.clone(); let v_row = v_row.clone(); let v_self = v_self.clone(); let v_separator = v_separator.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_dict_literal(vec![]));
    let t298_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "splitlines"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t300_item) = py_iter_next(&t298_iter) else { break; };
        let t301_unpack = py_unpack(&t300_item, 2);
        cell_store(&v_number, t301_unpack[0].clone());
        cell_store(&v_row, t301_unpack[1].clone());
        let t302_code = py_run_loop_body({ let v_stripped = v_stripped.clone(); let v_row = v_row.clone(); let v_raw_key = v_raw_key.clone(); let v_separator = v_separator.clone(); let v_raw_value = v_raw_value.clone(); let v_key = v_key.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_number = v_number.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_row, "row"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_stripped, "stripped"))), { let v_stripped = v_stripped.clone(); move || py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "startswith"), &vec![v_str("#")], &Vec::new()) })) {
        signal_continue();
    }
    let t303_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_row, "row"), "partition"), &vec![v_str("=")], &Vec::new()), 3);
    cell_store(&v_raw_key, t303_unpack[0].clone());
    cell_store(&v_separator, t303_unpack[1].clone());
    cell_store(&v_raw_value, t303_unpack[2].clone());
    cell_store(&v_key, py_call(&py_attr(&cell_load(&v_raw_key, "raw_key"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_separator, "separator"))), { let v_self = v_self.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_key_values の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は「キー=値」の形で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_raw_value, "raw_value"), "strip"), &Vec::new(), &Vec::new()));
} });
        if t302_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_to_key_values", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t304_bound = py_bind("_to_key_values", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t304_bound[0].clone());
let v_line = cell(t304_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_lines, v_list(vec![]));
    let t305_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t307_item) = py_iter_next(&t305_iter) else { break; };
        let t308_unpack = py_unpack(&t307_item, 2);
        cell_store(&v_key, t308_unpack[0].clone());
        cell_store(&v_value, t308_unpack[1].clone());
        let t309_code = py_run_loop_body({ let v_self = v_self.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); let v_lines = v_lines.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_data_scalar_text"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("to_key_values"), v_string(py_fstr(&["キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値"]))], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "=", &py_fstr_value(&cell_load(&v_text, "text"), 0, ""), "\n"]))], &Vec::new());
} });
        if t309_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_lines, "lines")], &Vec::new()), cell_load(&v_line, "line"), v_str("to_key_values")], &Vec::new()));
} })
})), ("_is_data_key", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t310_bound = py_bind("_is_data_key", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t310_bound[0].clone());
py_run_func({ let v_key = v_key.clone(); move || {
    signal_return(py_and(&py_call(&py_builtin("bool"), &vec![cell_load(&v_key, "key")], &Vec::new()), { let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t311_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t311_pull = t311_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t312_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t312_item) = t312_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t312_item);
                return Some(py_or(&py_call(&py_attr(&cell_load(&v_char, "char"), "isspace"), &Vec::new(), &Vec::new()), { let v_char = v_char.clone(); move || py_or(&v_bool(py_contains(&v_str("#="), &cell_load(&v_char, "char"))), { let v_char = v_char.clone(); move || py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }) }) }));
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
} }], &Vec::new()))) }));
} })
})), ("_parse_markdown_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t313_bound = py_bind("_parse_markdown_table", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t313_bound[0].clone());
let v_line = cell(t313_bound[1].clone());
let v_self = cell(self_value.clone());
let v_cells = cell(v_unbound());
let v_number = cell(v_unbound());
let v_parsed = cell(v_unbound());
let v_row = cell(v_unbound());
let v_rows = cell(v_unbound());
py_run_func({ let v_cells = v_cells.clone(); let v_line = v_line.clone(); let v_number = v_number.clone(); let v_parsed = v_parsed.clone(); let v_row = v_row.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_rows, py_call(&py_attr(&cell_load(&v_text, "text"), "splitlines"), &Vec::new(), &Vec::new()));
    while py_truthy(&py_and(&cell_load(&v_rows, "rows"), { let v_rows = v_rows.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), "strip"), &Vec::new(), &Vec::new()))) })) {
        let t315_code = py_run_loop_body({ let v_rows = v_rows.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_rows, "rows"), "pop"), &vec![v_int(0)], &Vec::new());
} });
        if t315_code == 1 { break; }
    }
    while py_truthy(&py_and(&cell_load(&v_rows, "rows"), { let v_rows = v_rows.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_subscript(&cell_load(&v_rows, "rows"), &py_unary("-", &v_int(1))), "strip"), &Vec::new(), &Vec::new()))) })) {
        let t317_code = py_run_loop_body({ let v_rows = v_rows.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_rows, "rows"), "pop"), &Vec::new(), &Vec::new());
} });
        if t317_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_rows, "rows")], &Vec::new()), &v_int(2)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table には見出しと区切りの行が必要です"]))], &Vec::new()));
    }
    cell_store(&v_parsed, v_list(vec![]));
    let t318_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_rows, "rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t320_item) = py_iter_next(&t318_iter) else { break; };
        let t321_unpack = py_unpack(&t320_item, 2);
        cell_store(&v_number, t321_unpack[0].clone());
        cell_store(&v_row, t321_unpack[1].clone());
        let t322_code = py_run_loop_body({ let v_row = v_row.clone(); let v_line = v_line.clone(); let v_number = v_number.clone(); let v_cells = v_cells.clone(); let v_self = v_self.clone(); let v_parsed = v_parsed.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_row, "row"), "strip"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は空にできません"]))], &Vec::new()));
    }
    cell_store(&v_cells, py_call(&py_attr(&cell_load(&v_self, "self"), "_markdown_cells"), &vec![cell_load(&v_row, "row")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_cells, "cells")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目にセルがありません"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&cell_load(&v_parsed, "parsed"), { let v_cells = v_cells.clone(); let v_parsed = v_parsed.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_cells, "cells")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0))], &Vec::new())))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_cells, "cells")], &Vec::new()), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0))], &Vec::new()), 0, ""), " 列です"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_parsed, "parsed"), "append"), &vec![cell_load(&v_cells, "cells")], &Vec::new());
} });
        if t322_code == 1 { break; }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_parsed = v_parsed.clone(); {
    let v_cell = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(1))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t323_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_cell = v_cell.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t323_pull = t323_pull.clone(); let v_parsed = v_parsed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t324_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t324_item) = t324_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_cell, t324_item);
                return Some(py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "fullmatch"), &vec![v_str(":?-{3,}:?"), cell_load(&v_cell, "cell")], &Vec::new()));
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
} }], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の 2 行目は--- の区切りで書いてください"]))], &Vec::new()));
    }
    signal_return(v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_parsed, "parsed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))))])));
} })
})), ("_markdown_cells", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t325_bound = py_bind("_markdown_cells", &["row"], vec![], &[], vec![], args, kwargs);
let v_row = cell(t325_bound[0].clone());
let v_cells = cell(v_unbound());
let v_char = cell(v_unbound());
let v_current = cell(v_unbound());
let v_index = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_cells = v_cells.clone(); let v_char = v_char.clone(); let v_current = v_current.clone(); let v_index = v_index.clone(); let v_row = v_row.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_row, "row"), "strip"), &Vec::new(), &Vec::new()));
    cell_store(&v_cells, v_list(vec![]));
    cell_store(&v_current, v_list(vec![]));
    cell_store(&v_index, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
        let t327_code = py_run_loop_body({ let v_char = v_char.clone(); let v_text = v_text.clone(); let v_index = v_index.clone(); let v_current = v_current.clone(); let v_cells = v_cells.clone(); move || {
    cell_store(&v_char, py_subscript(&cell_load(&v_text, "text"), &cell_load(&v_index, "index")));
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\\"))), { let v_index = v_index.clone(); let v_text = v_text.clone(); move || py_and(&v_bool(py_compare_op("<", &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()))), { let v_text = v_text.clone(); let v_index = v_index.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_text, "text"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &v_str("|"))) }) })) {
        let _ = py_call(&py_attr(&cell_load(&v_current, "current"), "append"), &vec![v_str("|")], &Vec::new());
        cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(2)));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("|")))) {
            let _ = py_call(&py_attr(&cell_load(&v_cells, "cells"), "append"), &vec![py_call(&py_attr(&py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_current, "current")], &Vec::new()), "strip"), &Vec::new(), &Vec::new())], &Vec::new());
            cell_store(&v_current, v_list(vec![]));
            cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
        } else {
            let _ = py_call(&py_attr(&cell_load(&v_current, "current"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
            cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
        }
    }
} });
        if t327_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_cells, "cells"), "append"), &vec![py_call(&py_attr(&py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_current, "current")], &Vec::new()), "strip"), &Vec::new(), &Vec::new())], &Vec::new());
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_text, "text"), "startswith"), &vec![v_str("|")], &Vec::new()), { let v_cells = v_cells.clone(); move || py_and(&cell_load(&v_cells, "cells"), { let v_cells = v_cells.clone(); move || v_bool(!py_truthy(&py_subscript(&cell_load(&v_cells, "cells"), &v_int(0)))) }) })) {
        let _ = py_call(&py_attr(&cell_load(&v_cells, "cells"), "pop"), &vec![v_int(0)], &Vec::new());
    }
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_text, "text"), "endswith"), &vec![v_str("|")], &Vec::new()), { let v_text = v_text.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "endswith"), &vec![v_str("\\|")], &Vec::new()))) })) {
        if py_truthy(&py_and(&cell_load(&v_cells, "cells"), { let v_cells = v_cells.clone(); move || v_bool(!py_truthy(&py_subscript(&cell_load(&v_cells, "cells"), &py_unary("-", &v_int(1))))) })) {
            let _ = py_call(&py_attr(&cell_load(&v_cells, "cells"), "pop"), &Vec::new(), &Vec::new());
        }
    }
    signal_return(cell_load(&v_cells, "cells"));
} })
})), ("_to_markdown_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t328_bound = py_bind("_to_markdown_table", &["rows", "line", "name"], vec![v_str("to_markdown_table")], &[], vec![], args, kwargs);
let v_rows = cell(t328_bound[0].clone());
let v_line = cell(t328_bound[1].clone());
let v_name = cell(t328_bound[2].clone());
let v_self = cell(self_value.clone());
let v_fields = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_row = cell(v_unbound());
py_run_func({ let v_fields = v_fields.clone(); let v_index = v_index.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_name = v_name.clone(); let v_row = v_row.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_rows, "rows")))) {
        signal_return(v_str(""));
    }
    cell_store(&v_fields, v_list(vec![]));
    let t329_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_rows, "rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t331_item) = py_iter_next(&t329_iter) else { break; };
        let t332_unpack = py_unpack(&t331_item, 2);
        cell_store(&v_index, t332_unpack[0].clone());
        cell_store(&v_row, t332_unpack[1].clone());
        let t333_code = py_run_loop_body({ let v_row = v_row.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_fields = v_fields.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_row, "row"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目はリストで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_row, "row")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は空のリストにできません"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&cell_load(&v_fields, "fields"), { let v_row = v_row.clone(); let v_fields = v_fields.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))], &Vec::new())))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))], &Vec::new()), 0, ""), " 列です"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_fields, "fields"), "append"), &vec![{ let v_row = v_row.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); {
    let v_column = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t334_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_row, "row")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t335_item) = py_iter_next(&t334_iter) else { break; };
        let t336_unpack = py_unpack(&t335_item, 2);
        cell_store(&v_column, t336_unpack[0].clone());
        cell_store(&v_value, t336_unpack[1].clone());
        items.push(py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_data_scalar_text"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目"]))], &Vec::new()), "replace"), &vec![v_str("|"), v_str("\\|")], &Vec::new()));
    }
    v_list(items)
} }], &Vec::new());
} });
        if t333_code == 1 { break; }
    }
    cell_store(&v_lines, v_list(vec![py_bin_op("+", &py_bin_op("+", &v_str("| "), &py_call(&py_attr(&v_str(" | "), "join"), &vec![py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))], &Vec::new())), &v_str(" |")), py_bin_op("+", &py_bin_op("+", &v_str("| "), &py_call(&py_attr(&v_str(" | "), "join"), &vec![{ let v_fields = v_fields.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t337_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t337_pull = t337_pull.clone(); let v_fields = v_fields.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t338_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t338_item) = t338_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t338_item);
                return Some(v_str("---"));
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
} }], &Vec::new())), &v_str(" |"))]));
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "extend"), &vec![{ let v_fields = v_fields.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_fields, "fields"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t339_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t339_pull = t339_pull.clone(); let v_fields = v_fields.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t340_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t340_item) = t340_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t340_item);
                return Some(py_bin_op("+", &py_bin_op("+", &v_str("| "), &py_call(&py_attr(&v_str(" | "), "join"), &vec![cell_load(&v_row, "row")], &Vec::new())), &v_str(" |")));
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
} }], &Vec::new());
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_lines = v_lines.clone(); {
    let v_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t341_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_text = v_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t341_pull = t341_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t342_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t342_item) = t342_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_text, t342_item);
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
} }], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
} })
})), ("_parse_ini", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t343_bound = py_bind("_parse_ini", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t343_bound[0].clone());
let v_line = cell(t343_bound[1].clone());
let v_self = cell(self_value.clone());
let v_current = cell(v_unbound());
let v_key = cell(v_unbound());
let v_number = cell(v_unbound());
let v_raw_key = cell(v_unbound());
let v_raw_value = cell(v_unbound());
let v_result = cell(v_unbound());
let v_row = cell(v_unbound());
let v_section = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_current = v_current.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_number = v_number.clone(); let v_raw_key = v_raw_key.clone(); let v_raw_value = v_raw_value.clone(); let v_result = v_result.clone(); let v_row = v_row.clone(); let v_section = v_section.clone(); let v_self = v_self.clone(); let v_separator = v_separator.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_dict_literal(vec![]));
    cell_store(&v_current, v_none());
    let t344_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "splitlines"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t346_item) = py_iter_next(&t344_iter) else { break; };
        let t347_unpack = py_unpack(&t346_item, 2);
        cell_store(&v_number, t347_unpack[0].clone());
        cell_store(&v_row, t347_unpack[1].clone());
        let t348_code = py_run_loop_body({ let v_stripped = v_stripped.clone(); let v_row = v_row.clone(); let v_line = v_line.clone(); let v_number = v_number.clone(); let v_section = v_section.clone(); let v_self = v_self.clone(); let v_result = v_result.clone(); let v_current = v_current.clone(); let v_raw_key = v_raw_key.clone(); let v_separator = v_separator.clone(); let v_raw_value = v_raw_value.clone(); let v_key = v_key.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_row, "row"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_stripped, "stripped"))), { let v_stripped = v_stripped.clone(); move || v_bool(py_contains(&v_str("#;"), &py_subscript(&cell_load(&v_stripped, "stripped"), &v_int(0)))) })) {
        signal_continue();
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "startswith"), &vec![v_str("[")], &Vec::new())) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "endswith"), &vec![v_str("]")], &Vec::new()))), { let v_stripped = v_stripped.clone(); move || v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &v_int(3))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は「[セクション]」の形で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_section, py_call(&py_attr(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: py_unary("-", &v_int(1)), step: v_none() }))), "strip"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_ini_section"), &vec![cell_load(&v_section, "section")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_section, "section")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))], &Vec::new()));
        }
        cell_store(&v_current, py_dict_literal(vec![]));
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_section, "section"), &cell_load(&v_current, "current"));
        signal_continue();
    }
    let t349_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_row, "row"), "partition"), &vec![v_str("=")], &Vec::new()), 3);
    cell_store(&v_raw_key, t349_unpack[0].clone());
    cell_store(&v_separator, t349_unpack[1].clone());
    cell_store(&v_raw_value, t349_unpack[2].clone());
    cell_store(&v_key, py_call(&py_attr(&cell_load(&v_raw_key, "raw_key"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_is(&cell_load(&v_current, "current"), &v_none()))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目はセクションの外に書けません"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_separator, "separator"))), { let v_self = v_self.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は「キー=値」の形で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_current, "current"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_raw_value, "raw_value"), "strip"), &Vec::new(), &Vec::new()));
} });
        if t348_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_to_ini", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t350_bound = py_bind("_to_ini", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t350_bound[0].clone());
let v_line = cell(t350_bound[1].clone());
let v_self = cell(self_value.clone());
let v_blocks = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_key = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_section = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_blocks = v_blocks.clone(); let v_entries = v_entries.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_section = v_section.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_blocks, v_list(vec![]));
    let t351_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t353_item) = py_iter_next(&t351_iter) else { break; };
        let t354_unpack = py_unpack(&t353_item, 2);
        cell_store(&v_section, t354_unpack[0].clone());
        cell_store(&v_entries, t354_unpack[1].clone());
        let t355_code = py_run_loop_body({ let v_self = v_self.clone(); let v_section = v_section.clone(); let v_line = v_line.clone(); let v_entries = v_entries.clone(); let v_lines = v_lines.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_text = v_text.clone(); let v_blocks = v_blocks.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_ini_section"), &vec![cell_load(&v_section, "section")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entries, "entries"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' の値は辞書で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_lines, v_list(vec![v_string(py_fstr(&["[", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "]"]))]));
    let t356_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_entries, "entries"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t358_item) = py_iter_next(&t356_iter) else { break; };
        let t359_unpack = py_unpack(&t358_item, 2);
        cell_store(&v_key, t359_unpack[0].clone());
        cell_store(&v_value, t359_unpack[1].clone());
        let t360_code = py_run_loop_body({ let v_self = v_self.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); let v_section = v_section.clone(); let v_lines = v_lines.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_data_key"), &vec![cell_load(&v_key, "key")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))], &Vec::new()));
    }
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_data_scalar_text"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("to_ini"), v_string(py_fstr(&["セクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値"]))], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "=", &py_fstr_value(&cell_load(&v_text, "text"), 0, "")]))], &Vec::new());
} });
        if t360_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_blocks, "blocks"), "append"), &vec![py_bin_op("+", &py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_lines, "lines")], &Vec::new()), &v_str("\n"))], &Vec::new());
} });
        if t355_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_blocks, "blocks")], &Vec::new()), cell_load(&v_line, "line"), v_str("to_ini")], &Vec::new()));
} })
})), ("_is_ini_section", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t361_bound = py_bind("_is_ini_section", &["section"], vec![], &[], vec![], args, kwargs);
let v_section = cell(t361_bound[0].clone());
py_run_func({ let v_section = v_section.clone(); move || {
    signal_return(py_and(&py_call(&py_builtin("bool"), &vec![cell_load(&v_section, "section")], &Vec::new()), { let v_section = v_section.clone(); move || py_and(&v_bool(py_eq(&cell_load(&v_section, "section"), &py_call(&py_attr(&cell_load(&v_section, "section"), "strip"), &Vec::new(), &Vec::new()))), { let v_section = v_section.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_section = v_section.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_section, "section")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t362_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t362_pull = t362_pull.clone(); let v_section = v_section.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t363_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t363_item) = t363_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t363_item);
                return Some(py_or(&v_bool(py_contains(&v_str("[]"), &cell_load(&v_char, "char"))), { let v_char = v_char.clone(); move || py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))) }) }));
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
} }], &Vec::new()))) }) }));
} })
})), ("_parse_toml", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t364_bound = py_bind("_parse_toml", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t364_bound[0].clone());
let v_line = cell(t364_bound[1].clone());
let v_self = cell(self_value.clone());
let v_converted = cell(v_unbound());
let v_detail = cell(v_unbound());
let v_error = cell(v_unbound());
let v_match = cell(v_unbound());
let v_place = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_converted = v_converted.clone(); let v_detail = v_detail.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_match = v_match.clone(); let v_place = v_place.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    let t366_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.tomllib"), "tomllib"), "loads"), &vec![cell_load(&v_text, "text")], &Vec::new()));
} }));
    match t366_result {
        Ok(()) => {}
        Err(t367_exc) => {
            let t367_exc = match t367_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t368_matched = false;
            if !t368_matched && py_exc_matches(&t367_exc, &py_attr(&py_load_global(&g_get("_evaluator_data_format.tomllib"), "tomllib"), "TOMLDecodeError")) {
                t368_matched = true;
                py_current_exc_push(t367_exc.clone());
                cell_store(&v_error, t367_exc.clone());
                let t369_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_detail = v_detail.clone(); let v_error = v_error.clone(); let v_match = v_match.clone(); let v_place = v_place.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_detail, py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()));
    cell_store(&v_match, py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "search"), &vec![v_str("\\(at line (\\d+), column (\\d+)\\)"), cell_load(&v_detail, "detail")], &Vec::new()));
    cell_store(&v_place, py_cond(py_truthy(&cell_load(&v_match, "match")), { let v_match = v_match.clone(); move || v_string(py_fstr(&["（TOML の ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(1)], &Vec::new()), 0, ""), " 行目 ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(2)], &Vec::new()), 0, ""), " 列目付近）"])) }, move || v_str("")));
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": TOML として読めません", &py_fstr_value(&cell_load(&v_place, "place"), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t369_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t368_matched && py_exc_matches(&t367_exc, &py_builtin("RecursionError")) {
                t368_matched = true;
                py_current_exc_push(t367_exc.clone());
                let t370_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": TOML の入れ子が深すぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t370_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t368_matched {
                py_raise_value(t367_exc);
            }
        }
    }
    cell_store(&v_converted, py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_value"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_json_value"), &vec![cell_load(&v_converted, "converted"), cell_load(&v_line, "line")], &Vec::new());
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_converted, "converted"), py_builtin("dict")], &Vec::new())), &v_none());
    signal_return(cell_load(&v_converted, "converted"));
} })
})), ("_toml_value", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t371_bound = py_bind("_toml_value", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t371_bound[0].clone());
let v_line = cell(t371_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())) {
        signal_return({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t372_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_value, "value"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t373_item) = py_iter_next(&t372_iter) else { break; };
        let t374_unpack = py_unpack(&t373_item, 2);
        cell_store(&v_key, t374_unpack[0].clone());
        cell_store(&v_item, t374_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_value"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()));
    }
    result
} });
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())) {
        signal_return({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t375_iter = py_iterate(&cell_load(&v_value, "value"));
    loop {
        let Some(t376_item) = py_iter_next(&t375_iter) else { break; };
        cell_store(&v_item, t376_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_value"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_data_format.datetime"), "datetime"), "datetime"), py_attr(&py_load_global(&g_get("_evaluator_data_format.datetime"), "datetime"), "date"), py_attr(&py_load_global(&g_get("_evaluator_data_format.datetime"), "datetime"), "time")])], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_value, "value"), "isoformat"), &Vec::new(), &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_to_toml", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t377_bound = py_bind("_to_toml", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t377_bound[0].clone());
let v_line = cell(t377_bound[1].clone());
let v_self = cell(self_value.clone());
let v_lines = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_lines, v_list(vec![]));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_table"), &vec![cell_load(&v_target, "target"), v_list(vec![]), cell_load(&v_lines, "lines"), cell_load(&v_line, "line"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new());
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
        signal_return(v_str(""));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_data_text_result"), &vec![py_bin_op("+", &py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_lines, "lines")], &Vec::new()), &v_str("\n")), cell_load(&v_line, "line"), v_str("to_toml")], &Vec::new()));
} })
})), ("_toml_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t378_bound = py_bind("_toml_table", &["table", "path", "lines", "line", "seen"], vec![], &[], vec![], args, kwargs);
let v_table = cell(t378_bound[0].clone());
let v_path = cell(t378_bound[1].clone());
let v_lines = cell(t378_bound[2].clone());
let v_line = cell(t378_bound[3].clone());
let v_seen = cell(t378_bound[4].clone());
let v_self = cell(self_value.clone());
let v_deferred = cell(v_unbound());
let v_item = cell(v_unbound());
let v_key = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_deferred = v_deferred.clone(); let v_item = v_item.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_path = v_path.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_table = v_table.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call(&py_builtin("id"), &vec![cell_load(&v_table, "table")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 自分自身を含む値は TOML にできません"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_table, "table")], &Vec::new())], &Vec::new());
    let t398_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_deferred = v_deferred.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_table = v_table.clone(); let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_path = v_path.clone(); let v_item = v_item.clone(); move || {
    let t380_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_deferred = v_deferred.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_table = v_table.clone(); let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_path = v_path.clone(); let v_item = v_item.clone(); move || {
    cell_store(&v_deferred, v_list(vec![]));
    let t382_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_table, "table"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t384_item) = py_iter_next(&t382_iter) else { break; };
        let t385_unpack = py_unpack(&t384_item, 2);
        cell_store(&v_key, t385_unpack[0].clone());
        cell_store(&v_value, t385_unpack[1].clone());
        let t386_code = py_run_loop_body({ let v_value = v_value.clone(); let v_deferred = v_deferred.clone(); let v_key = v_key.clone(); let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move || {
    if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new()), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new()), { let v_value = v_value.clone(); move || py_and(&cell_load(&v_value, "value"), { let v_value = v_value.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t387_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t387_pull = t387_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t388_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t388_item) = t388_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t388_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new()));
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
} }], &Vec::new()) }) }) })) {
        let _ = py_call(&py_attr(&cell_load(&v_deferred, "deferred"), "append"), &vec![v_tuple(vec![cell_load(&v_key, "key"), cell_load(&v_value, "value")])], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_key"), &vec![cell_load(&v_key, "key")], &Vec::new()), 0, ""), " = ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_inline"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")], &Vec::new()), 0, "")]))], &Vec::new());
    }
} });
        if t386_code == 1 { break; }
    }
    let t389_iter = py_iterate(&cell_load(&v_deferred, "deferred"));
    loop {
        let Some(t391_item) = py_iter_next(&t389_iter) else { break; };
        let t392_unpack = py_unpack(&t391_item, 2);
        cell_store(&v_key, t392_unpack[0].clone());
        cell_store(&v_value, t392_unpack[1].clone());
        let t393_code = py_run_loop_body({ let v_lines = v_lines.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_path = v_path.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))) })) {
        let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_str("")], &Vec::new());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_string(py_fstr(&["[", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_path"), &vec![v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))]))], &Vec::new()), 0, ""), "]"]))], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_table"), &vec![cell_load(&v_value, "value"), v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))])), cell_load(&v_lines, "lines"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")], &Vec::new());
    } else {
        py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())), &v_none());
        let t394_iter = py_iterate(&cell_load(&v_value, "value"));
        loop {
            let Some(t396_item) = py_iter_next(&t394_iter) else { break; };
            cell_store(&v_item, t396_item);
            let t397_code = py_run_loop_body({ let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_path = v_path.clone(); let v_key = v_key.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))) })) {
        let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_str("")], &Vec::new());
    }
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![v_string(py_fstr(&["[[", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_path"), &vec![v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))]))], &Vec::new()), 0, ""), "]]"]))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_table"), &vec![cell_load(&v_item, "item"), v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))])), cell_load(&v_lines, "lines"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")], &Vec::new());
} });
            if t397_code == 1 { break; }
        }
    }
} });
        if t393_code == 1 { break; }
    }
} }));
    match t380_result {
        Ok(()) => {}
        Err(t381_exc) => {
            std::panic::resume_unwind(t381_exc);
        }
    }
} }));
    let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "discard"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_table, "table")], &Vec::new())], &Vec::new());
    if let Err(payload) = t398_result {
        std::panic::resume_unwind(payload);
    }
} })
})), ("_toml_inline", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t399_bound = py_bind("_toml_inline", &["value", "line", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t399_bound[0].clone());
let v_line = cell(t399_bound[1].clone());
let v_seen = cell(t399_bound[2].clone());
let v_self = cell(self_value.clone());
let v_inner = cell(v_unbound());
py_run_func({ let v_inner = v_inner.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_string"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("bool")], &Vec::new())) {
        signal_return(py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false")));
    }
    if py_truthy(&py_call(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())) {
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 大きすぎる数値は TOML にできません"]))], &Vec::new()));
        }
        let t401_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); move || {
    signal_return(py_call(&py_builtin("repr"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} }));
        match t401_result {
            Ok(()) => {}
            Err(t402_exc) => {
                let t402_exc = match t402_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t403_matched = false;
                if !t403_matched && py_exc_matches(&t402_exc, &py_builtin("ValueError")) {
                    t403_matched = true;
                    py_current_exc_push(t402_exc.clone());
                    let t404_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎて TOML にできません"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t404_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t403_matched {
                    py_raise_value(t402_exc);
                }
            }
        }
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new())) {
        if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 自分自身を含む値は TOML にできません"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        let t413_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_inner = v_inner.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move || {
    let t406_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_inner = v_inner.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())) {
        cell_store(&v_inner, py_call(&py_attr(&v_str(", "), "join"), &vec![{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t408_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t408_pull = t408_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t409_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t409_item) = t409_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t409_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_inline"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")], &Vec::new()));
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
        signal_return(v_string(py_fstr(&["[", &py_fstr_value(&cell_load(&v_inner, "inner"), 0, ""), "]"])));
    }
    cell_store(&v_inner, py_call(&py_attr(&v_str(", "), "join"), &vec![{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_value, "value"), "items"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t410_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t410_pull = t410_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t411_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t411_item) = t411_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t412_unpack = py_unpack(&t411_item, 2);
                cell_store(&v_key, t412_unpack[0].clone());
                cell_store(&v_item, t412_unpack[1].clone());
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_key"), &vec![cell_load(&v_key, "key")], &Vec::new()), 0, ""), " = ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_toml_inline"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")], &Vec::new()), 0, "")])));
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
    signal_return(py_bin_op("+", &py_bin_op("+", &v_str("{"), &cell_load(&v_inner, "inner")), &v_str("}")));
} }));
    match t406_result {
        Ok(()) => {}
        Err(t407_exc) => {
            std::panic::resume_unwind(t407_exc);
        }
    }
} }));
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "discard"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        if let Err(payload) = t413_result {
            std::panic::resume_unwind(payload);
        }
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_toml に書けるのは文字列か数値か真偽値かリストか辞書だけです"]))], &Vec::new()));
} })
})), ("_toml_string", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t414_bound = py_bind("_toml_string", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t414_bound[0].clone());
py_run_func({ let v_text = v_text.clone(); move || {
    signal_return(py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.json"), "json"), "dumps"), &vec![cell_load(&v_text, "text")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false))])), "replace"), &vec![v_str("\u{7f}"), v_str("\\u007F")], &Vec::new()));
} })
})), ("_toml_key", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t415_bound = py_bind("_toml_key", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t415_bound[0].clone());
let v_cls = cell(self_value.clone());
py_run_func({ let v_cls = v_cls.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "fullmatch"), &vec![v_str("[A-Za-z0-9_-]+"), cell_load(&v_key, "key")], &Vec::new())) {
        signal_return(cell_load(&v_key, "key"));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_toml_string"), &vec![cell_load(&v_key, "key")], &Vec::new()));
} })
})), ("_toml_path", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t416_bound = py_bind("_toml_path", &["path"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t416_bound[0].clone());
let v_cls = cell(self_value.clone());
py_run_func({ let v_cls = v_cls.clone(); let v_path = v_path.clone(); move || {
    signal_return(py_call(&py_attr(&v_str("."), "join"), &vec![{ let v_path = v_path.clone(); let v_cls = v_cls.clone(); {
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_path, "path")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t417_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t417_pull = t417_pull.clone(); let v_path = v_path.clone(); let v_cls = v_cls.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t418_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t418_item) = t418_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_key, t418_item);
                return Some(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_toml_key"), &vec![cell_load(&v_key, "key")], &Vec::new()));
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
})), ("_csv_column", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t419_bound = py_bind("_csv_column", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t419_bound[0].clone());
let v_line = cell(t419_bound[1].clone());
let v_self = cell(self_value.clone());
let v_column = cell(v_unbound());
let v_delimiter = cell(v_unbound());
let v_header = cell(v_unbound());
let v_index = cell(v_unbound());
let v_parsed = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_column = v_column.clone(); let v_delimiter = v_delimiter.clone(); let v_header = v_header.clone(); let v_index = v_index.clone(); let v_line = v_line.clone(); let v_parsed = v_parsed.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![v_str("csv_column"), v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_values, "values"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))))])), cell_load(&v_line, "line")], &Vec::new()));
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("csv_column")], &Vec::new()));
    cell_store(&v_parsed, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parsed, "parsed")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column には見出しの行が必要です"]))], &Vec::new()));
    }
    cell_store(&v_header, py_subscript(&py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0)), &v_int(0)));
    cell_store(&v_column, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("str")], &Vec::new())) {
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_column, "column"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column の列 '", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), "' は見出しにありません"]))], &Vec::new()));
        }
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_header, "header"), "index"), &vec![cell_load(&v_column, "column")], &Vec::new()));
    } else {
        if py_truthy(&py_and(&py_call(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &vec![cell_load(&v_column, "column")], &Vec::new()), { let v_column = v_column.clone(); move || py_and(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("bool")], &Vec::new()))), { let v_column = v_column.clone(); move || py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("float")], &Vec::new()))), { let v_column = v_column.clone(); move || py_call(&py_attr(&cell_load(&v_column, "column"), "is_integer"), &Vec::new(), &Vec::new()) }) }) })) {
            cell_store(&v_index, py_call(&py_builtin("int"), &vec![cell_load(&v_column, "column")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&{
    let t420_cmp = v_int(0);
    let mut t421_cmp_result = true;
    let t422_cmp = if t421_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t421_cmp_result && !py_compare_op("<=", &t420_cmp, &t422_cmp) { t421_cmp_result = false; }
    let t423_cmp = if t421_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_header, "header")], &Vec::new()) } else { v_none() };
    if t421_cmp_result && !py_compare_op("<", &t422_cmp, &t423_cmp) { t421_cmp_result = false; }
    v_bool(t421_cmp_result)
}))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column の列の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_header, "header")], &Vec::new()), &v_int(1)), 0, ""), " までです"]))], &Vec::new()));
            }
        } else {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column の列は見出しの名前か0 始まりの位置で書いてください"]))], &Vec::new()));
        }
    }
    signal_return({ let v_parsed = v_parsed.clone(); let v_index = v_index.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t424_iter = py_iterate(&py_subscript(&cell_load(&v_parsed, "parsed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t425_item) = py_iter_next(&t424_iter) else { break; };
        let t426_unpack = py_unpack(&t425_item, 2);
        cell_store(&v_row, t426_unpack[0].clone());
        cell_store(&v__, t426_unpack[1].clone());
        items.push(py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index")));
    }
    v_list(items)
} });
} })
})), ("_sort_csv", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t427_bound = py_bind("_sort_csv", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t427_bound[0].clone());
let v_line = cell(t427_bound[1].clone());
let v_self = cell(self_value.clone());
let v_column = cell(v_unbound());
let v_delimiter = cell(v_unbound());
let v_header = cell(v_unbound());
let v_index = cell(v_unbound());
let v_parsed = cell(v_unbound());
let v_rows = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_column = v_column.clone(); let v_delimiter = v_delimiter.clone(); let v_header = v_header.clone(); let v_index = v_index.clone(); let v_line = v_line.clone(); let v_parsed = v_parsed.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_delimiter, py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_delimiter"), &vec![v_str("sort_csv"), v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_values, "values"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))))])), cell_load(&v_line, "line")], &Vec::new()));
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("sort_csv")], &Vec::new()));
    cell_store(&v_parsed, py_call(&py_attr(&cell_load(&v_self, "self"), "_parse_csv_rows"), &vec![cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parsed, "parsed")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv には見出しの行が必要です"]))], &Vec::new()));
    }
    cell_store(&v_header, py_subscript(&py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0)), &v_int(0)));
    cell_store(&v_column, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("str")], &Vec::new())) {
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_column, "column"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv の列 '", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), "' は見出しにありません"]))], &Vec::new()));
        }
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_header, "header"), "index"), &vec![cell_load(&v_column, "column")], &Vec::new()));
    } else {
        if py_truthy(&py_and(&py_call(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &vec![cell_load(&v_column, "column")], &Vec::new()), { let v_column = v_column.clone(); move || py_and(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("bool")], &Vec::new()))), { let v_column = v_column.clone(); move || py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_column, "column"), py_builtin("float")], &Vec::new()))), { let v_column = v_column.clone(); move || py_call(&py_attr(&cell_load(&v_column, "column"), "is_integer"), &Vec::new(), &Vec::new()) }) }) })) {
            cell_store(&v_index, py_call(&py_builtin("int"), &vec![cell_load(&v_column, "column")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&{
    let t428_cmp = v_int(0);
    let mut t429_cmp_result = true;
    let t430_cmp = if t429_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t429_cmp_result && !py_compare_op("<=", &t428_cmp, &t430_cmp) { t429_cmp_result = false; }
    let t431_cmp = if t429_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_header, "header")], &Vec::new()) } else { v_none() };
    if t429_cmp_result && !py_compare_op("<", &t430_cmp, &t431_cmp) { t429_cmp_result = false; }
    v_bool(t429_cmp_result)
}))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv の列の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_header, "header")], &Vec::new()), &v_int(1)), 0, ""), " までです"]))], &Vec::new()));
            }
        } else {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv の列は見出しの名前か0 始まりの位置で書いてください"]))], &Vec::new()));
        }
    }
    cell_store(&v_rows, { let v_parsed = v_parsed.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t432_iter = py_iterate(&py_subscript(&cell_load(&v_parsed, "parsed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t433_item) = py_iter_next(&t432_iter) else { break; };
        let t434_unpack = py_unpack(&t433_item, 2);
        cell_store(&v_row, t434_unpack[0].clone());
        cell_store(&v__, t434_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
    let _ = py_call(&py_attr(&cell_load(&v_rows, "rows"), "sort"), &Vec::new(), &py_kwargs(vec![(Some("key"), { let v_index = v_index.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t435_bound = py_bind("<lambda>", &["row"], vec![], &[], vec![], args, kwargs);
let v_row = cell(t435_bound[0].clone());
py_run_func({ let v_row = v_row.clone(); let v_index = v_index.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index")));
} })
}) })]));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_csv_text"), &vec![v_list(py_arg_list(vec![ArgPart::Arg(cell_load(&v_header, "header")), ArgPart::Star(cell_load(&v_rows, "rows"))])), cell_load(&v_delimiter, "delimiter")], &Vec::new()));
} })
})), ("_json_depth", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t436_bound = py_bind("_json_depth", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t436_bound[0].clone());
let v_line = cell(t436_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_check_json_value"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("for_write"), v_bool(true))]));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_json_depth_inner"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
} })
})), ("_json_depth_inner", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t437_bound = py_bind("_json_depth_inner", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t437_bound[0].clone());
let v_line = cell(t437_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
            signal_return(v_int(1));
        }
        signal_return(py_bin_op("+", &v_int(1), &py_call(&py_builtin("max"), &vec![{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_value, "value"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t438_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t438_pull = t438_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t439_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t439_item) = t439_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t439_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_json_depth_inner"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()));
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
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
            signal_return(v_int(1));
        }
        signal_return(py_bin_op("+", &v_int(1), &py_call(&py_builtin("max"), &vec![{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t440_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t440_pull = t440_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t441_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t441_item) = t441_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t441_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_json_depth_inner"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new()));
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
    signal_return(v_int(0));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_data_format._DataFormatMixin", t442_class);
}
