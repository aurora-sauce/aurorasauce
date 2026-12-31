// 📌 生成コード: src/asl/_evaluator_collection.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_collection() {
    g_set("_evaluator_collection.math", py_module_of("math"));
    g_set("_evaluator_collection._LIST_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"));
    g_set("_evaluator_collection.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_collection._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("_evaluator_collection._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t198_class = py_make_class("_CollectionMixin", vec![], vec![("_collection_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_collection_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_first = cell(v_unbound());
let v_flattened = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_key = cell(v_unbound());
let v_other = cell(v_unbound());
let v_plucked = cell(v_unbound());
let v_position = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_result = cell(v_unbound());
let v_second = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_size = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("map_list"), v_str("filter_list_type"), v_str("partition_value"), v_str("split_at"), v_str("windows"), v_str("concat_lists"), v_str("interleave"), v_str("transpose"), v_str("unzip_lists"), v_str("enumerate_list"), v_str("cumulative_sum"), v_str("differences")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion3_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("dedupe_adjacent"), v_str("runs_of"), v_str("split_by_value"), v_str("indices_of"), v_str("starts_with_list"), v_str("ends_with_list"), v_str("common_prefix"), v_str("common_suffix"), v_str("move_to_front"), v_str("move_to_back"), v_str("insert_sorted"), v_str("is_sorted_list"), v_str("pair_up")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion4_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_while_value"), v_str("drop_while_value"), v_str("every_nth"), v_str("pad_start_list"), v_str("pad_end_list"), v_str("remove_range"), v_str("insert_list_at"), v_str("arg_min"), v_str("arg_max"), v_str("longest_run"), v_str("all_equal"), v_str("prefixes"), v_str("flatten_deep")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion5_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("suffixes"), v_str("take_last"), v_str("drop_last"), v_str("take_until_value"), v_str("drop_until_value"), v_str("repeat_list"), v_str("replace_range"), v_str("count_distinct"), v_str("mode_value"), v_str("least_common_value"), v_str("value_ratio"), v_str("is_palindrome_list"), v_str("contains_sublist")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion6_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("index_of_sublist"), v_str("last_index_of_sublist"), v_str("count_sublist"), v_str("replace_sublist"), v_str("remove_sublist"), v_str("duplicate_values"), v_str("singleton_values"), v_str("values_with_count"), v_str("has_duplicates"), v_str("all_distinct"), v_str("adjacent_pairs"), v_str("expand_runs"), v_str("nth_from_end")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion7_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_last_value"), v_str("replace_first_value"), v_str("replace_last_value"), v_str("trim_start_value"), v_str("trim_end_value"), v_str("group_consecutive"), v_str("split_into"), v_str("windows_with_step"), v_str("run_lengths"), v_str("run_values"), v_str("count_common"), v_str("is_subset"), v_str("is_disjoint")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion8_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_at_indices"), v_str("drop_at_indices"), v_str("replace_at_indices"), v_str("move_element"), v_str("remove_values"), v_str("keep_values"), v_str("count_runs"), v_str("longest_run_length"), v_str("shortest_run_length"), v_str("most_common_values"), v_str("least_common_values"), v_str("zip_longest_lists"), v_str("transpose_padded")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion9_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("swap_elements"), v_str("reverse_range"), v_str("center_elements"), v_str("count_inversions"), v_str("longest_ascending_run"), v_str("longest_descending_run"), v_str("split_ascending_runs"), v_str("split_descending_runs"), v_str("count_ascending_pairs"), v_str("count_descending_pairs"), v_str("count_equal_pairs"), v_str("adjacent_sums"), v_str("adjacent_products")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion10_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half"), v_str("second_half"), v_str("even_index_elements"), v_str("odd_index_elements"), v_str("local_maxima"), v_str("local_minima"), v_str("remove_min_element"), v_str("remove_max_element"), v_str("sort_range"), v_str("rotate_range"), v_str("adjacent_ratios"), v_str("count_sign_changes"), v_str("count_between")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion11_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third"), v_str("middle_third"), v_str("last_third"), v_str("drop_smallest"), v_str("drop_largest"), v_str("keep_smallest"), v_str("keep_largest"), v_str("adjacent_absolute_differences"), v_str("count_above_value"), v_str("count_below_value"), v_str("indices_between"), v_str("elements_between"), v_str("reverse_sort_range")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion12_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter"), v_str("second_quarter"), v_str("third_quarter"), v_str("fourth_quarter"), v_str("count_at_least_value"), v_str("count_at_most_value"), v_str("indices_above"), v_str("indices_below"), v_str("elements_above"), v_str("elements_below"), v_str("adjacent_maxima"), v_str("adjacent_minima"), v_str("adjacent_averages")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_expansion13_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("range_list")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_range_list_builtin", &[cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("repeat_value")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_value の個数は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_value の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
    }
    return py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0))]), &cell_load(&v_count, "count"));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("merge_dicts"), v_str("get_or"), v_str("pick"), v_str("omit"), v_str("entries")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("from_entries")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_from_entries_builtin", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("map_values"), v_str("filter_type"), v_str("keep_value"), v_str("drop_value"), v_str("invert_dict"), v_str("rename_keys"), v_str("fill_defaults"), v_str("get_path"), v_str("get_path_or"), v_str("has_value"), v_str("keys_with_value"), v_str("zip_dict"), v_str("sort_dict_by_key"), v_str("sort_dict_by_value")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion2_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sum_values"), v_str("average_values"), v_str("min_entry"), v_str("max_entry"), v_str("type_counts"), v_str("common_keys"), v_str("diff_keys"), v_str("changed_keys"), v_str("deep_merge"), v_str("flatten_dict"), v_str("prefix_keys"), v_str("scale_values")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion3_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("map_keys"), v_str("suffix_keys"), v_str("strip_key_prefix"), v_str("unflatten_dict"), v_str("value_counts"), v_str("median_values"), v_str("product_values"), v_str("top_entries"), v_str("bottom_entries"), v_str("has_path"), v_str("set_path"), v_str("remove_path"), v_str("dict_diff")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion4_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_dict"), v_str("take_entries"), v_str("drop_entries"), v_str("filter_key_prefix"), v_str("filter_key_suffix"), v_str("strip_key_suffix"), v_str("keys_by_value"), v_str("add_dicts"), v_str("subtract_dicts"), v_str("normalize_values"), v_str("range_values"), v_str("variance_values"), v_str("stddev_values")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion5_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last_entries"), v_str("drop_last_entries"), v_str("first_entry"), v_str("last_entry"), v_str("entry_at"), v_str("filter_key_contains"), v_str("dict_from_keys"), v_str("multiply_dicts"), v_str("clamp_values"), v_str("round_values"), v_str("cumulative_values"), v_str("rank_values"), v_str("distinct_values")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion6_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_with_type"), v_str("entry_with_value"), v_str("last_entry_with_value"), v_str("count_entries_with_value"), v_str("has_duplicate_values"), v_str("swap_keys"), v_str("move_key"), v_str("rotate_entries"), v_str("sort_dict_by_key_length"), v_str("divide_dicts"), v_str("filter_value_range"), v_str("geometric_mean_values"), v_str("harmonic_mean_values")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion7_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_starting_with"), v_str("keys_ending_with"), v_str("keys_containing"), v_str("rename_key"), v_str("put_if_absent"), v_str("replace_dict_value"), v_str("drop_type"), v_str("sort_dict_by_value_length"), v_str("key_length_counts"), v_str("longest_key"), v_str("shortest_key"), v_str("sum_squares_values"), v_str("root_mean_square_values")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion8_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("slice_entries"), v_str("split_entries"), v_str("chunk_entries"), v_str("keys_above_value"), v_str("keys_below_value"), v_str("remove_empty_values"), v_str("fill_missing_keys"), v_str("group_keys_by_type"), v_str("increment_values"), v_str("value_length_counts"), v_str("total_value_length"), v_str("longest_value_key"), v_str("shortest_value_key")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion9_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_at_least_value"), v_str("keys_at_most_value"), v_str("center_entries"), v_str("every_nth_entry"), v_str("reverse_range_entries"), v_str("wrap_values"), v_str("negate_values"), v_str("absolute_values"), v_str("reciprocal_values"), v_str("count_positive_values"), v_str("count_negative_values"), v_str("count_zero_values"), v_str("average_value_length")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion10_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_entries"), v_str("second_half_entries"), v_str("even_index_entries"), v_str("odd_index_entries"), v_str("remove_min_entry"), v_str("remove_max_entry"), v_str("sort_range_entries"), v_str("rotate_range_entries"), v_str("keys_between_values"), v_str("count_values_between"), v_str("square_values"), v_str("sqrt_values"), v_str("sign_values")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion11_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_entries"), v_str("middle_third_entries"), v_str("last_third_entries"), v_str("drop_smallest_entries"), v_str("drop_largest_entries"), v_str("keep_smallest_entries"), v_str("keep_largest_entries"), v_str("adjacent_value_differences"), v_str("reverse_sort_range_entries"), v_str("count_values_above"), v_str("count_values_below"), v_str("entries_between_values"), v_str("values_between_values")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion12_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_entries"), v_str("second_quarter_entries"), v_str("third_quarter_entries"), v_str("fourth_quarter_entries"), v_str("count_values_at_least"), v_str("count_values_at_most"), v_str("entries_above_values"), v_str("entries_below_values"), v_str("values_above_values"), v_str("values_below_values"), v_str("adjacent_value_maxima"), v_str("adjacent_value_minima"), v_str("adjacent_value_averages")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_dict_expansion13_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first"), v_str("last")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))]));
    }
    return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first")))), { let v_target = v_target.clone(); move || py_subscript(&cell_load(&v_target, "target"), &v_int(0)) }, { let v_target = v_target.clone(); move || py_subscript(&cell_load(&v_target, "target"), &py_unary("-", &v_int(1))) });
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take"), v_str("drop")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take")))) {
        return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("flatten")))) {
    cell_store(&v_flattened, v_list(vec![]));
    let t3_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
        let t6_unpack = py_unpack(&t5_item, 2);
        cell_store(&v_index, t6_unpack[0].clone());
        cell_store(&v_item, t6_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_flattened, "flattened"), "extend", &[cell_load(&v_item, "item")]);
    }
    return cell_load(&v_flattened, "flattened");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chunk")))) {
    cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": chunk の大きさは 1 以上で書いてください"]))]));
    }
    return { let v_target = v_target.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t7_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_size, "size")]));
    loop {
        let Some(t8_item) = py_iter_next(&t7_iter) else { break; };
        cell_store(&v_start, t8_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))]));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zip_lists")))) {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_lists の 2 つのリストは同じ長さで書いてください（", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個と ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), 0, ""), " 個です）"]))]));
    }
    return { let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t9_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t10_item) = py_iter_next(&t9_iter) else { break; };
        let t11_unpack = py_unpack(&t10_item, 2);
        cell_store(&v_left, t11_unpack[0].clone());
        cell_store(&v_right, t11_unpack[1].clone());
        items.push(v_list(vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")]));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        return v_list(vec![]);
    }
    cell_store(&v_shift, py_bin_op("%", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_shift, "shift"), &v_int(0)))) {
        return py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]);
    }
    return py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_shift, "shift")), stop: v_none(), step: v_none() })))]), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &cell_load(&v_shift, "shift")), step: v_none() })))]));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("insert_at"), v_str("remove_at"), v_str("replace_at")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_position, py_call_method(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &py_kwargs(vec![(Some("allow_end"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_at"))))])));
    cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_at")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "insert", &[cell_load(&v_position, "position"), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]);
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_at")))) {
            py_del_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"));
        } else {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_at")))) {
    cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    let t12_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_second, "second")), py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"))]), 2);
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"), &t12_unpack[0].clone());
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_second, "second"), &t12_unpack[1].clone());
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_value"), v_str("replace_value"), v_str("count_value"), v_str("last_index_of")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_positions, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t13_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t14_item) = py_iter_next(&t13_iter) else { break; };
        let t15_unpack = py_unpack(&t14_item, 2);
        cell_store(&v_position, t15_unpack[0].clone());
        cell_store(&v_item, t15_unpack[1].clone());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
            items.push(cell_load(&v_position, "position"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_value")))) {
        return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_positions, "positions")]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("last_index_of")))) {
        return py_cond(py_truthy(&cell_load(&v_positions, "positions")), { let v_positions = v_positions.clone(); move || py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))) }, move || py_unary("-", &v_int(1)));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_positions, "positions")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値はリストにありません"]))]));
    }
    cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_value")))) {
        py_del_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)));
    } else {
        let t16_iter = py_iterate(&cell_load(&v_positions, "positions"));
        loop {
            let Some(t18_item) = py_iter_next(&t16_iter) else { break; };
            cell_store(&v_position, t18_item);
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice_list")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_list の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_list の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_list の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]);
}
cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_plucked, v_list(vec![]));
let t19_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t21_item) = py_iter_next(&t19_iter) else { break; };
    cell_store(&v_item, t21_item);
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": pluck できるのは辞書だけのリストです"]))]));
    }
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_item, "item")]), 0, "")]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_plucked, "plucked"), "append", &[py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))]);
}
return cell_load(&v_plucked, "plucked");
})), ("_list_expansion3_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t22_bound = py_bind("_list_expansion3_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t22_bound[0].clone());
let v_values = cell(t22_bound[1].clone());
let v_line = cell(t22_bound[2].clone());
let v_self = cell(self_value.clone());
let v_difference = cell(v_unbound());
let v_differences = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_lefts = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_other = cell(v_unbound());
let v_position = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_rights = cell(v_unbound());
let v_rows = cell(v_unbound());
let v_running = cell(v_unbound());
let v_size = cell(v_unbound());
let v_target = cell(v_unbound());
let v_totals = cell(v_unbound());
let v_type_name = cell(v_unbound());
let v_value = cell(v_unbound());
let v_width = cell(v_unbound());
py_run_func({ let v_difference = v_difference.clone(); let v_differences = v_differences.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_lefts = v_lefts.clone(); let v_line = v_line.clone(); let v_matched = v_matched.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_position = v_position.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_rights = v_rights.clone(); let v_rows = v_rows.clone(); let v_running = v_running.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_target = v_target.clone(); let v_totals = v_totals.clone(); let v_type_name = v_type_name.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_width = v_width.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("concat_lists")))) {
        cell_store(&v_result, v_list(vec![]));
        let t23_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_values, "values")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t25_item) = py_iter_next(&t23_iter) else { break; };
            let t26_unpack = py_unpack(&t25_item, 2);
            cell_store(&v_index, t26_unpack[0].clone());
            cell_store(&v_value, t26_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": concat_lists の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "extend", &[cell_load(&v_value, "value")]);
            if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": concat_lists の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
            }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("map_list")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_map_list_builtin", &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_list_type")))) {
        cell_store(&v_type_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_list_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))]));
        }
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t27_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t28_item) = py_iter_next(&t27_iter) else { break; };
        cell_store(&v_item, t28_item);
        if py_truthy(&v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_type_builtin", &[v_str("type_of"), cell_load(&v_item, "item")]), &cell_load(&v_type_name, "type_name")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("partition_value")))) {
        cell_store(&v_matched, v_list(vec![]));
        cell_store(&v_rest, v_list(vec![]));
        let t29_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t31_item) = py_iter_next(&t29_iter) else { break; };
            cell_store(&v_item, t31_item);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
                let _ = py_call_method_no_kw(&cell_load(&v_matched, "matched"), "append", &[cell_load(&v_item, "item")]);
            } else {
                let _ = py_call_method_no_kw(&cell_load(&v_rest, "rest"), "append", &[cell_load(&v_item, "item")]);
            }
        }
        signal_return(v_list(vec![cell_load(&v_matched, "matched"), cell_load(&v_rest, "rest")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_at")))) {
        cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_at の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
        }
        signal_return(v_list(vec![py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))]), py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("windows")))) {
        cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": windows の大きさは 1 以上で書いてください"]))]));
        }
        signal_return({ let v_target = v_target.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t32_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_size, "size")), &v_int(1))]));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_start, t33_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interleave")))) {
        cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_result, v_list(vec![]));
        let t34_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("max"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])])]));
        loop {
            let Some(t36_item) = py_iter_next(&t34_iter) else { break; };
            cell_store(&v_index, t36_item);
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"))]);
            }
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_index, "index"))]);
            }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("transpose")))) {
        cell_store(&v_rows, v_list(vec![]));
        cell_store(&v_width, v_none());
        let t37_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t39_item) = py_iter_next(&t37_iter) else { break; };
            let t40_unpack = py_unpack(&t39_item, 2);
            cell_store(&v_index, t40_unpack[0].clone());
            cell_store(&v_item, t40_unpack[1].clone());
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": transpose の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))]));
            }
            if py_truthy(&v_bool(py_is(&cell_load(&v_width, "width"), &v_none()))) {
                cell_store(&v_width, py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]));
            } else {
                if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]), &cell_load(&v_width, "width")))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": transpose の行の長さはそろえて書いてください（1 番目は ", &py_fstr_value(&cell_load(&v_width, "width"), 0, ""), " 個、", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]), 0, ""), " 個です）"]))]));
                }
            }
            let _ = py_call_method_no_kw(&cell_load(&v_rows, "rows"), "append", &[cell_load(&v_item, "item")]);
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_width = v_width.clone(); move || v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0))) })) {
            signal_return(v_list(vec![]));
        }
        signal_return({ let v_width = v_width.clone(); let v_rows = v_rows.clone(); {
    let v_column = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t41_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_width, "width")]));
    loop {
        let Some(t42_item) = py_iter_next(&t41_iter) else { break; };
        cell_store(&v_column, t42_item);
        items.push({ let v_rows = v_rows.clone(); let v_column = v_column.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t43_iter = py_iterate(&cell_load(&v_rows, "rows"));
    loop {
        let Some(t44_item) = py_iter_next(&t43_iter) else { break; };
        cell_store(&v_row, t44_item);
        items.push(py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_column, "column")));
    }
    v_list(items)
} });
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("unzip_lists")))) {
        cell_store(&v_lefts, v_list(vec![]));
        cell_store(&v_rights, v_list(vec![]));
        let t45_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t47_item) = py_iter_next(&t45_iter) else { break; };
            let t48_unpack = py_unpack(&t47_item, 2);
            cell_store(&v_index, t48_unpack[0].clone());
            cell_store(&v_item, t48_unpack[1].clone());
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")]))), { let v_item = v_item.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]), &v_int(2))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unzip_lists の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は2 個のリストで書いてください"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_lefts, "lefts"), "append", &[py_subscript(&cell_load(&v_item, "item"), &v_int(0))]);
            let _ = py_call_method_no_kw(&cell_load(&v_rights, "rights"), "append", &[py_subscript(&cell_load(&v_item, "item"), &v_int(1))]);
        }
        signal_return(v_list(vec![cell_load(&v_lefts, "lefts"), cell_load(&v_rights, "rights")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("enumerate_list")))) {
        signal_return({ let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t49_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t50_item) = py_iter_next(&t49_iter) else { break; };
        let t51_unpack = py_unpack(&t50_item, 2);
        cell_store(&v_index, t51_unpack[0].clone());
        cell_store(&v_item, t51_unpack[1].clone());
        items.push(py_dict_literal(vec![(Some(v_str("index")), cell_load(&v_index, "index")), (Some(v_str("value")), cell_load(&v_item, "item"))]));
    }
    v_list(items)
} });
    }
    let t52_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t54_item) = py_iter_next(&t52_iter) else { break; };
        cell_store(&v_item, t54_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))]));
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_collection.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))]));
        }
    }
    let t56_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_totals = v_totals.clone(); let v_running = v_running.clone(); let v_item = v_item.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_differences = v_differences.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_sum")))) {
        cell_store(&v_totals, v_list(vec![]));
        cell_store(&v_running, v_int(0));
        let t58_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t60_item) = py_iter_next(&t58_iter) else { break; };
            cell_store(&v_item, t60_item);
            cell_store(&v_running, py_bin_op("+", &cell_load(&v_running, "running"), &cell_load(&v_item, "item")));
            if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_running, "running"), py_builtin("float")]), { let v_running = v_running.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_collection.math"), "math"), "isfinite", &[cell_load(&v_running, "running")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_totals, "totals"), "append", &[cell_load(&v_running, "running")]);
        }
        signal_return(cell_load(&v_totals, "totals"));
    }
    cell_store(&v_differences, { let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t61_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t62_item) = py_iter_next(&t61_iter) else { break; };
        cell_store(&v_index, t62_item);
        items.push(py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"))));
    }
    v_list(items)
} });
} }));
    match t56_result {
        Ok(()) => {}
        Err(t57_exc) => {
            let t57_exc = match t57_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t63_matched = false;
            if !t63_matched && py_exc_matches(&t57_exc, &py_builtin("OverflowError")) {
                t63_matched = true;
                py_current_exc_push(t57_exc.clone());
                let t64_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t64_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t63_matched {
                py_raise_value(t57_exc);
            }
        }
    }
    let t65_iter = py_iterate(&cell_load(&v_differences, "differences"));
    loop {
        let Some(t67_item) = py_iter_next(&t65_iter) else { break; };
        cell_store(&v_difference, t67_item);
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_difference, "difference"), py_builtin("float")]), { let v_difference = v_difference.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_collection.math"), "math"), "isfinite", &[cell_load(&v_difference, "difference")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
        }
    }
    signal_return(cell_load(&v_differences, "differences"));
} })
})), ("_map_list_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t68_bound = py_bind("_map_list_builtin", &["target", "operation", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t68_bound[0].clone());
let v_operation = cell(t68_bound[1].clone());
let v_line = cell(t68_bound[2].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("text"), v_str("number"), v_str("upper"), v_str("lower"), v_str("trim"), v_str("abs"), v_str("negate")]), &cell_load(&v_operation, "operation")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の変換は \"text\" / \"number\" / \"upper\" / \"lower\" / \"trim\" / \"abs\" / \"negate\" のどれかで書いてください"]))]));
}
cell_store(&v_result, v_list(vec![]));
let t69_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t71_item) = py_iter_next(&t69_iter) else { break; };
    let t72_unpack = py_unpack(&t71_item, 2);
    cell_store(&v_index, t72_unpack[0].clone());
    cell_store(&v_item, t72_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("text")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_item, "item")])]);
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("number")))) {
            let t74_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_number", &[cell_load(&v_item, "item"), cell_load(&v_line, "line")])]);
} }));
            match t74_result {
                Ok(()) => {}
                Err(t75_exc) => {
                    let t75_exc = match t75_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t76_matched = false;
                    if !t76_matched && py_exc_matches(&t75_exc, &py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError")) {
                        t76_matched = true;
                        py_current_exc_push(t75_exc.clone());
                        let t77_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_index = v_index.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目を数値に変換できません"]))]));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t77_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t76_matched {
                        py_raise_value(t75_exc);
                    }
                }
            }
        } else {
            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("upper"), v_str("lower"), v_str("trim")]), &cell_load(&v_operation, "operation")))) {
                if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("str")])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))]));
                }
                if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("upper")))) {
                    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_item, "item"), "upper", &[])]);
                } else {
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("lower")))) {
                        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_item, "item"), "lower", &[])]);
                    } else {
                        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_item, "item"), "strip", &[])]);
                    }
                }
            } else {
                if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は数値で書いてください"]))]));
                }
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("abs")))), { let v_item = v_item.clone(); move || py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_item, "item")]) }, { let v_item = v_item.clone(); move || py_unary("-", &cell_load(&v_item, "item")) })]);
            }
        }
    }
}
return cell_load(&v_result, "result");
})), ("_list_expansion4_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t78_bound = py_bind("_list_expansion4_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t78_bound[0].clone());
let v_values = cell(t78_bound[1].clone());
let v_line = cell(t78_bound[2].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_direction = cell(v_unbound());
let v_groups = cell(v_unbound());
let v_heads = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_lists = cell(v_unbound());
let v_other = cell(v_unbound());
let v_pairs = cell(v_unbound());
let v_part = cell(v_unbound());
let v_position = cell(v_unbound());
let v_result = cell(v_unbound());
let v_runs = cell(v_unbound());
let v_shortest = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dedupe_adjacent")))) {
    cell_store(&v_result, v_list(vec![]));
    let t79_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t81_item) = py_iter_next(&t79_iter) else { break; };
        cell_store(&v_item, t81_item);
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_result, "result"))), { let v_self = v_self.clone(); let v_result = v_result.clone(); let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_result, "result"), &py_unary("-", &v_int(1))), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])]))) })) {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_item, "item")]);
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("runs_of")))) {
    cell_store(&v_runs, v_list(vec![]));
    let t82_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
        cell_store(&v_item, t84_item);
        if py_truthy(&py_and(&cell_load(&v_runs, "runs"), { let v_self = v_self.clone(); let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), &v_int(0)), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])]) })) {
            let t85_obj = py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1)));
            let t86_idx = v_int(1);
            py_set_item(&t85_obj, &t86_idx, &py_aug_assign("+", &py_subscript(&t85_obj, &t86_idx), &v_int(1)));
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_runs, "runs"), "append", &[v_list(vec![cell_load(&v_item, "item"), v_int(1)])]);
        }
    }
    return cell_load(&v_runs, "runs");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_by_value")))) {
    cell_store(&v_groups, v_list(vec![v_list(vec![])]));
    let t87_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t89_item) = py_iter_next(&t87_iter) else { break; };
        cell_store(&v_item, t89_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
            let _ = py_call_method_no_kw(&cell_load(&v_groups, "groups"), "append", &[v_list(vec![])]);
        } else {
            let _ = py_call_method_no_kw(&py_subscript(&cell_load(&v_groups, "groups"), &py_unary("-", &v_int(1))), "append", &[cell_load(&v_item, "item")]);
        }
    }
    return cell_load(&v_groups, "groups");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_of")))) {
    return { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t90_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t91_item) = py_iter_next(&t90_iter) else { break; };
        let t92_unpack = py_unpack(&t91_item, 2);
        cell_store(&v_position, t92_unpack[0].clone());
        cell_store(&v_item, t92_unpack[1].clone());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
            items.push(cell_load(&v_position, "position"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("starts_with_list"), v_str("ends_with_list")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        return v_bool(false);
    }
    cell_store(&v_part, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("starts_with_list")))), { let v_target = v_target.clone(); let v_other = v_other.clone(); move || py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), step: v_none() }))) }, { let v_target = v_target.clone(); let v_other = v_other.clone(); move || py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), stop: v_none(), step: v_none() }))) }));
    return py_call_no_kw(&py_builtin("all"), &[{ let v_part = v_part.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_part, "part"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t93_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t93_pull = t93_pull.clone(); let v_part = v_part.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t94_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t94_item) = t94_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t95_unpack = py_unpack(&t94_item, 2);
                cell_store(&v_left, t95_unpack[0].clone());
                cell_store(&v_right, t95_unpack[1].clone());
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_left, "left"), cell_load(&v_right, "right"), py_call_no_kw(&py_builtin("set"), &[])]));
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
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("common_prefix"), v_str("common_suffix")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_lists, v_list(vec![]));
    let t96_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t98_item) = py_iter_next(&t96_iter) else { break; };
        let t99_unpack = py_unpack(&t98_item, 2);
        cell_store(&v_index, t99_unpack[0].clone());
        cell_store(&v_item, t99_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_lists, "lists"), "append", &[cell_load(&v_item, "item")]);
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lists, "lists")))) {
        return v_list(vec![]);
    }
    cell_store(&v_shortest, py_call_no_kw(&py_builtin("min"), &[{ let v_lists = v_lists.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lists, "lists")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t100_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t100_pull = t100_pull.clone(); let v_lists = v_lists.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t101_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t101_item) = t101_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t101_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]));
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
    cell_store(&v_count, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &cell_load(&v_shortest, "shortest")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_prefix")))) {
            cell_store(&v_heads, { let v_lists = v_lists.clone(); let v_count = v_count.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t103_iter = py_iterate(&cell_load(&v_lists, "lists"));
    loop {
        let Some(t104_item) = py_iter_next(&t103_iter) else { break; };
        cell_store(&v_item, t104_item);
        items.push(py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_count, "count")));
    }
    v_list(items)
} });
        } else {
            cell_store(&v_heads, { let v_lists = v_lists.clone(); let v_count = v_count.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t105_iter = py_iterate(&cell_load(&v_lists, "lists"));
    loop {
        let Some(t106_item) = py_iter_next(&t105_iter) else { break; };
        cell_store(&v_item, t106_item);
        items.push(py_subscript(&cell_load(&v_item, "item"), &py_bin_op("-", &py_unary("-", &v_int(1)), &cell_load(&v_count, "count"))));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_heads = v_heads.clone(); let v_self = v_self.clone(); {
    let v_head = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_heads, "heads"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t107_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_head = v_head.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t107_pull = t107_pull.clone(); let v_heads = v_heads.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t108_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t108_item) = t108_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_head, t108_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_heads, "heads"), &v_int(0)), cell_load(&v_head, "head"), py_call_no_kw(&py_builtin("set"), &[])]));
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
            break;
        }
        cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_prefix")))) {
        return py_call_no_kw(&py_builtin("list"), &[py_subscript(&py_subscript(&cell_load(&v_lists, "lists"), &v_int(0)), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_count, "count"), &v_int(0)))) {
        return v_list(vec![]);
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&py_subscript(&cell_load(&v_lists, "lists"), &v_int(0)), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_lists, "lists"), &v_int(0))]), &cell_load(&v_count, "count")), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("move_to_front"), v_str("move_to_back")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    cell_store(&v_item, py_call_method_no_kw(&cell_load(&v_result, "result"), "pop", &[cell_load(&v_position, "position")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_to_front")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "insert", &[v_int(0), cell_load(&v_item, "item")]);
    } else {
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_item, "item")]);
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pair_up")))) {
    return { let v_target = v_target.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t109_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), v_int(2)]));
    loop {
        let Some(t110_item) = py_iter_next(&t109_iter) else { break; };
        cell_store(&v_start, t110_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(2)), step: v_none() })))]));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_sorted_list")))) {
    cell_store(&v_direction, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str("asc")));
    if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("asc"), v_str("desc")]), &cell_load(&v_direction, "direction")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の向きは \"asc\" か \"desc\" で書いてください"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
    cell_store(&v_pairs, py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("asc")))) {
        return py_call_no_kw(&py_builtin("all"), &[{ let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_pairs, "pairs")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t111_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t111_pull = t111_pull.clone(); let v_pairs = v_pairs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t112_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t112_item) = t112_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t113_unpack = py_unpack(&t112_item, 2);
                cell_store(&v_left, t113_unpack[0].clone());
                cell_store(&v_right, t113_unpack[1].clone());
                return Some(v_bool(py_compare_op("<=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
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
    return py_call_no_kw(&py_builtin("all"), &[{ let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_pairs, "pairs")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t114_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t114_pull = t114_pull.clone(); let v_pairs = v_pairs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t115_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t115_item) = t115_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t116_unpack = py_unpack(&t115_item, 2);
                cell_store(&v_left, t116_unpack[0].clone());
                cell_store(&v_right, t116_unpack[1].clone());
                return Some(v_bool(py_compare_op(">=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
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
cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]) })))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": insert_sorted の値は数値か文字列で書いてください"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_target, "target")), ArgPart::Arg(cell_load(&v_value, "value"))])), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t117_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t117_pull = t117_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t118_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t118_item) = t118_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t119_unpack = py_unpack(&t118_item, 2);
                cell_store(&v_left, t119_unpack[0].clone());
                cell_store(&v_right, t119_unpack[1].clone());
                return Some(v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": insert_sorted できるのは小さい順に並んだリストだけです"]))]));
}
cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
cell_store(&v_position, v_int(0));
while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]))), { let v_result = v_result.clone(); let v_position = v_position.clone(); let v_value = v_value.clone(); move || v_bool(py_compare_op("<=", &py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_position, "position")), &cell_load(&v_value, "value"))) })) {
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
}
let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "insert", &[cell_load(&v_position, "position"), cell_load(&v_value, "value")]);
return cell_load(&v_result, "result");
})), ("_list_expansion5_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t121_bound = py_bind("_list_expansion5_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t121_bound[0].clone());
let v_values = cell(t121_bound[1].clone());
let v_line = cell(t121_bound[2].clone());
let v_self = cell(self_value.clone());
let v_best = cell(v_unbound());
let v_best_count = cell(v_unbound());
let v_best_value = cell(v_unbound());
let v_better = cell(v_unbound());
let v_count = cell(v_unbound());
let v_current_count = cell(v_unbound());
let v_current_value = cell(v_unbound());
let v_end = cell(v_unbound());
let v_flattened = cell(v_unbound());
let v_interval = cell(v_unbound());
let v_length = cell(v_unbound());
let v_other = cell(v_unbound());
let v_padding = cell(v_unbound());
let v_position = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let v_visit = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_while_value"), v_str("drop_while_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, v_int(0));
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))), { let v_self = v_self.clone(); let v_target = v_target.clone(); let v_count = v_count.clone(); let v_values = v_values.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_count, "count")), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])]) })) {
        cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_while_value")))) {
        return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("every_nth")))) {
    cell_store(&v_interval, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_interval, "interval"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": every_nth の間隔は 1 以上で書いてください"]))]));
    }
    cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]) }, move || v_int(0)));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": every_nth の開始位置は 0 以上で書いてください"]))]));
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: cell_load(&v_interval, "interval") })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pad_start_list"), v_str("pad_end_list")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("長さ")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長さは 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_length, "length"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_length, "length")))) {
        return py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]);
    }
    cell_store(&v_padding, py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), &py_bin_op("-", &cell_load(&v_length, "length"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pad_start_list")))) {
        return py_bin_op("+", &cell_load(&v_padding, "padding"), &py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    }
    return py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]), &cell_load(&v_padding, "padding"));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_range")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_range の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_range の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_range の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
    }
    return py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))]), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_list_at")))) {
    cell_store(&v_position, py_call_method(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &py_kwargs(vec![(Some("allow_end"), v_bool(true))])));
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": insert_list_at の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
    }
    return py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))]), &py_call_no_kw(&py_builtin("list"), &[cell_load(&v_other, "other")])), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))]));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("arg_min"), v_str("arg_max")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
    cell_store(&v_best, v_int(0));
    let t123_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])]));
    loop {
        let Some(t125_item) = py_iter_next(&t123_iter) else { break; };
        cell_store(&v_position, t125_item);
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("arg_min")))) {
            cell_store(&v_better, v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_best, "best")))));
        } else {
            cell_store(&v_better, v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_best, "best")))));
        }
        if py_truthy(&cell_load(&v_better, "better")) {
            cell_store(&v_best, cell_load(&v_position, "position"));
        }
    }
    return cell_load(&v_best, "best");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_run")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストのlongest_runは求められません"]))]));
    }
    cell_store(&v_best_value, py_subscript(&cell_load(&v_target, "target"), &v_int(0)));
    cell_store(&v_best_count, v_int(1));
    cell_store(&v_current_value, py_subscript(&cell_load(&v_target, "target"), &v_int(0)));
    cell_store(&v_current_count, v_int(1));
    let t126_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])]));
    loop {
        let Some(t128_item) = py_iter_next(&t126_iter) else { break; };
        cell_store(&v_position, t128_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_position, "position"), &v_int(1))), py_call_no_kw(&py_builtin("set"), &[])])) {
            cell_store(&v_current_count, py_aug_assign("+", &cell_load(&v_current_count, "current_count"), &v_int(1)));
        } else {
            cell_store(&v_current_value, py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")));
            cell_store(&v_current_count, v_int(1));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_current_count, "current_count"), &cell_load(&v_best_count, "best_count")))) {
            cell_store(&v_best_value, cell_load(&v_current_value, "current_value"));
            cell_store(&v_best_count, cell_load(&v_current_count, "current_count"));
        }
    }
    return v_list(vec![cell_load(&v_best_value, "best_value"), cell_load(&v_best_count, "best_count")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("all_equal")))) {
    return py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); let v_self = v_self.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t129_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t129_pull = t129_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t130_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t130_item) = t130_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t130_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &v_int(0)), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])]));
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("prefixes")))) {
    cell_store(&v_total, py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prefixes の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
    }
    return { let v_target = v_target.clone(); {
    let v_count = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t131_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t132_item) = py_iter_next(&t131_iter) else { break; };
        cell_store(&v_count, t132_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
    }
    v_list(items)
} };
}
cell_store(&v_flattened, v_list(vec![]));
cell_store(&v_visit, { let v_line = v_line.clone(); let v_visit = v_visit.clone(); let v_flattened = v_flattened.clone(); py_func("visit", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t133_bound = py_bind("visit", &["items", "path"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t133_bound[0].clone());
let v_path = cell(t133_bound[1].clone());
let v_item = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&cell_load(&v_path, "path"), &py_call_no_kw(&py_builtin("id"), &[cell_load(&v_items, "items")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_deep できるのは自分自身を含まないリストだけです"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_path, "path"), "add", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_items, "items")])]);
let t140_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_item = v_item.clone(); let v_items = v_items.clone(); let v_visit = v_visit.clone(); let v_path = v_path.clone(); let v_flattened = v_flattened.clone(); let v_line = v_line.clone(); move || {
    let t135_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_item = v_item.clone(); let v_items = v_items.clone(); let v_visit = v_visit.clone(); let v_path = v_path.clone(); let v_flattened = v_flattened.clone(); let v_line = v_line.clone(); move || {
    let t137_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t139_item) = py_iter_next(&t137_iter) else { break; };
        cell_store(&v_item, t139_item);
        if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")])) {
            let _ = py_call_no_kw(&cell_load(&v_visit, "visit"), &[cell_load(&v_item, "item"), cell_load(&v_path, "path")]);
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_flattened, "flattened"), "append", &[cell_load(&v_item, "item")]);
            if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_flattened, "flattened")]), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_deep の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
            }
        }
    }
} }));
    match t135_result {
        Ok(()) => {}
        Err(t136_exc) => {
            std::panic::resume_unwind(t136_exc);
        }
    }
} }));
let _ = py_call_method_no_kw(&cell_load(&v_path, "path"), "discard", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_items, "items")])]);
if let Err(payload) = t140_result {
    std::panic::resume_unwind(payload);
}
v_none()
}) });
let _ = py_call_no_kw(&cell_load(&v_visit, "visit"), &[cell_load(&v_target, "target"), py_call_no_kw(&py_builtin("set"), &[])]);
return cell_load(&v_flattened, "flattened");
})), ("_list_expansion6_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t141_bound = py_bind("_list_expansion6_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t141_bound[0].clone());
let v_values = cell(t141_bound[1].clone());
let v_line = cell(t141_bound[2].clone());
let v_self = cell(self_value.clone());
let v_best = cell(v_unbound());
let v_better = cell(v_unbound());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_other = cell(v_unbound());
let v_position = cell(v_unbound());
let v_result_length = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("suffixes")))) {
    cell_store(&v_total, py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": suffixes の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
    }
    return { let v_target = v_target.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t142_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t143_item) = py_iter_next(&t142_iter) else { break; };
        cell_store(&v_start, t143_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))]));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last"), v_str("drop_last")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_last")))) {
        return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_no_kw(&py_builtin("max"), &[v_int(0), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_count, "count"))]), stop: v_none(), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_no_kw(&py_builtin("max"), &[v_int(0), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_count, "count"))]), step: v_none() })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_until_value"), v_str("drop_until_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_position, py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]));
    let t144_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t146_item) = py_iter_next(&t144_iter) else { break; };
        let t147_unpack = py_unpack(&t146_item, 2);
        cell_store(&v_index, t147_unpack[0].clone());
        cell_store(&v_item, t147_unpack[1].clone());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
            cell_store(&v_position, cell_load(&v_index, "index"));
            break;
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_until_value")))) {
        return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("repeat_list")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_list の回数は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_count, "count")), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_list の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
    }
    return py_bin_op("*", &py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]), &cell_load(&v_count, "count"));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_range")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
    }
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result_length, py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
    }
    return py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))]), &py_call_no_kw(&py_builtin("list"), &[cell_load(&v_other, "other")])), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))]));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_distinct"), v_str("mode_value"), v_str("least_common_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_kinds, v_list(vec![]));
    let t148_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t150_item) = py_iter_next(&t148_iter) else { break; };
        cell_store(&v_item, t150_item);
        let t151_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
        let mut t152_broke = false;
        loop {
            let Some(t153_item) = py_iter_next(&t151_iter) else { break; };
            cell_store(&v_kind, t153_item);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])])) {
                py_set_item(&cell_load(&v_kind, "kind"), &v_int(1), &py_bin_op("+", &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &v_int(1)));
                t152_broke = true;
                break;
            }
        }
        if !t152_broke {
            let _ = py_call_method_no_kw(&cell_load(&v_kinds, "kinds"), "append", &[v_list(vec![cell_load(&v_item, "item"), v_int(1)])]);
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_distinct")))) {
        return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kinds, "kinds")]);
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_kinds, "kinds")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
    }
    cell_store(&v_best, py_subscript(&cell_load(&v_kinds, "kinds"), &v_int(0)));
    let t154_iter = py_iterate(&py_subscript(&cell_load(&v_kinds, "kinds"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t156_item) = py_iter_next(&t154_iter) else { break; };
        cell_store(&v_kind, t156_item);
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mode_value")))) {
            cell_store(&v_better, v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_best, "best"), &v_int(1))]))));
        } else {
            cell_store(&v_better, v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_best, "best"), &v_int(1))]))));
        }
        if py_truthy(&cell_load(&v_better, "better")) {
            cell_store(&v_best, cell_load(&v_kind, "kind"));
        }
    }
    return py_subscript(&cell_load(&v_best, "best"), &v_int(0));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_ratio")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストのvalue_ratioは求められません"]))]));
    }
    cell_store(&v_matched, py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t157_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t157_pull = t157_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t158_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t158_item) = t158_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t158_item);
                if !(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])]))) { continue; }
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
    return py_bin_op("/", &cell_load(&v_matched, "matched"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_palindrome_list")))) {
    return py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); let v_self = v_self.clone(); {
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t159_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t159_pull = t159_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t160_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t160_item) = t160_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_index, t160_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)), &cell_load(&v_index, "index"))), py_call_no_kw(&py_builtin("set"), &[])]));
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
cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
    return v_bool(false);
}
return py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_start = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), &v_int(1))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t161_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_start = v_start.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t161_pull = t161_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t162_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t162_item) = t162_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_start, t162_item);
                return Some(py_call_no_kw(&py_builtin("all"), &[{ let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t163_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t163_pull = t163_pull.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t164_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t164_item) = t164_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t164_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_offset, "offset"))), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_offset, "offset")), py_call_no_kw(&py_builtin("set"), &[])]));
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
})), ("_list_expansion7_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t165_bound = py_bind("_list_expansion7_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t165_bound[0].clone());
let v_values = cell(t165_bound[1].clone());
let v_line = cell(t165_bound[2].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_item = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_matches_at = cell(v_unbound());
let v_other = cell(v_unbound());
let v_pairs = cell(v_unbound());
let v_position = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_replacement = cell(v_unbound());
let v_result = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("index_of_sublist"), v_str("last_index_of_sublist"), v_str("count_sublist"), v_str("replace_sublist"), v_str("remove_sublist")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_matches_at, { let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); py_func("matches_at", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t166_bound = py_bind("matches_at", &["start"], vec![], &[], vec![], args, kwargs);
let v_start = cell(t166_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_no_kw(&py_builtin("all"), &[{ let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t167_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t167_pull = t167_pull.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t168_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t168_item) = t168_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t168_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_offset, "offset"))), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_offset, "offset")), py_call_no_kw(&py_builtin("set"), &[])]));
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
}) });
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("index_of_sublist"), v_str("last_index_of_sublist"), v_str("count_sublist")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
            return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_sublist")))), move || v_int(0), move || py_unary("-", &v_int(1)));
        }
        cell_store(&v_positions, { let v_target = v_target.clone(); let v_other = v_other.clone(); let v_matches_at = v_matches_at.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t169_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), &v_int(1))]));
    loop {
        let Some(t170_item) = py_iter_next(&t169_iter) else { break; };
        cell_store(&v_start, t170_item);
        if py_truthy(&py_call_no_kw(&cell_load(&v_matches_at, "matches_at"), &[cell_load(&v_start, "start")])) {
            items.push(cell_load(&v_start, "start"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_sublist")))) {
            return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_positions, "positions")]);
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_positions, "positions")))) {
            return py_unary("-", &v_int(1));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("index_of_sublist")))) {
            return py_subscript(&cell_load(&v_positions, "positions"), &v_int(0));
        }
        return py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1)));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_other, "other")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の探す並びは空にできません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_sublist")))) {
        cell_store(&v_replacement, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    } else {
        cell_store(&v_replacement, v_list(vec![]));
    }
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_position, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        if py_truthy(&py_and(&v_bool(py_compare_op("<=", &py_bin_op("+", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))), { let v_matches_at = v_matches_at.clone(); let v_position = v_position.clone(); move || py_call_no_kw(&cell_load(&v_matches_at, "matches_at"), &[cell_load(&v_position, "position")]) })) {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "extend", &[cell_load(&v_replacement, "replacement")]);
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position"))]);
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("duplicate_values"), v_str("singleton_values"), v_str("values_with_count"), v_str("has_duplicates"), v_str("all_distinct")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_kinds, v_list(vec![]));
    let t172_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t174_item) = py_iter_next(&t172_iter) else { break; };
        cell_store(&v_item, t174_item);
        let t175_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
        let mut t176_broke = false;
        loop {
            let Some(t177_item) = py_iter_next(&t175_iter) else { break; };
            cell_store(&v_kind, t177_item);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])])) {
                py_set_item(&cell_load(&v_kind, "kind"), &v_int(1), &py_bin_op("+", &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &v_int(1)));
                t176_broke = true;
                break;
            }
        }
        if !t176_broke {
            let _ = py_call_method_no_kw(&cell_load(&v_kinds, "kinds"), "append", &[v_list(vec![cell_load(&v_item, "item"), v_int(1)])]);
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_duplicates")))) {
        return py_call_no_kw(&py_builtin("any"), &[{ let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_kinds, "kinds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t178_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kind = v_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t178_pull = t178_pull.clone(); let v_kinds = v_kinds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t179_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t179_item) = t179_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kind, t179_item);
                return Some(v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &v_int(1))));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("all_distinct")))) {
        return py_call_no_kw(&py_builtin("all"), &[{ let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_kinds, "kinds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t180_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kind = v_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t180_pull = t180_pull.clone(); let v_kinds = v_kinds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t181_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t181_item) = t181_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kind, t181_item);
                return Some(v_bool(py_eq(&py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &v_int(1))));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("duplicate_values")))) {
        return { let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t182_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t183_item) = py_iter_next(&t182_iter) else { break; };
        cell_store(&v_kind, t183_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &v_int(1)))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} };
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("singleton_values")))) {
        return { let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t184_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t185_item) = py_iter_next(&t184_iter) else { break; };
        cell_store(&v_kind, t185_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &v_int(1)))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} };
    }
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": values_with_count の個数は 1 以上で書いてください"]))]));
    }
    return { let v_kinds = v_kinds.clone(); let v_count = v_count.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t186_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t187_item) = py_iter_next(&t186_iter) else { break; };
        cell_store(&v_kind, t187_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &cell_load(&v_count, "count")))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_pairs")))) {
    return { let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t188_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t189_item) = py_iter_next(&t188_iter) else { break; };
        cell_store(&v_index, t189_item);
        items.push(v_list(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))]));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("expand_runs")))) {
    cell_store(&v_pairs, v_list(vec![]));
    cell_store(&v_total, v_int(0));
    let t190_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t192_item) = py_iter_next(&t190_iter) else { break; };
        cell_store(&v_item, t192_item);
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("list")]))), { let v_item = v_item.clone(); move || v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_item, "item")]), &v_int(2))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_runs の要素は [値, 個数] の組で書いてください"]))]));
        }
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_item, "item"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_runs の個数は 0 以上で書いてください"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_pairs, "pairs"), "append", &[v_tuple(vec![py_subscript(&cell_load(&v_item, "item"), &v_int(0)), cell_load(&v_count, "count")])]);
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_count, "count")));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_runs の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
        }
    }
    return { let v_pairs = v_pairs.clone(); {
    let v__ = cell(v_unbound());
    let v_count = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t193_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t194_item) = py_iter_next(&t193_iter) else { break; };
        let t195_unpack = py_unpack(&t194_item, 2);
        cell_store(&v_value, t195_unpack[0].clone());
        cell_store(&v_count, t195_unpack[1].clone());
        let t196_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
        loop {
            let Some(t197_item) = py_iter_next(&t196_iter) else { break; };
            cell_store(&v__, t197_item);
            items.push(cell_load(&v_value, "value"));
        }
    }
    v_list(items)
} };
}
cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_from_end の位置は 0 以上で書いてください"]))]));
}
if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_from_end の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
}
return py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)), &cell_load(&v_position, "position")));
}))], t1_class_vars.clone());
    g_set("_evaluator_collection._CollectionMixin", t198_class);
}
