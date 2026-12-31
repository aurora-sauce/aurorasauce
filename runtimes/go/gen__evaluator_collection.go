// 📌 生成コード: src/asl/_evaluator_collection.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_collection_AslRuntimeError any = pyUnbound
var asl__evaluator_collection__CollectionMixin any = pyUnbound
var asl__evaluator_collection__LIST_RESULT_LIMIT any = pyUnbound
var asl__evaluator_collection__is_number any = pyUnbound
var asl__evaluator_collection__suggestion any = pyUnbound
var asl__evaluator_collection_math any = pyUnbound

func aslInit__evaluator_collection() {
	__name__ := "asl._evaluator_collection"
	_ = __name__
	asl__evaluator_collection_math = pyModuleOf("math")
	asl__evaluator_collection__LIST_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT")
	asl__evaluator_collection_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_collection__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	asl__evaluator_collection__suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	t1_classVars := map[string]any{}
	t267_class := pyMakeClass("_CollectionMixin", []any{}, map[string]*pyMethod{"_collection_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_collection_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_count any = pyUnbound
		var v_end any = pyUnbound
		var v_first any = pyUnbound
		var v_flattened any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_key any = pyUnbound
		var v_other any = pyUnbound
		var v_plucked any = pyUnbound
		var v_position any = pyUnbound
		var v_positions any = pyUnbound
		var v_result any = pyUnbound
		var v_second any = pyUnbound
		var v_shift any = pyUnbound
		var v_size any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		_ = v_count
		_ = v_end
		_ = v_first
		_ = v_flattened
		_ = v_index
		_ = v_item
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_plucked
		_ = v_position
		_ = v_positions
		_ = v_result
		_ = v_second
		_ = v_self
		_ = v_shift
		_ = v_size
		_ = v_start
		_ = v_target
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"map_list", "filter_list_type", "partition_value", "split_at", "windows", "concat_lists", "interleave", "transpose", "unzip_lists", "enumerate_list", "cumulative_sum", "differences"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion3_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"dedupe_adjacent", "runs_of", "split_by_value", "indices_of", "starts_with_list", "ends_with_list", "common_prefix", "common_suffix", "move_to_front", "move_to_back", "insert_sorted", "is_sorted_list", "pair_up"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion4_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_while_value", "drop_while_value", "every_nth", "pad_start_list", "pad_end_list", "remove_range", "insert_list_at", "arg_min", "arg_max", "longest_run", "all_equal", "prefixes", "flatten_deep"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion5_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"suffixes", "take_last", "drop_last", "take_until_value", "drop_until_value", "repeat_list", "replace_range", "count_distinct", "mode_value", "least_common_value", "value_ratio", "is_palindrome_list", "contains_sublist"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion6_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"index_of_sublist", "last_index_of_sublist", "count_sublist", "replace_sublist", "remove_sublist", "duplicate_values", "singleton_values", "values_with_count", "has_duplicates", "all_distinct", "adjacent_pairs", "expand_runs", "nth_from_end"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion7_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_last_value", "replace_first_value", "replace_last_value", "trim_start_value", "trim_end_value", "group_consecutive", "split_into", "windows_with_step", "run_lengths", "run_values", "count_common", "is_subset", "is_disjoint"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion8_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_at_indices", "drop_at_indices", "replace_at_indices", "move_element", "remove_values", "keep_values", "count_runs", "longest_run_length", "shortest_run_length", "most_common_values", "least_common_values", "zip_longest_lists", "transpose_padded"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion9_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"swap_elements", "reverse_range", "center_elements", "count_inversions", "longest_ascending_run", "longest_descending_run", "split_ascending_runs", "split_descending_runs", "count_ascending_pairs", "count_descending_pairs", "count_equal_pairs", "adjacent_sums", "adjacent_products"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion10_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_half", "second_half", "even_index_elements", "odd_index_elements", "local_maxima", "local_minima", "remove_min_element", "remove_max_element", "sort_range", "rotate_range", "adjacent_ratios", "count_sign_changes", "count_between"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion11_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third", "middle_third", "last_third", "drop_smallest", "drop_largest", "keep_smallest", "keep_largest", "adjacent_absolute_differences", "count_above_value", "count_below_value", "indices_between", "elements_between", "reverse_sort_range"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion12_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_quarter", "second_quarter", "third_quarter", "fourth_quarter", "count_at_least_value", "count_at_most_value", "indices_above", "indices_below", "elements_above", "elements_below", "adjacent_maxima", "adjacent_minima", "adjacent_averages"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_expansion13_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "range_list")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_range_list_builtin"), []any{v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "repeat_value")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": repeat_value の個数は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_count, "count"), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": repeat_value の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("*", &pyList{items: []any{pySubscript(v_values, pyInt(0))}}, pyLoadLocal(v_count, "count"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"merge_dicts", "get_or", "pick", "omit", "entries"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "from_entries")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_from_entries_builtin"), []any{pySubscript(v_values, pyInt(0)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"map_values", "filter_type", "keep_value", "drop_value", "invert_dict", "rename_keys", "fill_defaults", "get_path", "get_path_or", "has_value", "keys_with_value", "zip_dict", "sort_dict_by_key", "sort_dict_by_value"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion2_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sum_values", "average_values", "min_entry", "max_entry", "type_counts", "common_keys", "diff_keys", "changed_keys", "deep_merge", "flatten_dict", "prefix_keys", "scale_values"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion3_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"map_keys", "suffix_keys", "strip_key_prefix", "unflatten_dict", "value_counts", "median_values", "product_values", "top_entries", "bottom_entries", "has_path", "set_path", "remove_path", "dict_diff"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion4_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"reverse_dict", "take_entries", "drop_entries", "filter_key_prefix", "filter_key_suffix", "strip_key_suffix", "keys_by_value", "add_dicts", "subtract_dicts", "normalize_values", "range_values", "variance_values", "stddev_values"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion5_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_last_entries", "drop_last_entries", "first_entry", "last_entry", "entry_at", "filter_key_contains", "dict_from_keys", "multiply_dicts", "clamp_values", "round_values", "cumulative_values", "rank_values", "distinct_values"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion6_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys_with_type", "entry_with_value", "last_entry_with_value", "count_entries_with_value", "has_duplicate_values", "swap_keys", "move_key", "rotate_entries", "sort_dict_by_key_length", "divide_dicts", "filter_value_range", "geometric_mean_values", "harmonic_mean_values"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion7_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys_starting_with", "keys_ending_with", "keys_containing", "rename_key", "put_if_absent", "replace_dict_value", "drop_type", "sort_dict_by_value_length", "key_length_counts", "longest_key", "shortest_key", "sum_squares_values", "root_mean_square_values"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion8_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"slice_entries", "split_entries", "chunk_entries", "keys_above_value", "keys_below_value", "remove_empty_values", "fill_missing_keys", "group_keys_by_type", "increment_values", "value_length_counts", "total_value_length", "longest_value_key", "shortest_value_key"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion9_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys_at_least_value", "keys_at_most_value", "center_entries", "every_nth_entry", "reverse_range_entries", "wrap_values", "negate_values", "absolute_values", "reciprocal_values", "count_positive_values", "count_negative_values", "count_zero_values", "average_value_length"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion10_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_half_entries", "second_half_entries", "even_index_entries", "odd_index_entries", "remove_min_entry", "remove_max_entry", "sort_range_entries", "rotate_range_entries", "keys_between_values", "count_values_between", "square_values", "sqrt_values", "sign_values"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion11_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third_entries", "middle_third_entries", "last_third_entries", "drop_smallest_entries", "drop_largest_entries", "keep_smallest_entries", "keep_largest_entries", "adjacent_value_differences", "reverse_sort_range_entries", "count_values_above", "count_values_below", "entries_between_values", "values_between_values"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion12_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_quarter_entries", "second_quarter_entries", "third_quarter_entries", "fourth_quarter_entries", "count_values_at_least", "count_values_at_most", "entries_above_values", "entries_below_values", "values_above_values", "values_below_values", "adjacent_value_maxima", "adjacent_value_minima", "adjacent_value_averages"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dict_expansion13_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"first", "last"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストの", pyFStrValue(v_name, 0, ""), "は取り出せません")}, nil))
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "first")), func() any { return pySubscript(pyLoadLocal(v_target, "target"), pyInt(0)) }, func() any { return pySubscript(pyLoadLocal(v_target, "target"), pyUnary("-", pyInt(1))) })})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take", "drop"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "take")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_count, "count"), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "flatten")) {
				v_flattened = &pyList{items: []any{}}
				t3_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("start", pyInt(1))))
				for {
					t5_item, t6_ok := t3_iter.next()
					if !t6_ok {
						break
					}
					t7_unpack := pyUnpack(t5_item, 2)
					v_index = t7_unpack[0]
					v_item = t7_unpack[1]
					t8_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": flatten の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目はリストで書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_flattened, "flattened"), "extend"), []any{pyLoadLocal(v_item, "item")}, nil)
					})
					if t8_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_flattened, "flattened")})
			}
			if pyTruthy(pyEq(v_name, "chunk")) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": chunk の大きさは 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_start any = pyUnbound
					_ = v_start
					var items []any
					t9_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_size, "size")}, nil))
					for {
						t10_item, t11_ok := t9_iter.next()
						if !t11_ok {
							break
						}
						v_start = t10_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "zip_lists")) {
				v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": zip_lists の 2 つのリストは同じ長さで書いてください（", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個と ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var items []any
					t12_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_other, "other")}, pyKwargs("strict", true)))
					for {
						t13_item, t14_ok := t12_iter.next()
						if !t14_ok {
							break
						}
						t15_unpack := pyUnpack(t13_item, 2)
						v_left = t15_unpack[0]
						v_right = t15_unpack[1]
						items = append(items, &pyList{items: []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}})
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "rotate")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				v_shift = pyBinOp("%", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				if pyTruthy(pyEq(pyLoadLocal(v_shift, "shift"), pyInt(0))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyUnary("-", pyLoadLocal(v_shift, "shift")), stop: nil, step: nil})}, nil), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyUnary("-", pyLoadLocal(v_shift, "shift")), step: nil})}, nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"insert_at", "remove_at", "replace_at"}}, v_name)) {
				v_position = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, pyKwargs("allow_end", pyEq(v_name, "insert_at")))
				v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
				if pyTruthy(pyEq(v_name, "insert_at")) {
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "insert"), []any{pyLoadLocal(v_position, "position"), pySubscript(v_values, pyInt(2))}, nil)
				} else {
					if pyTruthy(pyEq(v_name, "remove_at")) {
						pyDelItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_position, "position"))
					} else {
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_position, "position"), pySubscript(v_values, pyInt(2)))
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "swap_at")) {
				v_first = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, nil)
				v_second = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(2)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, nil)
				v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
				t16_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_result, "result"), pyLoadLocal(v_second, "second")), pySubscript(pyLoadLocal(v_result, "result"), pyLoadLocal(v_first, "first"))}}, 2)
				pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_first, "first"), t16_unpack[0])
				pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_second, "second"), t16_unpack[1])
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_value", "replace_value", "count_value", "last_index_of"}}, v_name)) {
				v_positions = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t17_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t18_item, t19_ok := t17_iter.next()
						if !t19_ok {
							break
						}
						t20_unpack := pyUnpack(t18_item, 2)
						v_position = t20_unpack[0]
						v_item = t20_unpack[1]
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							items = append(items, pyLoadLocal(v_position, "position"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "count_value")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_positions, "positions")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "last_index_of")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_positions, "positions")), func() any { return pySubscript(pyLoadLocal(v_positions, "positions"), pyUnary("-", pyInt(1))) }, func() any { return pyUnary("-", pyInt(1)) })})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_positions, "positions")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値はリストにありません")}, nil))
				}
				v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
				if pyTruthy(pyEq(v_name, "remove_value")) {
					pyDelItem(pyLoadLocal(v_result, "result"), pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(0)))
				} else {
					t21_iter := pyIterate(pyLoadLocal(v_positions, "positions"))
					for {
						t23_item, t24_ok := t21_iter.next()
						if !t24_ok {
							break
						}
						v_position = t23_item
						t25_code := pyRunLoopBody(func() {
							pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_position, "position"), pySubscript(v_values, pyInt(2)))
						})
						if t25_code == 1 {
							break
						}
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "slice_list")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice_list の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice_list の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice_list の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)})
			}
			v_key = pyCall(pyAttr(v_self, "_require_key"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			v_plucked = &pyList{items: []any{}}
			t26_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t28_item, t29_ok := t26_iter.next()
				if !t29_ok {
					break
				}
				v_item = t28_item
				t30_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": pluck できるのは辞書だけのリストです")}, nil))
					}
					if pyTruthy((!pyContains(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_collection__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_item, "item")}, nil), 0, ""))}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_plucked, "plucked"), "append"), []any{pySubscript(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key"))}, nil)
				})
				if t30_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_plucked, "plucked")})
		})
	}}, "_list_expansion3_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t31_bound := pyBind("_list_expansion3_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t31_bound
		v_name := t31_bound[0]
		v_values := t31_bound[1]
		v_line := t31_bound[2]
		var v_difference any = pyUnbound
		var v_differences any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_lefts any = pyUnbound
		var v_matched any = pyUnbound
		var v_other any = pyUnbound
		var v_position any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_rights any = pyUnbound
		var v_rows any = pyUnbound
		var v_running any = pyUnbound
		var v_size any = pyUnbound
		var v_target any = pyUnbound
		var v_totals any = pyUnbound
		var v_type_name any = pyUnbound
		var v_value any = pyUnbound
		var v_width any = pyUnbound
		_ = v_difference
		_ = v_differences
		_ = v_index
		_ = v_item
		_ = v_lefts
		_ = v_line
		_ = v_matched
		_ = v_name
		_ = v_other
		_ = v_position
		_ = v_rest
		_ = v_result
		_ = v_rights
		_ = v_rows
		_ = v_running
		_ = v_self
		_ = v_size
		_ = v_target
		_ = v_totals
		_ = v_type_name
		_ = v_value
		_ = v_values
		_ = v_width
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "concat_lists")) {
				v_result = &pyList{items: []any{}}
				t32_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_values}, pyKwargs("start", pyInt(1))))
				for {
					t34_item, t35_ok := t32_iter.next()
					if !t35_ok {
						break
					}
					t36_unpack := pyUnpack(t34_item, 2)
					v_index = t36_unpack[0]
					v_value = t36_unpack[1]
					t37_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("list")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": concat_lists の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目はリストで書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "extend"), []any{pyLoadLocal(v_value, "value")}, nil)
						if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": concat_lists の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
						}
					})
					if t37_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "map_list")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_map_list_builtin"), []any{pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "filter_list_type")) {
				v_type_name = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyContains(&pyTuple{items: []any{"数値", "文字列", "真偽値", "リスト", "辞書"}}, pyLoadLocal(v_type_name, "type_name")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": filter_list_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t38_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t39_item, t40_ok := t38_iter.next()
						if !t40_ok {
							break
						}
						v_item = t39_item
						if pyTruthy(pyEq(pyCall(pyAttr(v_self, "_type_builtin"), []any{"type_of", pyLoadLocal(v_item, "item")}, nil), pyLoadLocal(v_type_name, "type_name"))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "partition_value")) {
				v_matched = &pyList{items: []any{}}
				v_rest = &pyList{items: []any{}}
				t41_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t43_item, t44_ok := t41_iter.next()
					if !t44_ok {
						break
					}
					v_item = t43_item
					t45_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							_ = pyCall(pyAttr(pyLoadLocal(v_matched, "matched"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_rest, "rest"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
						}
					})
					if t45_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_matched, "matched"), pyLoadLocal(v_rest, "rest")}}})
			}
			if pyTruthy(pyEq(v_name, "split_at")) {
				v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": split_at の位置 ", pyFStrValue(pyLoadLocal(v_position, "position"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_position, "position"), step: nil})}, nil), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_position, "position"), stop: nil, step: nil})}, nil)}}})
			}
			if pyTruthy(pyEq(v_name, "windows")) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": windows の大きさは 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_start any = pyUnbound
					_ = v_start
					var items []any
					t46_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_size, "size")), pyInt(1))}, nil))
					for {
						t47_item, t48_ok := t46_iter.next()
						if !t48_ok {
							break
						}
						v_start = t47_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "interleave")) {
				v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_result = &pyList{items: []any{}}
				t49_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("max"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)}, nil)}, nil))
				for {
					t51_item, t52_ok := t49_iter.next()
					if !t52_ok {
						break
					}
					v_index = t51_item
					t53_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index"))}, nil)
						}
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_other, "other"), pyLoadLocal(v_index, "index"))}, nil)
						}
					})
					if t53_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "transpose")) {
				v_rows = &pyList{items: []any{}}
				v_width = nil
				t54_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("start", pyInt(1))))
				for {
					t56_item, t57_ok := t54_iter.next()
					if !t57_ok {
						break
					}
					t58_unpack := pyUnpack(t56_item, 2)
					v_index = t58_unpack[0]
					v_item = t58_unpack[1]
					t59_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": transpose の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目はリストで書いてください")}, nil))
						}
						if pyTruthy(pyIs(pyLoadLocal(v_width, "width"), nil)) {
							v_width = pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil)
						} else {
							if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil), pyLoadLocal(v_width, "width")))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": transpose の行の長さはそろえて書いてください（1 番目は ", pyFStrValue(pyLoadLocal(v_width, "width"), 0, ""), " 個、", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil), 0, ""), " 個です）")}, nil))
							}
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_rows, "rows"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					})
					if t59_code == 1 {
						break
					}
				}
				if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_rows, "rows"))), func() any { return pyEq(pyLoadLocal(v_width, "width"), pyInt(0)) })) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				panic(pyReturnSignal{value: func() any {
					var v_column any = pyUnbound
					_ = v_column
					var items []any
					t60_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_width, "width")}, nil))
					for {
						t61_item, t62_ok := t60_iter.next()
						if !t62_ok {
							break
						}
						v_column = t61_item
						items = append(items, func() any {
							var v_row any = pyUnbound
							_ = v_row
							var items []any
							t63_iter := pyIterate(pyLoadLocal(v_rows, "rows"))
							for {
								t64_item, t65_ok := t63_iter.next()
								if !t65_ok {
									break
								}
								v_row = t64_item
								items = append(items, pySubscript(pyLoadLocal(v_row, "row"), pyLoadLocal(v_column, "column")))
							}
							return &pyList{items: items}
						}())
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "unzip_lists")) {
				v_lefts = &pyList{items: []any{}}
				v_rights = &pyList{items: []any{}}
				t66_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("start", pyInt(1))))
				for {
					t68_item, t69_ok := t66_iter.next()
					if !t69_ok {
						break
					}
					t70_unpack := pyUnpack(t68_item, 2)
					v_index = t70_unpack[0]
					v_item = t70_unpack[1]
					t71_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil))), func() any {
							return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil), pyInt(2)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": unzip_lists の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は2 個のリストで書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_lefts, "lefts"), "append"), []any{pySubscript(pyLoadLocal(v_item, "item"), pyInt(0))}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_rights, "rights"), "append"), []any{pySubscript(pyLoadLocal(v_item, "item"), pyInt(1))}, nil)
					})
					if t71_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_lefts, "lefts"), pyLoadLocal(v_rights, "rights")}}})
			}
			if pyTruthy(pyEq(v_name, "enumerate_list")) {
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t72_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t73_item, t74_ok := t72_iter.next()
						if !t74_ok {
							break
						}
						t75_unpack := pyUnpack(t73_item, 2)
						v_index = t75_unpack[0]
						v_item = t75_unpack[1]
						items = append(items, pyDictLiteral("index", pyLoadLocal(v_index, "index"), "value", pyLoadLocal(v_item, "item")))
					}
					return &pyList{items: items}
				}()})
			}
			t76_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t78_item, t79_ok := t76_iter.next()
				if !t79_ok {
					break
				}
				v_item = t78_item
				t80_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_collection__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけのリストです")}, nil))
					}
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_collection_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけのリストです")}, nil))
					}
				})
				if t80_code == 1 {
					break
				}
			}
			func() {
				defer func() {
					t82_exc := recover()
					if t82_exc == nil {
						return
					}
					if pyExcMatches(t82_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t82_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t82_exc)
				}()
				if pyTruthy(pyEq(v_name, "cumulative_sum")) {
					v_totals = &pyList{items: []any{}}
					v_running = pyInt(0)
					t83_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t85_item, t86_ok := t83_iter.next()
						if !t86_ok {
							break
						}
						v_item = t85_item
						t87_code := pyRunLoopBody(func() {
							v_running = pyBinOp("+", pyLoadLocal(v_running, "running"), pyLoadLocal(v_item, "item"))
							if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_running, "running"), pyBuiltin("float")}, nil), func() any {
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_collection_math, "math"), "isfinite"), []any{pyLoadLocal(v_running, "running")}, nil)))
							})) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_totals, "totals"), "append"), []any{pyLoadLocal(v_running, "running")}, nil)
						})
						if t87_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_totals, "totals")})
				}
				v_differences = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t88_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
					for {
						t89_item, t90_ok := t88_iter.next()
						if !t90_ok {
							break
						}
						v_index = t89_item
						items = append(items, pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index"))))
					}
					return &pyList{items: items}
				}()
			}()
			t91_iter := pyIterate(pyLoadLocal(v_differences, "differences"))
			for {
				t93_item, t94_ok := t91_iter.next()
				if !t94_ok {
					break
				}
				v_difference = t93_item
				t95_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_difference, "difference"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_collection_math, "math"), "isfinite"), []any{pyLoadLocal(v_difference, "difference")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
					}
				})
				if t95_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_differences, "differences")})
		})
	}}, "_map_list_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t96_bound := pyBind("_map_list_builtin", []string{"target", "operation", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t96_bound
		v_target := t96_bound[0]
		v_operation := t96_bound[1]
		v_line := t96_bound[2]
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_result any = pyUnbound
		_ = v_index
		_ = v_item
		_ = v_line
		_ = v_operation
		_ = v_result
		_ = v_self
		_ = v_target
		return pyRunFunc(func() {
			if pyTruthy((!pyContains(&pyTuple{items: []any{"text", "number", "upper", "lower", "trim", "abs", "negate"}}, v_operation))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_list の変換は \"text\" / \"number\" / \"upper\" / \"lower\" / \"trim\" / \"abs\" / \"negate\" のどれかで書いてください")}, nil))
			}
			v_result = &pyList{items: []any{}}
			t97_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_target}, pyKwargs("start", pyInt(1))))
			for {
				t99_item, t100_ok := t97_iter.next()
				if !t100_ok {
					break
				}
				t101_unpack := pyUnpack(t99_item, 2)
				v_index = t101_unpack[0]
				v_item = t101_unpack[1]
				t102_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(v_operation, "text")) {
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_display"), []any{pyLoadLocal(v_item, "item")}, nil)}, nil)
					} else {
						if pyTruthy(pyEq(v_operation, "number")) {
							func() {
								defer func() {
									t104_exc := recover()
									if t104_exc == nil {
										return
									}
									if pyExcMatches(t104_exc, pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError")) {
										pyCurrentExc = append(pyCurrentExc, t104_exc)
										defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
										pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_list の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目を数値に変換できません")}, nil))
										return
									}
									panic(t104_exc)
								}()
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_to_number"), []any{pyLoadLocal(v_item, "item"), v_line}, nil)}, nil)
							}()
						} else {
							if pyTruthy(pyContains(&pyTuple{items: []any{"upper", "lower", "trim"}}, v_operation)) {
								if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("str")}, nil)))) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_list の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は文字列で書いてください")}, nil))
								}
								if pyTruthy(pyEq(v_operation, "upper")) {
									_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(pyLoadLocal(v_item, "item"), "upper"), nil, nil)}, nil)
								} else {
									if pyTruthy(pyEq(v_operation, "lower")) {
										_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(pyLoadLocal(v_item, "item"), "lower"), nil, nil)}, nil)
									} else {
										_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(pyLoadLocal(v_item, "item"), "strip"), nil, nil)}, nil)
									}
								}
							} else {
								if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_collection__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_list の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は数値で書いてください")}, nil))
								}
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCond(pyTruthy(pyEq(v_operation, "abs")), func() any { return pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_item, "item")}, nil) }, func() any { return pyUnary("-", pyLoadLocal(v_item, "item")) })}, nil)
							}
						}
					}
				})
				if t102_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_list_expansion4_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t105_bound := pyBind("_list_expansion4_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t105_bound
		v_name := t105_bound[0]
		v_values := t105_bound[1]
		v_line := t105_bound[2]
		var v_count any = pyUnbound
		var v_direction any = pyUnbound
		var v_groups any = pyUnbound
		var v_heads any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_lists any = pyUnbound
		var v_other any = pyUnbound
		var v_pairs any = pyUnbound
		var v_part any = pyUnbound
		var v_position any = pyUnbound
		var v_result any = pyUnbound
		var v_runs any = pyUnbound
		var v_shortest any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_count
		_ = v_direction
		_ = v_groups
		_ = v_heads
		_ = v_index
		_ = v_item
		_ = v_line
		_ = v_lists
		_ = v_name
		_ = v_other
		_ = v_pairs
		_ = v_part
		_ = v_position
		_ = v_result
		_ = v_runs
		_ = v_self
		_ = v_shortest
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "dedupe_adjacent")) {
				v_result = &pyList{items: []any{}}
				t106_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t108_item, t109_ok := t106_iter.next()
					if !t109_ok {
						break
					}
					v_item = t108_item
					t110_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_result, "result"))), func() any {
							return (!pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_result, "result"), pyUnary("-", pyInt(1))), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil)))
						})) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
						}
					})
					if t110_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "runs_of")) {
				v_runs = &pyList{items: []any{}}
				t111_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t113_item, t114_ok := t111_iter.next()
					if !t114_ok {
						break
					}
					v_item = t113_item
					t115_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyLoadLocal(v_runs, "runs"), func() any {
							return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pySubscript(pyLoadLocal(v_runs, "runs"), pyUnary("-", pyInt(1))), pyInt(0)), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil)
						})) {
							t116_obj := pySubscript(pyLoadLocal(v_runs, "runs"), pyUnary("-", pyInt(1)))
							t117_idx := pyInt(1)
							pySetItem(t116_obj, t117_idx, pyAugAssign("+", pySubscript(t116_obj, t117_idx), pyInt(1)))
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_runs, "runs"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_item, "item"), pyInt(1)}}}, nil)
						}
					})
					if t115_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_runs, "runs")})
			}
			if pyTruthy(pyEq(v_name, "split_by_value")) {
				v_groups = &pyList{items: []any{&pyList{items: []any{}}}}
				t118_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t120_item, t121_ok := t118_iter.next()
					if !t121_ok {
						break
					}
					v_item = t120_item
					t122_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							_ = pyCall(pyAttr(pyLoadLocal(v_groups, "groups"), "append"), []any{&pyList{items: []any{}}}, nil)
						} else {
							_ = pyCall(pyAttr(pySubscript(pyLoadLocal(v_groups, "groups"), pyUnary("-", pyInt(1))), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
						}
					})
					if t122_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_groups, "groups")})
			}
			if pyTruthy(pyEq(v_name, "indices_of")) {
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t123_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t124_item, t125_ok := t123_iter.next()
						if !t125_ok {
							break
						}
						t126_unpack := pyUnpack(t124_item, 2)
						v_position = t126_unpack[0]
						v_item = t126_unpack[1]
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							items = append(items, pyLoadLocal(v_position, "position"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"starts_with_list", "ends_with_list"}}, v_name)) {
				v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					panic(pyReturnSignal{value: false})
				}
				v_part = pyCond(pyTruthy(pyEq(v_name, "starts_with_list")), func() any {
					return pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil), step: nil})
				}, func() any {
					return pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)), stop: nil, step: nil})
				})
				panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_part, "part"), pyLoadLocal(v_other, "other")}, pyKwargs("strict", true)))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t127_item, t128_ok := it0.next()
								if !t128_ok {
									it0 = nil
									return nil, false
								}
								t129_unpack := pyUnpack(t127_item, 2)
								v_left = t129_unpack[0]
								v_right = t129_unpack[1]
								return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
							}
						}
						return nil, false
					}
					return &pyIter{next: func() (any, bool) {
						if done {
							return nil, false
						}
						value, ok := pull(0)
						if !ok {
							done = true
						}
						return value, ok
					}}
				}()}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"common_prefix", "common_suffix"}}, v_name)) {
				v_lists = &pyList{items: []any{}}
				t130_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("start", pyInt(1))))
				for {
					t132_item, t133_ok := t130_iter.next()
					if !t133_ok {
						break
					}
					t134_unpack := pyUnpack(t132_item, 2)
					v_index = t134_unpack[0]
					v_item = t134_unpack[1]
					t135_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目はリストで書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_lists, "lists"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					})
					if t135_code == 1 {
						break
					}
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_lists, "lists")))) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				v_shortest = pyCall(pyBuiltin("min"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_lists, "lists"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t136_item, t137_ok := it0.next()
								if !t137_ok {
									it0 = nil
									return nil, false
								}
								v_item = t136_item
								return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil), true
							}
						}
						return nil, false
					}
					return &pyIter{next: func() (any, bool) {
						if done {
							return nil, false
						}
						value, ok := pull(0)
						if !ok {
							done = true
						}
						return value, ok
					}}
				}()}, nil)
				v_count = pyInt(0)
				for pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyLoadLocal(v_shortest, "shortest"))) {
					t139_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "common_prefix")) {
							v_heads = func() any {
								var v_item any = pyUnbound
								_ = v_item
								var items []any
								t140_iter := pyIterate(pyLoadLocal(v_lists, "lists"))
								for {
									t141_item, t142_ok := t140_iter.next()
									if !t142_ok {
										break
									}
									v_item = t141_item
									items = append(items, pySubscript(pyLoadLocal(v_item, "item"), pyLoadLocal(v_count, "count")))
								}
								return &pyList{items: items}
							}()
						} else {
							v_heads = func() any {
								var v_item any = pyUnbound
								_ = v_item
								var items []any
								t143_iter := pyIterate(pyLoadLocal(v_lists, "lists"))
								for {
									t144_item, t145_ok := t143_iter.next()
									if !t145_ok {
										break
									}
									v_item = t144_item
									items = append(items, pySubscript(pyLoadLocal(v_item, "item"), pyBinOp("-", pyUnary("-", pyInt(1)), pyLoadLocal(v_count, "count"))))
								}
								return &pyList{items: items}
							}()
						}
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
							var v_head any = pyUnbound
							_ = v_head
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pySubscript(pyLoadLocal(v_heads, "heads"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t146_item, t147_ok := it0.next()
										if !t147_ok {
											it0 = nil
											return nil, false
										}
										v_head = t146_item
										return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_heads, "heads"), pyInt(0)), pyLoadLocal(v_head, "head"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
									}
								}
								return nil, false
							}
							return &pyIter{next: func() (any, bool) {
								if done {
									return nil, false
								}
								value, ok := pull(0)
								if !ok {
									done = true
								}
								return value, ok
							}}
						}()}, nil)))) {
							panic(pyBreakSignal{})
						}
						v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyInt(1))
					})
					if t139_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "common_prefix")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pySubscript(pyLoadLocal(v_lists, "lists"), pyInt(0)), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_count, "count"), pyInt(0))) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pySubscript(pyLoadLocal(v_lists, "lists"), pyInt(0)), &pySlice{start: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_lists, "lists"), pyInt(0))}, nil), pyLoadLocal(v_count, "count")), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"move_to_front", "move_to_back"}}, v_name)) {
				v_position = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, nil)
				v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
				v_item = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "pop"), []any{pyLoadLocal(v_position, "position")}, nil)
				if pyTruthy(pyEq(v_name, "move_to_front")) {
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "insert"), []any{pyInt(0), pyLoadLocal(v_item, "item")}, nil)
				} else {
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "pair_up")) {
				panic(pyReturnSignal{value: func() any {
					var v_start any = pyUnbound
					_ = v_start
					var items []any
					t148_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2)}, nil))
					for {
						t149_item, t150_ok := t148_iter.next()
						if !t150_ok {
							break
						}
						v_start = t149_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyInt(2)), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "is_sorted_list")) {
				v_direction = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))), func() any { return pySubscript(v_values, pyInt(1)) }, func() any { return "asc" })
				if pyTruthy((!pyContains(&pyTuple{items: []any{"asc", "desc"}}, pyLoadLocal(v_direction, "direction")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の向きは \"asc\" か \"desc\" で書いてください")}, nil))
				}
				_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_pairs = pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false))
				if pyTruthy(pyEq(pyLoadLocal(v_direction, "direction"), "asc")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
						var v_left any = pyUnbound
						_ = v_left
						var v_right any = pyUnbound
						_ = v_right
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_pairs, "pairs"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t151_item, t152_ok := it0.next()
									if !t152_ok {
										it0 = nil
										return nil, false
									}
									t153_unpack := pyUnpack(t151_item, 2)
									v_left = t153_unpack[0]
									v_right = t153_unpack[1]
									return pyCompareOp("<=", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")), true
								}
							}
							return nil, false
						}
						return &pyIter{next: func() (any, bool) {
							if done {
								return nil, false
							}
							value, ok := pull(0)
							if !ok {
								done = true
							}
							return value, ok
						}}
					}()}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_pairs, "pairs"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t154_item, t155_ok := it0.next()
								if !t155_ok {
									it0 = nil
									return nil, false
								}
								t156_unpack := pyUnpack(t154_item, 2)
								v_left = t156_unpack[0]
								v_right = t156_unpack[1]
								return pyCompareOp(">=", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")), true
							}
						}
						return nil, false
					}
					return &pyIter{next: func() (any, bool) {
						if done {
							return nil, false
						}
						value, ok := pull(0)
						if !ok {
							done = true
						}
						return value, ok
					}}
				}()}, nil)})
			}
			v_value = pySubscript(v_values, pyInt(1))
			if pyTruthy((!pyTruthy(pyOr(pyCall(pyLoadGlobal(asl__evaluator_collection__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
				return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)
			})))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": insert_sorted の値は数値か文字列で書いてください")}, nil))
			}
			_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{&pyList{items: pyArgList(pyStarArg(pyLoadLocal(v_target, "target")), pyArg(pyLoadLocal(v_value, "value")))}, v_line, v_name}, nil)
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_left any = pyUnbound
				_ = v_left
				var v_right any = pyUnbound
				_ = v_right
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t157_item, t158_ok := it0.next()
							if !t158_ok {
								it0 = nil
								return nil, false
							}
							t159_unpack := pyUnpack(t157_item, 2)
							v_left = t159_unpack[0]
							v_right = t159_unpack[1]
							return pyCompareOp(">", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")), true
						}
					}
					return nil, false
				}
				return &pyIter{next: func() (any, bool) {
					if done {
						return nil, false
					}
					value, ok := pull(0)
					if !ok {
						done = true
					}
					return value, ok
				}}
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": insert_sorted できるのは小さい順に並んだリストだけです")}, nil))
			}
			v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
			v_position = pyInt(0)
			for pyTruthy(pyAnd(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil)), func() any {
				return pyCompareOp("<=", pySubscript(pyLoadLocal(v_result, "result"), pyLoadLocal(v_position, "position")), pyLoadLocal(v_value, "value"))
			})) {
				t161_code := pyRunLoopBody(func() {
					v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
				})
				if t161_code == 1 {
					break
				}
			}
			_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "insert"), []any{pyLoadLocal(v_position, "position"), pyLoadLocal(v_value, "value")}, nil)
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_list_expansion5_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t162_bound := pyBind("_list_expansion5_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t162_bound
		v_name := t162_bound[0]
		v_values := t162_bound[1]
		v_line := t162_bound[2]
		var v_best any = pyUnbound
		var v_best_count any = pyUnbound
		var v_best_value any = pyUnbound
		var v_better any = pyUnbound
		var v_count any = pyUnbound
		var v_current_count any = pyUnbound
		var v_current_value any = pyUnbound
		var v_end any = pyUnbound
		var v_flattened any = pyUnbound
		var v_interval any = pyUnbound
		var v_length any = pyUnbound
		var v_other any = pyUnbound
		var v_padding any = pyUnbound
		var v_position any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		var v_visit any = pyUnbound
		_ = v_best
		_ = v_best_count
		_ = v_best_value
		_ = v_better
		_ = v_count
		_ = v_current_count
		_ = v_current_value
		_ = v_end
		_ = v_flattened
		_ = v_interval
		_ = v_length
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_padding
		_ = v_position
		_ = v_self
		_ = v_start
		_ = v_target
		_ = v_total
		_ = v_values
		_ = v_visit
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_while_value", "drop_while_value"}}, v_name)) {
				v_count = pyInt(0)
				for pyTruthy(pyAnd(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), func() any {
					return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_count, "count")), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)
				})) {
					t164_code := pyRunLoopBody(func() {
						v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyInt(1))
					})
					if t164_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "take_while_value")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_count, "count"), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "every_nth")) {
				v_interval = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "間隔"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_interval, "interval"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": every_nth の間隔は 1 以上で書いてください")}, nil))
				}
				v_start = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(3))), func() any {
					return pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "開始位置"}, nil)
				}, func() any { return pyInt(0) })
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": every_nth の開始位置は 0 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: pyLoadLocal(v_interval, "interval")})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pad_start_list", "pad_end_list"}}, v_name)) {
				v_length = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "長さ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_length, "length"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の長さは 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_length, "length"), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_length, "length"))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)})
				}
				v_padding = pyBinOp("*", &pyList{items: []any{pySubscript(v_values, pyInt(2))}}, pyBinOp("-", pyLoadLocal(v_length, "length"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)))
				if pyTruthy(pyEq(v_name, "pad_start_list")) {
					panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_padding, "padding"), pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil))})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_padding, "padding"))})
			}
			if pyTruthy(pyEq(v_name, "remove_range")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": remove_range の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": remove_range の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": remove_range の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil})}, nil), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil})}, nil))})
			}
			if pyTruthy(pyEq(v_name, "insert_list_at")) {
				v_position = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, pyKwargs("allow_end", true))
				v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
				if pyTruthy(pyCompareOp(">", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": insert_list_at の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_position, "position"), step: nil})}, nil), pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_other, "other")}, nil)), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_position, "position"), stop: nil, step: nil})}, nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"arg_min", "arg_max"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストの", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
				}
				_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_best = pyInt(0)
				t165_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
				for {
					t167_item, t168_ok := t165_iter.next()
					if !t168_ok {
						break
					}
					v_position = t167_item
					t169_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "arg_min")) {
							v_better = pyCompareOp("<", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position")), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_best, "best")))
						} else {
							v_better = pyCompareOp(">", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position")), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_best, "best")))
						}
						if pyTruthy(pyLoadLocal(v_better, "better")) {
							v_best = pyLoadLocal(v_position, "position")
						}
					})
					if t169_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_best, "best")})
			}
			if pyTruthy(pyEq(v_name, "longest_run")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストのlongest_runは求められません")}, nil))
				}
				v_best_value = pySubscript(pyLoadLocal(v_target, "target"), pyInt(0))
				v_best_count = pyInt(1)
				v_current_value = pySubscript(pyLoadLocal(v_target, "target"), pyInt(0))
				v_current_count = pyInt(1)
				t170_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
				for {
					t172_item, t173_ok := t170_iter.next()
					if !t173_ok {
						break
					}
					v_position = t172_item
					t174_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position")), pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyLoadLocal(v_position, "position"), pyInt(1))), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							v_current_count = pyAugAssign("+", pyLoadLocal(v_current_count, "current_count"), pyInt(1))
						} else {
							v_current_value = pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position"))
							v_current_count = pyInt(1)
						}
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_current_count, "current_count"), pyLoadLocal(v_best_count, "best_count"))) {
							v_best_value = pyLoadLocal(v_current_value, "current_value")
							v_best_count = pyLoadLocal(v_current_count, "current_count")
						}
					})
					if t174_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_best_value, "best_value"), pyLoadLocal(v_best_count, "best_count")}}})
			}
			if pyTruthy(pyEq(v_name, "all_equal")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t175_item, t176_ok := it0.next()
								if !t176_ok {
									it0 = nil
									return nil, false
								}
								v_item = t175_item
								return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyInt(0)), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
							}
						}
						return nil, false
					}
					return &pyIter{next: func() (any, bool) {
						if done {
							return nil, false
						}
						value, ok := pull(0)
						if !ok {
							done = true
						}
						return value, ok
					}}
				}()}, nil)})
			}
			if pyTruthy(pyEq(v_name, "prefixes")) {
				v_total = pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))), pyInt(2))
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": prefixes の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_count any = pyUnbound
					_ = v_count
					var items []any
					t177_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
					for {
						t178_item, t179_ok := t177_iter.next()
						if !t179_ok {
							break
						}
						v_count = t178_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			v_flattened = &pyList{items: []any{}}
			v_visit = &pyFunc{name: "visit", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t180_bound := pyBind("visit", []string{"items", "path"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t180_bound
				v_items := t180_bound[0]
				v_path := t180_bound[1]
				var v_item any = pyUnbound
				_ = v_item
				_ = v_items
				_ = v_path
				return pyRunFunc(func() {
					if pyTruthy(pyContains(v_path, pyCall(pyBuiltin("id"), []any{v_items}, nil))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": flatten_deep できるのは自分自身を含まないリストだけです")}, nil))
					}
					_ = pyCall(pyAttr(v_path, "add"), []any{pyCall(pyBuiltin("id"), []any{v_items}, nil)}, nil)
					func() {
						defer func() {
							_ = pyCall(pyAttr(v_path, "discard"), []any{pyCall(pyBuiltin("id"), []any{v_items}, nil)}, nil)
						}()
						t182_iter := pyIterate(v_items)
						for {
							t184_item, t185_ok := t182_iter.next()
							if !t185_ok {
								break
							}
							v_item = t184_item
							t186_code := pyRunLoopBody(func() {
								if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil)) {
									_ = pyCall(pyLoadLocal(v_visit, "visit"), []any{pyLoadLocal(v_item, "item"), v_path}, nil)
								} else {
									_ = pyCall(pyAttr(pyLoadLocal(v_flattened, "flattened"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
									if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_flattened, "flattened")}, nil), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
										pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": flatten_deep の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
									}
								}
							})
							if t186_code == 1 {
								break
							}
						}
					}()
				})
			}}
			_ = pyCall(pyLoadLocal(v_visit, "visit"), []any{pyLoadLocal(v_target, "target"), pyCall(pyBuiltin("set"), nil, nil)}, nil)
			panic(pyReturnSignal{value: pyLoadLocal(v_flattened, "flattened")})
		})
	}}, "_list_expansion6_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t187_bound := pyBind("_list_expansion6_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t187_bound
		v_name := t187_bound[0]
		v_values := t187_bound[1]
		v_line := t187_bound[2]
		var v_best any = pyUnbound
		var v_better any = pyUnbound
		var v_count any = pyUnbound
		var v_end any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_kind any = pyUnbound
		var v_kinds any = pyUnbound
		var v_matched any = pyUnbound
		var v_other any = pyUnbound
		var v_position any = pyUnbound
		var v_result_length any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		_ = v_best
		_ = v_better
		_ = v_count
		_ = v_end
		_ = v_index
		_ = v_item
		_ = v_kind
		_ = v_kinds
		_ = v_line
		_ = v_matched
		_ = v_name
		_ = v_other
		_ = v_position
		_ = v_result_length
		_ = v_self
		_ = v_start
		_ = v_target
		_ = v_total
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "suffixes")) {
				v_total = pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))), pyInt(2))
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": suffixes の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_start any = pyUnbound
					_ = v_start
					var items []any
					t188_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
					for {
						t189_item, t190_ok := t188_iter.next()
						if !t190_ok {
							break
						}
						v_start = t189_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: nil})}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_last", "drop_last"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "take_last")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyCall(pyBuiltin("max"), []any{pyInt(0), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_count, "count"))}, nil), stop: nil, step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyCall(pyBuiltin("max"), []any{pyInt(0), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_count, "count"))}, nil), step: nil})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_until_value", "drop_until_value"}}, v_name)) {
				v_position = pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)
				t191_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
				for {
					t193_item, t194_ok := t191_iter.next()
					if !t194_ok {
						break
					}
					t195_unpack := pyUnpack(t193_item, 2)
					v_index = t195_unpack[0]
					v_item = t195_unpack[1]
					t196_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							v_position = pyLoadLocal(v_index, "index")
							panic(pyBreakSignal{})
						}
					})
					if t196_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "take_until_value")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_position, "position"), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_position, "position"), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "repeat_list")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "回数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": repeat_list の回数は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_count, "count")), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": repeat_list の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("*", pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_count, "count"))})
			}
			if pyTruthy(pyEq(v_name, "replace_range")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": replace_range の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": replace_range の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": replace_range の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name}, nil)
				v_result_length = pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyBinOp("-", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start"))), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil))
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_result_length, "result_length"), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": replace_range の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil})}, nil), pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_other, "other")}, nil)), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil})}, nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_distinct", "mode_value", "least_common_value"}}, v_name)) {
				v_kinds = &pyList{items: []any{}}
				t197_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t199_item, t200_ok := t197_iter.next()
					if !t200_ok {
						break
					}
					v_item = t199_item
					t201_code := pyRunLoopBody(func() {
						t202_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
						t203_broke := false
						for {
							t204_item, t205_ok := t202_iter.next()
							if !t205_ok {
								break
							}
							v_kind = t204_item
							t206_code := pyRunLoopBody(func() {
								if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(0)), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
									pySetItem(pyLoadLocal(v_kind, "kind"), pyInt(1), pyBinOp("+", pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyInt(1)))
									panic(pyBreakSignal{})
								}
							})
							if t206_code == 1 {
								t203_broke = true
								break
							}
						}
						if !t203_broke {
							_ = pyCall(pyAttr(pyLoadLocal(v_kinds, "kinds"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_item, "item"), pyInt(1)}}}, nil)
						}
					})
					if t201_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "count_distinct")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kinds, "kinds")}, nil)})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_kinds, "kinds")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストの", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
				}
				v_best = pySubscript(pyLoadLocal(v_kinds, "kinds"), pyInt(0))
				t207_iter := pyIterate(pySubscript(pyLoadLocal(v_kinds, "kinds"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t209_item, t210_ok := t207_iter.next()
					if !t210_ok {
						break
					}
					v_kind = t209_item
					t211_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "mode_value")) {
							v_better = pyCompareOp(">", pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_best, "best"), pyInt(1))}, nil))
						} else {
							v_better = pyCompareOp("<", pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_best, "best"), pyInt(1))}, nil))
						}
						if pyTruthy(pyLoadLocal(v_better, "better")) {
							v_best = pyLoadLocal(v_kind, "kind")
						}
					})
					if t211_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_best, "best"), pyInt(0))})
			}
			if pyTruthy(pyEq(v_name, "value_ratio")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストのvalue_ratioは求められません")}, nil))
				}
				v_matched = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_target, "target"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t212_item, t213_ok := it0.next()
								if !t213_ok {
									it0 = nil
									return nil, false
								}
								v_item = t212_item
								if !(pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil))) {
									continue
								}
								return pyInt(1), true
							}
						}
						return nil, false
					}
					return &pyIter{next: func() (any, bool) {
						if done {
							return nil, false
						}
						value, ok := pull(0)
						if !ok {
							done = true
						}
						return value, ok
					}}
				}()}, nil)
				panic(pyReturnSignal{value: pyBinOp("/", pyLoadLocal(v_matched, "matched"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))})
			}
			if pyTruthy(pyEq(v_name, "is_palindrome_list")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
					var v_index any = pyUnbound
					_ = v_index
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t214_item, t215_ok := it0.next()
								if !t215_ok {
									it0 = nil
									return nil, false
								}
								v_index = t214_item
								return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1)), pyLoadLocal(v_index, "index"))), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
							}
						}
						return nil, false
					}
					return &pyIter{next: func() (any, bool) {
						if done {
							return nil, false
						}
						value, ok := pull(0)
						if !ok {
							done = true
						}
						return value, ok
					}}
				}()}, nil)})
			}
			v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
				panic(pyReturnSignal{value: false})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
				var v_start any = pyUnbound
				_ = v_start
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)), pyInt(1))}, nil))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t216_item, t217_ok := it0.next()
							if !t217_ok {
								it0 = nil
								return nil, false
							}
							v_start = t216_item
							return pyCall(pyBuiltin("all"), []any{func() any {
								var v_offset any = pyUnbound
								_ = v_offset
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)}, nil))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t218_item, t219_ok := it0.next()
											if !t219_ok {
												it0 = nil
												return nil, false
											}
											v_offset = t218_item
											return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_offset, "offset"))), pySubscript(pyLoadLocal(v_other, "other"), pyLoadLocal(v_offset, "offset")), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
										}
									}
									return nil, false
								}
								return &pyIter{next: func() (any, bool) {
									if done {
										return nil, false
									}
									value, ok := pull(0)
									if !ok {
										done = true
									}
									return value, ok
								}}
							}()}, nil), true
						}
					}
					return nil, false
				}
				return &pyIter{next: func() (any, bool) {
					if done {
						return nil, false
					}
					value, ok := pull(0)
					if !ok {
						done = true
					}
					return value, ok
				}}
			}()}, nil)})
		})
	}}, "_list_expansion7_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t220_bound := pyBind("_list_expansion7_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t220_bound
		v_name := t220_bound[0]
		v_values := t220_bound[1]
		v_line := t220_bound[2]
		var v_count any = pyUnbound
		var v_item any = pyUnbound
		var v_kind any = pyUnbound
		var v_kinds any = pyUnbound
		var v_matches_at any = pyUnbound
		var v_other any = pyUnbound
		var v_pairs any = pyUnbound
		var v_position any = pyUnbound
		var v_positions any = pyUnbound
		var v_replacement any = pyUnbound
		var v_result any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		_ = v_count
		_ = v_item
		_ = v_kind
		_ = v_kinds
		_ = v_line
		_ = v_matches_at
		_ = v_name
		_ = v_other
		_ = v_pairs
		_ = v_position
		_ = v_positions
		_ = v_replacement
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_total
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"index_of_sublist", "last_index_of_sublist", "count_sublist", "replace_sublist", "remove_sublist"}}, v_name)) {
				v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_matches_at = &pyFunc{name: "matches_at", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t221_bound := pyBind("matches_at", []string{"start"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t221_bound
					v_start := t221_bound[0]
					_ = v_start
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
							var v_offset any = pyUnbound
							_ = v_offset
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t222_item, t223_ok := it0.next()
										if !t223_ok {
											it0 = nil
											return nil, false
										}
										v_offset = t222_item
										return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("+", v_start, pyLoadLocal(v_offset, "offset"))), pySubscript(pyLoadLocal(v_other, "other"), pyLoadLocal(v_offset, "offset")), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
									}
								}
								return nil, false
							}
							return &pyIter{next: func() (any, bool) {
								if done {
									return nil, false
								}
								value, ok := pull(0)
								if !ok {
									done = true
								}
								return value, ok
							}}
						}()}, nil)})
					})
				}}
				if pyTruthy(pyContains(&pyTuple{items: []any{"index_of_sublist", "last_index_of_sublist", "count_sublist"}}, v_name)) {
					if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
						panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "count_sublist")), func() any { return pyInt(0) }, func() any { return pyUnary("-", pyInt(1)) })})
					}
					v_positions = func() any {
						var v_start any = pyUnbound
						_ = v_start
						var items []any
						t224_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)), pyInt(1))}, nil))
						for {
							t225_item, t226_ok := t224_iter.next()
							if !t226_ok {
								break
							}
							v_start = t225_item
							if pyTruthy(pyCall(pyLoadLocal(v_matches_at, "matches_at"), []any{pyLoadLocal(v_start, "start")}, nil)) {
								items = append(items, pyLoadLocal(v_start, "start"))
							}
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyEq(v_name, "count_sublist")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_positions, "positions")}, nil)})
					}
					if pyTruthy((!pyTruthy(pyLoadLocal(v_positions, "positions")))) {
						panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
					}
					if pyTruthy(pyEq(v_name, "index_of_sublist")) {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(0))})
					}
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_positions, "positions"), pyUnary("-", pyInt(1)))})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_other, "other")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の探す並びは空にできません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "replace_sublist")) {
					v_replacement = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
				} else {
					v_replacement = &pyList{items: []any{}}
				}
				v_result = &pyList{items: []any{}}
				v_position = pyInt(0)
				for pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					t228_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyCompareOp("<=", pyBinOp("+", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), func() any {
							return pyCall(pyLoadLocal(v_matches_at, "matches_at"), []any{pyLoadLocal(v_position, "position")}, nil)
						})) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "extend"), []any{pyLoadLocal(v_replacement, "replacement")}, nil)
							v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil))
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position"))}, nil)
							v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						}
						if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
						}
					})
					if t228_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"duplicate_values", "singleton_values", "values_with_count", "has_duplicates", "all_distinct"}}, v_name)) {
				v_kinds = &pyList{items: []any{}}
				t229_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t231_item, t232_ok := t229_iter.next()
					if !t232_ok {
						break
					}
					v_item = t231_item
					t233_code := pyRunLoopBody(func() {
						t234_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
						t235_broke := false
						for {
							t236_item, t237_ok := t234_iter.next()
							if !t237_ok {
								break
							}
							v_kind = t236_item
							t238_code := pyRunLoopBody(func() {
								if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(0)), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
									pySetItem(pyLoadLocal(v_kind, "kind"), pyInt(1), pyBinOp("+", pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyInt(1)))
									panic(pyBreakSignal{})
								}
							})
							if t238_code == 1 {
								t235_broke = true
								break
							}
						}
						if !t235_broke {
							_ = pyCall(pyAttr(pyLoadLocal(v_kinds, "kinds"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_item, "item"), pyInt(1)}}}, nil)
						}
					})
					if t233_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "has_duplicates")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
						var v_kind any = pyUnbound
						_ = v_kind
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_kinds, "kinds"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t239_item, t240_ok := it0.next()
									if !t240_ok {
										it0 = nil
										return nil, false
									}
									v_kind = t239_item
									return pyCompareOp(">", pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyInt(1)), true
								}
							}
							return nil, false
						}
						return &pyIter{next: func() (any, bool) {
							if done {
								return nil, false
							}
							value, ok := pull(0)
							if !ok {
								done = true
							}
							return value, ok
						}}
					}()}, nil)})
				}
				if pyTruthy(pyEq(v_name, "all_distinct")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
						var v_kind any = pyUnbound
						_ = v_kind
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_kinds, "kinds"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t241_item, t242_ok := it0.next()
									if !t242_ok {
										it0 = nil
										return nil, false
									}
									v_kind = t241_item
									return pyEq(pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyInt(1)), true
								}
							}
							return nil, false
						}
						return &pyIter{next: func() (any, bool) {
							if done {
								return nil, false
							}
							value, ok := pull(0)
							if !ok {
								done = true
							}
							return value, ok
						}}
					}()}, nil)})
				}
				if pyTruthy(pyEq(v_name, "duplicate_values")) {
					panic(pyReturnSignal{value: func() any {
						var v_kind any = pyUnbound
						_ = v_kind
						var items []any
						t243_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
						for {
							t244_item, t245_ok := t243_iter.next()
							if !t245_ok {
								break
							}
							v_kind = t244_item
							if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyInt(1))) {
								items = append(items, pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(0)))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "singleton_values")) {
					panic(pyReturnSignal{value: func() any {
						var v_kind any = pyUnbound
						_ = v_kind
						var items []any
						t246_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
						for {
							t247_item, t248_ok := t246_iter.next()
							if !t248_ok {
								break
							}
							v_kind = t247_item
							if pyTruthy(pyEq(pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyInt(1))) {
								items = append(items, pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(0)))
							}
						}
						return &pyList{items: items}
					}()})
				}
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": values_with_count の個数は 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_kind any = pyUnbound
					_ = v_kind
					var items []any
					t249_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
					for {
						t250_item, t251_ok := t249_iter.next()
						if !t251_ok {
							break
						}
						v_kind = t250_item
						if pyTruthy(pyEq(pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyLoadLocal(v_count, "count"))) {
							items = append(items, pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(0)))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "adjacent_pairs")) {
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t252_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
					for {
						t253_item, t254_ok := t252_iter.next()
						if !t254_ok {
							break
						}
						v_index = t253_item
						items = append(items, &pyList{items: []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)))}})
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "expand_runs")) {
				v_pairs = &pyList{items: []any{}}
				v_total = pyInt(0)
				t255_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t257_item, t258_ok := t255_iter.next()
					if !t258_ok {
						break
					}
					v_item = t257_item
					t259_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil))), func() any {
							return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil), pyInt(2)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": expand_runs の要素は [値, 個数] の組で書いてください")}, nil))
						}
						v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_item, "item"), pyInt(1)), v_line, v_name, "個数"}, nil)
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": expand_runs の個数は 0 以上で書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_pairs, "pairs"), "append"), []any{&pyTuple{items: []any{pySubscript(pyLoadLocal(v_item, "item"), pyInt(0)), pyLoadLocal(v_count, "count")}}}, nil)
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_count, "count"))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": expand_runs の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_collection__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
						}
					})
					if t259_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_count any = pyUnbound
					_ = v_count
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t260_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
					for {
						t261_item, t262_ok := t260_iter.next()
						if !t262_ok {
							break
						}
						t263_unpack := pyUnpack(t261_item, 2)
						v_value = t263_unpack[0]
						v_count = t263_unpack[1]
						t264_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
						for {
							t265_item, t266_ok := t264_iter.next()
							if !t266_ok {
								break
							}
							v__ = t265_item
							items = append(items, pyLoadLocal(v_value, "value"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": nth_from_end の位置は 0 以上で書いてください")}, nil))
			}
			if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_collection_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": nth_from_end の位置 ", pyFStrValue(pyLoadLocal(v_position, "position"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
			}
			panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1)), pyLoadLocal(v_position, "position")))})
		})
	}}}, t1_classVars)
	asl__evaluator_collection__CollectionMixin = t267_class
}
