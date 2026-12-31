// 📌 生成コード: src/asl/_evaluator_collection.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_collection() {
    g_set("_evaluator_collection.math", py_module_of("math"));
    g_set("_evaluator_collection._LIST_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"));
    g_set("_evaluator_collection.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_collection._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("_evaluator_collection._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t228_class = py_make_class("_CollectionMixin", vec![], vec![("_collection_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
py_run_func({ let v_count = v_count.clone(); let v_end = v_end.clone(); let v_first = v_first.clone(); let v_flattened = v_flattened.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_plucked = v_plucked.clone(); let v_position = v_position.clone(); let v_positions = v_positions.clone(); let v_result = v_result.clone(); let v_second = v_second.clone(); let v_self = v_self.clone(); let v_shift = v_shift.clone(); let v_size = v_size.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("map_list"), v_str("filter_list_type"), v_str("partition_value"), v_str("split_at"), v_str("windows"), v_str("concat_lists"), v_str("interleave"), v_str("transpose"), v_str("unzip_lists"), v_str("enumerate_list"), v_str("cumulative_sum"), v_str("differences")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion3_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("dedupe_adjacent"), v_str("runs_of"), v_str("split_by_value"), v_str("indices_of"), v_str("starts_with_list"), v_str("ends_with_list"), v_str("common_prefix"), v_str("common_suffix"), v_str("move_to_front"), v_str("move_to_back"), v_str("insert_sorted"), v_str("is_sorted_list"), v_str("pair_up")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion4_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_while_value"), v_str("drop_while_value"), v_str("every_nth"), v_str("pad_start_list"), v_str("pad_end_list"), v_str("remove_range"), v_str("insert_list_at"), v_str("arg_min"), v_str("arg_max"), v_str("longest_run"), v_str("all_equal"), v_str("prefixes"), v_str("flatten_deep")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion5_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("suffixes"), v_str("take_last"), v_str("drop_last"), v_str("take_until_value"), v_str("drop_until_value"), v_str("repeat_list"), v_str("replace_range"), v_str("count_distinct"), v_str("mode_value"), v_str("least_common_value"), v_str("value_ratio"), v_str("is_palindrome_list"), v_str("contains_sublist")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion6_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("index_of_sublist"), v_str("last_index_of_sublist"), v_str("count_sublist"), v_str("replace_sublist"), v_str("remove_sublist"), v_str("duplicate_values"), v_str("singleton_values"), v_str("values_with_count"), v_str("has_duplicates"), v_str("all_distinct"), v_str("adjacent_pairs"), v_str("expand_runs"), v_str("nth_from_end")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion7_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_last_value"), v_str("replace_first_value"), v_str("replace_last_value"), v_str("trim_start_value"), v_str("trim_end_value"), v_str("group_consecutive"), v_str("split_into"), v_str("windows_with_step"), v_str("run_lengths"), v_str("run_values"), v_str("count_common"), v_str("is_subset"), v_str("is_disjoint")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion8_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_at_indices"), v_str("drop_at_indices"), v_str("replace_at_indices"), v_str("move_element"), v_str("remove_values"), v_str("keep_values"), v_str("count_runs"), v_str("longest_run_length"), v_str("shortest_run_length"), v_str("most_common_values"), v_str("least_common_values"), v_str("zip_longest_lists"), v_str("transpose_padded")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion9_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("swap_elements"), v_str("reverse_range"), v_str("center_elements"), v_str("count_inversions"), v_str("longest_ascending_run"), v_str("longest_descending_run"), v_str("split_ascending_runs"), v_str("split_descending_runs"), v_str("count_ascending_pairs"), v_str("count_descending_pairs"), v_str("count_equal_pairs"), v_str("adjacent_sums"), v_str("adjacent_products")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion10_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half"), v_str("second_half"), v_str("even_index_elements"), v_str("odd_index_elements"), v_str("local_maxima"), v_str("local_minima"), v_str("remove_min_element"), v_str("remove_max_element"), v_str("sort_range"), v_str("rotate_range"), v_str("adjacent_ratios"), v_str("count_sign_changes"), v_str("count_between")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion11_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third"), v_str("middle_third"), v_str("last_third"), v_str("drop_smallest"), v_str("drop_largest"), v_str("keep_smallest"), v_str("keep_largest"), v_str("adjacent_absolute_differences"), v_str("count_above_value"), v_str("count_below_value"), v_str("indices_between"), v_str("elements_between"), v_str("reverse_sort_range")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion12_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter"), v_str("second_quarter"), v_str("third_quarter"), v_str("fourth_quarter"), v_str("count_at_least_value"), v_str("count_at_most_value"), v_str("indices_above"), v_str("indices_below"), v_str("elements_above"), v_str("elements_below"), v_str("adjacent_maxima"), v_str("adjacent_minima"), v_str("adjacent_averages")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_list_expansion13_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("range_list")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_range_list_builtin"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("repeat_value")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_value の個数は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_value の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        signal_return(py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0))]), &cell_load(&v_count, "count")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("merge_dicts"), v_str("get_or"), v_str("pick"), v_str("omit"), v_str("entries")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("from_entries")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_from_entries_builtin"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("map_values"), v_str("filter_type"), v_str("keep_value"), v_str("drop_value"), v_str("invert_dict"), v_str("rename_keys"), v_str("fill_defaults"), v_str("get_path"), v_str("get_path_or"), v_str("has_value"), v_str("keys_with_value"), v_str("zip_dict"), v_str("sort_dict_by_key"), v_str("sort_dict_by_value")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion2_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sum_values"), v_str("average_values"), v_str("min_entry"), v_str("max_entry"), v_str("type_counts"), v_str("common_keys"), v_str("diff_keys"), v_str("changed_keys"), v_str("deep_merge"), v_str("flatten_dict"), v_str("prefix_keys"), v_str("scale_values")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion3_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("map_keys"), v_str("suffix_keys"), v_str("strip_key_prefix"), v_str("unflatten_dict"), v_str("value_counts"), v_str("median_values"), v_str("product_values"), v_str("top_entries"), v_str("bottom_entries"), v_str("has_path"), v_str("set_path"), v_str("remove_path"), v_str("dict_diff")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion4_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("reverse_dict"), v_str("take_entries"), v_str("drop_entries"), v_str("filter_key_prefix"), v_str("filter_key_suffix"), v_str("strip_key_suffix"), v_str("keys_by_value"), v_str("add_dicts"), v_str("subtract_dicts"), v_str("normalize_values"), v_str("range_values"), v_str("variance_values"), v_str("stddev_values")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion5_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last_entries"), v_str("drop_last_entries"), v_str("first_entry"), v_str("last_entry"), v_str("entry_at"), v_str("filter_key_contains"), v_str("dict_from_keys"), v_str("multiply_dicts"), v_str("clamp_values"), v_str("round_values"), v_str("cumulative_values"), v_str("rank_values"), v_str("distinct_values")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion6_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_with_type"), v_str("entry_with_value"), v_str("last_entry_with_value"), v_str("count_entries_with_value"), v_str("has_duplicate_values"), v_str("swap_keys"), v_str("move_key"), v_str("rotate_entries"), v_str("sort_dict_by_key_length"), v_str("divide_dicts"), v_str("filter_value_range"), v_str("geometric_mean_values"), v_str("harmonic_mean_values")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion7_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_starting_with"), v_str("keys_ending_with"), v_str("keys_containing"), v_str("rename_key"), v_str("put_if_absent"), v_str("replace_dict_value"), v_str("drop_type"), v_str("sort_dict_by_value_length"), v_str("key_length_counts"), v_str("longest_key"), v_str("shortest_key"), v_str("sum_squares_values"), v_str("root_mean_square_values")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion8_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("slice_entries"), v_str("split_entries"), v_str("chunk_entries"), v_str("keys_above_value"), v_str("keys_below_value"), v_str("remove_empty_values"), v_str("fill_missing_keys"), v_str("group_keys_by_type"), v_str("increment_values"), v_str("value_length_counts"), v_str("total_value_length"), v_str("longest_value_key"), v_str("shortest_value_key")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion9_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_at_least_value"), v_str("keys_at_most_value"), v_str("center_entries"), v_str("every_nth_entry"), v_str("reverse_range_entries"), v_str("wrap_values"), v_str("negate_values"), v_str("absolute_values"), v_str("reciprocal_values"), v_str("count_positive_values"), v_str("count_negative_values"), v_str("count_zero_values"), v_str("average_value_length")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion10_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_entries"), v_str("second_half_entries"), v_str("even_index_entries"), v_str("odd_index_entries"), v_str("remove_min_entry"), v_str("remove_max_entry"), v_str("sort_range_entries"), v_str("rotate_range_entries"), v_str("keys_between_values"), v_str("count_values_between"), v_str("square_values"), v_str("sqrt_values"), v_str("sign_values")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion11_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_entries"), v_str("middle_third_entries"), v_str("last_third_entries"), v_str("drop_smallest_entries"), v_str("drop_largest_entries"), v_str("keep_smallest_entries"), v_str("keep_largest_entries"), v_str("adjacent_value_differences"), v_str("reverse_sort_range_entries"), v_str("count_values_above"), v_str("count_values_below"), v_str("entries_between_values"), v_str("values_between_values")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion12_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_entries"), v_str("second_quarter_entries"), v_str("third_quarter_entries"), v_str("fourth_quarter_entries"), v_str("count_values_at_least"), v_str("count_values_at_most"), v_str("entries_above_values"), v_str("entries_below_values"), v_str("values_above_values"), v_str("values_below_values"), v_str("adjacent_value_maxima"), v_str("adjacent_value_minima"), v_str("adjacent_value_averages")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_dict_expansion13_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first"), v_str("last")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))], &Vec::new()));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first")))), { let v_target = v_target.clone(); move || py_subscript(&cell_load(&v_target, "target"), &v_int(0)) }, { let v_target = v_target.clone(); move || py_subscript(&cell_load(&v_target, "target"), &py_unary("-", &v_int(1))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take"), v_str("drop")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("flatten")))) {
        cell_store(&v_flattened, v_list(vec![]));
        let t3_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
            let t6_unpack = py_unpack(&t5_item, 2);
            cell_store(&v_index, t6_unpack[0].clone());
            cell_store(&v_item, t6_unpack[1].clone());
            let t7_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_flattened = v_flattened.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_flattened, "flattened"), "extend"), &vec![cell_load(&v_item, "item")], &Vec::new());
} });
            if t7_code == 1 { break; }
        }
        signal_return(cell_load(&v_flattened, "flattened"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chunk")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": chunk の大きさは 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t8_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_size, "size")], &Vec::new()));
    loop {
        let Some(t9_item) = py_iter_next(&t8_iter) else { break; };
        cell_store(&v_start, t9_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zip_lists")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_lists の 2 つのリストは同じ長さで書いてください（", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個と ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t10_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t11_item) = py_iter_next(&t10_iter) else { break; };
        let t12_unpack = py_unpack(&t11_item, 2);
        cell_store(&v_left, t12_unpack[0].clone());
        cell_store(&v_right, t12_unpack[1].clone());
        items.push(v_list(vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            signal_return(v_list(vec![]));
        }
        cell_store(&v_shift, py_bin_op("%", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_shift, "shift"), &v_int(0)))) {
            signal_return(py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_shift, "shift")), stop: v_none(), step: v_none() })))], &Vec::new()), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &cell_load(&v_shift, "shift")), step: v_none() })))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("insert_at"), v_str("remove_at"), v_str("replace_at")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &py_kwargs(vec![(Some("allow_end"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_at"))))])));
        cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_at")))) {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "insert"), &vec![cell_load(&v_position, "position"), py_subscript(&cell_load(&v_values, "values"), &v_int(2))], &Vec::new());
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_at")))) {
                py_del_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"));
            } else {
                py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_at")))) {
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        let t13_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_second, "second")), py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"))]), 2);
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"), &t13_unpack[0].clone());
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_second, "second"), &t13_unpack[1].clone());
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_value"), v_str("replace_value"), v_str("count_value"), v_str("last_index_of")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_positions, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t14_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t15_item) = py_iter_next(&t14_iter) else { break; };
        let t16_unpack = py_unpack(&t15_item, 2);
        cell_store(&v_position, t16_unpack[0].clone());
        cell_store(&v_item, t16_unpack[1].clone());
        if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
            items.push(cell_load(&v_position, "position"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_value")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_positions, "positions")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("last_index_of")))) {
            signal_return(py_cond(py_truthy(&cell_load(&v_positions, "positions")), { let v_positions = v_positions.clone(); move || py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))) }, move || py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_positions, "positions")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値はリストにありません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_value")))) {
            py_del_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)));
        } else {
            let t17_iter = py_iterate(&cell_load(&v_positions, "positions"));
            loop {
                let Some(t19_item) = py_iter_next(&t17_iter) else { break; };
                cell_store(&v_position, t19_item);
                let t20_code = py_run_loop_body({ let v_result = v_result.clone(); let v_position = v_position.clone(); let v_values = v_values.clone(); move || {
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
} });
                if t20_code == 1 { break; }
            }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice_list")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_list の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_list の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_list の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
    }
    cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_plucked, v_list(vec![]));
    let t21_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t23_item) = py_iter_next(&t21_iter) else { break; };
        cell_store(&v_item, t23_item);
        let t24_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_plucked = v_plucked.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": pluck できるのは辞書だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_collection._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_item, "item")], &Vec::new()), 0, "")]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_plucked, "plucked"), "append"), &vec![py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))], &Vec::new());
} });
        if t24_code == 1 { break; }
    }
    signal_return(cell_load(&v_plucked, "plucked"));
} })
})), ("_list_expansion3_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("_list_expansion3_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t25_bound[0].clone());
let v_values = cell(t25_bound[1].clone());
let v_line = cell(t25_bound[2].clone());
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
        let t26_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_values, "values")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t28_item) = py_iter_next(&t26_iter) else { break; };
            let t29_unpack = py_unpack(&t28_item, 2);
            cell_store(&v_index, t29_unpack[0].clone());
            cell_store(&v_value, t29_unpack[1].clone());
            let t30_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": concat_lists の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "extend"), &vec![cell_load(&v_value, "value")], &Vec::new());
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": concat_lists の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
    }
} });
            if t30_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("map_list")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_map_list_builtin"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_list_type")))) {
        cell_store(&v_type_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_list_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t31_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t32_item) = py_iter_next(&t31_iter) else { break; };
        cell_store(&v_item, t32_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_type_builtin"), &vec![v_str("type_of"), cell_load(&v_item, "item")], &Vec::new()), &cell_load(&v_type_name, "type_name")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("partition_value")))) {
        cell_store(&v_matched, v_list(vec![]));
        cell_store(&v_rest, v_list(vec![]));
        let t33_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t35_item) = py_iter_next(&t33_iter) else { break; };
            cell_store(&v_item, t35_item);
            let t36_code = py_run_loop_body({ let v_self = v_self.clone(); let v_item = v_item.clone(); let v_values = v_values.clone(); let v_matched = v_matched.clone(); let v_rest = v_rest.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_matched, "matched"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_rest, "rest"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    }
} });
            if t36_code == 1 { break; }
        }
        signal_return(v_list(vec![cell_load(&v_matched, "matched"), cell_load(&v_rest, "rest")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_at")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_at の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(v_list(vec![py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))], &Vec::new()), py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))], &Vec::new())]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("windows")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": windows の大きさは 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t37_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_size, "size")), &v_int(1))], &Vec::new()));
    loop {
        let Some(t38_item) = py_iter_next(&t37_iter) else { break; };
        cell_store(&v_start, t38_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interleave")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, v_list(vec![]));
        let t39_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("max"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())], &Vec::new())], &Vec::new()));
        loop {
            let Some(t41_item) = py_iter_next(&t39_iter) else { break; };
            cell_store(&v_index, t41_item);
            let t42_code = py_run_loop_body({ let v_index = v_index.clone(); let v_target = v_target.clone(); let v_result = v_result.clone(); let v_other = v_other.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"))], &Vec::new());
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())))) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_index, "index"))], &Vec::new());
    }
} });
            if t42_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("transpose")))) {
        cell_store(&v_rows, v_list(vec![]));
        cell_store(&v_width, v_none());
        let t43_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t45_item) = py_iter_next(&t43_iter) else { break; };
            let t46_unpack = py_unpack(&t45_item, 2);
            cell_store(&v_index, t46_unpack[0].clone());
            cell_store(&v_item, t46_unpack[1].clone());
            let t47_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_width = v_width.clone(); let v_rows = v_rows.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": transpose の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_is(&cell_load(&v_width, "width"), &v_none()))) {
        cell_store(&v_width, py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()));
    } else {
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()), &cell_load(&v_width, "width"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": transpose の行の長さはそろえて書いてください（1 番目は ", &py_fstr_value(&cell_load(&v_width, "width"), 0, ""), " 個、", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_rows, "rows"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
} });
            if t47_code == 1 { break; }
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_rows, "rows"))), { let v_width = v_width.clone(); move || v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0))) })) {
            signal_return(v_list(vec![]));
        }
        signal_return({ let v_width = v_width.clone(); let v_rows = v_rows.clone(); {
    let v_column = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t48_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_width, "width")], &Vec::new()));
    loop {
        let Some(t49_item) = py_iter_next(&t48_iter) else { break; };
        cell_store(&v_column, t49_item);
        items.push({ let v_rows = v_rows.clone(); let v_column = v_column.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t50_iter = py_iterate(&cell_load(&v_rows, "rows"));
    loop {
        let Some(t51_item) = py_iter_next(&t50_iter) else { break; };
        cell_store(&v_row, t51_item);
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
        let t52_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t54_item) = py_iter_next(&t52_iter) else { break; };
            let t55_unpack = py_unpack(&t54_item, 2);
            cell_store(&v_index, t55_unpack[0].clone());
            cell_store(&v_item, t55_unpack[1].clone());
            let t56_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_lefts = v_lefts.clone(); let v_rights = v_rights.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new()))), { let v_item = v_item.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()), &v_int(2)))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unzip_lists の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は2 個のリストで書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_lefts, "lefts"), "append"), &vec![py_subscript(&cell_load(&v_item, "item"), &v_int(0))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_rights, "rights"), "append"), &vec![py_subscript(&cell_load(&v_item, "item"), &v_int(1))], &Vec::new());
} });
            if t56_code == 1 { break; }
        }
        signal_return(v_list(vec![cell_load(&v_lefts, "lefts"), cell_load(&v_rights, "rights")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("enumerate_list")))) {
        signal_return({ let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t57_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t58_item) = py_iter_next(&t57_iter) else { break; };
        let t59_unpack = py_unpack(&t58_item, 2);
        cell_store(&v_index, t59_unpack[0].clone());
        cell_store(&v_item, t59_unpack[1].clone());
        items.push(py_dict_literal(vec![(Some(v_str("index")), cell_load(&v_index, "index")), (Some(v_str("value")), cell_load(&v_item, "item"))]));
    }
    v_list(items)
} });
    }
    let t60_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t62_item) = py_iter_next(&t60_iter) else { break; };
        cell_store(&v_item, t62_item);
        let t63_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_collection._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_collection.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))], &Vec::new()));
    }
} });
        if t63_code == 1 { break; }
    }
    let t65_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_totals = v_totals.clone(); let v_running = v_running.clone(); let v_item = v_item.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_differences = v_differences.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_sum")))) {
        cell_store(&v_totals, v_list(vec![]));
        cell_store(&v_running, v_int(0));
        let t67_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
            cell_store(&v_item, t69_item);
            let t70_code = py_run_loop_body({ let v_running = v_running.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_totals = v_totals.clone(); move || {
    cell_store(&v_running, py_bin_op("+", &cell_load(&v_running, "running"), &cell_load(&v_item, "item")));
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_running, "running"), py_builtin("float")], &Vec::new()), { let v_running = v_running.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_collection.math"), "math"), "isfinite"), &vec![cell_load(&v_running, "running")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_totals, "totals"), "append"), &vec![cell_load(&v_running, "running")], &Vec::new());
} });
            if t70_code == 1 { break; }
        }
        signal_return(cell_load(&v_totals, "totals"));
    }
    cell_store(&v_differences, { let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t71_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t72_item) = py_iter_next(&t71_iter) else { break; };
        cell_store(&v_index, t72_item);
        items.push(py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"))));
    }
    v_list(items)
} });
} }));
    match t65_result {
        Ok(()) => {}
        Err(t66_exc) => {
            let t66_exc = match t66_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t73_matched = false;
            if !t73_matched && py_exc_matches(&t66_exc, &py_builtin("OverflowError")) {
                t73_matched = true;
                py_current_exc_push(t66_exc.clone());
                let t74_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t74_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t73_matched {
                py_raise_value(t66_exc);
            }
        }
    }
    let t75_iter = py_iterate(&cell_load(&v_differences, "differences"));
    loop {
        let Some(t77_item) = py_iter_next(&t75_iter) else { break; };
        cell_store(&v_difference, t77_item);
        let t78_code = py_run_loop_body({ let v_difference = v_difference.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_difference, "difference"), py_builtin("float")], &Vec::new()), { let v_difference = v_difference.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_collection.math"), "math"), "isfinite"), &vec![cell_load(&v_difference, "difference")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
} });
        if t78_code == 1 { break; }
    }
    signal_return(cell_load(&v_differences, "differences"));
} })
})), ("_map_list_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t79_bound = py_bind("_map_list_builtin", &["target", "operation", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t79_bound[0].clone());
let v_operation = cell(t79_bound[1].clone());
let v_line = cell(t79_bound[2].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_index = v_index.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_operation = v_operation.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("text"), v_str("number"), v_str("upper"), v_str("lower"), v_str("trim"), v_str("abs"), v_str("negate")]), &cell_load(&v_operation, "operation"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の変換は \"text\" / \"number\" / \"upper\" / \"lower\" / \"trim\" / \"abs\" / \"negate\" のどれかで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_result, v_list(vec![]));
    let t80_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t82_item) = py_iter_next(&t80_iter) else { break; };
        let t83_unpack = py_unpack(&t82_item, 2);
        cell_store(&v_index, t83_unpack[0].clone());
        cell_store(&v_item, t83_unpack[1].clone());
        let t84_code = py_run_loop_body({ let v_operation = v_operation.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("text")))) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_item, "item")], &Vec::new())], &Vec::new());
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("number")))) {
            let t86_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_to_number"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} }));
            match t86_result {
                Ok(()) => {}
                Err(t87_exc) => {
                    let t87_exc = match t87_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t88_matched = false;
                    if !t88_matched && py_exc_matches(&t87_exc, &py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError")) {
                        t88_matched = true;
                        py_current_exc_push(t87_exc.clone());
                        let t89_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_index = v_index.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目を数値に変換できません"]))], &Vec::new()));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t89_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t88_matched {
                        py_raise_value(t87_exc);
                    }
                }
            }
        } else {
            if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("upper"), v_str("lower"), v_str("trim")]), &cell_load(&v_operation, "operation")))) {
                if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("str")], &Vec::new())))) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))], &Vec::new()));
                }
                if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("upper")))) {
                    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_item, "item"), "upper"), &Vec::new(), &Vec::new())], &Vec::new());
                } else {
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("lower")))) {
                        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_item, "item"), "lower"), &Vec::new(), &Vec::new())], &Vec::new());
                    } else {
                        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_item, "item"), "strip"), &Vec::new(), &Vec::new())], &Vec::new());
                    }
                }
            } else {
                if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_collection._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_list の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は数値で書いてください"]))], &Vec::new()));
                }
                let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("abs")))), { let v_item = v_item.clone(); move || py_call(&py_builtin("abs"), &vec![cell_load(&v_item, "item")], &Vec::new()) }, { let v_item = v_item.clone(); move || py_unary("-", &cell_load(&v_item, "item")) })], &Vec::new());
            }
        }
    }
} });
        if t84_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_list_expansion4_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t90_bound = py_bind("_list_expansion4_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t90_bound[0].clone());
let v_values = cell(t90_bound[1].clone());
let v_line = cell(t90_bound[2].clone());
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
py_run_func({ let v_count = v_count.clone(); let v_direction = v_direction.clone(); let v_groups = v_groups.clone(); let v_heads = v_heads.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); let v_lists = v_lists.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_pairs = v_pairs.clone(); let v_part = v_part.clone(); let v_position = v_position.clone(); let v_result = v_result.clone(); let v_runs = v_runs.clone(); let v_self = v_self.clone(); let v_shortest = v_shortest.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dedupe_adjacent")))) {
        cell_store(&v_result, v_list(vec![]));
        let t91_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t93_item) = py_iter_next(&t91_iter) else { break; };
            cell_store(&v_item, t93_item);
            let t94_code = py_run_loop_body({ let v_result = v_result.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_result, "result"))), { let v_self = v_self.clone(); let v_result = v_result.clone(); let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_result, "result"), &py_unary("-", &v_int(1))), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()))) })) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    }
} });
            if t94_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("runs_of")))) {
        cell_store(&v_runs, v_list(vec![]));
        let t95_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t97_item) = py_iter_next(&t95_iter) else { break; };
            cell_store(&v_item, t97_item);
            let t98_code = py_run_loop_body({ let v_runs = v_runs.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_runs, "runs"), { let v_self = v_self.clone(); let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), &v_int(0)), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()) })) {
        let t99_obj = py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1)));
        let t100_idx = v_int(1);
        py_set_item(&t99_obj, &t100_idx, &py_aug_assign("+", &py_subscript(&t99_obj, &t100_idx), &v_int(1)));
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_runs, "runs"), "append"), &vec![v_list(vec![cell_load(&v_item, "item"), v_int(1)])], &Vec::new());
    }
} });
            if t98_code == 1 { break; }
        }
        signal_return(cell_load(&v_runs, "runs"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_by_value")))) {
        cell_store(&v_groups, v_list(vec![v_list(vec![])]));
        let t101_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t103_item) = py_iter_next(&t101_iter) else { break; };
            cell_store(&v_item, t103_item);
            let t104_code = py_run_loop_body({ let v_self = v_self.clone(); let v_item = v_item.clone(); let v_values = v_values.clone(); let v_groups = v_groups.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_groups, "groups"), "append"), &vec![v_list(vec![])], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&py_subscript(&cell_load(&v_groups, "groups"), &py_unary("-", &v_int(1))), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    }
} });
            if t104_code == 1 { break; }
        }
        signal_return(cell_load(&v_groups, "groups"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_of")))) {
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t105_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t106_item) = py_iter_next(&t105_iter) else { break; };
        let t107_unpack = py_unpack(&t106_item, 2);
        cell_store(&v_position, t107_unpack[0].clone());
        cell_store(&v_item, t107_unpack[1].clone());
        if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
            items.push(cell_load(&v_position, "position"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("starts_with_list"), v_str("ends_with_list")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_part, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("starts_with_list")))), { let v_target = v_target.clone(); let v_other = v_other.clone(); move || py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), step: v_none() }))) }, { let v_target = v_target.clone(); let v_other = v_other.clone(); move || py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), stop: v_none(), step: v_none() }))) }));
        signal_return(py_call(&py_builtin("all"), &vec![{ let v_part = v_part.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_part, "part"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t108_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t108_pull = t108_pull.clone(); let v_part = v_part.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t109_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t109_item) = t109_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t110_unpack = py_unpack(&t109_item, 2);
                cell_store(&v_left, t110_unpack[0].clone());
                cell_store(&v_right, t110_unpack[1].clone());
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("common_prefix"), v_str("common_suffix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lists, v_list(vec![]));
        let t111_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t113_item) = py_iter_next(&t111_iter) else { break; };
            let t114_unpack = py_unpack(&t113_item, 2);
            cell_store(&v_index, t114_unpack[0].clone());
            cell_store(&v_item, t114_unpack[1].clone());
            let t115_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_lists = v_lists.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はリストで書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_lists, "lists"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
} });
            if t115_code == 1 { break; }
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lists, "lists")))) {
            signal_return(v_list(vec![]));
        }
        cell_store(&v_shortest, py_call(&py_builtin("min"), &vec![{ let v_lists = v_lists.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_lists, "lists")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t116_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t116_pull = t116_pull.clone(); let v_lists = v_lists.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t117_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t117_item) = t117_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t117_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
        cell_store(&v_count, v_int(0));
        while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &cell_load(&v_shortest, "shortest")))) {
            let t119_code = py_run_loop_body({ let v_name = v_name.clone(); let v_heads = v_heads.clone(); let v_lists = v_lists.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_prefix")))) {
        cell_store(&v_heads, { let v_lists = v_lists.clone(); let v_count = v_count.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t120_iter = py_iterate(&cell_load(&v_lists, "lists"));
    loop {
        let Some(t121_item) = py_iter_next(&t120_iter) else { break; };
        cell_store(&v_item, t121_item);
        items.push(py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_count, "count")));
    }
    v_list(items)
} });
    } else {
        cell_store(&v_heads, { let v_lists = v_lists.clone(); let v_count = v_count.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t122_iter = py_iterate(&cell_load(&v_lists, "lists"));
    loop {
        let Some(t123_item) = py_iter_next(&t122_iter) else { break; };
        cell_store(&v_item, t123_item);
        items.push(py_subscript(&cell_load(&v_item, "item"), &py_bin_op("-", &py_unary("-", &v_int(1)), &cell_load(&v_count, "count"))));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_heads = v_heads.clone(); let v_self = v_self.clone(); {
    let v_head = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_heads, "heads"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t124_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_head = v_head.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t124_pull = t124_pull.clone(); let v_heads = v_heads.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t125_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t125_item) = t125_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_head, t125_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_heads, "heads"), &v_int(0)), cell_load(&v_head, "head"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
        signal_break();
    }
    cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
} });
            if t119_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_prefix")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&py_subscript(&cell_load(&v_lists, "lists"), &v_int(0)), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_count, "count"), &v_int(0)))) {
            signal_return(v_list(vec![]));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&py_subscript(&cell_load(&v_lists, "lists"), &v_int(0)), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_lists, "lists"), &v_int(0))], &Vec::new()), &cell_load(&v_count, "count")), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("move_to_front"), v_str("move_to_back")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        cell_store(&v_item, py_call(&py_attr(&cell_load(&v_result, "result"), "pop"), &vec![cell_load(&v_position, "position")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_to_front")))) {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "insert"), &vec![v_int(0), cell_load(&v_item, "item")], &Vec::new());
        } else {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pair_up")))) {
        signal_return({ let v_target = v_target.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t126_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), v_int(2)], &Vec::new()));
    loop {
        let Some(t127_item) = py_iter_next(&t126_iter) else { break; };
        cell_store(&v_start, t127_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(2)), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_sorted_list")))) {
        cell_store(&v_direction, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str("asc")));
        if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("asc"), v_str("desc")]), &cell_load(&v_direction, "direction"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の向きは \"asc\" か \"desc\" で書いてください"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        cell_store(&v_pairs, py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("asc")))) {
            signal_return(py_call(&py_builtin("all"), &vec![{ let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_pairs, "pairs")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t128_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t128_pull = t128_pull.clone(); let v_pairs = v_pairs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t129_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t129_item) = t129_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t130_unpack = py_unpack(&t129_item, 2);
                cell_store(&v_left, t130_unpack[0].clone());
                cell_store(&v_right, t130_unpack[1].clone());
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("all"), &vec![{ let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_pairs, "pairs")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t131_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t131_pull = t131_pull.clone(); let v_pairs = v_pairs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t132_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t132_item) = t132_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t133_unpack = py_unpack(&t132_item, 2);
                cell_store(&v_left, t133_unpack[0].clone());
                cell_store(&v_right, t133_unpack[1].clone());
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
} }], &Vec::new()));
    }
    cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_or(&py_call(&py_load_global(&g_get("_evaluator_collection._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()) })))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": insert_sorted の値は数値か文字列で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_target, "target")), ArgPart::Arg(cell_load(&v_value, "value"))])), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t134_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t134_pull = t134_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t135_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t135_item) = t135_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t136_unpack = py_unpack(&t135_item, 2);
                cell_store(&v_left, t136_unpack[0].clone());
                cell_store(&v_right, t136_unpack[1].clone());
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": insert_sorted できるのは小さい順に並んだリストだけです"]))], &Vec::new()));
    }
    cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    cell_store(&v_position, v_int(0));
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()))), { let v_result = v_result.clone(); let v_position = v_position.clone(); let v_value = v_value.clone(); move || v_bool(py_compare_op("<=", &py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_position, "position")), &cell_load(&v_value, "value"))) })) {
        let t138_code = py_run_loop_body({ let v_position = v_position.clone(); move || {
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
} });
        if t138_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "insert"), &vec![cell_load(&v_position, "position"), cell_load(&v_value, "value")], &Vec::new());
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_list_expansion5_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t139_bound = py_bind("_list_expansion5_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t139_bound[0].clone());
let v_values = cell(t139_bound[1].clone());
let v_line = cell(t139_bound[2].clone());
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
py_run_func({ let v_best = v_best.clone(); let v_best_count = v_best_count.clone(); let v_best_value = v_best_value.clone(); let v_better = v_better.clone(); let v_count = v_count.clone(); let v_current_count = v_current_count.clone(); let v_current_value = v_current_value.clone(); let v_end = v_end.clone(); let v_flattened = v_flattened.clone(); let v_interval = v_interval.clone(); let v_length = v_length.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_padding = v_padding.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_values = v_values.clone(); let v_visit = v_visit.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_while_value"), v_str("drop_while_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, v_int(0));
        while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))), { let v_self = v_self.clone(); let v_target = v_target.clone(); let v_count = v_count.clone(); let v_values = v_values.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_count, "count")), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()) })) {
            let t141_code = py_run_loop_body({ let v_count = v_count.clone(); move || {
    cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
} });
            if t141_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_while_value")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("every_nth")))) {
        cell_store(&v_interval, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_interval, "interval"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": every_nth の間隔は 1 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()) }, move || v_int(0)));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": every_nth の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: cell_load(&v_interval, "interval") })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pad_start_list"), v_str("pad_end_list")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("長さ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_length, "length"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長さは 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_length, "length"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_length, "length")))) {
            signal_return(py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        }
        cell_store(&v_padding, py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), &py_bin_op("-", &cell_load(&v_length, "length"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pad_start_list")))) {
            signal_return(py_bin_op("+", &cell_load(&v_padding, "padding"), &py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new())));
        }
        signal_return(py_bin_op("+", &py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_padding, "padding")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_range")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_range の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_range の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_range の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))], &Vec::new()), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_list_at")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &py_kwargs(vec![(Some("allow_end"), v_bool(true))])));
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": insert_list_at の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))], &Vec::new()), &py_call(&py_builtin("list"), &vec![cell_load(&v_other, "other")], &Vec::new())), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("arg_min"), v_str("arg_max")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        cell_store(&v_best, v_int(0));
        let t142_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
        loop {
            let Some(t144_item) = py_iter_next(&t142_iter) else { break; };
            cell_store(&v_position, t144_item);
            let t145_code = py_run_loop_body({ let v_name = v_name.clone(); let v_better = v_better.clone(); let v_target = v_target.clone(); let v_position = v_position.clone(); let v_best = v_best.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("arg_min")))) {
        cell_store(&v_better, v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_best, "best")))));
    } else {
        cell_store(&v_better, v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_best, "best")))));
    }
    if py_truthy(&cell_load(&v_better, "better")) {
        cell_store(&v_best, cell_load(&v_position, "position"));
    }
} });
            if t145_code == 1 { break; }
        }
        signal_return(cell_load(&v_best, "best"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_run")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストのlongest_runは求められません"]))], &Vec::new()));
        }
        cell_store(&v_best_value, py_subscript(&cell_load(&v_target, "target"), &v_int(0)));
        cell_store(&v_best_count, v_int(1));
        cell_store(&v_current_value, py_subscript(&cell_load(&v_target, "target"), &v_int(0)));
        cell_store(&v_current_count, v_int(1));
        let t146_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
        loop {
            let Some(t148_item) = py_iter_next(&t146_iter) else { break; };
            cell_store(&v_position, t148_item);
            let t149_code = py_run_loop_body({ let v_self = v_self.clone(); let v_target = v_target.clone(); let v_position = v_position.clone(); let v_current_count = v_current_count.clone(); let v_current_value = v_current_value.clone(); let v_best_count = v_best_count.clone(); let v_best_value = v_best_value.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_position, "position"), &v_int(1))), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        cell_store(&v_current_count, py_aug_assign("+", &cell_load(&v_current_count, "current_count"), &v_int(1)));
    } else {
        cell_store(&v_current_value, py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")));
        cell_store(&v_current_count, v_int(1));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_current_count, "current_count"), &cell_load(&v_best_count, "best_count")))) {
        cell_store(&v_best_value, cell_load(&v_current_value, "current_value"));
        cell_store(&v_best_count, cell_load(&v_current_count, "current_count"));
    }
} });
            if t149_code == 1 { break; }
        }
        signal_return(v_list(vec![cell_load(&v_best_value, "best_value"), cell_load(&v_best_count, "best_count")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("all_equal")))) {
        signal_return(py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); let v_self = v_self.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t150_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t150_pull = t150_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t151_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t151_item) = t151_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t151_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &v_int(0)), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("prefixes")))) {
        cell_store(&v_total, py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prefixes の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); {
    let v_count = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t152_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t153_item) = py_iter_next(&t152_iter) else { break; };
        cell_store(&v_count, t153_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
    }
    cell_store(&v_flattened, v_list(vec![]));
    cell_store(&v_visit, { let v_line = v_line.clone(); let v_visit = v_visit.clone(); let v_flattened = v_flattened.clone(); py_func("visit", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t154_bound = py_bind("visit", &["items", "path"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t154_bound[0].clone());
let v_path = cell(t154_bound[1].clone());
let v_item = cell(v_unbound());
py_run_func({ let v_item = v_item.clone(); let v_items = v_items.clone(); let v_path = v_path.clone(); let v_line = v_line.clone(); let v_visit = v_visit.clone(); let v_flattened = v_flattened.clone(); move || {
    if py_truthy(&v_bool(py_contains(&cell_load(&v_path, "path"), &py_call(&py_builtin("id"), &vec![cell_load(&v_items, "items")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_deep できるのは自分自身を含まないリストだけです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "add"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new());
    let t162_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_item = v_item.clone(); let v_items = v_items.clone(); let v_visit = v_visit.clone(); let v_path = v_path.clone(); let v_flattened = v_flattened.clone(); let v_line = v_line.clone(); move || {
    let t156_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_item = v_item.clone(); let v_items = v_items.clone(); let v_visit = v_visit.clone(); let v_path = v_path.clone(); let v_flattened = v_flattened.clone(); let v_line = v_line.clone(); move || {
    let t158_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t160_item) = py_iter_next(&t158_iter) else { break; };
        cell_store(&v_item, t160_item);
        let t161_code = py_run_loop_body({ let v_item = v_item.clone(); let v_visit = v_visit.clone(); let v_path = v_path.clone(); let v_flattened = v_flattened.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new())) {
        let _ = py_call(&cell_load(&v_visit, "visit"), &vec![cell_load(&v_item, "item"), cell_load(&v_path, "path")], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_flattened, "flattened"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_flattened, "flattened")], &Vec::new()), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_deep の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
    }
} });
        if t161_code == 1 { break; }
    }
} }));
    match t156_result {
        Ok(()) => {}
        Err(t157_exc) => {
            std::panic::resume_unwind(t157_exc);
        }
    }
} }));
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "discard"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new());
    if let Err(payload) = t162_result {
        std::panic::resume_unwind(payload);
    }
} })
}) });
    let _ = py_call(&cell_load(&v_visit, "visit"), &vec![cell_load(&v_target, "target"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new());
    signal_return(cell_load(&v_flattened, "flattened"));
} })
})), ("_list_expansion6_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t163_bound = py_bind("_list_expansion6_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t163_bound[0].clone());
let v_values = cell(t163_bound[1].clone());
let v_line = cell(t163_bound[2].clone());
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
py_run_func({ let v_best = v_best.clone(); let v_better = v_better.clone(); let v_count = v_count.clone(); let v_end = v_end.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_kind = v_kind.clone(); let v_kinds = v_kinds.clone(); let v_line = v_line.clone(); let v_matched = v_matched.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_position = v_position.clone(); let v_result_length = v_result_length.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("suffixes")))) {
        cell_store(&v_total, py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": suffixes の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t164_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t165_item) = py_iter_next(&t164_iter) else { break; };
        cell_store(&v_start, t165_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last"), v_str("drop_last")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_last")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_builtin("max"), &vec![v_int(0), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_count, "count"))], &Vec::new()), stop: v_none(), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_builtin("max"), &vec![v_int(0), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_count, "count"))], &Vec::new()), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_until_value"), v_str("drop_until_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_position, py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        let t166_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        loop {
            let Some(t168_item) = py_iter_next(&t166_iter) else { break; };
            let t169_unpack = py_unpack(&t168_item, 2);
            cell_store(&v_index, t169_unpack[0].clone());
            cell_store(&v_item, t169_unpack[1].clone());
            let t170_code = py_run_loop_body({ let v_self = v_self.clone(); let v_item = v_item.clone(); let v_values = v_values.clone(); let v_position = v_position.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        cell_store(&v_position, cell_load(&v_index, "index"));
        signal_break();
    }
} });
            if t170_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_until_value")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("repeat_list")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_list の回数は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_count, "count")), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat_list の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        signal_return(py_bin_op("*", &py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_count, "count")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_range")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result_length, py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_result_length, "result_length"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": replace_range の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))], &Vec::new()), &py_call(&py_builtin("list"), &vec![cell_load(&v_other, "other")], &Vec::new())), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_distinct"), v_str("mode_value"), v_str("least_common_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_kinds, v_list(vec![]));
        let t171_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t173_item) = py_iter_next(&t171_iter) else { break; };
            cell_store(&v_item, t173_item);
            let t174_code = py_run_loop_body({ let v_kind = v_kind.clone(); let v_kinds = v_kinds.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move || {
    let t175_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    let mut t176_broke = false;
    loop {
        let Some(t177_item) = py_iter_next(&t175_iter) else { break; };
        cell_store(&v_kind, t177_item);
        let t178_code = py_run_loop_body({ let v_self = v_self.clone(); let v_kind = v_kind.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        py_set_item(&cell_load(&v_kind, "kind"), &v_int(1), &py_bin_op("+", &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &v_int(1)));
        signal_break();
    }
} });
        if t178_code == 1 { t176_broke = true; break; }
    }
    if !t176_broke {
        let _ = py_call(&py_attr(&cell_load(&v_kinds, "kinds"), "append"), &vec![v_list(vec![cell_load(&v_item, "item"), v_int(1)])], &Vec::new());
    }
} });
            if t174_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_distinct")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_kinds, "kinds")], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_kinds, "kinds")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
        }
        cell_store(&v_best, py_subscript(&cell_load(&v_kinds, "kinds"), &v_int(0)));
        let t179_iter = py_iterate(&py_subscript(&cell_load(&v_kinds, "kinds"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t181_item) = py_iter_next(&t179_iter) else { break; };
            cell_store(&v_kind, t181_item);
            let t182_code = py_run_loop_body({ let v_name = v_name.clone(); let v_better = v_better.clone(); let v_kind = v_kind.clone(); let v_best = v_best.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mode_value")))) {
        cell_store(&v_better, v_bool(py_compare_op(">", &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_best, "best"), &v_int(1))], &Vec::new()))));
    } else {
        cell_store(&v_better, v_bool(py_compare_op("<", &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_best, "best"), &v_int(1))], &Vec::new()))));
    }
    if py_truthy(&cell_load(&v_better, "better")) {
        cell_store(&v_best, cell_load(&v_kind, "kind"));
    }
} });
            if t182_code == 1 { break; }
        }
        signal_return(py_subscript(&cell_load(&v_best, "best"), &v_int(0)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_ratio")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストのvalue_ratioは求められません"]))], &Vec::new()));
        }
        cell_store(&v_matched, py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t183_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t183_pull = t183_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t184_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t184_item) = t184_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t184_item);
                if !(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()))) { continue; }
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
        signal_return(py_bin_op("/", &cell_load(&v_matched, "matched"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_palindrome_list")))) {
        signal_return(py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); let v_self = v_self.clone(); {
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t185_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t185_pull = t185_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t186_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t186_item) = t186_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_index, t186_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)), &cell_load(&v_index, "index"))), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
    cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
        signal_return(v_bool(false));
    }
    signal_return(py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_start = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), &v_int(1))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t187_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_start = v_start.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t187_pull = t187_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t188_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t188_item) = t188_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_start, t188_item);
                return Some(py_call(&py_builtin("all"), &vec![{ let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t189_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t189_pull = t189_pull.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t190_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t190_item) = t190_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t190_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_offset, "offset"))), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_offset, "offset")), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
})), ("_list_expansion7_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t191_bound = py_bind("_list_expansion7_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t191_bound[0].clone());
let v_values = cell(t191_bound[1].clone());
let v_line = cell(t191_bound[2].clone());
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
py_run_func({ let v_count = v_count.clone(); let v_item = v_item.clone(); let v_kind = v_kind.clone(); let v_kinds = v_kinds.clone(); let v_line = v_line.clone(); let v_matches_at = v_matches_at.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_pairs = v_pairs.clone(); let v_position = v_position.clone(); let v_positions = v_positions.clone(); let v_replacement = v_replacement.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("index_of_sublist"), v_str("last_index_of_sublist"), v_str("count_sublist"), v_str("replace_sublist"), v_str("remove_sublist")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_matches_at, { let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); py_func("matches_at", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t192_bound = py_bind("matches_at", &["start"], vec![], &[], vec![], args, kwargs);
let v_start = cell(t192_bound[0].clone());
py_run_func({ let v_start = v_start.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    signal_return(py_call(&py_builtin("all"), &vec![{ let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t193_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t193_pull = t193_pull.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t194_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t194_item) = t194_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t194_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_offset, "offset"))), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_offset, "offset")), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
}) });
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("index_of_sublist"), v_str("last_index_of_sublist"), v_str("count_sublist")]), &cell_load(&v_name, "name")))) {
            if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
                signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_sublist")))), move || v_int(0), move || py_unary("-", &v_int(1))));
            }
            cell_store(&v_positions, { let v_target = v_target.clone(); let v_other = v_other.clone(); let v_matches_at = v_matches_at.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t195_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), &v_int(1))], &Vec::new()));
    loop {
        let Some(t196_item) = py_iter_next(&t195_iter) else { break; };
        cell_store(&v_start, t196_item);
        if py_truthy(&py_call(&cell_load(&v_matches_at, "matches_at"), &vec![cell_load(&v_start, "start")], &Vec::new())) {
            items.push(cell_load(&v_start, "start"));
        }
    }
    v_list(items)
} });
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_sublist")))) {
                signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_positions, "positions")], &Vec::new()));
            }
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_positions, "positions")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("index_of_sublist")))) {
                signal_return(py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)));
            }
            signal_return(py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_other, "other")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の探す並びは空にできません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_sublist")))) {
            cell_store(&v_replacement, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        } else {
            cell_store(&v_replacement, v_list(vec![]));
        }
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_position, v_int(0));
        while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            let t198_code = py_run_loop_body({ let v_position = v_position.clone(); let v_other = v_other.clone(); let v_target = v_target.clone(); let v_matches_at = v_matches_at.clone(); let v_result = v_result.clone(); let v_replacement = v_replacement.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&v_bool(py_compare_op("<=", &py_bin_op("+", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))), { let v_matches_at = v_matches_at.clone(); let v_position = v_position.clone(); move || py_call(&cell_load(&v_matches_at, "matches_at"), &vec![cell_load(&v_position, "position")], &Vec::new()) })) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "extend"), &vec![cell_load(&v_replacement, "replacement")], &Vec::new());
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())));
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position"))], &Vec::new());
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
    }
} });
            if t198_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("duplicate_values"), v_str("singleton_values"), v_str("values_with_count"), v_str("has_duplicates"), v_str("all_distinct")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_kinds, v_list(vec![]));
        let t199_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t201_item) = py_iter_next(&t199_iter) else { break; };
            cell_store(&v_item, t201_item);
            let t202_code = py_run_loop_body({ let v_kind = v_kind.clone(); let v_kinds = v_kinds.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move || {
    let t203_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    let mut t204_broke = false;
    loop {
        let Some(t205_item) = py_iter_next(&t203_iter) else { break; };
        cell_store(&v_kind, t205_item);
        let t206_code = py_run_loop_body({ let v_self = v_self.clone(); let v_kind = v_kind.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        py_set_item(&cell_load(&v_kind, "kind"), &v_int(1), &py_bin_op("+", &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &v_int(1)));
        signal_break();
    }
} });
        if t206_code == 1 { t204_broke = true; break; }
    }
    if !t204_broke {
        let _ = py_call(&py_attr(&cell_load(&v_kinds, "kinds"), "append"), &vec![v_list(vec![cell_load(&v_item, "item"), v_int(1)])], &Vec::new());
    }
} });
            if t202_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_duplicates")))) {
            signal_return(py_call(&py_builtin("any"), &vec![{ let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_kinds, "kinds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t207_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kind = v_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t207_pull = t207_pull.clone(); let v_kinds = v_kinds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t208_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t208_item) = t208_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kind, t208_item);
                return Some(v_bool(py_compare_op(">", &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &v_int(1))));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("all_distinct")))) {
            signal_return(py_call(&py_builtin("all"), &vec![{ let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_kinds, "kinds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t209_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kind = v_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t209_pull = t209_pull.clone(); let v_kinds = v_kinds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t210_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t210_item) = t210_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kind, t210_item);
                return Some(v_bool(py_eq(&py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &v_int(1))));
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("duplicate_values")))) {
            signal_return({ let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t211_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t212_item) = py_iter_next(&t211_iter) else { break; };
        cell_store(&v_kind, t212_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &v_int(1)))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("singleton_values")))) {
            signal_return({ let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t213_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t214_item) = py_iter_next(&t213_iter) else { break; };
        cell_store(&v_kind, t214_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &v_int(1)))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} });
        }
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": values_with_count の個数は 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_kinds = v_kinds.clone(); let v_count = v_count.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t215_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t216_item) = py_iter_next(&t215_iter) else { break; };
        cell_store(&v_kind, t216_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &cell_load(&v_count, "count")))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_pairs")))) {
        signal_return({ let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t217_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t218_item) = py_iter_next(&t217_iter) else { break; };
        cell_store(&v_index, t218_item);
        items.push(v_list(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("expand_runs")))) {
        cell_store(&v_pairs, v_list(vec![]));
        cell_store(&v_total, v_int(0));
        let t219_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t221_item) = py_iter_next(&t219_iter) else { break; };
            cell_store(&v_item, t221_item);
            let t222_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); let v_name = v_name.clone(); let v_pairs = v_pairs.clone(); let v_total = v_total.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("list")], &Vec::new()))), { let v_item = v_item.clone(); move || v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_item, "item")], &Vec::new()), &v_int(2)))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_runs の要素は [値, 個数] の組で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_item, "item"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_runs の個数は 0 以上で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_pairs, "pairs"), "append"), &vec![v_tuple(vec![py_subscript(&cell_load(&v_item, "item"), &v_int(0)), cell_load(&v_count, "count")])], &Vec::new());
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_count, "count")));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_runs の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_collection._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
    }
} });
            if t222_code == 1 { break; }
        }
        signal_return({ let v_pairs = v_pairs.clone(); {
    let v__ = cell(v_unbound());
    let v_count = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t223_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t224_item) = py_iter_next(&t223_iter) else { break; };
        let t225_unpack = py_unpack(&t224_item, 2);
        cell_store(&v_value, t225_unpack[0].clone());
        cell_store(&v_count, t225_unpack[1].clone());
        let t226_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
        loop {
            let Some(t227_item) = py_iter_next(&t226_iter) else { break; };
            cell_store(&v__, t227_item);
            items.push(cell_load(&v_value, "value"));
        }
    }
    v_list(items)
} });
    }
    cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_from_end の位置は 0 以上で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_collection.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": nth_from_end の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
    }
    signal_return(py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)), &cell_load(&v_position, "position"))));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_collection._CollectionMixin", t228_class);
}
