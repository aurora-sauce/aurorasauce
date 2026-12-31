// 📌 生成コード: src/asl/_evaluator_builtin.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_builtin_AslRuntimeError any = pyUnbound
var asl__evaluator_builtin_CallExpr any = pyUnbound
var asl__evaluator_builtin_Environment any = pyUnbound
var asl__evaluator_builtin__BUILTIN_ARITY any = pyUnbound
var asl__evaluator_builtin__BuiltinMixin any = pyUnbound
var asl__evaluator_builtin__COLLECTION_BUILTINS any = pyUnbound
var asl__evaluator_builtin__DATE_BUILTINS any = pyUnbound
var asl__evaluator_builtin__ENCODING_BUILTINS any = pyUnbound
var asl__evaluator_builtin__FILE_BUILTINS any = pyUnbound
var asl__evaluator_builtin__LIST_BUILTINS any = pyUnbound
var asl__evaluator_builtin__PATTERN_BUILTINS any = pyUnbound
var asl__evaluator_builtin__RANDOM_BUILTINS any = pyUnbound
var asl__evaluator_builtin__STATISTICS_BUILTINS any = pyUnbound
var asl__evaluator_builtin__TEXT_RESULT_LIMIT any = pyUnbound
var asl__evaluator_builtin__TYPE_BUILTINS any = pyUnbound
var asl__evaluator_builtin__suggestion any = pyUnbound
var asl__evaluator_builtin_re any = pyUnbound
var asl__evaluator_builtin_unicodedata any = pyUnbound

