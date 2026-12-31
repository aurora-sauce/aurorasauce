// 📌 生成コード: src/asl/_evaluator_data_format.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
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
    let t401_class = py_make_class("_DataFormatMixin", vec![], vec![("_data_format_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_flat_pairs, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_toml"), v_str("key_values_values")]), &cell_load(&v_name, "name")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("query_string_values"), v_str("key_values_values")]), &cell_load(&v_name, "name")))) {
            signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_flat_pairs, "flat_pairs"), "values", &[])]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_flat_pairs, "flat_pairs")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_to_key_values"), v_str("toml_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_flat_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        let t3_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_flat_toml, "flat_toml"), "items", &[]));
        loop {
            let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
            let t6_unpack = py_unpack(&t5_item, 2);
            cell_store(&v_key, t6_unpack[0].clone());
            cell_store(&v_value, t6_unpack[1].clone());
            if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])])) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))]));
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_key_values")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[cell_load(&v_flat_toml, "flat_toml"), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[cell_load(&v_flat_toml, "flat_toml"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_section_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_section, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_ini, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_parsed_ini, "parsed_ini"), &cell_load(&v_section, "section")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ini_section_values のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))]));
        }
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&py_subscript(&cell_load(&v_parsed_ini, "parsed_ini"), &cell_load(&v_section, "section")), "values", &[])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_section_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_section, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_parsed_toml, "parsed_toml"), "get", &[cell_load(&v_section, "section")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entries, "entries"), py_builtin("dict")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_section_values の表 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))]));
        }
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_entries, "entries"), "values", &[])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_json_lines"), v_str("middle_third_json_lines"), v_str("last_third_json_lines"), v_str("reverse_sort_range_json_lines"), v_str("adjacent_json_line_length_differences")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_dumped, { let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t7_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t8_item) = py_iter_next(&t7_iter) else { break; };
        cell_store(&v_item, t8_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_json_line_length_differences")))) {
            signal_return({ let v_dumped = v_dumped.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t9_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_dumped, "dumped"), py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t10_item) = py_iter_next(&t9_iter) else { break; };
        let t11_unpack = py_unpack(&t10_item, 2);
        cell_store(&v_left, t11_unpack[0].clone());
        cell_store(&v_right, t11_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_right, "right")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_left, "left")]))]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_json_lines")))) {
            cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
            cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))]));
            }
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
            }
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_dumped, "dumped")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（件は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_dumped, "dumped")]), 0, ""), " 件です）"]))]));
            }
            cell_store(&v_segment, py_call(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))])));
            cell_store(&v_chosen, py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))));
        } else {
            let t12_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_dumped, "dumped")]), v_int(3)]), 2);
            cell_store(&v_base, t12_unpack[0].clone());
            cell_store(&v_extra, t12_unpack[1].clone());
            cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t13_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)]));
    loop {
        let Some(t14_item) = py_iter_next(&t13_iter) else { break; };
        cell_store(&v_index, t14_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
            cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
            cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_third_json_lines"), v_str("middle_third_json_lines"), v_str("last_third_json_lines")]), "index", &[cell_load(&v_name, "name")]));
            cell_store(&v_chosen, py_subscript(&cell_load(&v_dumped, "dumped"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_chosen = v_chosen.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_chosen, "chosen")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t15_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t15_pull = t15_pull.clone(); let v_chosen = v_chosen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t16_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t16_item) = t16_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t16_item);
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ini_to_markdown_table"), v_str("toml_to_markdown_table"), v_str("toml_to_json_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_sections, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_markdown_table")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }));
        cell_store(&v_section_rows, v_list(vec![v_list(vec![v_str("section"), v_str("key"), v_str("value")])]));
        cell_store(&v_section_records, v_list(vec![]));
        let t17_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_sections, "parsed_sections"), "items", &[]));
        loop {
            let Some(t19_item) = py_iter_next(&t17_iter) else { break; };
            let t20_unpack = py_unpack(&t19_item, 2);
            cell_store(&v_section, t20_unpack[0].clone());
            cell_store(&v_entries, t20_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entries, "entries"), py_builtin("dict")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は表（辞書）で書いてください"]))]));
            }
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_section_rows, "section_rows"), "append", &[v_list(vec![cell_load(&v_section, "section"), v_str(""), v_str("")])]);
                let _ = py_call_method_no_kw(&cell_load(&v_section_records, "section_records"), "append", &[py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), v_str("")), (Some(v_str("value")), v_str(""))])]);
            }
            let t21_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_entries, "entries"), "items", &[]));
            loop {
                let Some(t23_item) = py_iter_next(&t21_iter) else { break; };
                let t24_unpack = py_unpack(&t23_item, 2);
                cell_store(&v_key, t24_unpack[0].clone());
                cell_store(&v_value, t24_unpack[1].clone());
                if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])])) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))]));
                }
                let _ = py_call_method_no_kw(&cell_load(&v_section_rows, "section_rows"), "append", &[v_list(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), cell_load(&v_value, "value")])]);
                let _ = py_call_method_no_kw(&cell_load(&v_section_records, "section_records"), "append", &[py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))])]);
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_json_lines")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_section_records = v_section_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_section_records, "section_records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t25_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t25_pull = t25_pull.clone(); let v_section_records = v_section_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t26_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t26_item) = t26_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t26_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_record, "record"), cell_load(&v_line, "line")]), 0, ""), "\n"])));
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_section_rows, "section_rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("markdown_table_to_ini"), v_str("markdown_table_to_toml")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_table_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_eq(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0)), &v_list(vec![v_str("section"), v_str("key"), v_str("value")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しは section,key,value で書いてください"]))]));
        }
        cell_store(&v_converted_sections, py_dict_literal(vec![]));
        let t27_iter = py_iterate(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t29_item) = py_iter_next(&t27_iter) else { break; };
            let t30_unpack = py_unpack(&t29_item, 3);
            cell_store(&v_section, t30_unpack[0].clone());
            cell_store(&v_key, t30_unpack[1].clone());
            cell_store(&v_value, t30_unpack[2].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_ini_section", &[cell_load(&v_section, "section")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))]));
            }
            cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_converted_sections, "converted_sections"), "setdefault", &[cell_load(&v_section, "section"), py_dict_literal(vec![])]));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
                if py_truthy(&cell_load(&v_value, "value")) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーが空の行は値も空にしてください"]))]));
                }
                continue;
            }
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_ini")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_ini", &[cell_load(&v_converted_sections, "converted_sections"), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[cell_load(&v_converted_sections, "converted_sections"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_markdown_table"), v_str("query_string_to_markdown_table")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_pair_map, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_values_to_markdown_table")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }));
        cell_store(&v_pair_rows, v_list(vec![v_list(vec![v_str("key"), v_str("value")])]));
        let _ = py_call_method_no_kw(&cell_load(&v_pair_rows, "pair_rows"), "extend", &[{ let v_parsed_pair_map = v_parsed_pair_map.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_pair_map, "parsed_pair_map"), "items", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t31_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t31_pull = t31_pull.clone(); let v_parsed_pair_map = v_parsed_pair_map.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t32_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t32_item) = t32_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t33_unpack = py_unpack(&t32_item, 2);
                cell_store(&v_key, t33_unpack[0].clone());
                cell_store(&v_value, t33_unpack[1].clone());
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
} }]);
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_pair_rows, "pair_rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("markdown_table_to_key_values"), v_str("markdown_table_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_table_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_eq(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0)), &v_list(vec![v_str("key"), v_str("value")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しは key,value で書いてください"]))]));
        }
        cell_store(&v_converted_pair_map, py_dict_literal(vec![]));
        let t34_iter = py_iterate(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t36_item) = py_iter_next(&t34_iter) else { break; };
            let t37_unpack = py_unpack(&t36_item, 2);
            cell_store(&v_key, t37_unpack[0].clone());
            cell_store(&v_value, t37_unpack[1].clone());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_key_values")))) {
                if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
                }
            } else {
                if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t38_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t38_pull = t38_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t39_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t39_item) = t39_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t39_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }));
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
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは空や書けない文字にできません"]))]));
                }
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_converted_pair_map, "converted_pair_map"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            py_set_item(&cell_load(&v_converted_pair_map, "converted_pair_map"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_key_values")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[cell_load(&v_converted_pair_map, "converted_pair_map"), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[cell_load(&v_converted_pair_map, "converted_pair_map"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_toml")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_converted_toml_map, py_dict_literal(vec![]));
        let t40_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")])], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t42_item) = py_iter_next(&t40_iter) else { break; };
            let t43_unpack = py_unpack(&t42_item, 2);
            cell_store(&v_index, t43_unpack[0].clone());
            cell_store(&v_item, t43_unpack[1].clone());
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]))), { let v_item = v_item.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("set"), &[cell_load(&v_item, "item")]), &py_set_literal(vec![v_str("section"), v_str("key"), v_str("value")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は section・key・value の辞書で書いてください"]))]));
            }
            cell_store(&v_section, py_subscript(&cell_load(&v_item, "item"), &v_str("section")));
            cell_store(&v_key, py_subscript(&cell_load(&v_item, "item"), &v_str("key")));
            cell_store(&v_value, py_subscript(&cell_load(&v_item, "item"), &v_str("value")));
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_section, "section"), py_builtin("str")]))), { let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目の section・key は文字列で書いてください"]))]));
            }
            if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_section, "section"))), { let v_section = v_section.clone(); let v_key = v_key.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_section = v_section.clone(); let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_bin_op("+", &cell_load(&v_section, "section"), &cell_load(&v_key, "key"))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t44_pull = t44_pull.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t45_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t45_item) = t45_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t45_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }));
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
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目の section・key は空や書けない文字にできません"]))]));
            }
            cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_converted_toml_map, "converted_toml_map"), "setdefault", &[cell_load(&v_section, "section"), py_dict_literal(vec![])]));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
                if py_truthy(&v_bool(!py_eq(&cell_load(&v_value, "value"), &v_str("")))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml のキーが空の件は値も空の文字列にしてください"]))]));
                }
                continue;
            }
            if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])]), { let v_value = v_value.clone(); move || v_bool(py_is(&cell_load(&v_value, "value"), &v_none())) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))]));
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_toml のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[cell_load(&v_converted_toml_map, "converted_toml_map"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_section_keys")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_section, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_ini_map, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_parsed_ini_map, "parsed_ini_map"), &cell_load(&v_section, "section")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ini_section_keys のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))]));
        }
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&py_subscript(&cell_load(&v_parsed_ini_map, "parsed_ini_map"), &cell_load(&v_section, "section")), "keys", &[])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_key_counts"), v_str("count_toml_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_toml_map, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_key_counts, { let v_parsed_toml_map = v_parsed_toml_map.clone(); {
    let v_entries = cell(v_unbound());
    let v_section = cell(v_unbound());
    let result = v_dict();
    let t46_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_toml_map, "parsed_toml_map"), "items", &[]));
    loop {
        let Some(t47_item) = py_iter_next(&t46_iter) else { break; };
        let t48_unpack = py_unpack(&t47_item, 2);
        cell_store(&v_section, t48_unpack[0].clone());
        cell_store(&v_entries, t48_unpack[1].clone());
        if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entries, "entries"), py_builtin("dict")])) {
            py_dict_set(&result, &cell_load(&v_section, "section"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entries, "entries")]));
        }
    }
    result
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_key_counts")))) {
            signal_return(cell_load(&v_key_counts, "key_counts"));
        }
        signal_return(py_call_no_kw(&py_builtin("sum"), &[py_call_method_no_kw(&cell_load(&v_key_counts, "key_counts"), "values", &[])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_json_lines"), v_str("query_string_to_json_lines"), v_str("query_string_keys"), v_str("key_values_keys"), v_str("count_query_string_pairs"), v_str("count_key_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_pairs, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_json_lines"), v_str("key_values_keys"), v_str("count_key_values")]), &cell_load(&v_name, "name")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("query_string_keys"), v_str("key_values_keys")]), &cell_load(&v_name, "name")))) {
            signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_parsed_pairs, "parsed_pairs"), "keys", &[])]));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_query_string_pairs"), v_str("count_key_values")]), &cell_load(&v_name, "name")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parsed_pairs, "parsed_pairs")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_parsed_pairs = v_parsed_pairs.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&{ let v_parsed_pairs = v_parsed_pairs.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_pairs, "parsed_pairs"), "items", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t49_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t49_pull = t49_pull.clone(); let v_parsed_pairs = v_parsed_pairs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t50_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t50_item) = t50_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t51_unpack = py_unpack(&t50_item, 2);
                cell_store(&v_key, t51_unpack[0].clone());
                cell_store(&v_value, t51_unpack[1].clone());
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
    let t52_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t52_pull = t52_pull.clone(); let v_parsed_pairs = v_parsed_pairs.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t53_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t53_item) = t53_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t53_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_record, "record"), cell_load(&v_line, "line")]), 0, ""), "\n"])));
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("json_lines_to_key_values"), v_str("json_lines_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_converted_pairs, py_dict_literal(vec![]));
        let t54_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")])], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t56_item) = py_iter_next(&t54_iter) else { break; };
            let t57_unpack = py_unpack(&t56_item, 2);
            cell_store(&v_index, t57_unpack[0].clone());
            cell_store(&v_item, t57_unpack[1].clone());
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]))), { let v_item = v_item.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("set"), &[cell_load(&v_item, "item")]), &py_set_literal(vec![v_str("key"), v_str("value")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目はkey・value の辞書で書いてください"]))]));
            }
            cell_store(&v_key, py_subscript(&cell_load(&v_item, "item"), &v_str("key")));
            cell_store(&v_value, py_subscript(&cell_load(&v_item, "item"), &v_str("value")));
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")]))), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目のkey・value は文字列で書いてください"]))]));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_key_values")))) {
                if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
                }
                if py_truthy(&v_bool(!py_eq(&cell_load(&v_value, "value"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))]));
                }
            } else {
                if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t58_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t58_pull = t58_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t59_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t59_item) = t59_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t59_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }));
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
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは空や書けない文字にできません"]))]));
                }
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_converted_pairs, "converted_pairs"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            py_set_item(&cell_load(&v_converted_pairs, "converted_pairs"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_key_values")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[cell_load(&v_converted_pairs, "converted_pairs"), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[cell_load(&v_converted_pairs, "converted_pairs"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_to_csv"), v_str("csv_to_toml")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_csv")))) {
            cell_store(&v_parsed_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
            cell_store(&v_fields, v_list(vec![v_list(vec![v_str("section"), v_str("key"), v_str("value")])]));
            let t60_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_toml, "parsed_toml"), "items", &[]));
            loop {
                let Some(t62_item) = py_iter_next(&t60_iter) else { break; };
                let t63_unpack = py_unpack(&t62_item, 2);
                cell_store(&v_section, t63_unpack[0].clone());
                cell_store(&v_entries, t63_unpack[1].clone());
                if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entries, "entries"), py_builtin("dict")])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_csv の '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は表（辞書）で書いてください"]))]));
                }
                if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
                    let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "append", &[v_list(vec![cell_load(&v_section, "section"), v_str(""), v_str("")])]);
                }
                let t64_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_entries, "entries"), "items", &[]));
                loop {
                    let Some(t66_item) = py_iter_next(&t64_iter) else { break; };
                    let t67_unpack = py_unpack(&t66_item, 2);
                    cell_store(&v_key, t67_unpack[0].clone());
                    cell_store(&v_value, t67_unpack[1].clone());
                    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])])) {
                        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_csv のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))]));
                    }
                    let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "append", &[v_list(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_field", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_fields, "fields")]), &v_int(1)), v_int(3)])])]);
                }
            }
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        cell_store(&v_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t68_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
    loop {
        let Some(t69_item) = py_iter_next(&t68_iter) else { break; };
        let t70_unpack = py_unpack(&t69_item, 2);
        cell_store(&v_row, t70_unpack[0].clone());
        cell_store(&v__, t70_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_rows = v_rows.clone(); move || v_bool(!py_eq(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_list(vec![v_str("section"), v_str("key"), v_str("value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml の見出しはsection,key,value で書いてください"]))]));
        }
        cell_store(&v_converted_toml, py_dict_literal(vec![]));
        let t71_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t73_item) = py_iter_next(&t71_iter) else { break; };
            let t74_unpack = py_unpack(&t73_item, 3);
            cell_store(&v_section, t74_unpack[0].clone());
            cell_store(&v_key, t74_unpack[1].clone());
            cell_store(&v_value, t74_unpack[2].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_ini_section", &[cell_load(&v_section, "section")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))]));
            }
            cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_converted_toml, "converted_toml"), "setdefault", &[cell_load(&v_section, "section"), py_dict_literal(vec![])]));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
                if py_truthy(&cell_load(&v_value, "value")) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のキーが空の行は値も空にしてください"]))]));
                }
                continue;
            }
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_toml のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[cell_load(&v_converted_toml, "converted_toml"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_section_keys")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_section, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_parsed_toml, "parsed_toml"), "get", &[cell_load(&v_section, "section")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entries, "entries"), py_builtin("dict")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_section_keys の表 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' はありません"]))]));
        }
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_entries, "entries"), "keys", &[])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_values のキーは空にできません"]))]));
        }
        cell_store(&v_extracted, v_list(vec![]));
        let t75_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")])], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t77_item) = py_iter_next(&t75_iter) else { break; };
            let t78_unpack = py_unpack(&t77_item, 2);
            cell_store(&v_index, t78_unpack[0].clone());
            cell_store(&v_item, t78_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_values の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は辞書で書いてください"]))]));
            }
            if py_truthy(&v_bool(!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_values の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目にキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' はありません"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_extracted, "extracted"), "append", &[py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))]);
        }
        signal_return(cell_load(&v_extracted, "extracted"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_toml_sections")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t79_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t79_pull = t79_pull.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t80_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t80_item) = t80_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t80_item);
                if !(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")]))) { continue; }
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
} }]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_csv"), v_str("csv_to_key_values"), v_str("query_string_to_csv"), v_str("csv_to_query_string"), v_str("count_csv_columns")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_csv_columns")))) {
            cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
            signal_return(py_cond(py_truthy(&cell_load(&v_rows, "rows")), { let v_rows = v_rows.clone(); move || py_call_no_kw(&py_builtin("len"), &[py_subscript(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_int(0))]) }, move || v_int(0)));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("key_values_to_csv"), v_str("query_string_to_csv")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_parsed, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_values_to_csv")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }));
            cell_store(&v_fields, v_list(vec![v_list(vec![v_str("key"), v_str("value")])]));
            let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "extend", &[{ let v_parsed = v_parsed.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed, "parsed"), "items", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t81_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t81_pull = t81_pull.clone(); let v_parsed = v_parsed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t82_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t82_item) = t82_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t83_unpack = py_unpack(&t82_item, 2);
                cell_store(&v_key, t83_unpack[0].clone());
                cell_store(&v_value, t83_unpack[1].clone());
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
} }]);
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        cell_store(&v_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t84_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
    loop {
        let Some(t85_item) = py_iter_next(&t84_iter) else { break; };
        let t86_unpack = py_unpack(&t85_item, 2);
        cell_store(&v_row, t86_unpack[0].clone());
        cell_store(&v__, t86_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_rows = v_rows.clone(); move || v_bool(!py_eq(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_list(vec![v_str("key"), v_str("value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しはkey,value で書いてください"]))]));
        }
        cell_store(&v_converted_kv, py_dict_literal(vec![]));
        let t87_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t89_item) = py_iter_next(&t87_iter) else { break; };
            let t90_unpack = py_unpack(&t89_item, 2);
            cell_store(&v_key, t90_unpack[0].clone());
            cell_store(&v_value, t90_unpack[1].clone());
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_key_values")))) {
                if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
                }
                if py_truthy(&v_bool(!py_eq(&cell_load(&v_value, "value"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))]));
                }
            } else {
                if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t91_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t91_pull = t91_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t92_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t92_item) = t92_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t92_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }));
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
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_query_string のキーは空や書けない文字にできません"]))]));
                }
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_converted_kv, "converted_kv"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            py_set_item(&cell_load(&v_converted_kv, "converted_kv"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_key_values")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[cell_load(&v_converted_kv, "converted_kv"), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[cell_load(&v_converted_kv, "converted_kv"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_json_lines")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_records, v_list(vec![]));
        let t93_iter = py_iterate(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), "items", &[]));
        loop {
            let Some(t95_item) = py_iter_next(&t93_iter) else { break; };
            let t96_unpack = py_unpack(&t95_item, 2);
            cell_store(&v_section, t96_unpack[0].clone());
            cell_store(&v_entries, t96_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_records, "records"), "append", &[py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), v_str("")), (Some(v_str("value")), v_str(""))])]);
            }
            let t97_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_entries, "entries"), "items", &[]));
            loop {
                let Some(t99_item) = py_iter_next(&t97_iter) else { break; };
                let t100_unpack = py_unpack(&t99_item, 2);
                cell_store(&v_key, t100_unpack[0].clone());
                cell_store(&v_value, t100_unpack[1].clone());
                let _ = py_call_method_no_kw(&cell_load(&v_records, "records"), "append", &[py_dict_literal(vec![(Some(v_str("section")), cell_load(&v_section, "section")), (Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))])]);
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_records, "records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t101_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t101_pull = t101_pull.clone(); let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t102_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t102_item) = t102_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t102_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_record, "record"), cell_load(&v_line, "line")]), 0, ""), "\n"])));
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_ini")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_converted_ini, py_dict_literal(vec![]));
        let t103_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_items, "items")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t105_item) = py_iter_next(&t103_iter) else { break; };
            let t106_unpack = py_unpack(&t105_item, 2);
            cell_store(&v_index, t106_unpack[0].clone());
            cell_store(&v_item, t106_unpack[1].clone());
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]))), { let v_item = v_item.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("set"), &[cell_load(&v_item, "item")]), &py_set_literal(vec![v_str("section"), v_str("key"), v_str("value")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は section・key・value の辞書で書いてください"]))]));
            }
            cell_store(&v_section, py_subscript(&cell_load(&v_item, "item"), &v_str("section")));
            cell_store(&v_key, py_subscript(&cell_load(&v_item, "item"), &v_str("key")));
            cell_store(&v_value, py_subscript(&cell_load(&v_item, "item"), &v_str("value")));
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), cell_load(&v_value, "value")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t107_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t107_pull = t107_pull.clone(); let v_section = v_section.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t108_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t108_item) = t108_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t108_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_part, "part"), py_builtin("str")]));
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
} }])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目の section・key・value は文字列で書いてください"]))]));
            }
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_section, "section"), py_builtin("str")])), &v_none());
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])), &v_none());
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])), &v_none());
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_ini_section", &[cell_load(&v_section, "section")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))]));
            }
            cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_converted_ini, "converted_ini"), "setdefault", &[cell_load(&v_section, "section"), py_dict_literal(vec![])]));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
                if py_truthy(&cell_load(&v_value, "value")) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のキーが空の件は値も空にしてください"]))]));
                }
                continue;
            }
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            if py_truthy(&v_bool(!py_eq(&cell_load(&v_value, "value"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))]));
            }
            py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_ini", &[cell_load(&v_converted_ini, "converted_ini"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_keys")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_keys, v_list(vec![]));
        let t109_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")])], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t111_item) = py_iter_next(&t109_iter) else { break; };
            let t112_unpack = py_unpack(&t111_item, 2);
            cell_store(&v_index, t112_unpack[0].clone());
            cell_store(&v_item, t112_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_keys の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 件目は辞書で書いてください"]))]));
            }
            let t113_iter = py_iterate(&cell_load(&v_item, "item"));
            loop {
                let Some(t115_item) = py_iter_next(&t113_iter) else { break; };
                cell_store(&v_key, t115_item);
                if py_truthy(&v_bool(!py_contains(&cell_load(&v_keys, "keys"), &cell_load(&v_key, "key")))) {
                    let _ = py_call_method_no_kw(&cell_load(&v_keys, "keys"), "append", &[cell_load(&v_key, "key")]);
                }
            }
        }
        signal_return(cell_load(&v_keys, "keys"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("markdown_table_header"), v_str("count_markdown_table_columns")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_header, py_subscript(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), &v_int(0)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_header")))) {
            signal_return(cell_load(&v_header, "header"));
        }
        signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_header, "header")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_ini_sections")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_toml_keys"), v_str("toml_sections")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_toml_keys")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parsed_toml, "parsed_toml")]));
        }
        signal_return({ let v_parsed_toml = v_parsed_toml.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t116_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_toml, "parsed_toml"), "items", &[]));
    loop {
        let Some(t117_item) = py_iter_next(&t116_iter) else { break; };
        let t118_unpack = py_unpack(&t117_item, 2);
        cell_store(&v_key, t118_unpack[0].clone());
        cell_store(&v_value, t118_unpack[1].clone());
        if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_json_lines"), v_str("json_lines_to_csv"), v_str("ini_to_csv"), v_str("csv_to_ini")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_json_lines")))) {
            cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
            cell_store(&v_records, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_records", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line")]));
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_records, "records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t119_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t119_pull = t119_pull.clone(); let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t120_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t120_item) = t120_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t120_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_record, "record"), cell_load(&v_line, "line")]), 0, ""), "\n"])));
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_csv")))) {
            cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
                signal_return(v_str(""));
            }
            if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t121_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t121_pull = t121_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t122_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t122_item) = t122_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t122_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]));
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
} }])) {
                signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_csv_records_text", &[cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")]));
            }
            if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t123_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t123_pull = t123_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t124_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t124_item) = t124_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t124_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")]));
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
} }])) {
                signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_csv_text", &[cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")]));
            }
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_csv の要素は辞書だけかリストだけにそろえてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_csv")))) {
            cell_store(&v_parsed_ini, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
            cell_store(&v_fields, v_list(vec![v_list(vec![v_str("section"), v_str("key"), v_str("value")])]));
            let t125_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_ini, "parsed_ini"), "items", &[]));
            loop {
                let Some(t127_item) = py_iter_next(&t125_iter) else { break; };
                let t128_unpack = py_unpack(&t127_item, 2);
                cell_store(&v_section, t128_unpack[0].clone());
                cell_store(&v_entries, t128_unpack[1].clone());
                if py_truthy(&v_bool(!py_truthy(&cell_load(&v_entries, "entries")))) {
                    let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "append", &[v_list(vec![cell_load(&v_section, "section"), v_str(""), v_str("")])]);
                }
                let t129_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_entries, "entries"), "items", &[]));
                loop {
                    let Some(t131_item) = py_iter_next(&t129_iter) else { break; };
                    let t132_unpack = py_unpack(&t131_item, 2);
                    cell_store(&v_key, t132_unpack[0].clone());
                    cell_store(&v_value, t132_unpack[1].clone());
                    let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "append", &[v_list(vec![cell_load(&v_section, "section"), cell_load(&v_key, "key"), cell_load(&v_value, "value")])]);
                }
            }
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[cell_load(&v_fields, "fields"), cell_load(&v_delimiter, "delimiter")]));
        }
        cell_store(&v_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t133_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
    loop {
        let Some(t134_item) = py_iter_next(&t133_iter) else { break; };
        let t135_unpack = py_unpack(&t134_item, 2);
        cell_store(&v_row, t135_unpack[0].clone());
        cell_store(&v__, t135_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_rows = v_rows.clone(); move || v_bool(!py_eq(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), &v_list(vec![v_str("section"), v_str("key"), v_str("value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini の見出しはsection,key,value で書いてください"]))]));
        }
        cell_store(&v_converted, py_dict_literal(vec![]));
        let t136_iter = py_iterate(&py_subscript(&cell_load(&v_rows, "rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t138_item) = py_iter_next(&t136_iter) else { break; };
            let t139_unpack = py_unpack(&t138_item, 3);
            cell_store(&v_section, t139_unpack[0].clone());
            cell_store(&v_key, t139_unpack[1].clone());
            cell_store(&v_value, t139_unpack[2].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_ini_section", &[cell_load(&v_section, "section")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))]));
            }
            cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_converted, "converted"), "setdefault", &[cell_load(&v_section, "section"), py_dict_literal(vec![])]));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
                if py_truthy(&cell_load(&v_value, "value")) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のキーが空の行は値も空にしてください"]))]));
                }
                continue;
            }
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
            }
            if py_truthy(&v_bool(!py_eq(&cell_load(&v_value, "value"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))]));
            }
            py_set_item(&cell_load(&v_entries, "entries"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_ini", &[cell_load(&v_converted, "converted"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_json_lines")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_table_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_records, py_call_method(&cell_load(&v_self, "self"), "_csv_records", &[{ let v_table_rows = v_table_rows.clone(); {
    let v_number = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t140_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_table_rows, "table_rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t141_item) = py_iter_next(&t140_iter) else { break; };
        let t142_unpack = py_unpack(&t141_item, 2);
        cell_store(&v_number, t142_unpack[0].clone());
        cell_store(&v_row, t142_unpack[1].clone());
        items.push(v_tuple(vec![cell_load(&v_row, "row"), cell_load(&v_number, "number")]));
    }
    v_list(items)
} }, cell_load(&v_line, "line")], &py_kwargs(vec![(Some("label"), v_str("Markdown 表"))])));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_record = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_records, "records")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t143_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_record = v_record.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t143_pull = t143_pull.clone(); let v_records = v_records.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t144_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t144_item) = t144_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_record, t144_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_record, "record"), cell_load(&v_line, "line")]), 0, ""), "\n"])));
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_markdown_table")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t145_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t145_pull = t145_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t146_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t146_item) = t146_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t146_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]));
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
} }])) {
            signal_return(py_call_method(&cell_load(&v_self, "self"), "_records_to_markdown_table", &[cell_load(&v_items, "items"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t147_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t147_pull = t147_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t148_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t148_item) = t148_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t148_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")]));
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
} }])) {
            signal_return(py_call_method(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_items, "items"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_lines_to_markdown_table の要素は辞書だけかリストだけにそろえてください"]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_json_lines"), v_str("count_json_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_json_lines")))) {
            signal_return(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_items, "items")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t149_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t149_pull = t149_pull.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t150_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t150_item) = t150_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t150_item);
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]), 0, ""), "\n"])));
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_key_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_kv, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[py_call_no_kw(&py_builtin("dict"), &[py_call_no_kw(&py_builtin("reversed"), &[py_call_method_no_kw(&cell_load(&v_parsed_kv, "parsed_kv"), "items", &[])])]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_query_string")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_qs, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[py_call_no_kw(&py_builtin("dict"), &[py_call_no_kw(&py_builtin("reversed"), &[py_call_method_no_kw(&cell_load(&v_parsed_qs, "parsed_qs"), "items", &[])])]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_ini_keys"), v_str("ini_key_counts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_ini, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_ini_keys")))) {
            signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_parsed_ini = v_parsed_ini.clone(); {
    let v_entries = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_ini, "parsed_ini"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t151_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entries = v_entries.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t151_pull = t151_pull.clone(); let v_parsed_ini = v_parsed_ini.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t152_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t152_item) = t152_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entries, t152_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entries, "entries")]));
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
        signal_return({ let v_parsed_ini = v_parsed_ini.clone(); {
    let v_entries = cell(v_unbound());
    let v_section = cell(v_unbound());
    let result = v_dict();
    let t153_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_ini, "parsed_ini"), "items", &[]));
    loop {
        let Some(t154_item) = py_iter_next(&t153_iter) else { break; };
        let t155_unpack = py_unpack(&t154_item, 2);
        cell_store(&v_section, t155_unpack[0].clone());
        cell_store(&v_entries, t155_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_section, "section"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entries, "entries")]));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_keys")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), "keys", &[])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_toml")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_ini")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        let t156_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_toml, "parsed_toml"), "items", &[]));
        loop {
            let Some(t158_item) = py_iter_next(&t156_iter) else { break; };
            let t159_unpack = py_unpack(&t158_item, 2);
            cell_store(&v_section, t159_unpack[0].clone());
            cell_store(&v_entries, t159_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entries, "entries"), py_builtin("dict")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_ini の '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は表（辞書）で書いてください"]))]));
            }
            let t160_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_entries, "entries"), "items", &[]));
            loop {
                let Some(t162_item) = py_iter_next(&t160_iter) else { break; };
                let t163_unpack = py_unpack(&t162_item, 2);
                cell_store(&v_key, t163_unpack[0].clone());
                cell_store(&v_value, t163_unpack[1].clone());
                if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])])) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": toml_to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです"]))]));
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_ini", &[cell_load(&v_parsed_toml, "parsed_toml"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("query_string_to_key_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_qs, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        let t164_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_parsed_qs, "parsed_qs"), "items", &[]));
        loop {
            let Some(t166_item) = py_iter_next(&t164_iter) else { break; };
            let t167_unpack = py_unpack(&t166_item, 2);
            cell_store(&v_key, t167_unpack[0].clone());
            cell_store(&v_value, t167_unpack[1].clone());
            if py_truthy(&v_bool(!py_eq(&cell_load(&v_value, "value"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": query_string_to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値の前後に空白は入れられません"]))]));
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[cell_load(&v_parsed_qs, "parsed_qs"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_values_to_query_string")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_key_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("format_json_lines"), v_str("sort_json_lines")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_lines, { let v_items = v_items.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t168_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t169_item) = py_iter_next(&t168_iter) else { break; };
        cell_store(&v_item, t169_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_json_lines")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "sort", &[]);
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_lines = v_lines.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t170_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t170_pull = t170_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t171_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t171_item) = t171_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t171_item);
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("transpose_markdown_table"), v_str("reverse_markdown_table_rows"), v_str("count_markdown_table_rows")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_table_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_markdown_table_rows")))) {
            signal_return(py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_table_rows, "table_rows")]), &v_int(1)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("transpose_markdown_table")))) {
            cell_store(&v_table_rows, { let v_table_rows = v_table_rows.clone(); {
    let v_column = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t172_iter = py_iterate(&py_call(&py_builtin("zip"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_table_rows, "table_rows"))]), &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t173_item) = py_iter_next(&t172_iter) else { break; };
        cell_store(&v_column, t173_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[cell_load(&v_column, "column")]));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_table_rows, v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0))), ArgPart::Star(py_call_no_kw(&py_builtin("reversed"), &[py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))]))])));
        }
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_table_rows, "table_rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_csv_columns"), v_str("count_csv_rows")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t174_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
    loop {
        let Some(t175_item) = py_iter_next(&t174_iter) else { break; };
        let t176_unpack = py_unpack(&t175_item, 2);
        cell_store(&v_row, t176_unpack[0].clone());
        cell_store(&v__, t176_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_csv_rows")))) {
            signal_return(py_call_no_kw(&py_builtin("max"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parsed_rows, "parsed_rows")]), &v_int(1)), v_int(0)]));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parsed_rows, "parsed_rows")))) {
            signal_return(v_str(""));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[{ let v_parsed_rows = v_parsed_rows.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t177_iter = py_iterate(&cell_load(&v_parsed_rows, "parsed_rows"));
    loop {
        let Some(t178_item) = py_iter_next(&t177_iter) else { break; };
        cell_store(&v_row, t178_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_row, "row")])]));
    }
    v_list(items)
} }, cell_load(&v_delimiter, "delimiter")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_sections")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), "keys", &[])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("toml_to_json"), v_str("query_string_to_json")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_indent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_indent", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_parsed_value, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("toml_to_json")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }));
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_parsed_value, "parsed_value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("json_to_toml"), v_str("json_to_query_string")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは辞書の JSON だけです"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_toml")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("format_toml"), v_str("sort_toml")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_toml")))) {
            cell_store(&v_sorted_toml, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sorted_data_value", &[cell_load(&v_parsed_toml, "parsed_toml")]));
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_sorted_toml, "sorted_toml"), py_builtin("dict")])), &v_none());
            cell_store(&v_parsed_toml, cell_load(&v_sorted_toml, "sorted_toml"));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[cell_load(&v_parsed_toml, "parsed_toml"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_json")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_indent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_indent", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_table_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_records, py_call_method(&cell_load(&v_self, "self"), "_csv_records", &[{ let v_table_rows = v_table_rows.clone(); {
    let v_number = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t179_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_table_rows, "table_rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t180_item) = py_iter_next(&t179_iter) else { break; };
        let t181_unpack = py_unpack(&t180_item, 2);
        cell_store(&v_number, t181_unpack[0].clone());
        cell_store(&v_row, t181_unpack[1].clone());
        items.push(v_tuple(vec![cell_load(&v_row, "row"), cell_load(&v_number, "number")]));
    }
    v_list(items)
} }, cell_load(&v_line, "line")], &py_kwargs(vec![(Some("label"), v_str("Markdown 表"))])));
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_records, "records"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_markdown_table")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_markdown_table に渡せるのはリストの JSON だけです"]))]));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t182_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t182_pull = t182_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t183_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t183_item) = t183_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t183_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]));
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
} }])) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_records_to_markdown_table", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t184_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t184_pull = t184_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t185_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t185_item) = t185_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t185_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")]));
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
} }])) {
            signal_return(py_call_method(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), v_str("json_to_markdown_table"))])));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_markdown_table の要素は辞書だけかリストだけにそろえてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_markdown_table")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_markdown_table", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_markdown_table"), v_str("markdown_table_column")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_table_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_table_column_index", &[py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0)), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_column")))) {
            signal_return({ let v_table_rows = v_table_rows.clone(); let v_index = v_index.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t186_iter = py_iterate(&py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t187_item) = py_iter_next(&t186_iter) else { break; };
        cell_store(&v_row, t187_item);
        items.push(py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index")));
    }
    v_list(items)
} });
        }
        cell_store(&v_body, py_call(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_table_rows, "table_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("key"), { let v_index = v_index.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t188_bound = py_bind("<lambda>", &["row"], vec![], &[], vec![], args, kwargs);
let v_row = cell(t188_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index"));
}) })])));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_markdown_table", &[v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_table_rows, "table_rows"), &v_int(0))), ArgPart::Star(cell_load(&v_body, "body"))])), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("transpose_csv"), v_str("reverse_csv_rows")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_rows, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); let v_delimiter = v_delimiter.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t189_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
    loop {
        let Some(t190_item) = py_iter_next(&t189_iter) else { break; };
        let t191_unpack = py_unpack(&t190_item, 2);
        cell_store(&v_row, t191_unpack[0].clone());
        cell_store(&v__, t191_unpack[1].clone());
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
    let t192_iter = py_iterate(&py_call(&py_builtin("zip"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_parsed_rows, "parsed_rows"))]), &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t193_item) = py_iter_next(&t192_iter) else { break; };
        cell_store(&v_column, t193_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[cell_load(&v_column, "column")]));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_parsed_rows, v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_parsed_rows, "parsed_rows"), &v_int(0))), ArgPart::Star(py_call_no_kw(&py_builtin("reversed"), &[py_subscript(&cell_load(&v_parsed_rows, "parsed_rows"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))]))])));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[cell_load(&v_parsed_rows, "parsed_rows"), cell_load(&v_delimiter, "delimiter")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_toml")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        let t195_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]);
} }));
        match t195_result {
            Ok(()) => {}
            Err(t196_exc) => {
                let t196_exc = match t196_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t197_matched = false;
                if !t197_matched && py_exc_matches(&t196_exc, &py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError")) {
                    t197_matched = true;
                    py_current_exc_push(t196_exc.clone());
                    let t198_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t198_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t197_matched {
                    py_raise_value(t196_exc);
                }
            }
        }
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_toml")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_toml", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_toml")))) {
        cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_toml", &[cell_load(&v_target, "target"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ini_to_json"), v_str("key_values_to_json")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_indent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_indent", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_parsed, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ini_to_json")))), { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }, { let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]) }));
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_parsed, "parsed"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("json_to_ini"), v_str("json_to_key_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは辞書の JSON だけです"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_ini")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_ini", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("format_ini"), v_str("sort_ini")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_ini, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_ini")))) {
            cell_store(&v_parsed_ini, { let v_parsed_ini = v_parsed_ini.clone(); {
    let v_entries = cell(v_unbound());
    let v_section = cell(v_unbound());
    let result = v_dict();
    let t199_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_parsed_ini, "parsed_ini"), "items", &[])]));
    loop {
        let Some(t200_item) = py_iter_next(&t199_iter) else { break; };
        let t201_unpack = py_unpack(&t200_item, 2);
        cell_store(&v_section, t201_unpack[0].clone());
        cell_store(&v_entries, t201_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_section, "section"), &py_call_no_kw(&py_builtin("dict"), &[py_call_no_kw(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_entries, "entries"), "items", &[])])]));
    }
    result
} });
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_ini", &[cell_load(&v_parsed_ini, "parsed_ini"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_key_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_kv, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[py_call_no_kw(&py_builtin("dict"), &[py_call_no_kw(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_parsed_kv, "parsed_kv"), "items", &[])])]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_query_string")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_parsed_qs, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[py_call_no_kw(&py_builtin("dict"), &[py_call_no_kw(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_parsed_qs, "parsed_qs"), "items", &[])])]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_column")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_column", &[cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_shape")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        signal_return(py_dict_literal(vec![(Some(v_str("rows")), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_rows, "rows")])), (Some(v_str("columns")), py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_rows, "rows"), &v_int(0))]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_query_string"), v_str("is_valid_key_values"), v_str("is_valid_markdown_table"), v_str("is_valid_ini")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        let t203_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_query_string")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]);
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_key_values")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]);
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_markdown_table")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]);
            } else {
                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]);
            }
        }
    }
} }));
        match t203_result {
            Ok(()) => {}
            Err(t204_exc) => {
                let t204_exc = match t204_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t205_matched = false;
                if !t205_matched && py_exc_matches(&t204_exc, &py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError")) {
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
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_ini")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_ini", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_ini")))) {
        cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_ini", &[cell_load(&v_target, "target"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_lines_to_json")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_lines_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        cell_store(&v_indent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_indent", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_items, "items"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), cell_load(&v_indent, "indent"))])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_to_json_lines")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_json_lines に渡せるのはリストの JSON だけです"]))]));
        }
        cell_store(&v_lines, { let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t207_iter = py_iterate(&cell_load(&v_value, "value"));
    loop {
        let Some(t208_item) = py_iter_next(&t207_iter) else { break; };
        cell_store(&v_item, t208_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
        signal_return(py_call_method_no_kw(&v_str(""), "join", &[{ let v_lines = v_lines.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t209_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t209_pull = t209_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t210_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t210_item) = t210_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t210_item);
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
} }]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("json_depth")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_depth", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_markdown_table"), v_str("markdown_table_to_csv"), v_str("format_csv")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("markdown_table_to_csv")))) {
            cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_csv_text", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")]));
        }
        cell_store(&v_parsed, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
        cell_store(&v_rows, { let v_parsed = v_parsed.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t211_iter = py_iterate(&cell_load(&v_parsed, "parsed"));
    loop {
        let Some(t212_item) = py_iter_next(&t211_iter) else { break; };
        let t213_unpack = py_unpack(&t212_item, 2);
        cell_store(&v_row, t213_unpack[0].clone());
        cell_store(&v__, t213_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("format_csv")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[cell_load(&v_rows, "rows"), cell_load(&v_delimiter, "delimiter")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_csv")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_sort_csv", &[cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("csv_to_json"), v_str("json_to_csv")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("csv_to_json")))) {
            cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
            cell_store(&v_records, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_records", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line")]));
            signal_return(py_call_method(&cell_load(&v_self, "self"), "_dump_json", &[cell_load(&v_records, "records"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("indent"), v_int(2))])));
        }
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_json_text", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_csv に渡せるのはリストの JSON だけです"]))]));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
            signal_return(v_str(""));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t214_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t214_pull = t214_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t215_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t215_item) = t215_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t215_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]));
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
} }])) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_csv_records_text", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")]));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t216_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t216_pull = t216_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t217_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t217_item) = t217_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t217_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")]));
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
} }])) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_csv_text", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_delimiter, "delimiter")]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": json_to_csv の要素は辞書だけかリストだけにそろえてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_query_string")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_query_string", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_query_string")))) {
        cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_query_string", &[cell_load(&v_target, "target"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_key_values")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_key_values", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("to_key_values")))) {
        cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_key_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parse_markdown_table")))) {
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_markdown_table", &[cell_load(&v_text, "text"), cell_load(&v_line, "line")]));
    }
    cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line")]));
} })
})), ("_check_data_text_result", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t218_bound = py_bind("_check_data_text_result", &["text", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t218_bound[0].clone());
let v_line = cell(t218_bound[1].clone());
let v_name = cell(t218_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_load_global(&g_get("_evaluator_data_format._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_data_format._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです"]))]));
}
return cell_load(&v_text, "text");
})), ("_sorted_data_value", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t219_bound = py_bind("_sorted_data_value", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t219_bound[0].clone());
let v_cls = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])) {
    return { let v_value = v_value.clone(); let v_cls = v_cls.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t220_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_value, "value")]));
    loop {
        let Some(t221_item) = py_iter_next(&t220_iter) else { break; };
        cell_store(&v_key, t221_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_sorted_data_value", &[py_subscript(&cell_load(&v_value, "value"), &cell_load(&v_key, "key"))]));
    }
    result
} };
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])) {
    return { let v_value = v_value.clone(); let v_cls = v_cls.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t222_iter = py_iterate(&cell_load(&v_value, "value"));
    loop {
        let Some(t223_item) = py_iter_next(&t222_iter) else { break; };
        cell_store(&v_item, t223_item);
        items.push(py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_sorted_data_value", &[cell_load(&v_item, "item")]));
    }
    v_list(items)
} };
}
return cell_load(&v_value, "value");
})), ("_table_column_index", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t224_bound = py_bind("_table_column_index", &["header", "column", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_header = cell(t224_bound[0].clone());
let v_column = cell(t224_bound[1].clone());
let v_line = cell(t224_bound[2].clone());
let v_name = cell(t224_bound[3].clone());
let v_index = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("str")])) {
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_column, "column")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の列 '", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), "' は見出しにありません"]))]));
    }
    return py_call_method_no_kw(&cell_load(&v_header, "header"), "index", &[cell_load(&v_column, "column")]);
}
if py_truthy(&py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &[cell_load(&v_column, "column")]), { let v_column = v_column.clone(); move || py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("bool")]))), { let v_column = v_column.clone(); move || py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("float")]))), { let v_column = v_column.clone(); move || py_call_method_no_kw(&cell_load(&v_column, "column"), "is_integer", &[]) }) }) })) {
    cell_store(&v_index, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_column, "column")]));
    if py_truthy(&v_bool(!py_truthy(&{
    let t225_cmp = v_int(0);
    let mut t226_cmp_result = true;
    let t227_cmp = if t226_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t226_cmp_result && !py_compare_op("<=", &t225_cmp, &t227_cmp) { t226_cmp_result = false; }
    let t228_cmp = if t226_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_header, "header")]) } else { v_none() };
    if t226_cmp_result && !py_compare_op("<", &t227_cmp, &t228_cmp) { t226_cmp_result = false; }
    v_bool(t226_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の列の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_header, "header")]), &v_int(1)), 0, ""), " までです"]))]));
    }
    return cell_load(&v_index, "index");
}
py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の列は見出しの名前か0 始まりの位置で書いてください"]))]));
})), ("_records_to_markdown_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t229_bound = py_bind("_records_to_markdown_table", &["records", "line", "name"], vec![v_str("json_to_markdown_table")], &[], vec![], args, kwargs);
let v_records = cell(t229_bound[0].clone());
let v_line = cell(t229_bound[1].clone());
let v_name = cell(t229_bound[2].clone());
let v_self = cell(self_value.clone());
let v_header = cell(v_unbound());
let v_key = cell(v_unbound());
let v_record = cell(v_unbound());
let v_rows = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_header, v_list(vec![]));
let t230_iter = py_iterate(&cell_load(&v_records, "records"));
loop {
    let Some(t232_item) = py_iter_next(&t230_iter) else { break; };
    cell_store(&v_record, t232_item);
    py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_record, "record"), py_builtin("dict")])), &v_none());
    let t233_iter = py_iterate(&cell_load(&v_record, "record"));
    loop {
        let Some(t235_item) = py_iter_next(&t233_iter) else { break; };
        cell_store(&v_key, t235_item);
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の見出しになるキーは空にできません"]))]));
        }
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_key, "key")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_header, "header"), "append", &[cell_load(&v_key, "key")]);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_header, "header")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には見出しになるキーがありません"]))]));
}
cell_store(&v_rows, v_list(vec![cell_load(&v_header, "header")]));
let t236_iter = py_iterate(&cell_load(&v_records, "records"));
loop {
    let Some(t238_item) = py_iter_next(&t236_iter) else { break; };
    cell_store(&v_record, t238_item);
    py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_record, "record"), py_builtin("dict")])), &v_none());
    let _ = py_call_method_no_kw(&cell_load(&v_rows, "rows"), "append", &[{ let v_header = v_header.clone(); let v_record = v_record.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t239_iter = py_iterate(&cell_load(&v_header, "header"));
    loop {
        let Some(t240_item) = py_iter_next(&t239_iter) else { break; };
        cell_store(&v_key, t240_item);
        items.push(py_call_method_no_kw(&cell_load(&v_record, "record"), "get", &[cell_load(&v_key, "key"), v_str("")]));
    }
    v_list(items)
} }]);
}
return py_call_method(&cell_load(&v_self, "self"), "_to_markdown_table", &[cell_load(&v_rows, "rows"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("name"), cell_load(&v_name, "name"))]));
})), ("_data_scalar_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t241_bound = py_bind("_data_scalar_text", &["value", "line", "name", "place"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t241_bound[0].clone());
let v_line = cell(t241_bound[1].clone());
let v_name = cell(t241_bound[2].clone());
let v_place = cell(t241_bound[3].clone());
let v_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
    cell_store(&v_text, cell_load(&v_value, "value"));
} else {
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("bool")])) {
        cell_store(&v_text, py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false")));
    } else {
        if py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &[cell_load(&v_value, "value")])) {
            if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_data_format.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "の数値が大きすぎます"]))]));
            }
            let t243_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_text, py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")]));
} }));
            match t243_result {
                Ok(()) => {}
                Err(t244_exc) => {
                    let t244_exc = match t244_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t245_matched = false;
                    if !t245_matched && py_exc_matches(&t244_exc, &py_builtin("ValueError")) {
                        t245_matched = true;
                        py_current_exc_push(t244_exc.clone());
                        let t246_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_place = v_place.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "の数値が大きすぎます"]))]));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t246_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t245_matched {
                        py_raise_value(t244_exc);
                    }
                }
            }
        } else {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "に書けるのは文字列か数値か真偽値だけです"]))]));
        }
    }
}
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t247_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t247_pull = t247_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t248_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t248_item) = t248_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t248_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }));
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
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_place, "place"), 0, ""), "に書けない文字が含まれています"]))]));
}
return cell_load(&v_text, "text");
})), ("_parse_query_string", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t249_bound = py_bind("_parse_query_string", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t249_bound[0].clone());
let v_line = cell(t249_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_part = cell(v_unbound());
let v_raw_key = cell(v_unbound());
let v_raw_value = cell(v_unbound());
let v_result = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[v_str("?")])) {
    cell_store(&v_text, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
    return py_dict_literal(vec![]);
}
if py_truthy(&v_bool(py_contains(&cell_load(&v_text, "text"), &v_str("#")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string に # は入れられません"]))]));
}
cell_store(&v_result, py_dict_literal(vec![]));
let t250_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[v_str("&")]));
loop {
    let Some(t252_item) = py_iter_next(&t250_iter) else { break; };
    cell_store(&v_part, t252_item);
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_part, "part")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string の組は空にできません"]))]));
    }
    let t253_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_part, "part"), "partition", &[v_str("=")]), 3);
    cell_store(&v_raw_key, t253_unpack[0].clone());
    cell_store(&v_separator, t253_unpack[1].clone());
    cell_store(&v_raw_value, t253_unpack[2].clone());
    cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_query_part", &[cell_load(&v_raw_key, "raw_key"), cell_load(&v_line, "line")]));
    cell_store(&v_value, py_cond(py_truthy(&cell_load(&v_separator, "separator")), { let v_self = v_self.clone(); let v_raw_value = v_raw_value.clone(); let v_line = v_line.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_query_part", &[cell_load(&v_raw_value, "raw_value"), cell_load(&v_line, "line")]) }, move || v_str("")));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string のキーは空にできません"]))]));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
}
return cell_load(&v_result, "result");
})), ("_decode_query_part", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t254_bound = py_bind("_decode_query_part", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t254_bound[0].clone());
let v_line = cell(t254_bound[1].clone());
let v_decoded = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "search", &[v_str("%(?![0-9A-Fa-f]{2})"), cell_load(&v_text, "text")])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string の % の形が違います"]))]));
}
let t256_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_decoded = v_decoded.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_decoded, py_call(&py_load_global(&g_get("_evaluator_data_format.unquote_plus"), "unquote_plus"), &[cell_load(&v_text, "text")], &py_kwargs(vec![(Some("errors"), v_str("strict"))])));
} }));
match t256_result {
    Ok(()) => {}
    Err(t257_exc) => {
        let t257_exc = match t257_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t258_matched = false;
        if !t258_matched && py_exc_matches(&t257_exc, &py_builtin("UnicodeDecodeError")) {
            t258_matched = true;
            py_current_exc_push(t257_exc.clone());
            let t259_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string を UTF-8 として読めません"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t259_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t258_matched {
            py_raise_value(t257_exc);
        }
    }
}
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_decoded = v_decoded.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_decoded, "decoded")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t260_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t260_pull = t260_pull.clone(); let v_decoded = v_decoded.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t261_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t261_item) = t261_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t261_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }));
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
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_query_string に書けない文字が含まれています"]))]));
}
return cell_load(&v_decoded, "decoded");
})), ("_to_query_string", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t262_bound = py_bind("_to_query_string", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t262_bound[0].clone());
let v_line = cell(t262_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_parts, v_list(vec![]));
let t263_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t265_item) = py_iter_next(&t263_iter) else { break; };
    let t266_unpack = py_unpack(&t265_item, 2);
    cell_store(&v_key, t266_unpack[0].clone());
    cell_store(&v_value, t266_unpack[1].clone());
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_key, "key"))), { let v_key = v_key.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t267_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t267_pull = t267_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t268_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t268_item) = t268_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t268_item);
                return Some(py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }));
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
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_query_string のキーは空や書けない文字にできません"]))]));
    }
    cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_data_scalar_text", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("to_query_string"), v_string(py_fstr(&["キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値"]))]));
    let _ = py_call_method_no_kw(&cell_load(&v_parts, "parts"), "append", &[v_string(py_fstr(&[&py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_data_format.quote_plus"), "quote_plus"), &[cell_load(&v_key, "key")], &py_kwargs(vec![(Some("safe"), v_str(""))])), 0, ""), "=", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_data_format.quote_plus"), "quote_plus"), &[cell_load(&v_text, "text")], &py_kwargs(vec![(Some("safe"), v_str(""))])), 0, "")]))]);
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str("&"), "join", &[cell_load(&v_parts, "parts")]), cell_load(&v_line, "line"), v_str("to_query_string")]);
})), ("_parse_key_values", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t269_bound = py_bind("_parse_key_values", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t269_bound[0].clone());
let v_line = cell(t269_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_number = cell(v_unbound());
let v_raw_key = cell(v_unbound());
let v_raw_value = cell(v_unbound());
let v_result = cell(v_unbound());
let v_row = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, py_dict_literal(vec![]));
let t270_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "splitlines", &[])], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t272_item) = py_iter_next(&t270_iter) else { break; };
    let t273_unpack = py_unpack(&t272_item, 2);
    cell_store(&v_number, t273_unpack[0].clone());
    cell_store(&v_row, t273_unpack[1].clone());
    cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_row, "row"), "strip", &[]));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_stripped, "stripped"))), { let v_stripped = v_stripped.clone(); move || py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "startswith", &[v_str("#")]) })) {
        continue;
    }
    let t274_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_row, "row"), "partition", &[v_str("=")]), 3);
    cell_store(&v_raw_key, t274_unpack[0].clone());
    cell_store(&v_separator, t274_unpack[1].clone());
    cell_store(&v_raw_value, t274_unpack[2].clone());
    cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_raw_key, "raw_key"), "strip", &[]));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_separator, "separator"))), { let v_self = v_self.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_key_values の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は「キー=値」の形で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))]));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_raw_value, "raw_value"), "strip", &[]));
}
return cell_load(&v_result, "result");
})), ("_to_key_values", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t275_bound = py_bind("_to_key_values", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t275_bound[0].clone());
let v_line = cell(t275_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, v_list(vec![]));
let t276_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t278_item) = py_iter_next(&t276_iter) else { break; };
    let t279_unpack = py_unpack(&t278_item, 2);
    cell_store(&v_key, t279_unpack[0].clone());
    cell_store(&v_value, t279_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_key_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
    }
    cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_data_scalar_text", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("to_key_values"), v_string(py_fstr(&["キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値"]))]));
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "=", &py_fstr_value(&cell_load(&v_text, "text"), 0, ""), "\n"]))]);
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_lines, "lines")]), cell_load(&v_line, "line"), v_str("to_key_values")]);
})), ("_is_data_key", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t280_bound = py_bind("_is_data_key", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t280_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_and(&py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_key, "key")]), { let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_key = v_key.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_key, "key")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t281_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t281_pull = t281_pull.clone(); let v_key = v_key.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t282_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t282_item) = t282_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t282_item);
                return Some(py_or(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isspace", &[]), { let v_char = v_char.clone(); move || py_or(&v_bool(py_contains(&v_str("#="), &cell_load(&v_char, "char"))), { let v_char = v_char.clone(); move || py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }) }) }));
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
} }]))) });
})), ("_parse_markdown_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t283_bound = py_bind("_parse_markdown_table", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t283_bound[0].clone());
let v_line = cell(t283_bound[1].clone());
let v_self = cell(self_value.clone());
let v_cells = cell(v_unbound());
let v_number = cell(v_unbound());
let v_parsed = cell(v_unbound());
let v_row = cell(v_unbound());
let v_rows = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_rows, py_call_method_no_kw(&cell_load(&v_text, "text"), "splitlines", &[]));
while py_truthy(&py_and(&cell_load(&v_rows, "rows"), { let v_rows = v_rows.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_subscript(&cell_load(&v_rows, "rows"), &v_int(0)), "strip", &[]))) })) {
    let _ = py_call_method_no_kw(&cell_load(&v_rows, "rows"), "pop", &[v_int(0)]);
}
while py_truthy(&py_and(&cell_load(&v_rows, "rows"), { let v_rows = v_rows.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_subscript(&cell_load(&v_rows, "rows"), &py_unary("-", &v_int(1))), "strip", &[]))) })) {
    let _ = py_call_method_no_kw(&cell_load(&v_rows, "rows"), "pop", &[]);
}
if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_rows, "rows")]), &v_int(2)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table には見出しと区切りの行が必要です"]))]));
}
cell_store(&v_parsed, v_list(vec![]));
let t286_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_rows, "rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t288_item) = py_iter_next(&t286_iter) else { break; };
    let t289_unpack = py_unpack(&t288_item, 2);
    cell_store(&v_number, t289_unpack[0].clone());
    cell_store(&v_row, t289_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_row, "row"), "strip", &[])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は空にできません"]))]));
    }
    cell_store(&v_cells, py_call_method_no_kw(&cell_load(&v_self, "self"), "_markdown_cells", &[cell_load(&v_row, "row")]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_cells, "cells")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目にセルがありません"]))]));
    }
    if py_truthy(&py_and(&cell_load(&v_parsed, "parsed"), { let v_cells = v_cells.clone(); let v_parsed = v_parsed.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_cells, "cells")]), &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0))]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_cells, "cells")]), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0))]), 0, ""), " 列です"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_parsed, "parsed"), "append", &[cell_load(&v_cells, "cells")]);
}
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_parsed = v_parsed.clone(); {
    let v_cell = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(1))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t290_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_cell = v_cell.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t290_pull = t290_pull.clone(); let v_parsed = v_parsed.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t291_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t291_item) = t291_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_cell, t291_item);
                return Some(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "fullmatch", &[v_str(":?-{3,}:?"), cell_load(&v_cell, "cell")]));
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
} }])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_markdown_table の 2 行目は--- の区切りで書いてください"]))]));
}
return v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_parsed, "parsed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))))]));
})), ("_markdown_cells", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t292_bound = py_bind("_markdown_cells", &["row"], vec![], &[], vec![], args, kwargs);
let v_row = cell(t292_bound[0].clone());
let v_cells = cell(v_unbound());
let v_char = cell(v_unbound());
let v_current = cell(v_unbound());
let v_index = cell(v_unbound());
let v_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_row, "row"), "strip", &[]));
cell_store(&v_cells, v_list(vec![]));
cell_store(&v_current, v_list(vec![]));
cell_store(&v_index, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
    cell_store(&v_char, py_subscript(&cell_load(&v_text, "text"), &cell_load(&v_index, "index")));
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\\"))), { let v_index = v_index.clone(); let v_text = v_text.clone(); move || py_and(&v_bool(py_compare_op("<", &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]))), { let v_text = v_text.clone(); let v_index = v_index.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_text, "text"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &v_str("|"))) }) })) {
        let _ = py_call_method_no_kw(&cell_load(&v_current, "current"), "append", &[v_str("|")]);
        cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(2)));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("|")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_cells, "cells"), "append", &[py_call_method_no_kw(&py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_current, "current")]), "strip", &[])]);
            cell_store(&v_current, v_list(vec![]));
            cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_current, "current"), "append", &[cell_load(&v_char, "char")]);
            cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
        }
    }
}
let _ = py_call_method_no_kw(&cell_load(&v_cells, "cells"), "append", &[py_call_method_no_kw(&py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_current, "current")]), "strip", &[])]);
if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_text, "text"), "startswith", &[v_str("|")]), { let v_cells = v_cells.clone(); move || py_and(&cell_load(&v_cells, "cells"), { let v_cells = v_cells.clone(); move || v_bool(!py_truthy(&py_subscript(&cell_load(&v_cells, "cells"), &v_int(0)))) }) })) {
    let _ = py_call_method_no_kw(&cell_load(&v_cells, "cells"), "pop", &[v_int(0)]);
}
if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_text, "text"), "endswith", &[v_str("|")]), { let v_text = v_text.clone(); let v_cells = v_cells.clone(); move || py_and(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "endswith", &[v_str("\\|")]))), { let v_cells = v_cells.clone(); move || py_and(&cell_load(&v_cells, "cells"), { let v_cells = v_cells.clone(); move || v_bool(!py_truthy(&py_subscript(&cell_load(&v_cells, "cells"), &py_unary("-", &v_int(1))))) }) }) })) {
    let _ = py_call_method_no_kw(&cell_load(&v_cells, "cells"), "pop", &[]);
}
return cell_load(&v_cells, "cells");
})), ("_to_markdown_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t294_bound = py_bind("_to_markdown_table", &["rows", "line", "name"], vec![v_str("to_markdown_table")], &[], vec![], args, kwargs);
let v_rows = cell(t294_bound[0].clone());
let v_line = cell(t294_bound[1].clone());
let v_name = cell(t294_bound[2].clone());
let v_self = cell(self_value.clone());
let v_fields = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_row = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_rows, "rows")))) {
    return v_str("");
}
cell_store(&v_fields, v_list(vec![]));
let t295_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_rows, "rows")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t297_item) = py_iter_next(&t295_iter) else { break; };
    let t298_unpack = py_unpack(&t297_item, 2);
    cell_store(&v_index, t298_unpack[0].clone());
    cell_store(&v_row, t298_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_row, "row"), py_builtin("list")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目はリストで書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_row, "row")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は空のリストにできません"]))]));
    }
    if py_truthy(&py_and(&cell_load(&v_fields, "fields"), { let v_row = v_row.clone(); let v_fields = v_fields.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]), 0, ""), " 列ですが、最初の行は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))]), 0, ""), " 列です"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_fields, "fields"), "append", &[{ let v_row = v_row.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); {
    let v_column = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t299_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_row, "row")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t300_item) = py_iter_next(&t299_iter) else { break; };
        let t301_unpack = py_unpack(&t300_item, 2);
        cell_store(&v_column, t301_unpack[0].clone());
        cell_store(&v_value, t301_unpack[1].clone());
        items.push(py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_data_scalar_text", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 行目 ", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), " 列目"]))]), "replace", &[v_str("|"), v_str("\\|")]));
    }
    v_list(items)
} }]);
}
cell_store(&v_lines, v_list(vec![py_bin_op("+", &py_bin_op("+", &v_str("| "), &py_call_method_no_kw(&v_str(" | "), "join", &[py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))])), &v_str(" |")), py_bin_op("+", &py_bin_op("+", &v_str("| "), &py_call_method_no_kw(&v_str(" | "), "join", &[{ let v_fields = v_fields.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_fields, "fields"), &v_int(0))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t302_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t302_pull = t302_pull.clone(); let v_fields = v_fields.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t303_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t303_item) = t303_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t303_item);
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
} }])), &v_str(" |"))]));
let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "extend", &[{ let v_fields = v_fields.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_fields, "fields"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t304_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t304_pull = t304_pull.clone(); let v_fields = v_fields.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t305_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t305_item) = t305_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t305_item);
                return Some(py_bin_op("+", &py_bin_op("+", &v_str("| "), &py_call_method_no_kw(&v_str(" | "), "join", &[cell_load(&v_row, "row")])), &v_str(" |")));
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
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str(""), "join", &[{ let v_lines = v_lines.clone(); {
    let v_text = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lines, "lines")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t306_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_text = v_text.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t306_pull = t306_pull.clone(); let v_lines = v_lines.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t307_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t307_item) = t307_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_text, t307_item);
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
} }]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
})), ("_parse_ini", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t308_bound = py_bind("_parse_ini", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t308_bound[0].clone());
let v_line = cell(t308_bound[1].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, py_dict_literal(vec![]));
cell_store(&v_current, v_none());
let t309_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "splitlines", &[])], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t311_item) = py_iter_next(&t309_iter) else { break; };
    let t312_unpack = py_unpack(&t311_item, 2);
    cell_store(&v_number, t312_unpack[0].clone());
    cell_store(&v_row, t312_unpack[1].clone());
    cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_row, "row"), "strip", &[]));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_stripped, "stripped"))), { let v_stripped = v_stripped.clone(); move || v_bool(py_contains(&v_str("#;"), &py_subscript(&cell_load(&v_stripped, "stripped"), &v_int(0)))) })) {
        continue;
    }
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "startswith", &[v_str("[")])) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "endswith", &[v_str("]")]))), { let v_stripped = v_stripped.clone(); move || v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &v_int(3))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は「[セクション]」の形で書いてください"]))]));
        }
        cell_store(&v_section, py_call_method_no_kw(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: py_unary("-", &v_int(1)), step: v_none() }))), "strip", &[]));
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_ini_section", &[cell_load(&v_section, "section")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))]));
        }
        if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_section, "section")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))]));
        }
        cell_store(&v_current, py_dict_literal(vec![]));
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_section, "section"), &cell_load(&v_current, "current"));
        continue;
    }
    let t313_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_row, "row"), "partition", &[v_str("=")]), 3);
    cell_store(&v_raw_key, t313_unpack[0].clone());
    cell_store(&v_separator, t313_unpack[1].clone());
    cell_store(&v_raw_value, t313_unpack[2].clone());
    cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_raw_key, "raw_key"), "strip", &[]));
    if py_truthy(&v_bool(py_is(&cell_load(&v_current, "current"), &v_none()))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目はセクションの外に書けません"]))]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_separator, "separator"))), { let v_self = v_self.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini の ", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目は「キー=値」の形で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": parse_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています（", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), " 行目）"]))]));
    }
    py_set_item(&cell_load(&v_current, "current"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_raw_value, "raw_value"), "strip", &[]));
}
return cell_load(&v_result, "result");
})), ("_to_ini", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t314_bound = py_bind("_to_ini", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t314_bound[0].clone());
let v_line = cell(t314_bound[1].clone());
let v_self = cell(self_value.clone());
let v_blocks = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_key = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_section = cell(v_unbound());
let v_text = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_blocks, v_list(vec![]));
let t315_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t317_item) = py_iter_next(&t315_iter) else { break; };
    let t318_unpack = py_unpack(&t317_item, 2);
    cell_store(&v_section, t318_unpack[0].clone());
    cell_store(&v_entries, t318_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_ini_section", &[cell_load(&v_section, "section")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_ini のセクション名 '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' は使えません"]))]));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entries, "entries"), py_builtin("dict")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_ini のセクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' の値は辞書で書いてください"]))]));
    }
    cell_store(&v_lines, v_list(vec![v_string(py_fstr(&["[", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "]"]))]));
    let t319_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_entries, "entries"), "items", &[]));
    loop {
        let Some(t321_item) = py_iter_next(&t319_iter) else { break; };
        let t322_unpack = py_unpack(&t321_item, 2);
        cell_store(&v_key, t322_unpack[0].clone());
        cell_store(&v_value, t322_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_data_key", &[cell_load(&v_key, "key")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_ini のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は使えません"]))]));
        }
        cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_data_scalar_text", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("to_ini"), v_string(py_fstr(&["セクション '", &py_fstr_value(&cell_load(&v_section, "section"), 0, ""), "' のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値"]))]));
        let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "=", &py_fstr_value(&cell_load(&v_text, "text"), 0, "")]))]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_blocks, "blocks"), "append", &[py_bin_op("+", &py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_lines, "lines")]), &v_str("\n"))]);
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_blocks, "blocks")]), cell_load(&v_line, "line"), v_str("to_ini")]);
})), ("_is_ini_section", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t323_bound = py_bind("_is_ini_section", &["section"], vec![], &[], vec![], args, kwargs);
let v_section = cell(t323_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_and(&py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_section, "section")]), { let v_section = v_section.clone(); move || py_and(&v_bool(py_eq(&cell_load(&v_section, "section"), &py_call_method_no_kw(&cell_load(&v_section, "section"), "strip", &[]))), { let v_section = v_section.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_section = v_section.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_section, "section")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t324_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t324_pull = t324_pull.clone(); let v_section = v_section.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t325_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t325_item) = t325_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t325_item);
                return Some(py_or(&v_bool(py_contains(&v_str("[]"), &cell_load(&v_char, "char"))), { let v_char = v_char.clone(); move || py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32))), { let v_char = v_char.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))) }) }));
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
} }]))) }) });
})), ("_parse_toml", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t326_bound = py_bind("_parse_toml", &["text", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t326_bound[0].clone());
let v_line = cell(t326_bound[1].clone());
let v_self = cell(self_value.clone());
let v_converted = cell(v_unbound());
let v_detail = cell(v_unbound());
let v_error = cell(v_unbound());
let v_match = cell(v_unbound());
let v_place = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t328_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_value, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_data_format.tomllib"), "tomllib"), "loads", &[cell_load(&v_text, "text")]));
} }));
match t328_result {
    Ok(()) => {}
    Err(t329_exc) => {
        let t329_exc = match t329_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t330_matched = false;
        if !t330_matched && py_exc_matches(&t329_exc, &py_attr(&py_load_global(&g_get("_evaluator_data_format.tomllib"), "tomllib"), "TOMLDecodeError")) {
            t330_matched = true;
            py_current_exc_push(t329_exc.clone());
            cell_store(&v_error, t329_exc.clone());
            let t331_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_detail = v_detail.clone(); let v_error = v_error.clone(); let v_match = v_match.clone(); let v_place = v_place.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_detail, py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]));
    cell_store(&v_match, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "search", &[v_str("\\(at line (\\d+), column (\\d+)\\)"), cell_load(&v_detail, "detail")]));
    cell_store(&v_place, py_cond(py_truthy(&cell_load(&v_match, "match")), { let v_match = v_match.clone(); move || v_string(py_fstr(&["（TOML の ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(1)]), 0, ""), " 行目 ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(2)]), 0, ""), " 列目付近）"])) }, move || v_str("")));
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": TOML として読めません", &py_fstr_value(&cell_load(&v_place, "place"), 0, "")]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t331_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t330_matched && py_exc_matches(&t329_exc, &py_builtin("RecursionError")) {
            t330_matched = true;
            py_current_exc_push(t329_exc.clone());
            let t332_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": TOML の入れ子が深すぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t332_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t330_matched {
            py_raise_value(t329_exc);
        }
    }
}
cell_store(&v_converted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_value", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_json_value", &[cell_load(&v_converted, "converted"), cell_load(&v_line, "line")]);
py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_converted, "converted"), py_builtin("dict")])), &v_none());
return cell_load(&v_converted, "converted");
})), ("_toml_value", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t333_bound = py_bind("_toml_value", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t333_bound[0].clone());
let v_line = cell(t333_bound[1].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])) {
    return { let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t334_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_value, "value"), "items", &[]));
    loop {
        let Some(t335_item) = py_iter_next(&t334_iter) else { break; };
        let t336_unpack = py_unpack(&t335_item, 2);
        cell_store(&v_key, t336_unpack[0].clone());
        cell_store(&v_item, t336_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_value", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]));
    }
    result
} };
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])) {
    return { let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t337_iter = py_iterate(&cell_load(&v_value, "value"));
    loop {
        let Some(t338_item) = py_iter_next(&t337_iter) else { break; };
        cell_store(&v_item, t338_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_value", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]));
    }
    v_list(items)
} };
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_data_format.datetime"), "datetime"), "datetime"), py_attr(&py_load_global(&g_get("_evaluator_data_format.datetime"), "datetime"), "date"), py_attr(&py_load_global(&g_get("_evaluator_data_format.datetime"), "datetime"), "time")])])) {
    return py_call_method_no_kw(&cell_load(&v_value, "value"), "isoformat", &[]);
}
return cell_load(&v_value, "value");
})), ("_to_toml", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t339_bound = py_bind("_to_toml", &["target", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t339_bound[0].clone());
let v_line = cell(t339_bound[1].clone());
let v_self = cell(self_value.clone());
let v_lines = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, v_list(vec![]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_table", &[cell_load(&v_target, "target"), v_list(vec![]), cell_load(&v_lines, "lines"), cell_load(&v_line, "line"), py_call_no_kw(&py_builtin("set"), &[])]);
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lines, "lines")))) {
    return v_str("");
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_data_text_result", &[py_bin_op("+", &py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_lines, "lines")]), &v_str("\n")), cell_load(&v_line, "line"), v_str("to_toml")]);
})), ("_toml_table", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t340_bound = py_bind("_toml_table", &["table", "path", "lines", "line", "seen"], vec![], &[], vec![], args, kwargs);
let v_table = cell(t340_bound[0].clone());
let v_path = cell(t340_bound[1].clone());
let v_lines = cell(t340_bound[2].clone());
let v_line = cell(t340_bound[3].clone());
let v_seen = cell(t340_bound[4].clone());
let v_self = cell(self_value.clone());
let v_deferred = cell(v_unbound());
let v_item = cell(v_unbound());
let v_key = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call_no_kw(&py_builtin("id"), &[cell_load(&v_table, "table")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 自分自身を含む値は TOML にできません"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_table, "table")])]);
let t357_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_deferred = v_deferred.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_table = v_table.clone(); let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_path = v_path.clone(); let v_item = v_item.clone(); move || {
    let t342_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_deferred = v_deferred.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_table = v_table.clone(); let v_lines = v_lines.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_path = v_path.clone(); let v_item = v_item.clone(); move || {
    cell_store(&v_deferred, v_list(vec![]));
    let t344_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_table, "table"), "items", &[]));
    loop {
        let Some(t346_item) = py_iter_next(&t344_iter) else { break; };
        let t347_unpack = py_unpack(&t346_item, 2);
        cell_store(&v_key, t347_unpack[0].clone());
        cell_store(&v_value, t347_unpack[1].clone());
        if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")]), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")]), { let v_value = v_value.clone(); move || py_and(&cell_load(&v_value, "value"), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t348_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t348_pull = t348_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t349_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t349_item) = t349_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t349_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")]));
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
} }]) }) }) })) {
            let _ = py_call_method_no_kw(&cell_load(&v_deferred, "deferred"), "append", &[v_tuple(vec![cell_load(&v_key, "key"), cell_load(&v_value, "value")])]);
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_key", &[cell_load(&v_key, "key")]), 0, ""), " = ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_inline", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")]), 0, "")]))]);
        }
    }
    let t350_iter = py_iterate(&cell_load(&v_deferred, "deferred"));
    loop {
        let Some(t352_item) = py_iter_next(&t350_iter) else { break; };
        let t353_unpack = py_unpack(&t352_item, 2);
        cell_store(&v_key, t353_unpack[0].clone());
        cell_store(&v_value, t353_unpack[1].clone());
        if py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))) })) {
            let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_str("")]);
        }
        if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])) {
            let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_string(py_fstr(&["[", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_path", &[v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))]))]), 0, ""), "]"]))]);
            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_table", &[cell_load(&v_value, "value"), v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))])), cell_load(&v_lines, "lines"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")]);
        } else {
            py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])), &v_none());
            let t354_iter = py_iterate(&cell_load(&v_value, "value"));
            loop {
                let Some(t356_item) = py_iter_next(&t354_iter) else { break; };
                cell_store(&v_item, t356_item);
                if py_truthy(&py_and(&cell_load(&v_lines, "lines"), { let v_lines = v_lines.clone(); move || py_subscript(&cell_load(&v_lines, "lines"), &py_unary("-", &v_int(1))) })) {
                    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_str("")]);
                }
                let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[v_string(py_fstr(&["[[", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_path", &[v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))]))]), 0, ""), "]]"]))]);
                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_table", &[cell_load(&v_item, "item"), v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_path, "path")), ArgPart::Arg(cell_load(&v_key, "key"))])), cell_load(&v_lines, "lines"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")]);
            }
        }
    }
} }));
    match t342_result {
        Ok(()) => {}
        Err(t343_exc) => {
            std::panic::resume_unwind(t343_exc);
        }
    }
} }));
let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "discard", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_table, "table")])]);
if let Err(payload) = t357_result {
    std::panic::resume_unwind(payload);
}
v_none()
})), ("_toml_inline", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t358_bound = py_bind("_toml_inline", &["value", "line", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t358_bound[0].clone());
let v_line = cell(t358_bound[1].clone());
let v_seen = cell(t358_bound[2].clone());
let v_self = cell(self_value.clone());
let v_inner = cell(v_unbound());
py_run_func({ let v_inner = v_inner.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_string", &[cell_load(&v_value, "value")]));
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("bool")])) {
        signal_return(py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false")));
    }
    if py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &[cell_load(&v_value, "value")])) {
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_data_format.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 大きすぎる数値は TOML にできません"]))]));
        }
        let t360_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); move || {
    signal_return(py_call_no_kw(&py_builtin("repr"), &[cell_load(&v_value, "value")]));
} }));
        match t360_result {
            Ok(()) => {}
            Err(t361_exc) => {
                let t361_exc = match t361_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t362_matched = false;
                if !t362_matched && py_exc_matches(&t361_exc, &py_builtin("ValueError")) {
                    t362_matched = true;
                    py_current_exc_push(t361_exc.clone());
                    let t363_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎて TOML にできません"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t363_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t362_matched {
                    py_raise_value(t361_exc);
                }
            }
        }
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])])) {
        if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 自分自身を含む値は TOML にできません"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
        let t372_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_inner = v_inner.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move || {
    let t365_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_inner = v_inner.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move || {
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])) {
        cell_store(&v_inner, py_call_method_no_kw(&v_str(", "), "join", &[{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t367_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t367_pull = t367_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t368_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t368_item) = t368_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t368_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_inline", &[cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")]));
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
        signal_return(v_string(py_fstr(&["[", &py_fstr_value(&cell_load(&v_inner, "inner"), 0, ""), "]"])));
    }
    cell_store(&v_inner, py_call_method_no_kw(&v_str(", "), "join", &[{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_value, "value"), "items", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t369_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t369_pull = t369_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t370_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t370_item) = t370_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t371_unpack = py_unpack(&t370_item, 2);
                cell_store(&v_key, t371_unpack[0].clone());
                cell_store(&v_item, t371_unpack[1].clone());
                return Some(v_string(py_fstr(&[&py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_key", &[cell_load(&v_key, "key")]), 0, ""), " = ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_toml_inline", &[cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_seen, "seen")]), 0, "")])));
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
    signal_return(py_bin_op("+", &py_bin_op("+", &v_str("{"), &cell_load(&v_inner, "inner")), &v_str("}")));
} }));
    match t365_result {
        Ok(()) => {}
        Err(t366_exc) => {
            std::panic::resume_unwind(t366_exc);
        }
    }
} }));
        let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "discard", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
        if let Err(payload) = t372_result {
            std::panic::resume_unwind(payload);
        }
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": to_toml に書けるのは文字列か数値か真偽値かリストか辞書だけです"]))]));
} })
})), ("_toml_string", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t373_bound = py_bind("_toml_string", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t373_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_call_method(&py_load_global(&g_get("_evaluator_data_format.json"), "json"), "dumps", &[cell_load(&v_text, "text")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false))])), "replace", &[v_str("\u{7f}"), v_str("\\u007F")]);
})), ("_toml_key", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t374_bound = py_bind("_toml_key", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t374_bound[0].clone());
let v_cls = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_data_format.re"), "re"), "fullmatch", &[v_str("[A-Za-z0-9_-]+"), cell_load(&v_key, "key")])) {
    return cell_load(&v_key, "key");
}
return py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_toml_string", &[cell_load(&v_key, "key")]);
})), ("_toml_path", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t375_bound = py_bind("_toml_path", &["path"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t375_bound[0].clone());
let v_cls = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&v_str("."), "join", &[{ let v_path = v_path.clone(); let v_cls = v_cls.clone(); {
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_path, "path")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t376_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t376_pull = t376_pull.clone(); let v_path = v_path.clone(); let v_cls = v_cls.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t377_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t377_item) = t377_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_key, t377_item);
                return Some(py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_toml_key", &[cell_load(&v_key, "key")]));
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
})), ("_csv_column", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t378_bound = py_bind("_csv_column", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t378_bound[0].clone());
let v_line = cell(t378_bound[1].clone());
let v_self = cell(self_value.clone());
let v_column = cell(v_unbound());
let v_delimiter = cell(v_unbound());
let v_header = cell(v_unbound());
let v_index = cell(v_unbound());
let v_parsed = cell(v_unbound());
let v_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[v_str("csv_column"), v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_values, "values"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))))])), cell_load(&v_line, "line")]));
cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("csv_column")]));
cell_store(&v_parsed, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parsed, "parsed")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column には見出しの行が必要です"]))]));
}
cell_store(&v_header, py_subscript(&py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0)), &v_int(0)));
cell_store(&v_column, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("str")])) {
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_column, "column")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column の列 '", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), "' は見出しにありません"]))]));
    }
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_header, "header"), "index", &[cell_load(&v_column, "column")]));
} else {
    if py_truthy(&py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &[cell_load(&v_column, "column")]), { let v_column = v_column.clone(); move || py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("bool")]))), { let v_column = v_column.clone(); move || py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("float")]))), { let v_column = v_column.clone(); move || py_call_method_no_kw(&cell_load(&v_column, "column"), "is_integer", &[]) }) }) })) {
        cell_store(&v_index, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_column, "column")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t379_cmp = v_int(0);
    let mut t380_cmp_result = true;
    let t381_cmp = if t380_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t380_cmp_result && !py_compare_op("<=", &t379_cmp, &t381_cmp) { t380_cmp_result = false; }
    let t382_cmp = if t380_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_header, "header")]) } else { v_none() };
    if t380_cmp_result && !py_compare_op("<", &t381_cmp, &t382_cmp) { t380_cmp_result = false; }
    v_bool(t380_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column の列の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_header, "header")]), &v_int(1)), 0, ""), " までです"]))]));
        }
    } else {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": csv_column の列は見出しの名前か0 始まりの位置で書いてください"]))]));
    }
}
return { let v_parsed = v_parsed.clone(); let v_index = v_index.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t383_iter = py_iterate(&py_subscript(&cell_load(&v_parsed, "parsed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t384_item) = py_iter_next(&t383_iter) else { break; };
        let t385_unpack = py_unpack(&t384_item, 2);
        cell_store(&v_row, t385_unpack[0].clone());
        cell_store(&v__, t385_unpack[1].clone());
        items.push(py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index")));
    }
    v_list(items)
} };
})), ("_sort_csv", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t386_bound = py_bind("_sort_csv", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t386_bound[0].clone());
let v_line = cell(t386_bound[1].clone());
let v_self = cell(self_value.clone());
let v_column = cell(v_unbound());
let v_delimiter = cell(v_unbound());
let v_header = cell(v_unbound());
let v_index = cell(v_unbound());
let v_parsed = cell(v_unbound());
let v_rows = cell(v_unbound());
let v_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_delimiter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_delimiter", &[v_str("sort_csv"), v_list(py_arg_list(vec![ArgPart::Arg(py_subscript(&cell_load(&v_values, "values"), &v_int(0))), ArgPart::Star(py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() }))))])), cell_load(&v_line, "line")]));
cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("sort_csv")]));
cell_store(&v_parsed, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parse_csv_rows", &[cell_load(&v_text, "text"), cell_load(&v_line, "line"), cell_load(&v_delimiter, "delimiter")]));
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parsed, "parsed")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv には見出しの行が必要です"]))]));
}
cell_store(&v_header, py_subscript(&py_subscript(&cell_load(&v_parsed, "parsed"), &v_int(0)), &v_int(0)));
cell_store(&v_column, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("str")])) {
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_header, "header"), &cell_load(&v_column, "column")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv の列 '", &py_fstr_value(&cell_load(&v_column, "column"), 0, ""), "' は見出しにありません"]))]));
    }
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_header, "header"), "index", &[cell_load(&v_column, "column")]));
} else {
    if py_truthy(&py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format._is_number"), "_is_number"), &[cell_load(&v_column, "column")]), { let v_column = v_column.clone(); move || py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("bool")]))), { let v_column = v_column.clone(); move || py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_column, "column"), py_builtin("float")]))), { let v_column = v_column.clone(); move || py_call_method_no_kw(&cell_load(&v_column, "column"), "is_integer", &[]) }) }) })) {
        cell_store(&v_index, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_column, "column")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t387_cmp = v_int(0);
    let mut t388_cmp_result = true;
    let t389_cmp = if t388_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t388_cmp_result && !py_compare_op("<=", &t387_cmp, &t389_cmp) { t388_cmp_result = false; }
    let t390_cmp = if t388_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_header, "header")]) } else { v_none() };
    if t388_cmp_result && !py_compare_op("<", &t389_cmp, &t390_cmp) { t388_cmp_result = false; }
    v_bool(t388_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv の列の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_header, "header")]), &v_int(1)), 0, ""), " までです"]))]));
        }
    } else {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_data_format.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_csv の列は見出しの名前か0 始まりの位置で書いてください"]))]));
    }
}
cell_store(&v_rows, { let v_parsed = v_parsed.clone(); {
    let v__ = cell(v_unbound());
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t391_iter = py_iterate(&py_subscript(&cell_load(&v_parsed, "parsed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t392_item) = py_iter_next(&t391_iter) else { break; };
        let t393_unpack = py_unpack(&t392_item, 2);
        cell_store(&v_row, t393_unpack[0].clone());
        cell_store(&v__, t393_unpack[1].clone());
        items.push(cell_load(&v_row, "row"));
    }
    v_list(items)
} });
let _ = py_call_method(&cell_load(&v_rows, "rows"), "sort", &[], &py_kwargs(vec![(Some("key"), { let v_index = v_index.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t394_bound = py_bind("<lambda>", &["row"], vec![], &[], vec![], args, kwargs);
let v_row = cell(t394_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_index, "index"));
}) })]));
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_csv_text", &[v_list(py_arg_list(vec![ArgPart::Arg(cell_load(&v_header, "header")), ArgPart::Star(cell_load(&v_rows, "rows"))])), cell_load(&v_delimiter, "delimiter")]);
})), ("_json_depth", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t395_bound = py_bind("_json_depth", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t395_bound[0].clone());
let v_line = cell(t395_bound[1].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
let _ = py_call_method(&cell_load(&v_self, "self"), "_check_json_value", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")], &py_kwargs(vec![(Some("for_write"), v_bool(true))]));
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_depth_inner", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]);
})), ("_json_depth_inner", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t396_bound = py_bind("_json_depth_inner", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t396_bound[0].clone());
let v_line = cell(t396_bound[1].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
        return v_int(1);
    }
    return py_bin_op("+", &v_int(1), &py_call_no_kw(&py_builtin("max"), &[{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_value, "value"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t397_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t397_pull = t397_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t398_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t398_item) = t398_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t398_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_depth_inner", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]));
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
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_value, "value")))) {
        return v_int(1);
    }
    return py_bin_op("+", &v_int(1), &py_call_no_kw(&py_builtin("max"), &[{ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t399_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t399_pull = t399_pull.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t400_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t400_item) = t400_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t400_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_json_depth_inner", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")]));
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
return v_int(0);
}))], t1_class_vars.clone());
    g_set("_evaluator_data_format._DataFormatMixin", t401_class);
}