func aslInit__evaluator_builtin() {
	__name__ := "asl._evaluator_builtin"
	_ = __name__
	asl__evaluator_builtin_re = pyModuleOf("re")
	asl__evaluator_builtin_unicodedata = pyModuleOf("unicodedata")
	asl__evaluator_builtin__BUILTIN_ARITY = pyLoadGlobal(asl__evaluator_arity__BUILTIN_ARITY, "_BUILTIN_ARITY")
	asl__evaluator_builtin__COLLECTION_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__COLLECTION_BUILTINS, "_COLLECTION_BUILTINS")
	asl__evaluator_builtin__DATE_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__DATE_BUILTINS, "_DATE_BUILTINS")
	asl__evaluator_builtin__ENCODING_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__ENCODING_BUILTINS, "_ENCODING_BUILTINS")
	asl__evaluator_builtin__FILE_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__FILE_BUILTINS, "_FILE_BUILTINS")
	asl__evaluator_builtin__LIST_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__LIST_BUILTINS, "_LIST_BUILTINS")
	asl__evaluator_builtin__PATTERN_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__PATTERN_BUILTINS, "_PATTERN_BUILTINS")
	asl__evaluator_builtin__RANDOM_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__RANDOM_BUILTINS, "_RANDOM_BUILTINS")
	asl__evaluator_builtin__STATISTICS_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__STATISTICS_BUILTINS, "_STATISTICS_BUILTINS")
	asl__evaluator_builtin__TYPE_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__TYPE_BUILTINS, "_TYPE_BUILTINS")
	asl__evaluator_builtin__TEXT_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT")
	asl__evaluator_builtin_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_builtin_Environment = pyLoadGlobal(asl__evaluator_common_Environment, "Environment")
	asl__evaluator_builtin_CallExpr = pyLoadGlobal(asl_ast_CallExpr, "CallExpr")
	asl__evaluator_builtin__suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	t1_classVars := map[string]any{}
	t411_class := pyMakeClass("_BuiltinMixin", []any{}, map[string]*pyMethod{"_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_builtin", []string{"call", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_call := t2_bound[0]
		v_env := t2_bound[1]
		var v_after any = pyUnbound
		var v_allowed any = pyUnbound
		var v_arity any = pyUnbound
		var v_base any = pyUnbound
		var v_before any = pyUnbound
		var v_bound any = pyUnbound
		var v_candidate any = pyUnbound
		var v_candidates any = pyUnbound
		var v_char any = pyUnbound
		var v_chars any = pyUnbound
		var v_checked any = pyUnbound
		var v_code any = pyUnbound
		var v_count any = pyUnbound
		var v_counts any = pyUnbound
		var v_current any = pyUnbound
		var v_decomposed any = pyUnbound
		var v_end any = pyUnbound
		var v_expected any = pyUnbound
		var v_extra any = pyUnbound
		var v_fill any = pyUnbound
		var v_form any = pyUnbound
		var v_found any = pyUnbound
		var v_high any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_items any = pyUnbound
		var v_keep any = pyUnbound
		var v_kept any = pyUnbound
		var v_kept_chars any = pyUnbound
		var v_kept_words any = pyUnbound
		var v_key any = pyUnbound
		var v_label any = pyUnbound
		var v_left any = pyUnbound
		var v_length any = pyUnbound
		var v_lengths any = pyUnbound
		var v_letters any = pyUnbound
		var v_line any = pyUnbound
		var v_lines any = pyUnbound
		var v_low any = pyUnbound
		var v_marker any = pyUnbound
		var v_matched any = pyUnbound
		var v_matches any = pyUnbound
		var v_middle any = pyUnbound
		var v_minimum any = pyUnbound
		var v_name any = pyUnbound
		var v_new any = pyUnbound
		var v_number any = pyUnbound
		var v_old any = pyUnbound
		var v_order any = pyUnbound
		var v_other any = pyUnbound
		var v_other_char any = pyUnbound
		var v_padding any = pyUnbound
		var v_pairs any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		var v_position any = pyUnbound
		var v_positions any = pyUnbound
		var v_prefix any = pyUnbound
		var v_previous any = pyUnbound
		var v_removed any = pyUnbound
		var v_replaced any = pyUnbound
		var v_replacement any = pyUnbound
		var v_result any = pyUnbound
		var v_result_length any = pyUnbound
		var v_result_parts any = pyUnbound
		var v_row any = pyUnbound
		var v_seen any = pyUnbound
		var v_seen_chars any = pyUnbound
		var v_seen_words any = pyUnbound
		var v_segment any = pyUnbound
		var v_sentence any = pyUnbound
		var v_sentences any = pyUnbound
		var v_separator any = pyUnbound
		var v_shift any = pyUnbound
		var v_shortest any = pyUnbound
		var v_size any = pyUnbound
		var v_sizes any = pyUnbound
		var v_squeezed any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_step any = pyUnbound
		var v_stripped any = pyUnbound
		var v_suffix any = pyUnbound
		var v_tail any = pyUnbound
		var v_target any = pyUnbound
		var v_targets any = pyUnbound
		var v_text any = pyUnbound
		var v_times any = pyUnbound
		var v_unique any = pyUnbound
		var v_upper_next any = pyUnbound
		var v_values any = pyUnbound
		var v_vowels any = pyUnbound
		var v_width any = pyUnbound
		var v_word any = pyUnbound
		var v_words any = pyUnbound
		_ = v_after
		_ = v_allowed
		_ = v_arity
		_ = v_base
		_ = v_before
		_ = v_bound
		_ = v_call
		_ = v_candidate
		_ = v_candidates
		_ = v_char
		_ = v_chars
		_ = v_checked
		_ = v_code
		_ = v_count
		_ = v_counts
		_ = v_current
		_ = v_decomposed
		_ = v_end
		_ = v_env
		_ = v_expected
		_ = v_extra
		_ = v_fill
		_ = v_form
		_ = v_found
		_ = v_high
		_ = v_index
		_ = v_item
		_ = v_items
		_ = v_keep
		_ = v_kept
		_ = v_kept_chars
		_ = v_kept_words
		_ = v_key
		_ = v_label
		_ = v_left
		_ = v_length
		_ = v_lengths
		_ = v_letters
		_ = v_line
		_ = v_lines
		_ = v_low
		_ = v_marker
		_ = v_matched
		_ = v_matches
		_ = v_middle
		_ = v_minimum
		_ = v_name
		_ = v_new
		_ = v_number
		_ = v_old
		_ = v_order
		_ = v_other
		_ = v_other_char
		_ = v_padding
		_ = v_pairs
		_ = v_part
		_ = v_parts
		_ = v_position
		_ = v_positions
		_ = v_prefix
		_ = v_previous
		_ = v_removed
		_ = v_replaced
		_ = v_replacement
		_ = v_result
		_ = v_result_length
		_ = v_result_parts
		_ = v_row
		_ = v_seen
		_ = v_seen_chars
		_ = v_seen_words
		_ = v_segment
		_ = v_self
		_ = v_sentence
		_ = v_sentences
		_ = v_separator
		_ = v_shift
		_ = v_shortest
		_ = v_size
		_ = v_sizes
		_ = v_squeezed
		_ = v_start
		_ = v_starts
		_ = v_step
		_ = v_stripped
		_ = v_suffix
		_ = v_tail
		_ = v_target
		_ = v_targets
		_ = v_text
		_ = v_times
		_ = v_unique
		_ = v_upper_next
		_ = v_values
		_ = v_vowels
		_ = v_width
		_ = v_word
		_ = v_words
		return pyRunFunc(func() {
			v_arity = pySubscript(pyLoadGlobal(asl__evaluator_builtin__BUILTIN_ARITY, "_BUILTIN_ARITY"), pyAttr(v_call, "name"))
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_arity, "arity"), pyBuiltin("str")}, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_arity, "arity"), "endswith"), []any{"+"}, nil) })) {
				v_minimum = pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_arity, "arity"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})}, nil)
				if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyAttr(v_call, "arguments")}, nil), pyLoadLocal(v_minimum, "minimum"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_call, "line"), 0, ""), ": ", pyFStrValue(pyAttr(v_call, "name"), 0, ""), " の引数は ", pyFStrValue(pyLoadLocal(v_minimum, "minimum"), 0, ""), " 個以上ですが、", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyAttr(v_call, "arguments")}, nil), 0, ""), " 個渡されています")}, nil))
				}
			} else {
				v_allowed = pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_arity, "arity"), pyBuiltin("tuple")}, nil)), func() any { return pyLoadLocal(v_arity, "arity") }, func() any { return &pyTuple{items: []any{pyLoadLocal(v_arity, "arity")}} })
				if pyTruthy((!pyContains(pyLoadLocal(v_allowed, "allowed"), pyCall(pyBuiltin("len"), []any{pyAttr(v_call, "arguments")}, nil)))) {
					v_expected = pyCall(pyAttr(" 個か ", "join"), []any{func() any {
						var v_count any = pyUnbound
						_ = v_count
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_allowed, "allowed"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t3_item, t4_ok := it0.next()
									if !t4_ok {
										it0 = nil
										return nil, false
									}
									v_count = t3_item
									return pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_count, "count")}, nil), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_call, "line"), 0, ""), ": ", pyFStrValue(pyAttr(v_call, "name"), 0, ""), " の引数は ", pyFStrValue(pyLoadLocal(v_expected, "expected"), 0, ""), " 個ですが、", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyAttr(v_call, "arguments")}, nil), 0, ""), " 個渡されています")}, nil))
				}
			}
			v_values = func() any {
				var v_argument any = pyUnbound
				_ = v_argument
				var items []any
				t5_iter := pyIterate(pyAttr(v_call, "arguments"))
				for {
					t6_item, t7_ok := t5_iter.next()
					if !t7_ok {
						break
					}
					v_argument = t6_item
					items = append(items, pyCall(pyAttr(v_self, "_value"), []any{pyLoadLocal(v_argument, "argument"), v_env}, nil))
				}
				return &pyList{items: items}
			}()
			v_line = pyAttr(v_call, "line")
			v_name = pyAttr(v_call, "name")
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "args")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyAttr(v_self, "_arguments")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"env", "has_env"}}, pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_env_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "wait")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_wait_builtin"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__TYPE_BUILTINS, "_TYPE_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_type_builtin"), []any{pyLoadLocal(v_name, "name"), pySubscript(pyLoadLocal(v_values, "values"), pyInt(0))}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "format")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_builtin"), []any{pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count")) {
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("str"), pyBuiltin("dict")}}}, nil)) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0))}, nil)})
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": count に渡せるのはリストか文字列か辞書だけです")}, nil))
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys", "values", "has", "remove"}}, pyLoadLocal(v_name, "name"))) {
				v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "keys")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "keys"), nil, nil)}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "values")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "values"), nil, nil)}, nil)})
				}
				v_key = pyCall(pyAttr(v_self, "_require_key"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "has")) {
					panic(pyReturnSignal{value: pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key"))})
				}
				if pyTruthy((!pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_builtin__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_target, "target")}, nil), 0, ""))}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_target, "target"), "pop"), []any{pyLoadLocal(v_key, "key")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"push", "pop"}}, pyLoadLocal(v_name, "name"))) {
				v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "push")) {
					_ = pyCall(pyAttr(pyLoadLocal(v_target, "target"), "append"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1))}, nil)
					panic(pyReturnSignal{value: pyLoadLocal(v_target, "target")})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 空のリストから pop はできません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_target, "target"), "pop"), nil, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__FILE_BUILTINS, "_FILE_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				v_result = pyCall(pyAttr(v_self, "_file_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)
				if pyTruthy(pyContains(&pyTuple{items: []any{"read_file", "read_lines", "write_file", "append_file", "write_lines", "append_lines", "append_line"}}, pyLoadLocal(v_name, "name"))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_normalize_path_result"), []any{pyLoadLocal(v_result, "result")}, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__LIST_BUILTINS, "_LIST_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__STATISTICS_BUILTINS, "_STATISTICS_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				func() {
					defer func() {
						t9_exc := recover()
						if t9_exc == nil {
							return
						}
						if pyExcMatches(t9_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t9_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t9_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_statistics_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
				}()
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__COLLECTION_BUILTINS, "_COLLECTION_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_collection_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"parse_json", "to_json", "is_valid_json", "format_json", "minify_json", "to_json_pretty", "parse_json_lines", "to_json_lines", "is_valid_json_lines", "sort_json", "to_json_sorted", "json_keys"}}, pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_json_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"parse_csv", "to_csv", "parse_csv_records", "to_csv_records", "is_valid_csv", "csv_header", "csv_shape"}}, pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"csv_to_json", "json_to_csv", "parse_query_string", "to_query_string", "parse_key_values", "to_key_values", "parse_markdown_table", "to_markdown_table", "is_valid_query_string", "is_valid_key_values", "is_valid_markdown_table", "parse_ini", "to_ini", "is_valid_ini", "json_lines_to_json", "json_to_json_lines", "csv_to_markdown_table", "markdown_table_to_csv", "format_csv", "sort_csv", "json_depth", "parse_toml", "to_toml", "is_valid_toml", "ini_to_json", "json_to_ini", "key_values_to_json", "json_to_key_values", "format_ini", "sort_ini", "sort_key_values", "format_query_string", "csv_column", "markdown_table_shape", "toml_to_json", "json_to_toml", "format_toml", "sort_toml", "query_string_to_json", "json_to_query_string", "markdown_table_to_json", "json_to_markdown_table", "format_markdown_table", "sort_markdown_table", "markdown_table_column", "transpose_csv", "reverse_csv_rows", "ini_to_toml", "toml_to_ini", "query_string_to_key_values", "key_values_to_query_string", "format_key_values", "format_json_lines", "sort_json_lines", "transpose_markdown_table", "reverse_markdown_table_rows", "reverse_csv_columns", "count_csv_rows", "count_markdown_table_rows", "ini_sections", "csv_to_json_lines", "json_lines_to_csv", "markdown_table_to_json_lines", "json_lines_to_markdown_table", "ini_to_csv", "csv_to_ini", "reverse_json_lines", "reverse_key_values", "reverse_query_string", "count_json_lines", "count_ini_keys", "ini_key_counts", "toml_keys", "key_values_to_csv", "csv_to_key_values", "query_string_to_csv", "csv_to_query_string", "ini_to_json_lines", "json_lines_to_ini", "json_lines_keys", "markdown_table_header", "count_csv_columns", "count_markdown_table_columns", "count_ini_sections", "count_toml_keys", "toml_sections", "key_values_to_json_lines", "json_lines_to_key_values", "query_string_to_json_lines", "json_lines_to_query_string", "toml_to_csv", "csv_to_toml", "query_string_keys", "key_values_keys", "toml_section_keys", "json_lines_values", "count_query_string_pairs", "count_key_values", "count_toml_sections", "ini_to_markdown_table", "markdown_table_to_ini", "toml_to_markdown_table", "markdown_table_to_toml", "key_values_to_markdown_table", "markdown_table_to_key_values", "query_string_to_markdown_table", "markdown_table_to_query_string", "toml_to_json_lines", "json_lines_to_toml", "ini_section_keys", "toml_key_counts", "count_toml_entries", "key_values_to_toml", "toml_to_key_values", "query_string_to_toml", "toml_to_query_string", "ini_section_values", "toml_section_values", "query_string_values", "key_values_values", "first_third_json_lines", "middle_third_json_lines", "last_third_json_lines", "reverse_sort_range_json_lines", "adjacent_json_line_length_differences"}}, pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_data_format_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__PATTERN_BUILTINS, "_PATTERN_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pattern_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__ENCODING_BUILTINS, "_ENCODING_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_encoding_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__DATE_BUILTINS, "_DATE_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_date_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"floor", "ceil", "trunc", "round", "abs", "min", "max", "sqrt", "power", "divide_trunc", "sign", "clamp", "between", "lerp", "inverse_lerp", "map_range", "gcd", "lcm", "is_even", "is_odd", "round_to", "factorial", "is_prime", "divisors", "prime_factors", "digit_sum", "digit_count", "is_multiple_of", "is_coprime", "percent_of", "percent_change", "increase_by_percent", "decrease_by_percent", "is_perfect_square", "is_perfect_cube", "integer_sqrt", "next_prime", "prev_prime", "prime_count", "to_base", "from_base", "digits_of", "from_digits", "simplify_fraction", "percent_to_fraction", "compound_percent", "is_triangular_number", "triangular_number", "combinations", "permutations", "totient", "divisor_count", "divisor_sum", "is_perfect_number", "digital_root", "reverse_digits", "is_palindrome_number", "fraction_to_percent", "percent_difference", "is_abundant_number", "is_deficient_number", "aliquot_sum", "mobius_function", "liouville_function", "integer_log2", "bit_count", "bit_length", "trailing_zeros", "one_bit_ratio", "percent_point_change", "percent_to_ratio", "remaining_percent", "is_fibonacci_number", "is_harshad_number", "is_armstrong_number", "is_squarefree", "fibonacci_number", "catalan_number", "double_factorial", "primorial", "partition_count", "ratio_to_percent", "percent_of_percent", "add_fractions", "multiply_fractions", "is_pentagonal_number", "is_hexagonal_number", "is_pronic_number", "pentagonal_number", "hexagonal_number", "lucas_number", "bell_number", "derangement_count", "subtract_fractions", "divide_fractions", "compare_fractions", "percent_to_per_mille", "per_mille_to_percent", "is_heptagonal_number", "is_octagonal_number", "is_sphenic_number", "heptagonal_number", "octagonal_number", "tetrahedral_number", "lazy_caterer_number", "cake_number", "percent_to_basis_points", "basis_points_to_percent", "ratio_to_per_mille", "per_mille_to_ratio", "per_mille_to_fraction", "is_nonagonal_number", "is_decagonal_number", "is_semiprime_number", "nonagonal_number", "decagonal_number", "square_pyramidal_number", "jacobsthal_number", "pell_number", "ratio_to_basis_points", "basis_points_to_ratio", "basis_points_to_fraction", "fraction_to_per_mille", "fraction_to_basis_points", "is_hendecagonal_number", "is_dodecagonal_number", "is_practical_number", "hendecagonal_number", "dodecagonal_number", "pentagonal_pyramidal_number", "jacobsthal_lucas_number", "pell_lucas_number", "ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent", "fraction_to_parts_per_million", "is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion", "is_heptadecagonal_number", "is_octadecagonal_number", "is_composite_number", "heptadecagonal_number", "octadecagonal_number", "octagonal_pyramidal_number", "narayana_number", "recaman_number", "ratio_to_parts_per_quadrillion", "parts_per_quadrillion_to_ratio", "percent_to_parts_per_quadrillion", "parts_per_quadrillion_to_percent", "fraction_to_parts_per_quadrillion", "is_nonadecagonal_number", "is_icosagonal_number", "is_powerful_number", "nonadecagonal_number", "icosagonal_number", "nonagonal_pyramidal_number", "hofstadter_q_number", "integer_partition_number", "ratio_to_parts_per_quintillion", "parts_per_quintillion_to_ratio", "percent_to_parts_per_quintillion", "parts_per_quintillion_to_percent", "fraction_to_parts_per_quintillion", "is_henicosagonal_number", "is_docosagonal_number", "is_kaprekar_number", "henicosagonal_number", "docosagonal_number", "decagonal_pyramidal_number", "derangement_number", "euler_up_down_number", "ratio_to_parts_per_sextillion", "parts_per_sextillion_to_ratio", "percent_to_parts_per_sextillion", "parts_per_sextillion_to_percent", "fraction_to_parts_per_sextillion", "pi", "e", "tau", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "hypot", "degrees", "radians", "exp", "log", "log10", "log2"}}, pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_numeric_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_builtin__RANDOM_BUILTINS, "_RANDOM_BUILTINS"), pyLoadLocal(v_name, "name"))) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_random_builtin"), []any{pyLoadLocal(v_name, "name"), pyLoadLocal(v_values, "values"), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "number")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_number"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyLoadLocal(v_line, "line")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "text")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_display"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0))}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "join")) {
				v_items = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_separator = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_separator, "separator"), "join"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_items, "items"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t10_item, t11_ok := it0.next()
								if !t11_ok {
									it0 = nil
									return nil, false
								}
								v_item = t10_item
								return pyCall(pyAttr(v_self, "_display"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "join_lines")) {
				v_items = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				t12_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_items, "items")}, pyKwargs("start", pyInt(1))))
				for {
					t14_item, t15_ok := t12_iter.next()
					if !t15_ok {
						break
					}
					t16_unpack := pyUnpack(t14_item, 2)
					v_index = t16_unpack[0]
					v_item = t16_unpack[1]
					t17_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": join_lines の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は文字列で書いてください")}, nil))
						}
						if pyTruthy(pyOr(pyContains(pyLoadLocal(v_item, "item"), "\n"), func() any { return pyContains(pyLoadLocal(v_item, "item"), "\r") })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": join_lines の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目に改行は入れられません")}, nil))
						}
					})
					if t17_code == 1 {
						break
					}
				}
				v_result = pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": join_lines の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_name, "name"), "contains"), func() any {
				return pyCall(pyBuiltin("isinstance"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyBuiltin("list")}, nil)
			})) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t18_item, t19_ok := it0.next()
								if !t19_ok {
									it0 = nil
									return nil, false
								}
								v_item = t18_item
								return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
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
			if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_name, "name"), "contains"), func() any {
				return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyBuiltin("str")}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": contains に渡せるのは文字列かリストだけです")}, nil))
			}
			v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(0)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "trim")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "strip"), nil, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "upper")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "upper"), nil, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "lower")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "lower"), nil, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "contains")) {
				v_part = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pyContains(pyLoadLocal(v_text, "text"), pyLoadLocal(v_part, "part"))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "replace")) {
				v_old = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_new = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_old, "old")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": replace の探す文字列は空にできません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "replace"), []any{pyLoadLocal(v_old, "old"), pyLoadLocal(v_new, "new")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "slice")) {
				v_start = pyCall(pyAttr(v_self, "_slice_position"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_slice_position"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), "終了位置"}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": slice の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": slice の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（文字は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), 0, ""), " 文字です）")}, nil))
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "repeat_text")) {
				v_times = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "回数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_times, "times"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": repeat_text の回数は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyAnd(pyLoadLocal(v_text, "text"), func() any {
					return pyCompareOp(">", pyLoadLocal(v_times, "times"), pyBinOp("//", pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": repeat_text の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_text, "text"), pyLoadLocal(v_times, "times"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pad_left", "pad_right", "pad_center"}}, pyLoadLocal(v_name, "name"))) {
				v_width = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "幅"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_width, "width"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の幅は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_width, "width"), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の幅は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " までです")}, nil))
				}
				v_fill = " "
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(3))) {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyBuiltin("str")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の埋める文字は文字列で書いてください")}, nil))
					}
					v_fill = pySubscript(pyLoadLocal(v_values, "values"), pyInt(2))
					if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_fill, "fill")}, nil), pyInt(1)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の埋める文字は 1 文字で書いてください")}, nil))
					}
				}
				v_padding = pyBinOp("-", pyLoadLocal(v_width, "width"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_padding, "padding"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "pad_left")) {
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fill, "fill"), pyLoadLocal(v_padding, "padding")), pyLoadLocal(v_text, "text"))})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "pad_right")) {
					panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_text, "text"), pyBinOp("*", pyLoadLocal(v_fill, "fill"), pyLoadLocal(v_padding, "padding")))})
				}
				v_left = pyBinOp("//", pyLoadLocal(v_padding, "padding"), pyInt(2))
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fill, "fill"), pyLoadLocal(v_left, "left")), pyLoadLocal(v_text, "text")), pyBinOp("*", pyLoadLocal(v_fill, "fill"), pyBinOp("-", pyLoadLocal(v_padding, "padding"), pyLoadLocal(v_left, "left"))))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "split_lines")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"starts_with", "ends_with"}}, pyLoadLocal(v_name, "name"))) {
				v_part = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "starts_with")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "startswith"), []any{pyLoadLocal(v_part, "part")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "endswith"), []any{pyLoadLocal(v_part, "part")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_text", "find_text"}}, pyLoadLocal(v_name, "name"))) {
				v_part = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_part, "part")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の探す文字列は空にできません")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_text")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "count"), []any{pyLoadLocal(v_part, "part")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "find"), []any{pyLoadLocal(v_part, "part")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_text", "drop_text"}}, pyLoadLocal(v_name, "name"))) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "文字数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の文字数は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "take_text")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})})
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_count, "count"), stop: nil, step: nil})})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "split_words")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "wrap_text")) {
				v_width = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "幅"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_width, "width"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": wrap_text の幅は 1 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_width, "width"), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": wrap_text の幅は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " までです")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_wrap_text"), []any{pyLoadLocal(v_text, "text"), pyLoadLocal(v_width, "width")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_lines")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_words")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "find_last_text")) {
				v_part = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_part, "part")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": find_last_text の探す文字列は空にできません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "rfind"), []any{pyLoadLocal(v_part, "part")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "replace_times")) {
				v_old = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_new = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_times = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(3)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "回数"}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_old, "old")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": replace_times の探す文字列は空にできません")}, nil))
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_times, "times"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": replace_times の回数は 0 以上で書いてください")}, nil))
				}
				v_replaced = pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_times, "times"), pyCall(pyAttr(pyLoadLocal(v_text, "text"), "count"), []any{pyLoadLocal(v_old, "old")}, nil)}, nil)
				v_result_length = pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyBinOp("*", pyLoadLocal(v_replaced, "replaced"), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_new, "new")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_old, "old")}, nil))))
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_result_length, "result_length"), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": replace_times の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "replace"), []any{pyLoadLocal(v_old, "old"), pyLoadLocal(v_new, "new"), pyLoadLocal(v_times, "times")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_prefix", "remove_suffix"}}, pyLoadLocal(v_name, "name"))) {
				v_part = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "remove_prefix")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "removeprefix"), []any{pyLoadLocal(v_part, "part")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "removesuffix"), []any{pyLoadLocal(v_part, "part")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "trim_left")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "lstrip"), nil, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "trim_right")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "rstrip"), nil, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "indent_lines")) {
				v_prefix = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyOr(pyContains(pyLoadLocal(v_prefix, "prefix"), "\n"), func() any { return pyContains(pyLoadLocal(v_prefix, "prefix"), "\r") })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": indent_lines の行頭に付ける文字列に改行は入れられません")}, nil))
				}
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				v_result = pyCall(pyAttr("\n", "join"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_lines, "lines"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t20_item, t21_ok := it0.next()
								if !t21_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t20_item
								return pyCond(pyTruthy(pyLoadLocal(v_entry, "entry")), func() any { return pyBinOp("+", pyLoadLocal(v_prefix, "prefix"), pyLoadLocal(v_entry, "entry")) }, func() any { return pyLoadLocal(v_entry, "entry") }), true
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
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": indent_lines の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "dedent_lines")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dedent_lines"), []any{pyLoadLocal(v_text, "text")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "number_lines")) {
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				v_result = pyCall(pyAttr("\n", "join"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var v_index any = pyUnbound
					_ = v_index
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_lines, "lines")}, pyKwargs("start", pyInt(1))))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t22_item, t23_ok := it0.next()
								if !t23_ok {
									it0 = nil
									return nil, false
								}
								t24_unpack := pyUnpack(t22_item, 2)
								v_index = t24_unpack[0]
								v_entry = t24_unpack[1]
								return pyCond(pyTruthy(pyLoadLocal(v_entry, "entry")), func() any {
									return pyFStr(pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), ". ", pyFStrValue(pyLoadLocal(v_entry, "entry"), 0, ""))
								}, func() any { return pyFStr(pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), ".") }), true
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
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": number_lines の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_blank", "is_digits", "is_letters", "is_palindrome"}}, pyLoadLocal(v_name, "name"))) {
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_blank")) {
					panic(pyReturnSignal{value: (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "strip"), nil, nil)))})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_digits")) {
					panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_text, "text")}, nil), func() any {
						return pyCall(pyBuiltin("all"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_text, "text"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t25_item, t26_ok := it0.next()
										if !t26_ok {
											it0 = nil
											return nil, false
										}
										v_char = t25_item
										return pyEq(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_char, "char")}, nil), "Nd"), true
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
					})})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_letters")) {
					panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_text, "text")}, nil), func() any {
						return pyCall(pyBuiltin("all"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_text, "text"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t27_item, t28_ok := it0.next()
										if !t28_ok {
											it0 = nil
											return nil, false
										}
										v_char = t27_item
										return pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_char, "char")}, nil), "startswith"), []any{"L"}, nil), true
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
					})})
				}
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_text, "text"), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))}))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "capitalize_text")) {
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyAttr(pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyInt(1), step: nil}), "upper"), nil, nil), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyInt(1), stop: nil, step: nil}))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "title_case")) {
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
					var v_part any = pyUnbound
					_ = v_part
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_re, "re"), "split"), []any{"(\\s+)", pyLoadLocal(v_text, "text")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t29_item, t30_ok := it0.next()
								if !t30_ok {
									it0 = nil
									return nil, false
								}
								v_part = t29_item
								return pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_part, "part"), "isspace"), nil, nil)), func() any { return pyLoadLocal(v_part, "part") }, func() any {
									return pyBinOp("+", pyCall(pyAttr(pySubscript(pyLoadLocal(v_part, "part"), &pySlice{start: nil, stop: pyInt(1), step: nil}), "upper"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_part, "part"), &pySlice{start: pyInt(1), stop: nil, step: nil}), "lower"), nil, nil))
								}), true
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
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "swap_case")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "swapcase"), nil, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "reverse_text")) {
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))})})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "collapse_spaces")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "truncate_text")) {
				v_length = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "文字数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_length, "length"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": truncate_text の文字数は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_length, "length"), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": truncate_text の文字数は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " までです")}, nil))
				}
				v_marker = "…"
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(3))) {
					v_marker = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				}
				if pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyLoadLocal(v_length, "length"))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_length, "length"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_marker, "marker")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": truncate_text の文字数は省略記号の長さ以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyBinOp("-", pyLoadLocal(v_length, "length"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_marker, "marker")}, nil)), step: nil}), pyLoadLocal(v_marker, "marker"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ensure_prefix", "ensure_suffix"}}, pyLoadLocal(v_name, "name"))) {
				v_part = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "ensure_prefix")) {
					v_result = pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "startswith"), []any{pyLoadLocal(v_part, "part")}, nil)), func() any { return pyLoadLocal(v_text, "text") }, func() any { return pyBinOp("+", pyLoadLocal(v_part, "part"), pyLoadLocal(v_text, "text")) })
				} else {
					v_result = pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "endswith"), []any{pyLoadLocal(v_part, "part")}, nil)), func() any { return pyLoadLocal(v_text, "text") }, func() any { return pyBinOp("+", pyLoadLocal(v_text, "text"), pyLoadLocal(v_part, "part")) })
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"snake_case", "camel_case", "kebab_case"}}, pyLoadLocal(v_name, "name"))) {
				v_words = pyCall(pyAttr(v_self, "_case_words"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "snake_case")) {
					panic(pyReturnSignal{value: pyCall(pyAttr("_", "join"), []any{func() any {
						var v_word any = pyUnbound
						_ = v_word
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_words, "words"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t31_item, t32_ok := it0.next()
									if !t32_ok {
										it0 = nil
										return nil, false
									}
									v_word = t31_item
									return pyCall(pyAttr(pyLoadLocal(v_word, "word"), "lower"), nil, nil), true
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
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "kebab_case")) {
					panic(pyReturnSignal{value: pyCall(pyAttr("-", "join"), []any{func() any {
						var v_word any = pyUnbound
						_ = v_word
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_words, "words"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t33_item, t34_ok := it0.next()
									if !t34_ok {
										it0 = nil
										return nil, false
									}
									v_word = t33_item
									return pyCall(pyAttr(pyLoadLocal(v_word, "word"), "lower"), nil, nil), true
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
				if pyTruthy((!pyTruthy(pyLoadLocal(v_words, "words")))) {
					panic(pyReturnSignal{value: ""})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyAttr(pySubscript(pyLoadLocal(v_words, "words"), pyInt(0)), "lower"), nil, nil), pyCall(pyAttr("", "join"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pySubscript(pyLoadLocal(v_words, "words"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t35_item, t36_ok := it0.next()
								if !t36_ok {
									it0 = nil
									return nil, false
								}
								v_word = t35_item
								return pyBinOp("+", pyCall(pyAttr(pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: nil, stop: pyInt(1), step: nil}), "upper"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: pyInt(1), stop: nil, step: nil}), "lower"), nil, nil)), true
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
				}()}, nil))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "normalize_text")) {
				v_form = "NFC"
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(2))) {
					v_form = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
					if pyTruthy((!pyContains(&pyTuple{items: []any{"NFC", "NFD", "NFKC", "NFKD"}}, pyLoadLocal(v_form, "form")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": normalize_text の形式は \"NFC\" / \"NFD\" / \"NFKC\" / \"NFKD\" のどれかで書いてください")}, nil))
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "normalize"), []any{pyLoadLocal(v_form, "form"), pyLoadLocal(v_text, "text")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "strip_accents")) {
				v_decomposed = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "normalize"), []any{"NFKD", pyLoadLocal(v_text, "text")}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "normalize"), []any{"NFC", pyCall(pyAttr("", "join"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_decomposed, "decomposed"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t37_item, t38_ok := it0.next()
								if !t38_ok {
									it0 = nil
									return nil, false
								}
								v_char = t37_item
								if !(pyTruthy((!pyEq(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_char, "char")}, nil), "Mn")))) {
									continue
								}
								return pyLoadLocal(v_char, "char"), true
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
				}()}, nil)}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "squeeze_chars")) {
				v_targets = nil
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(2))) {
					v_targets = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
					if pyTruthy((!pyTruthy(pyLoadLocal(v_targets, "targets")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": squeeze_chars の対象文字は空にできません")}, nil))
					}
				}
				v_squeezed = &pyList{items: []any{}}
				t39_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t41_item, t42_ok := t39_iter.next()
					if !t42_ok {
						break
					}
					v_char = t41_item
					t43_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyLoadLocal(v_squeezed, "squeezed"), func() any {
							return pyAnd(pyEq(pySubscript(pyLoadLocal(v_squeezed, "squeezed"), pyUnary("-", pyInt(1))), pyLoadLocal(v_char, "char")), func() any {
								return pyOr(pyIs(pyLoadLocal(v_targets, "targets"), nil), func() any { return pyContains(pyLoadLocal(v_targets, "targets"), pyLoadLocal(v_char, "char")) })
							})
						})) {
							panic(pyContinueSignal{})
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_squeezed, "squeezed"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
					})
					if t43_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_squeezed, "squeezed")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "rotate_text")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "回す文字数"}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_text, "text")))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
				}
				v_shift = pyBinOp("%", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))
				panic(pyReturnSignal{value: pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_shift, "shift"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyLoadLocal(v_shift, "shift"), step: nil}))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "split_chunks")) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "塊の文字数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": split_chunks の塊の文字数は 1 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_size, "size"), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": split_chunks の塊の文字数は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " までです")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_start any = pyUnbound
					_ = v_start
					var items []any
					t44_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyLoadLocal(v_size, "size")}, nil))
					for {
						t45_item, t46_ok := t44_iter.next()
						if !t46_ok {
							break
						}
						v_start = t45_item
						items = append(items, pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil}))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "split_sentences")) {
				v_sentences = &pyList{items: []any{}}
				v_start = pyInt(0)
				t47_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_text, "text")}, nil))
				for {
					t49_item, t50_ok := t47_iter.next()
					if !t50_ok {
						break
					}
					t51_unpack := pyUnpack(t49_item, 2)
					v_index = t51_unpack[0]
					v_char = t51_unpack[1]
					t52_code := pyRunLoopBody(func() {
						if pyTruthy((!pyContains("。！？.!?", pyLoadLocal(v_char, "char")))) {
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_char, "char"), "."), func() any {
							return pyAnd(func() bool {
								t53_cmp := pyInt(0)
								t54_cmp := pyLoadLocal(v_index, "index")
								if !pyCompareOp("<", t53_cmp, t54_cmp) {
									return false
								}
								t55_cmp := pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(1))
								if !pyCompareOp("<", t54_cmp, t55_cmp) {
									return false
								}
								return true
							}(), func() any {
								return pyAnd(pyCall(pyAttr(pySubscript(pyLoadLocal(v_text, "text"), pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1))), "isdigit"), nil, nil), func() any {
									return pyCall(pyAttr(pySubscript(pyLoadLocal(v_text, "text"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), "isdigit"), nil, nil)
								})
							})
						})) {
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyContains(&pyTuple{items: []any{"。", "！", "？", ".", "!", "?"}}, pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(2)), step: nil}))) {
							panic(pyContinueSignal{})
						}
						v_sentence = pyCall(pyAttr(pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), step: nil}), "strip"), nil, nil)
						if pyTruthy(pyLoadLocal(v_sentence, "sentence")) {
							_ = pyCall(pyAttr(pyLoadLocal(v_sentences, "sentences"), "append"), []any{pyLoadLocal(v_sentence, "sentence")}, nil)
						}
						v_start = pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))
					})
					if t52_code == 1 {
						break
					}
				}
				v_tail = pyCall(pyAttr(pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: nil}), "strip"), nil, nil)
				if pyTruthy(pyLoadLocal(v_tail, "tail")) {
					_ = pyCall(pyAttr(pyLoadLocal(v_sentences, "sentences"), "append"), []any{pyLoadLocal(v_tail, "tail")}, nil)
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_sentences, "sentences")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"partition_text", "rpartition_text"}}, pyLoadLocal(v_name, "name"))) {
				v_separator = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_separator, "separator")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の区切りは空にできません")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "partition_text")) {
					t56_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "partition"), []any{pyLoadLocal(v_separator, "separator")}, nil), 3)
					v_before = t56_unpack[0]
					v_found = t56_unpack[1]
					v_after = t56_unpack[2]
				} else {
					t57_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "rpartition"), []any{pyLoadLocal(v_separator, "separator")}, nil), 3)
					v_before = t57_unpack[0]
					v_found = t57_unpack[1]
					v_after = t57_unpack[2]
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_found, "found"), pyLoadLocal(v_after, "after")}}})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_ascii")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "isascii"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pascal_case", "constant_case"}}, pyLoadLocal(v_name, "name"))) {
				v_words = pyCall(pyAttr(v_self, "_case_words"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "constant_case")) {
					panic(pyReturnSignal{value: pyCall(pyAttr("_", "join"), []any{func() any {
						var v_word any = pyUnbound
						_ = v_word
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_words, "words"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t58_item, t59_ok := it0.next()
									if !t59_ok {
										it0 = nil
										return nil, false
									}
									v_word = t58_item
									return pyCall(pyAttr(pyLoadLocal(v_word, "word"), "upper"), nil, nil), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_words, "words"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t60_item, t61_ok := it0.next()
								if !t61_ok {
									it0 = nil
									return nil, false
								}
								v_word = t60_item
								return pyBinOp("+", pyCall(pyAttr(pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: nil, stop: pyInt(1), step: nil}), "upper"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: pyInt(1), stop: nil, step: nil}), "lower"), nil, nil)), true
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
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "sentence_case")) {
				v_stripped = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "strip"), nil, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_stripped, "stripped")))) {
					panic(pyReturnSignal{value: ""})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyAttr(pySubscript(pyLoadLocal(v_stripped, "stripped"), &pySlice{start: nil, stop: pyInt(1), step: nil}), "upper"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_stripped, "stripped"), &pySlice{start: pyInt(1), stop: nil, step: nil}), "lower"), nil, nil))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "initials")) {
				v_separator = ""
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(2))) {
					v_separator = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				}
				v_result = pyCall(pyAttr(pyLoadLocal(v_separator, "separator"), "join"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t62_item, t63_ok := it0.next()
								if !t63_ok {
									it0 = nil
									return nil, false
								}
								v_word = t62_item
								return pyCall(pyAttr(pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: nil, stop: pyInt(1), step: nil}), "upper"), nil, nil), true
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
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": initials の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_word", "last_word", "longest_word", "shortest_word"}}, pyLoadLocal(v_name, "name"))) {
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_words, "words")))) {
					panic(pyReturnSignal{value: ""})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "first_word")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_words, "words"), pyInt(0))})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "last_word")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_words, "words"), pyUnary("-", pyInt(1)))})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "longest_word")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_words, "words")}, pyKwargs("key", pyBuiltin("len")))})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_words, "words")}, pyKwargs("key", pyBuiltin("len")))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "char_counts")) {
				v_counts = pyDictLiteral()
				t64_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t66_item, t67_ok := t64_iter.next()
					if !t67_ok {
						break
					}
					v_char = t66_item
					t68_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_char, "char"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_char, "char"), pyInt(0)}, nil), pyInt(1)))
					})
					if t68_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_counts, "counts")})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "most_common_char")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_text, "text")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": most_common_char は空の文字列には使えません")}, nil))
				}
				v_counts = pyDictLiteral()
				t69_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t71_item, t72_ok := t69_iter.next()
					if !t72_ok {
						break
					}
					v_char = t71_item
					t73_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_char, "char"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_char, "char"), pyInt(0)}, nil), pyInt(1)))
					})
					if t73_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_counts, "counts")}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t74_bound := pyBind("<lambda>", []string{"char"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t74_bound
					v_char := t74_bound[0]
					_ = v_char
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_counts, "counts"), v_char)})
					})
				}}))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "edit_distance")) {
				v_other = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyCompareOp(">", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": edit_distance は長さの積が ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " までの文字列に使えます")}, nil))
				}
				v_previous = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil), pyInt(1))}, nil)}, nil)
				t75_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_text, "text")}, pyKwargs("start", pyInt(1))))
				for {
					t77_item, t78_ok := t75_iter.next()
					if !t78_ok {
						break
					}
					t79_unpack := pyUnpack(t77_item, 2)
					v_index = t79_unpack[0]
					v_char = t79_unpack[1]
					t80_code := pyRunLoopBody(func() {
						v_current = &pyList{items: []any{pyLoadLocal(v_index, "index")}}
						t81_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_other, "other")}, pyKwargs("start", pyInt(1))))
						for {
							t83_item, t84_ok := t81_iter.next()
							if !t84_ok {
								break
							}
							t85_unpack := pyUnpack(t83_item, 2)
							v_position = t85_unpack[0]
							v_other_char = t85_unpack[1]
							t86_code := pyRunLoopBody(func() {
								_ = pyCall(pyAttr(pyLoadLocal(v_current, "current"), "append"), []any{pyCall(pyBuiltin("min"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_previous, "previous"), pyLoadLocal(v_position, "position")), pyInt(1)), pyBinOp("+", pySubscript(pyLoadLocal(v_current, "current"), pyBinOp("-", pyLoadLocal(v_position, "position"), pyInt(1))), pyInt(1)), pyBinOp("+", pySubscript(pyLoadLocal(v_previous, "previous"), pyBinOp("-", pyLoadLocal(v_position, "position"), pyInt(1))), (!pyEq(pyLoadLocal(v_char, "char"), pyLoadLocal(v_other_char, "other_char"))))}, nil)}, nil)
							})
							if t86_code == 1 {
								break
							}
						}
						v_previous = pyLoadLocal(v_current, "current")
					})
					if t80_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_previous, "previous"), pyUnary("-", pyInt(1)))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"contains_any", "contains_all"}}, pyLoadLocal(v_name, "name"))) {
				v_parts = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_checked = &pyList{items: []any{}}
				t87_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
				for {
					t89_item, t90_ok := t87_iter.next()
					if !t90_ok {
						break
					}
					v_part = t89_item
					t91_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_part, "part"), pyBuiltin("str")}, nil))), func() any { return (!pyTruthy(pyLoadLocal(v_part, "part"))) })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_checked, "checked"), "append"), []any{pyLoadLocal(v_part, "part")}, nil)
					})
					if t91_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "contains_any")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
						var v_part any = pyUnbound
						_ = v_part
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_checked, "checked"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t92_item, t93_ok := it0.next()
									if !t93_ok {
										it0 = nil
										return nil, false
									}
									v_part = t92_item
									return pyContains(pyLoadLocal(v_text, "text"), pyLoadLocal(v_part, "part")), true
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
					var v_part any = pyUnbound
					_ = v_part
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_checked, "checked"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t94_item, t95_ok := it0.next()
								if !t95_ok {
									it0 = nil
									return nil, false
								}
								v_part = t94_item
								return pyContains(pyLoadLocal(v_text, "text"), pyLoadLocal(v_part, "part")), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"dot_case", "train_case"}}, pyLoadLocal(v_name, "name"))) {
				v_words = pyCall(pyAttr(v_self, "_case_words"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "dot_case")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(".", "join"), []any{func() any {
						var v_word any = pyUnbound
						_ = v_word
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_words, "words"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t96_item, t97_ok := it0.next()
									if !t97_ok {
										it0 = nil
										return nil, false
									}
									v_word = t96_item
									return pyCall(pyAttr(pyLoadLocal(v_word, "word"), "lower"), nil, nil), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr("-", "join"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_words, "words"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t98_item, t99_ok := it0.next()
								if !t99_ok {
									it0 = nil
									return nil, false
								}
								v_word = t98_item
								return pyBinOp("+", pyCall(pyAttr(pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: nil, stop: pyInt(1), step: nil}), "upper"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: pyInt(1), stop: nil, step: nil}), "lower"), nil, nil)), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"reverse_words", "sort_words"}}, pyLoadLocal(v_name, "name"))) {
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "reverse_words")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_words, "words")}, nil)}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_words, "words")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "nth_word")) {
				v_number = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "何番目か"}, nil)
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t100_cmp := pyInt(1)
					t101_cmp := pyLoadLocal(v_number, "number")
					if !pyCompareOp("<=", t100_cmp, t101_cmp) {
						return false
					}
					t102_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil)
					if !pyCompareOp("<=", t101_cmp, t102_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": nth_word の何番目かは 1 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil), 0, ""), " までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_words, "words"), pyBinOp("-", pyLoadLocal(v_number, "number"), pyInt(1)))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_line", "last_line"}}, pyLoadLocal(v_name, "name"))) {
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_lines, "lines")))) {
					panic(pyReturnSignal{value: ""})
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "first_line")), func() any { return pySubscript(pyLoadLocal(v_lines, "lines"), pyInt(0)) }, func() any { return pySubscript(pyLoadLocal(v_lines, "lines"), pyUnary("-", pyInt(1))) })})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"word_counts", "most_common_word"}}, pyLoadLocal(v_name, "name"))) {
				v_counts = pyDictLiteral()
				t103_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
				for {
					t105_item, t106_ok := t103_iter.next()
					if !t106_ok {
						break
					}
					v_word = t105_item
					t107_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_word, "word"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_word, "word"), pyInt(0)}, nil), pyInt(1)))
					})
					if t107_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "word_counts")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_counts, "counts")})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_counts, "counts")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": most_common_word は単語の無い文字列には使えません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_counts, "counts")}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t108_bound := pyBind("<lambda>", []string{"word"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t108_bound
					v_word := t108_bound[0]
					_ = v_word
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_counts, "counts"), v_word)})
					})
				}}))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "least_common_char")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_text, "text")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": least_common_char は空の文字列には使えません")}, nil))
				}
				v_counts = pyDictLiteral()
				t109_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t111_item, t112_ok := t109_iter.next()
					if !t112_ok {
						break
					}
					v_char = t111_item
					t113_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_char, "char"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_char, "char"), pyInt(0)}, nil), pyInt(1)))
					})
					if t113_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_counts, "counts")}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t114_bound := pyBind("<lambda>", []string{"char"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t114_bound
					v_char := t114_bound[0]
					_ = v_char
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_counts, "counts"), v_char)})
					})
				}}))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "average_word_length")) {
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_words, "words")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": average_word_length は単語の無い文字列には使えません")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyBuiltin("sum"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_words, "words"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t115_item, t116_ok := it0.next()
								if !t116_ok {
									it0 = nil
									return nil, false
								}
								v_word = t115_item
								return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), true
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
				}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_anagram")) {
				v_other = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_text, "text")}, nil), pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_other, "other")}, nil))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "hamming_distance")) {
				v_other = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": hamming_distance は同じ文字数の文字列同士で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var v_other_char any = pyUnbound
					_ = v_other_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_text, "text"), pyLoadLocal(v_other, "other")}, pyKwargs("strict", true)))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t117_item, t118_ok := it0.next()
								if !t118_ok {
									it0 = nil
									return nil, false
								}
								t119_unpack := pyUnpack(t117_item, 2)
								v_char = t119_unpack[0]
								v_other_char = t119_unpack[1]
								if !(pyTruthy((!pyEq(pyLoadLocal(v_char, "char"), pyLoadLocal(v_other_char, "other_char"))))) {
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
				}()}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"starts_with_any", "ends_with_any"}}, pyLoadLocal(v_name, "name"))) {
				v_parts = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_checked = &pyList{items: []any{}}
				t120_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
				for {
					t122_item, t123_ok := t120_iter.next()
					if !t123_ok {
						break
					}
					v_part = t122_item
					t124_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_part, "part"), pyBuiltin("str")}, nil))), func() any { return (!pyTruthy(pyLoadLocal(v_part, "part"))) })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_checked, "checked"), "append"), []any{pyLoadLocal(v_part, "part")}, nil)
					})
					if t124_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "starts_with_any")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
						var v_part any = pyUnbound
						_ = v_part
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_checked, "checked"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t125_item, t126_ok := it0.next()
									if !t126_ok {
										it0 = nil
										return nil, false
									}
									v_part = t125_item
									return pyCall(pyAttr(pyLoadLocal(v_text, "text"), "startswith"), []any{pyLoadLocal(v_part, "part")}, nil), true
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
				panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
					var v_part any = pyUnbound
					_ = v_part
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_checked, "checked"))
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
								v_part = t127_item
								return pyCall(pyAttr(pyLoadLocal(v_text, "text"), "endswith"), []any{pyLoadLocal(v_part, "part")}, nil), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_unique_char", "last_unique_char"}}, pyLoadLocal(v_name, "name"))) {
				v_counts = pyDictLiteral()
				t129_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t131_item, t132_ok := t129_iter.next()
					if !t132_ok {
						break
					}
					v_char = t131_item
					t133_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_char, "char"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_char, "char"), pyInt(0)}, nil), pyInt(1)))
					})
					if t133_code == 1 {
						break
					}
				}
				v_unique = func() any {
					var v_char any = pyUnbound
					_ = v_char
					var items []any
					t134_iter := pyIterate(pyLoadLocal(v_text, "text"))
					for {
						t135_item, t136_ok := t134_iter.next()
						if !t136_ok {
							break
						}
						v_char = t135_item
						if pyTruthy(pyEq(pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_char, "char")), pyInt(1))) {
							items = append(items, pyLoadLocal(v_char, "char"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy((!pyTruthy(pyLoadLocal(v_unique, "unique")))) {
					panic(pyReturnSignal{value: ""})
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "first_unique_char")), func() any { return pySubscript(pyLoadLocal(v_unique, "unique"), pyInt(0)) }, func() any { return pySubscript(pyLoadLocal(v_unique, "unique"), pyUnary("-", pyInt(1))) })})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "alternating_case")) {
				v_result = &pyList{items: []any{}}
				v_upper_next = false
				t137_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t139_item, t140_ok := t137_iter.next()
					if !t140_ok {
						break
					}
					v_char = t139_item
					t141_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isalpha"), nil, nil)) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCond(pyTruthy(pyLoadLocal(v_upper_next, "upper_next")), func() any { return pyCall(pyAttr(pyLoadLocal(v_char, "char"), "upper"), nil, nil) }, func() any { return pyCall(pyAttr(pyLoadLocal(v_char, "char"), "lower"), nil, nil) })}, nil)
							v_upper_next = (!pyTruthy(pyLoadLocal(v_upper_next, "upper_next")))
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
						}
					})
					if t141_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"rot13_text", "caesar_shift"}}, pyLoadLocal(v_name, "name"))) {
				v_shift = pyInt(13)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "caesar_shift")) {
					v_shift = pyBinOp("%", pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "ずらす数"}, nil), pyInt(26))
				}
				v_result = &pyList{items: []any{}}
				t142_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t144_item, t145_ok := t142_iter.next()
					if !t145_ok {
						break
					}
					v_char = t144_item
					t146_code := pyRunLoopBody(func() {
						if pyTruthy(func() bool {
							t147_cmp := "a"
							t148_cmp := pyLoadLocal(v_char, "char")
							if !pyCompareOp("<=", t147_cmp, t148_cmp) {
								return false
							}
							t149_cmp := "z"
							if !pyCompareOp("<=", t148_cmp, t149_cmp) {
								return false
							}
							return true
						}()) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyBuiltin("chr"), []any{pyBinOp("+", pyBinOp("%", pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyCall(pyBuiltin("ord"), []any{"a"}, nil)), pyLoadLocal(v_shift, "shift")), pyInt(26)), pyCall(pyBuiltin("ord"), []any{"a"}, nil))}, nil)}, nil)
						} else {
							if pyTruthy(func() bool {
								t150_cmp := "A"
								t151_cmp := pyLoadLocal(v_char, "char")
								if !pyCompareOp("<=", t150_cmp, t151_cmp) {
									return false
								}
								t152_cmp := "Z"
								if !pyCompareOp("<=", t151_cmp, t152_cmp) {
									return false
								}
								return true
							}()) {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyBuiltin("chr"), []any{pyBinOp("+", pyBinOp("%", pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyCall(pyBuiltin("ord"), []any{"A"}, nil)), pyLoadLocal(v_shift, "shift")), pyInt(26)), pyCall(pyBuiltin("ord"), []any{"A"}, nil))}, nil)}, nil)
							} else {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
							}
						}
					})
					if t146_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "mask_text")) {
				v_keep = pyInt(1)
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(2))) {
					v_keep = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "残す文字数"}, nil)
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_keep, "keep"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": mask_text の残す文字数は 0 以上で書いてください")}, nil))
					}
				}
				if pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyBinOp("*", pyLoadLocal(v_keep, "keep"), pyInt(2)))) {
					panic(pyReturnSignal{value: pyBinOp("*", "*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_keep, "keep"), pyInt(0))) {
					panic(pyReturnSignal{value: pyBinOp("*", "*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyLoadLocal(v_keep, "keep"), step: nil}), pyBinOp("*", "*", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyBinOp("*", pyLoadLocal(v_keep, "keep"), pyInt(2))))), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyUnary("-", pyLoadLocal(v_keep, "keep")), stop: nil, step: nil}))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_empty_lines", "sort_lines", "unique_lines"}}, pyLoadLocal(v_name, "name"))) {
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "remove_empty_lines")) {
					v_lines = func() any {
						var v_row any = pyUnbound
						_ = v_row
						var items []any
						t153_iter := pyIterate(pyLoadLocal(v_lines, "lines"))
						for {
							t154_item, t155_ok := t153_iter.next()
							if !t155_ok {
								break
							}
							v_row = t154_item
							if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_row, "row"), "strip"), nil, nil)) {
								items = append(items, pyLoadLocal(v_row, "row"))
							}
						}
						return &pyList{items: items}
					}()
				} else {
					if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "sort_lines")) {
						v_lines = pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_lines, "lines")}, nil)
					} else {
						v_seen = pyCall(pyBuiltin("set"), nil, nil)
						v_kept = &pyList{items: []any{}}
						t156_iter := pyIterate(pyLoadLocal(v_lines, "lines"))
						for {
							t158_item, t159_ok := t156_iter.next()
							if !t159_ok {
								break
							}
							v_row = t158_item
							t160_code := pyRunLoopBody(func() {
								if pyTruthy((!pyContains(pyLoadLocal(v_seen, "seen"), pyLoadLocal(v_row, "row")))) {
									_ = pyCall(pyAttr(pyLoadLocal(v_seen, "seen"), "add"), []any{pyLoadLocal(v_row, "row")}, nil)
									_ = pyCall(pyAttr(pyLoadLocal(v_kept, "kept"), "append"), []any{pyLoadLocal(v_row, "row")}, nil)
								}
							})
							if t160_code == 1 {
								break
							}
						}
						v_lines = pyLoadLocal(v_kept, "kept")
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_lines, "lines")}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_pangram")) {
				v_letters = func() any {
					var v_char any = pyUnbound
					_ = v_char
					var items []any
					t161_iter := pyIterate(pyLoadLocal(v_text, "text"))
					for {
						t162_item, t163_ok := t161_iter.next()
						if !t163_ok {
							break
						}
						v_char = t162_item
						if pyTruthy(pyAnd(func() bool {
							t164_cmp := "a"
							t165_cmp := pyCall(pyAttr(pyLoadLocal(v_char, "char"), "lower"), nil, nil)
							if !pyCompareOp("<=", t164_cmp, t165_cmp) {
								return false
							}
							t166_cmp := "z"
							if !pyCompareOp("<=", t165_cmp, t166_cmp) {
								return false
							}
							return true
						}(), func() any { return pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isascii"), nil, nil) })) {
							items = append(items, pyCall(pyAttr(pyLoadLocal(v_char, "char"), "lower"), nil, nil))
						}
					}
					return pyToSet(items)
				}()
				panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_letters, "letters")}, nil), pyInt(26))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_isogram")) {
				v_letters = func() any {
					var v_char any = pyUnbound
					_ = v_char
					var items []any
					t167_iter := pyIterate(pyLoadLocal(v_text, "text"))
					for {
						t168_item, t169_ok := t167_iter.next()
						if !t169_ok {
							break
						}
						v_char = t168_item
						if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isalpha"), nil, nil)) {
							items = append(items, pyCall(pyAttr(pyLoadLocal(v_char, "char"), "lower"), nil, nil))
						}
					}
					return &pyList{items: items}
				}()
				panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_letters, "letters")}, nil), pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_letters, "letters")}, nil)}, nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"find_any", "find_last_any", "count_any", "replace_any", "remove_any", "split_any"}}, pyLoadLocal(v_name, "name"))) {
				v_candidates = pyCall(pyAttr(v_self, "_require_candidates"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_matches = pyCall(pyAttr(v_self, "_find_any_matches"), []any{pyLoadLocal(v_text, "text"), pyLoadLocal(v_candidates, "candidates")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "find_any")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matches, "matches")), func() any { return pySubscript(pySubscript(pyLoadLocal(v_matches, "matches"), pyInt(0)), pyInt(0)) }, func() any { return pyUnary("-", pyInt(1)) })})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "find_last_any")) {
					v_positions = func() any {
						var v_index any = pyUnbound
						_ = v_index
						var items []any
						t170_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil))
						for {
							t171_item, t172_ok := t170_iter.next()
							if !t172_ok {
								break
							}
							v_index = t171_item
							if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
								var v_candidate any = pyUnbound
								_ = v_candidate
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyLoadLocal(v_candidates, "candidates"))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t173_item, t174_ok := it0.next()
											if !t174_ok {
												it0 = nil
												return nil, false
											}
											v_candidate = t173_item
											return pyCall(pyAttr(pyLoadLocal(v_text, "text"), "startswith"), []any{pyLoadLocal(v_candidate, "candidate"), pyLoadLocal(v_index, "index")}, nil), true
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
								items = append(items, pyLoadLocal(v_index, "index"))
							}
						}
						return &pyList{items: items}
					}()
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_positions, "positions")), func() any { return pySubscript(pyLoadLocal(v_positions, "positions"), pyUnary("-", pyInt(1))) }, func() any { return pyUnary("-", pyInt(1)) })})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_any")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "split_any")) {
					v_parts = &pyList{items: []any{}}
					v_start = pyInt(0)
					t175_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
					for {
						t177_item, t178_ok := t175_iter.next()
						if !t178_ok {
							break
						}
						t179_unpack := pyUnpack(t177_item, 2)
						v_index = t179_unpack[0]
						v_candidate = t179_unpack[1]
						t180_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_parts, "parts"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_index, "index"), step: nil})}, nil)
							v_start = pyBinOp("+", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_candidate, "candidate")}, nil))
						})
						if t180_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_parts, "parts"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: nil})}, nil)
					panic(pyReturnSignal{value: pyLoadLocal(v_parts, "parts")})
				}
				v_replacement = ""
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "replace_any")) {
					v_replacement = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				}
				v_result_parts = &pyList{items: []any{}}
				v_result_length = pyInt(0)
				v_start = pyInt(0)
				t181_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
				for {
					t183_item, t184_ok := t181_iter.next()
					if !t184_ok {
						break
					}
					t185_unpack := pyUnpack(t183_item, 2)
					v_index = t185_unpack[0]
					v_candidate = t185_unpack[1]
					t186_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_result_parts, "result_parts"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_index, "index"), step: nil})}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_result_parts, "result_parts"), "append"), []any{pyLoadLocal(v_replacement, "replacement")}, nil)
						v_result_length = pyAugAssign("+", pyLoadLocal(v_result_length, "result_length"), pyBinOp("+", pyBinOp("-", pyLoadLocal(v_index, "index"), pyLoadLocal(v_start, "start")), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_replacement, "replacement")}, nil)))
						v_start = pyBinOp("+", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_candidate, "candidate")}, nil))
					})
					if t186_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_result_parts, "result_parts"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: nil})}, nil)
				v_result_length = pyAugAssign("+", pyLoadLocal(v_result_length, "result_length"), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyLoadLocal(v_start, "start")))
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_result_length, "result_length"), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result_parts, "result_parts")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"trim_chars", "trim_left_chars", "trim_right_chars"}}, pyLoadLocal(v_name, "name"))) {
				v_chars = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_chars, "chars")))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "trim_chars")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "strip"), []any{pyLoadLocal(v_chars, "chars")}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "trim_left_chars")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "lstrip"), []any{pyLoadLocal(v_chars, "chars")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "rstrip"), []any{pyLoadLocal(v_chars, "chars")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"hiragana_to_katakana", "katakana_to_hiragana"}}, pyLoadLocal(v_name, "name"))) {
				v_result = &pyList{items: []any{}}
				t187_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t189_item, t190_ok := t187_iter.next()
					if !t190_ok {
						break
					}
					v_char = t189_item
					t191_code := pyRunLoopBody(func() {
						v_code = pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil)
						if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_name, "name"), "hiragana_to_katakana"), func() any {
							return pyOr(func() bool {
								t195_cmp := pyInt(12353)
								t196_cmp := pyLoadLocal(v_code, "code")
								if !pyCompareOp("<=", t195_cmp, t196_cmp) {
									return false
								}
								t197_cmp := pyInt(12438)
								if !pyCompareOp("<=", t196_cmp, t197_cmp) {
									return false
								}
								return true
							}(), func() any {
								return func() bool {
									t192_cmp := pyInt(12445)
									t193_cmp := pyLoadLocal(v_code, "code")
									if !pyCompareOp("<=", t192_cmp, t193_cmp) {
										return false
									}
									t194_cmp := pyInt(12447)
									if !pyCompareOp("<=", t193_cmp, t194_cmp) {
										return false
									}
									return true
								}()
							})
						})) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyBuiltin("chr"), []any{pyBinOp("+", pyLoadLocal(v_code, "code"), pyInt(96))}, nil)}, nil)
						} else {
							if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_name, "name"), "katakana_to_hiragana"), func() any {
								return pyOr(func() bool {
									t201_cmp := pyInt(12449)
									t202_cmp := pyLoadLocal(v_code, "code")
									if !pyCompareOp("<=", t201_cmp, t202_cmp) {
										return false
									}
									t203_cmp := pyInt(12538)
									if !pyCompareOp("<=", t202_cmp, t203_cmp) {
										return false
									}
									return true
								}(), func() any {
									return func() bool {
										t198_cmp := pyInt(12541)
										t199_cmp := pyLoadLocal(v_code, "code")
										if !pyCompareOp("<=", t198_cmp, t199_cmp) {
											return false
										}
										t200_cmp := pyInt(12543)
										if !pyCompareOp("<=", t199_cmp, t200_cmp) {
											return false
										}
										return true
									}()
								})
							})) {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyBuiltin("chr"), []any{pyBinOp("-", pyLoadLocal(v_code, "code"), pyInt(96))}, nil)}, nil)
							} else {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
							}
						}
					})
					if t191_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_hiragana", "is_katakana"}}, pyLoadLocal(v_name, "name"))) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_text, "text")))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_hiragana")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("all"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_text, "text"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t204_item, t205_ok := it0.next()
									if !t205_ok {
										it0 = nil
										return nil, false
									}
									v_char = t204_item
									return pyOr(func() bool {
										t209_cmp := pyInt(12353)
										t210_cmp := pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil)
										if !pyCompareOp("<=", t209_cmp, t210_cmp) {
											return false
										}
										t211_cmp := pyInt(12438)
										if !pyCompareOp("<=", t210_cmp, t211_cmp) {
											return false
										}
										return true
									}(), func() any {
										return func() bool {
											t206_cmp := pyInt(12445)
											t207_cmp := pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil)
											if !pyCompareOp("<=", t206_cmp, t207_cmp) {
												return false
											}
											t208_cmp := pyInt(12447)
											if !pyCompareOp("<=", t207_cmp, t208_cmp) {
												return false
											}
											return true
										}()
									}), true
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
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_text, "text"))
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
								v_char = t212_item
								return pyOr(func() bool {
									t217_cmp := pyInt(12449)
									t218_cmp := pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil)
									if !pyCompareOp("<=", t217_cmp, t218_cmp) {
										return false
									}
									t219_cmp := pyInt(12538)
									if !pyCompareOp("<=", t218_cmp, t219_cmp) {
										return false
									}
									return true
								}(), func() any {
									return func() bool {
										t214_cmp := pyInt(12541)
										t215_cmp := pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil)
										if !pyCompareOp("<=", t214_cmp, t215_cmp) {
											return false
										}
										t216_cmp := pyInt(12543)
										if !pyCompareOp("<=", t215_cmp, t216_cmp) {
											return false
										}
										return true
									}()
								}), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_words", "drop_words", "take_lines", "drop_lines"}}, pyLoadLocal(v_name, "name"))) {
				v_label = pyCond(pyTruthy(pyContains(&pyTuple{items: []any{"take_words", "drop_words"}}, pyLoadLocal(v_name, "name"))), func() any { return "単語数" }, func() any { return "行数" })
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), pyLoadLocal(v_label, "label")}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"take_words", "drop_words"}}, pyLoadLocal(v_name, "name"))) {
					v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "take_words")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{pySubscript(pyLoadLocal(v_words, "words"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{pySubscript(pyLoadLocal(v_words, "words"), &pySlice{start: pyLoadLocal(v_count, "count"), stop: nil, step: nil})}, nil)})
				}
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "take_lines")) {
					panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{pySubscript(pyLoadLocal(v_lines, "lines"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{pySubscript(pyLoadLocal(v_lines, "lines"), &pySlice{start: pyLoadLocal(v_count, "count"), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "reverse_lines")) {
				panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{pyCall(pyBuiltin("reversed"), []any{pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "sort_chars")) {
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"unique_words", "unique_chars"}}, pyLoadLocal(v_name, "name"))) {
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "unique_words")) {
					v_seen_words = pyCall(pyBuiltin("set"), nil, nil)
					v_kept_words = &pyList{items: []any{}}
					t220_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					for {
						t222_item, t223_ok := t220_iter.next()
						if !t223_ok {
							break
						}
						v_word = t222_item
						t224_code := pyRunLoopBody(func() {
							if pyTruthy((!pyContains(pyLoadLocal(v_seen_words, "seen_words"), pyLoadLocal(v_word, "word")))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_seen_words, "seen_words"), "add"), []any{pyLoadLocal(v_word, "word")}, nil)
								_ = pyCall(pyAttr(pyLoadLocal(v_kept_words, "kept_words"), "append"), []any{pyLoadLocal(v_word, "word")}, nil)
							}
						})
						if t224_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_kept_words, "kept_words")})
				}
				v_seen_chars = pyCall(pyBuiltin("set"), nil, nil)
				v_kept_chars = &pyList{items: []any{}}
				t225_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t227_item, t228_ok := t225_iter.next()
					if !t228_ok {
						break
					}
					v_char = t227_item
					t229_code := pyRunLoopBody(func() {
						if pyTruthy((!pyContains(pyLoadLocal(v_seen_chars, "seen_chars"), pyLoadLocal(v_char, "char")))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_seen_chars, "seen_chars"), "add"), []any{pyLoadLocal(v_char, "char")}, nil)
							_ = pyCall(pyAttr(pyLoadLocal(v_kept_chars, "kept_chars"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
						}
					})
					if t229_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_kept_chars, "kept_chars")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"longest_line", "shortest_line"}}, pyLoadLocal(v_name, "name"))) {
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_lines, "lines")))) {
					panic(pyReturnSignal{value: ""})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "longest_line")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lines, "lines")}, pyKwargs("key", pyBuiltin("len")))})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lines, "lines")}, pyKwargs("key", pyBuiltin("len")))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "line_lengths")) {
				panic(pyReturnSignal{value: func() any {
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t230_iter := pyIterate(pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t231_item, t232_ok := t230_iter.next()
						if !t232_ok {
							break
						}
						v_row = t231_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "word_lengths")) {
				panic(pyReturnSignal{value: func() any {
					var v_word any = pyUnbound
					_ = v_word
					var items []any
					t233_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					for {
						t234_item, t235_ok := t233_iter.next()
						if !t235_ok {
							break
						}
						v_word = t234_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_unique_words")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"center_chars", "center_words"}}, pyLoadLocal(v_name, "name"))) {
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "center_chars")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_text, "text")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 空の文字列のcenter_charsは取り出せません")}, nil))
					}
					v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(2))
					if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(2))) {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: pyBinOp("+", pyLoadLocal(v_middle, "middle"), pyInt(1)), step: nil})})
					}
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_middle, "middle"), pyInt(1)), step: nil})})
				}
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_words, "words")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 単語の無い文字列のcenter_wordsは取り出せません")}, nil))
				}
				v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil), pyInt(2))
				if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil), pyInt(2))) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_words, "words"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: pyBinOp("+", pyLoadLocal(v_middle, "middle"), pyInt(1)), step: nil})})
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_words, "words"), &pySlice{start: pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_middle, "middle"), pyInt(1)), step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"every_nth_word", "every_nth_char"}}, pyLoadLocal(v_name, "name"))) {
				v_step = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "間隔"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_step, "step"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の間隔は 1 以上で書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "every_nth_word")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{pySubscript(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil), &pySlice{start: nil, stop: nil, step: pyLoadLocal(v_step, "step")})}, nil)})
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: nil, step: pyLoadLocal(v_step, "step")})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"words_at_least_length", "words_at_most_length"}}, pyLoadLocal(v_name, "name"))) {
				v_length = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "長さ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_length, "length"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の長さは 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "words_at_least_length")) {
					panic(pyReturnSignal{value: func() any {
						var v_word any = pyUnbound
						_ = v_word
						var items []any
						t236_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
						for {
							t237_item, t238_ok := t236_iter.next()
							if !t238_ok {
								break
							}
							v_word = t237_item
							if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_length, "length"))) {
								items = append(items, pyLoadLocal(v_word, "word"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_word any = pyUnbound
					_ = v_word
					var items []any
					t239_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					for {
						t240_item, t241_ok := t239_iter.next()
						if !t241_ok {
							break
						}
						v_word = t240_item
						if pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_length, "length"))) {
							items = append(items, pyLoadLocal(v_word, "word"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "reverse_range_chars")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": reverse_range_chars の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": reverse_range_chars の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": reverse_range_chars の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（文字は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pySubscript(pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil}), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))})), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil}))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "reverse_each_word")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t242_item, t243_ok := it0.next()
								if !t243_ok {
									it0 = nil
									return nil, false
								}
								v_word = t242_item
								return pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))}), true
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
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "sort_words_by_length")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)}, pyKwargs("key", pyBuiltin("len")))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "wrap_words")) {
				v_prefix = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_suffix = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				v_result_length = pyBinOp("+", pyCall(pyBuiltin("sum"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_words, "words"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t244_item, t245_ok := it0.next()
								if !t245_ok {
									it0 = nil
									return nil, false
								}
								v_word = t244_item
								return pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_prefix, "prefix")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_suffix, "suffix")}, nil)), true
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
				}()}, nil), pyCall(pyBuiltin("max"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil), pyInt(1)), pyInt(0)}, nil))
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_result_length, "result_length"), pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": wrap_words の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_builtin__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_words, "words"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t246_item, t247_ok := it0.next()
								if !t247_ok {
									it0 = nil
									return nil, false
								}
								v_word = t246_item
								return pyBinOp("+", pyBinOp("+", pyLoadLocal(v_prefix, "prefix"), pyLoadLocal(v_word, "word")), pyLoadLocal(v_suffix, "suffix")), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_vowels", "count_consonants"}}, pyLoadLocal(v_name, "name"))) {
				v_vowels = pyCall(pyBuiltin("set"), []any{"aeiouAEIOU"}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_vowels")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_text, "text"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t248_item, t249_ok := it0.next()
									if !t249_ok {
										it0 = nil
										return nil, false
									}
									v_char = t248_item
									if !(pyTruthy(pyContains(pyLoadLocal(v_vowels, "vowels"), pyLoadLocal(v_char, "char")))) {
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
					}()}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_text, "text"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t250_item, t251_ok := it0.next()
								if !t251_ok {
									it0 = nil
									return nil, false
								}
								v_char = t250_item
								if !(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isascii"), nil, nil), func() any {
									return pyAnd(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isalpha"), nil, nil), func() any { return (!pyContains(pyLoadLocal(v_vowels, "vowels"), pyLoadLocal(v_char, "char"))) })
								}))) {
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
				}()}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_all_same_char")) {
				panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_text, "text")}, nil), func() any {
					return pyEq(pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil), pyInt(1))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_half_chars", "second_half_chars"}}, pyLoadLocal(v_name, "name"))) {
				v_middle = pyBinOp("//", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(1)), pyInt(2))
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "first_half_chars")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyLoadLocal(v_middle, "middle"), step: nil})})
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: nil, step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"even_index_chars", "odd_index_chars"}}, pyLoadLocal(v_name, "name"))) {
				v_start = pyCond(pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "even_index_chars")), func() any { return pyInt(0) }, func() any { return pyInt(1) })
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: pyInt(2)})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"even_index_words", "odd_index_words"}}, pyLoadLocal(v_name, "name"))) {
				v_start = pyCond(pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "even_index_words")), func() any { return pyInt(0) }, func() any { return pyInt(1) })
				panic(pyReturnSignal{value: pySubscript(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: pyInt(2)})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_shortest_word", "remove_longest_word"}}, pyLoadLocal(v_name, "name"))) {
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_words, "words")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 単語の無い文字列には ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " できる単語がありません")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "remove_shortest_word")) {
					v_index = pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t252_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t252_bound
						v_i := t252_bound[0]
						_ = v_i
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_words, "words"), v_i)}, nil)})
						})
					}}))
				} else {
					v_index = pyCall(pyBuiltin("max"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t253_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t253_bound
						v_i := t253_bound[0]
						_ = v_i
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_words, "words"), v_i)}, nil)})
						})
					}}))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_words, "words"), &pySlice{start: nil, stop: pyLoadLocal(v_index, "index"), step: nil}), pySubscript(pyLoadLocal(v_words, "words"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), stop: nil, step: nil}))}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sort_range_chars", "rotate_range_chars"}}, pyLoadLocal(v_name, "name"))) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（文字は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), 0, ""), " 個です）")}, nil))
				}
				v_segment = pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "sort_range_chars")) {
					v_segment = pyCall(pyAttr("", "join"), []any{pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_segment, "segment")}, nil)}, nil)
				} else {
					v_shift = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(3)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "ずらす数"}, nil)
					if pyTruthy(pyLoadLocal(v_segment, "segment")) {
						v_shift = pyAugAssign("%", pyLoadLocal(v_shift, "shift"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_segment, "segment")}, nil))
						v_segment = pyBinOp("+", pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: pyLoadLocal(v_shift, "shift"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: nil, stop: pyLoadLocal(v_shift, "shift"), step: nil}))
					}
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyLoadLocal(v_segment, "segment")), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil}))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"words_between_lengths", "count_words_between"}}, pyLoadLocal(v_name, "name"))) {
				v_low = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "上限"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_low, "low"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_high, "high"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の下限と上限は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				v_words = func() any {
					var v_word any = pyUnbound
					_ = v_word
					var items []any
					t254_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					for {
						t255_item, t256_ok := t254_iter.next()
						if !t256_ok {
							break
						}
						v_word = t255_item
						if pyTruthy(func() bool {
							t257_cmp := pyLoadLocal(v_low, "low")
							t258_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil)
							if !pyCompareOp("<=", t257_cmp, t258_cmp) {
								return false
							}
							t259_cmp := pyLoadLocal(v_high, "high")
							if !pyCompareOp("<=", t258_cmp, t259_cmp) {
								return false
							}
							return true
						}()) {
							items = append(items, pyLoadLocal(v_word, "word"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "words_between_lengths")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_words, "words")})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third_chars", "middle_third_chars", "last_third_chars"}}, pyLoadLocal(v_name, "name"))) {
				t260_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(3)}, nil), 2)
				v_base = t260_unpack[0]
				v_extra = t260_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t261_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3)}, nil))
					for {
						t262_item, t263_ok := t261_iter.next()
						if !t263_ok {
							break
						}
						v_index = t262_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pyBinOp("+", pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(1)))}}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_third_chars", "middle_third_chars", "last_third_chars"}}, "index"), []any{pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"drop_shortest_words", "drop_longest_words", "keep_shortest_words", "keep_longest_words"}}, pyLoadLocal(v_name, "name"))) {
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の個数は 0 から単語の個数（", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil), 0, ""), " 個）までで書いてください")}, nil))
				}
				v_shortest = pyContains(&pyTuple{items: []any{"drop_shortest_words", "keep_shortest_words"}}, pyLoadLocal(v_name, "name"))
				v_order = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_words, "words")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t264_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t264_bound
					v_i := t264_bound[0]
					_ = v_i
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: &pyTuple{items: []any{pyCond(pyTruthy(pyLoadLocal(v_shortest, "shortest")), func() any {
							return pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_words, "words"), v_i)}, nil)
						}, func() any {
							return pyUnary("-", pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_words, "words"), v_i)}, nil))
						}), v_i}}})
					})
				}}))
				if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_name, "name"), "startswith"), []any{"keep_"}, nil)) {
					panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{func() any {
						var v_i any = pyUnbound
						_ = v_i
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pySubscript(pyLoadLocal(v_order, "order"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil}))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t265_item, t266_ok := it0.next()
									if !t266_ok {
										it0 = nil
										return nil, false
									}
									v_i = t265_item
									return pySubscript(pyLoadLocal(v_words, "words"), pyLoadLocal(v_i, "i")), true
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
				v_removed = pyCall(pyBuiltin("set"), []any{pySubscript(pyLoadLocal(v_order, "order"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(" ", "join"), []any{func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_words, "words")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t267_item, t268_ok := it0.next()
								if !t268_ok {
									it0 = nil
									return nil, false
								}
								t269_unpack := pyUnpack(t267_item, 2)
								v_index = t269_unpack[0]
								v_word = t269_unpack[1]
								if !(pyTruthy((!pyContains(pyLoadLocal(v_removed, "removed"), pyLoadLocal(v_index, "index"))))) {
									continue
								}
								return pyLoadLocal(v_word, "word"), true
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
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_word_length_differences")) {
				v_lengths = func() any {
					var v_word any = pyUnbound
					_ = v_word
					var items []any
					t270_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					for {
						t271_item, t272_ok := t270_iter.next()
						if !t272_ok {
							break
						}
						v_word = t271_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil))
					}
					return &pyList{items: items}
				}()
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t273_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lengths, "lengths")}, nil), pyInt(1))}, nil))
					for {
						t274_item, t275_ok := t273_iter.next()
						if !t275_ok {
							break
						}
						v_index = t274_item
						items = append(items, pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pySubscript(pyLoadLocal(v_lengths, "lengths"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), pySubscript(pyLoadLocal(v_lengths, "lengths"), pyLoadLocal(v_index, "index")))}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "reverse_sort_range_chars")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（文字は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), 0, ""), " 個です）")}, nil))
				}
				v_segment = pyCall(pyAttr("", "join"), []any{pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, pyKwargs("reverse", true))}, nil)
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyLoadLocal(v_segment, "segment")), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil}))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_words_longer_than", "count_words_shorter_than"}}, pyLoadLocal(v_name, "name"))) {
				v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "境界"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の境界は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_words_longer_than")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_word any = pyUnbound
						_ = v_word
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t276_item, t277_ok := it0.next()
									if !t277_ok {
										it0 = nil
										return nil, false
									}
									v_word = t276_item
									if !(pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
					}()}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_word any = pyUnbound
					_ = v_word
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t278_item, t279_ok := it0.next()
								if !t279_ok {
									it0 = nil
									return nil, false
								}
								v_word = t278_item
								if !(pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
				}()}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"chars_between", "count_chars_between"}}, pyLoadLocal(v_name, "name"))) {
				v_low = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				v_high = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(2)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_low, "low")}, nil), pyInt(1))), func() any {
					return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_high, "high")}, nil), pyInt(1)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の下限と上限は 1 文字で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				v_kept = pyCall(pyAttr("", "join"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_text, "text"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t280_item, t281_ok := it0.next()
								if !t281_ok {
									it0 = nil
									return nil, false
								}
								v_char = t280_item
								if !(pyTruthy(func() bool {
									t282_cmp := pyLoadLocal(v_low, "low")
									t283_cmp := pyLoadLocal(v_char, "char")
									if !pyCompareOp("<=", t282_cmp, t283_cmp) {
										return false
									}
									t284_cmp := pyLoadLocal(v_high, "high")
									if !pyCompareOp("<=", t283_cmp, t284_cmp) {
										return false
									}
									return true
								}())) {
									continue
								}
								return pyLoadLocal(v_char, "char"), true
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
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "chars_between")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_kept, "kept")})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kept, "kept")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_quarter_chars", "second_quarter_chars", "third_quarter_chars", "fourth_quarter_chars"}}, pyLoadLocal(v_name, "name"))) {
				t285_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(4)}, nil), 2)
				v_base = t285_unpack[0]
				v_extra = t285_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t286_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(4)}, nil))
					for {
						t287_item, t288_ok := t286_iter.next()
						if !t288_ok {
							break
						}
						v_index = t287_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t289_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t291_item, t292_ok := t289_iter.next()
					if !t292_ok {
						break
					}
					v_size = t291_item
					t293_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t293_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_quarter_chars", "second_quarter_chars", "third_quarter_chars", "fourth_quarter_chars"}}, "index"), []any{pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_words_at_least_length", "count_words_at_most_length", "words_longer_than", "words_shorter_than"}}, pyLoadLocal(v_name, "name"))) {
				v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "境界"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の境界は 0 以上で書いてください")}, nil))
				}
				v_words = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_words_at_least_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_word any = pyUnbound
						_ = v_word
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_words, "words"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t294_item, t295_ok := it0.next()
									if !t295_ok {
										it0 = nil
										return nil, false
									}
									v_word = t294_item
									if !(pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
					}()}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_words_at_most_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_word any = pyUnbound
						_ = v_word
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_words, "words"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t296_item, t297_ok := it0.next()
									if !t297_ok {
										it0 = nil
										return nil, false
									}
									v_word = t296_item
									if !(pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
					}()}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "words_longer_than")) {
					panic(pyReturnSignal{value: func() any {
						var v_word any = pyUnbound
						_ = v_word
						var items []any
						t298_iter := pyIterate(pyLoadLocal(v_words, "words"))
						for {
							t299_item, t300_ok := t298_iter.next()
							if !t300_ok {
								break
							}
							v_word = t299_item
							if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_bound, "bound"))) {
								items = append(items, pyLoadLocal(v_word, "word"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_word any = pyUnbound
					_ = v_word
					var items []any
					t301_iter := pyIterate(pyLoadLocal(v_words, "words"))
					for {
						t302_item, t303_ok := t301_iter.next()
						if !t303_ok {
							break
						}
						v_word = t302_item
						if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_word, "word"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_word_length_maxima", "adjacent_word_length_minima", "adjacent_word_length_averages"}}, pyLoadLocal(v_name, "name"))) {
				v_lengths = func() any {
					var v_word any = pyUnbound
					_ = v_word
					var items []any
					t304_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
					for {
						t305_item, t306_ok := t304_iter.next()
						if !t306_ok {
							break
						}
						v_word = t305_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil))
					}
					return &pyList{items: items}
				}()
				v_pairs = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_lengths, "lengths"), pySubscript(pyLoadLocal(v_lengths, "lengths"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false))}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_word_length_maxima")) {
					panic(pyReturnSignal{value: func() any {
						var v_after any = pyUnbound
						_ = v_after
						var v_before any = pyUnbound
						_ = v_before
						var items []any
						t307_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
						for {
							t308_item, t309_ok := t307_iter.next()
							if !t309_ok {
								break
							}
							t310_unpack := pyUnpack(t308_item, 2)
							v_before = t310_unpack[0]
							v_after = t310_unpack[1]
							items = append(items, pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_word_length_minima")) {
					panic(pyReturnSignal{value: func() any {
						var v_after any = pyUnbound
						_ = v_after
						var v_before any = pyUnbound
						_ = v_before
						var items []any
						t311_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
						for {
							t312_item, t313_ok := t311_iter.next()
							if !t313_ok {
								break
							}
							t314_unpack := pyUnpack(t312_item, 2)
							v_before = t314_unpack[0]
							v_after = t314_unpack[1]
							items = append(items, pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_after any = pyUnbound
					_ = v_after
					var v_before any = pyUnbound
					_ = v_before
					var items []any
					t315_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
					for {
						t316_item, t317_ok := t315_iter.next()
						if !t317_ok {
							break
						}
						t318_unpack := pyUnpack(t316_item, 2)
						v_before = t318_unpack[0]
						v_after = t318_unpack[1]
						items = append(items, pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{&pyList{items: []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}}}, nil), pyInt(2)))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"chars_above", "chars_below"}}, pyLoadLocal(v_name, "name"))) {
				v_bound = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_bound, "bound")}, nil), pyInt(1)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の境界は 1 文字で書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "chars_above")) {
					panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_text, "text"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t319_item, t320_ok := it0.next()
									if !t320_ok {
										it0 = nil
										return nil, false
									}
									v_char = t319_item
									if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_char, "char"), pyLoadLocal(v_bound, "bound")))) {
										continue
									}
									return pyLoadLocal(v_char, "char"), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_text, "text"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t321_item, t322_ok := it0.next()
								if !t322_ok {
									it0 = nil
									return nil, false
								}
								v_char = t321_item
								if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_char, "char"), pyLoadLocal(v_bound, "bound")))) {
									continue
								}
								return pyLoadLocal(v_char, "char"), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_fifth_chars", "second_fifth_chars", "third_fifth_chars", "fourth_fifth_chars", "fifth_fifth_chars"}}, pyLoadLocal(v_name, "name"))) {
				t323_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(5)}, nil), 2)
				v_base = t323_unpack[0]
				v_extra = t323_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t324_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(5)}, nil))
					for {
						t325_item, t326_ok := t324_iter.next()
						if !t326_ok {
							break
						}
						v_index = t325_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t327_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t329_item, t330_ok := t327_iter.next()
					if !t330_ok {
						break
					}
					v_size = t329_item
					t331_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t331_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_fifth_chars", "second_fifth_chars", "third_fifth_chars", "fourth_fifth_chars", "fifth_fifth_chars"}}, "index"), []any{pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_lines_at_least_length", "count_lines_at_most_length", "lines_longer_than", "lines_shorter_than"}}, pyLoadLocal(v_name, "name"))) {
				v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "境界"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の境界は 0 以上で書いてください")}, nil))
				}
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_lines_at_least_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_row any = pyUnbound
						_ = v_row
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_lines, "lines"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t332_item, t333_ok := it0.next()
									if !t333_ok {
										it0 = nil
										return nil, false
									}
									v_row = t332_item
									if !(pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
					}()}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_lines_at_most_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_row any = pyUnbound
						_ = v_row
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_lines, "lines"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t334_item, t335_ok := it0.next()
									if !t335_ok {
										it0 = nil
										return nil, false
									}
									v_row = t334_item
									if !(pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
					}()}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "lines_longer_than")) {
					panic(pyReturnSignal{value: func() any {
						var v_row any = pyUnbound
						_ = v_row
						var items []any
						t336_iter := pyIterate(pyLoadLocal(v_lines, "lines"))
						for {
							t337_item, t338_ok := t336_iter.next()
							if !t338_ok {
								break
							}
							v_row = t337_item
							if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyLoadLocal(v_bound, "bound"))) {
								items = append(items, pyLoadLocal(v_row, "row"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t339_iter := pyIterate(pyLoadLocal(v_lines, "lines"))
					for {
						t340_item, t341_ok := t339_iter.next()
						if !t341_ok {
							break
						}
						v_row = t340_item
						if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_row, "row"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_line_length_maxima", "adjacent_line_length_minima", "adjacent_line_length_averages"}}, pyLoadLocal(v_name, "name"))) {
				v_lengths = func() any {
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t342_iter := pyIterate(pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t343_item, t344_ok := t342_iter.next()
						if !t344_ok {
							break
						}
						v_row = t343_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil))
					}
					return &pyList{items: items}
				}()
				v_pairs = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_lengths, "lengths"), pySubscript(pyLoadLocal(v_lengths, "lengths"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false))}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_line_length_maxima")) {
					panic(pyReturnSignal{value: func() any {
						var v_after any = pyUnbound
						_ = v_after
						var v_before any = pyUnbound
						_ = v_before
						var items []any
						t345_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
						for {
							t346_item, t347_ok := t345_iter.next()
							if !t347_ok {
								break
							}
							t348_unpack := pyUnpack(t346_item, 2)
							v_before = t348_unpack[0]
							v_after = t348_unpack[1]
							items = append(items, pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_line_length_minima")) {
					panic(pyReturnSignal{value: func() any {
						var v_after any = pyUnbound
						_ = v_after
						var v_before any = pyUnbound
						_ = v_before
						var items []any
						t349_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
						for {
							t350_item, t351_ok := t349_iter.next()
							if !t351_ok {
								break
							}
							t352_unpack := pyUnpack(t350_item, 2)
							v_before = t352_unpack[0]
							v_after = t352_unpack[1]
							items = append(items, pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_after any = pyUnbound
					_ = v_after
					var v_before any = pyUnbound
					_ = v_before
					var items []any
					t353_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
					for {
						t354_item, t355_ok := t353_iter.next()
						if !t355_ok {
							break
						}
						t356_unpack := pyUnpack(t354_item, 2)
						v_before = t356_unpack[0]
						v_after = t356_unpack[1]
						items = append(items, pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{&pyList{items: []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}}}, nil), pyInt(2)))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"chars_at_or_above", "chars_at_or_below"}}, pyLoadLocal(v_name, "name"))) {
				v_bound = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
				if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_bound, "bound")}, nil), pyInt(1)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の境界は 1 文字で書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "chars_at_or_above")) {
					panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_text, "text"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t357_item, t358_ok := it0.next()
									if !t358_ok {
										it0 = nil
										return nil, false
									}
									v_char = t357_item
									if !(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_char, "char"), pyLoadLocal(v_bound, "bound")))) {
										continue
									}
									return pyLoadLocal(v_char, "char"), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_text, "text"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t359_item, t360_ok := it0.next()
								if !t360_ok {
									it0 = nil
									return nil, false
								}
								v_char = t359_item
								if !(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_char, "char"), pyLoadLocal(v_bound, "bound")))) {
									continue
								}
								return pyLoadLocal(v_char, "char"), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_sixth_chars", "second_sixth_chars", "third_sixth_chars", "fourth_sixth_chars", "fifth_sixth_chars", "sixth_sixth_chars"}}, pyLoadLocal(v_name, "name"))) {
				t361_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(6)}, nil), 2)
				v_base = t361_unpack[0]
				v_extra = t361_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t362_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(6)}, nil))
					for {
						t363_item, t364_ok := t362_iter.next()
						if !t364_ok {
							break
						}
						v_index = t363_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t365_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t367_item, t368_ok := t365_iter.next()
					if !t368_ok {
						break
					}
					v_size = t367_item
					t369_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t369_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_sixth_chars", "second_sixth_chars", "third_sixth_chars", "fourth_sixth_chars", "fifth_sixth_chars", "sixth_sixth_chars"}}, "index"), []any{pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"words_exactly_length", "count_words_exactly_length", "lines_exactly_length", "count_lines_exactly_length"}}, pyLoadLocal(v_name, "name"))) {
				v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "境界"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の境界は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"words_exactly_length", "count_words_exactly_length"}}, pyLoadLocal(v_name, "name"))) {
					v_items = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				} else {
					v_items = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				}
				v_matched = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t370_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t371_item, t372_ok := t370_iter.next()
						if !t372_ok {
							break
						}
						v_item = t371_item
						if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_name, "name"), "startswith"), []any{"count_"}, nil)) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_matched, "matched")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_word_length_sums", "adjacent_line_length_sums", "adjacent_line_length_differences"}}, pyLoadLocal(v_name, "name"))) {
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_word_length_sums")) {
					v_lengths = func() any {
						var v_word any = pyUnbound
						_ = v_word
						var items []any
						t373_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
						for {
							t374_item, t375_ok := t373_iter.next()
							if !t375_ok {
								break
							}
							v_word = t374_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil))
						}
						return &pyList{items: items}
					}()
				} else {
					v_lengths = func() any {
						var v_row any = pyUnbound
						_ = v_row
						var items []any
						t376_iter := pyIterate(pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil))
						for {
							t377_item, t378_ok := t376_iter.next()
							if !t378_ok {
								break
							}
							v_row = t377_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil))
						}
						return &pyList{items: items}
					}()
				}
				v_pairs = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_lengths, "lengths"), pySubscript(pyLoadLocal(v_lengths, "lengths"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false))}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_line_length_differences")) {
					panic(pyReturnSignal{value: func() any {
						var v_after any = pyUnbound
						_ = v_after
						var v_before any = pyUnbound
						_ = v_before
						var items []any
						t379_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
						for {
							t380_item, t381_ok := t379_iter.next()
							if !t381_ok {
								break
							}
							t382_unpack := pyUnpack(t380_item, 2)
							v_before = t382_unpack[0]
							v_after = t382_unpack[1]
							items = append(items, pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after"))}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_after any = pyUnbound
					_ = v_after
					var v_before any = pyUnbound
					_ = v_before
					var items []any
					t383_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
					for {
						t384_item, t385_ok := t383_iter.next()
						if !t385_ok {
							break
						}
						t386_unpack := pyUnpack(t384_item, 2)
						v_before = t386_unpack[0]
						v_after = t386_unpack[1]
						items = append(items, pyBinOp("+", pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_seventh_chars", "second_seventh_chars", "third_seventh_chars", "fourth_seventh_chars", "fifth_seventh_chars", "sixth_seventh_chars", "seventh_seventh_chars"}}, pyLoadLocal(v_name, "name"))) {
				t387_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(7)}, nil), 2)
				v_base = t387_unpack[0]
				v_extra = t387_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t388_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(7)}, nil))
					for {
						t389_item, t390_ok := t388_iter.next()
						if !t390_ok {
							break
						}
						v_index = t389_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t391_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t393_item, t394_ok := t391_iter.next()
					if !t394_ok {
						break
					}
					v_size = t393_item
					t395_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t395_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_seventh_chars", "second_seventh_chars", "third_seventh_chars", "fourth_seventh_chars", "fifth_seventh_chars", "sixth_seventh_chars", "seventh_seventh_chars"}}, "index"), []any{pyLoadLocal(v_name, "name")}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"words_not_exactly_length", "count_words_not_exactly_length", "lines_not_exactly_length", "count_lines_not_exactly_length"}}, pyLoadLocal(v_name, "name"))) {
				v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name"), "境界"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ", pyFStrValue(pyLoadLocal(v_name, "name"), 0, ""), " の境界は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"words_not_exactly_length", "count_words_not_exactly_length"}}, pyLoadLocal(v_name, "name"))) {
					v_items = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil)
				} else {
					v_items = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				}
				v_matched = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t396_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t397_item, t398_ok := t396_iter.next()
						if !t398_ok {
							break
						}
						v_item = t397_item
						if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_item, "item")}, nil), pyLoadLocal(v_bound, "bound")))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_name, "name"), "startswith"), []any{"count_"}, nil)) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_matched, "matched")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_word_length_products", "adjacent_line_length_products"}}, pyLoadLocal(v_name, "name"))) {
				if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "adjacent_word_length_products")) {
					v_lengths = func() any {
						var v_word any = pyUnbound
						_ = v_word
						var items []any
						t399_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), nil, nil))
						for {
							t400_item, t401_ok := t399_iter.next()
							if !t401_ok {
								break
							}
							v_word = t400_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil))
						}
						return &pyList{items: items}
					}()
				} else {
					v_lengths = func() any {
						var v_row any = pyUnbound
						_ = v_row
						var items []any
						t402_iter := pyIterate(pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil))
						for {
							t403_item, t404_ok := t402_iter.next()
							if !t404_ok {
								break
							}
							v_row = t403_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil))
						}
						return &pyList{items: items}
					}()
				}
				v_pairs = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_lengths, "lengths"), pySubscript(pyLoadLocal(v_lengths, "lengths"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false))}, nil)
				panic(pyReturnSignal{value: func() any {
					var v_after any = pyUnbound
					_ = v_after
					var v_before any = pyUnbound
					_ = v_before
					var items []any
					t405_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
					for {
						t406_item, t407_ok := t405_iter.next()
						if !t407_ok {
							break
						}
						t408_unpack := pyUnpack(t406_item, 2)
						v_before = t408_unpack[0]
						v_after = t408_unpack[1]
						items = append(items, pyBinOp("*", pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "count_distinct_chars")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_name, "name"), "is_alphanumeric")) {
				panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_text, "text")}, nil), func() any {
					return pyCall(pyBuiltin("all"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_text, "text"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t409_item, t410_ok := it0.next()
									if !t410_ok {
										it0 = nil
										return nil, false
									}
									v_char = t409_item
									return pyOr(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_char, "char")}, nil), "startswith"), []any{"L"}, nil), func() any {
										return pyEq(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_builtin_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_char, "char")}, nil), "Nd")
									}), true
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
				})})
			}
			v_separator = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(pyLoadLocal(v_values, "values"), pyInt(1)), pyLoadLocal(v_line, "line"), pyLoadLocal(v_name, "name")}, nil)
			if pyTruthy((!pyTruthy(pyLoadLocal(v_separator, "separator")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_builtin_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": split の区切りは空にできません")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_text, "text"), "split"), []any{pyLoadLocal(v_separator, "separator")}, nil)})
		})
	}}}, t1_classVars)
	asl__evaluator_builtin__BuiltinMixin = t411_class
}
