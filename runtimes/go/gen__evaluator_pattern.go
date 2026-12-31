// 📌 生成コード: src/asl/_evaluator_pattern.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_pattern_AslRuntimeError any = pyUnbound
var asl__evaluator_pattern__PATTERN_LIMIT any = pyUnbound
var asl__evaluator_pattern__PATTERN_REPEAT_LIMIT any = pyUnbound
var asl__evaluator_pattern__PATTERN_RESULT_LIMIT any = pyUnbound
var asl__evaluator_pattern__PATTERN_TEXT_LIMIT any = pyUnbound
var asl__evaluator_pattern__PatternMixin any = pyUnbound
var asl__evaluator_pattern__TEXT_RESULT_LIMIT any = pyUnbound
var asl__evaluator_pattern__is_number any = pyUnbound
var asl__evaluator_pattern_re any = pyUnbound

func aslInit__evaluator_pattern() {
	__name__ := "asl._evaluator_pattern"
	_ = __name__
	asl__evaluator_pattern_re = pyModuleOf("re")
	asl__evaluator_pattern__PATTERN_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_LIMIT, "_PATTERN_LIMIT")
	asl__evaluator_pattern__PATTERN_REPEAT_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_REPEAT_LIMIT, "_PATTERN_REPEAT_LIMIT")
	asl__evaluator_pattern__PATTERN_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT")
	asl__evaluator_pattern__PATTERN_TEXT_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_TEXT_LIMIT, "_PATTERN_TEXT_LIMIT")
	asl__evaluator_pattern__TEXT_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT")
	asl__evaluator_pattern_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_pattern__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t353_class := pyMakeClass("_PatternMixin", []any{}, map[string]*pyMethod{"_pattern_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_pattern_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_base any = pyUnbound
		var v_changed any = pyUnbound
		var v_chunk any = pyUnbound
		var v_converted any = pyUnbound
		var v_end any = pyUnbound
		var v_end_limit any = pyUnbound
		var v_extra any = pyUnbound
		var v_flag_values any = pyUnbound
		var v_found any = pyUnbound
		var v_found_matches any = pyUnbound
		var v_frequencies any = pyUnbound
		var v_gaps any = pyUnbound
		var v_group_number any = pyUnbound
		var v_group_value any = pyUnbound
		var v_index any = pyUnbound
		var v_label any = pyUnbound
		var v_last any = pyUnbound
		var v_last_match any = pyUnbound
		var v_left any = pyUnbound
		var v_lengths any = pyUnbound
		var v_limit any = pyUnbound
		var v_lines any = pyUnbound
		var v_mask any = pyUnbound
		var v_match any = pyUnbound
		var v_matches any = pyUnbound
		var v_matching any = pyUnbound
		var v_middle any = pyUnbound
		var v_needle any = pyUnbound
		var v_number any = pyUnbound
		var v_offset any = pyUnbound
		var v_order any = pyUnbound
		var v_ordered any = pyUnbound
		var v_pattern any = pyUnbound
		var v_position any = pyUnbound
		var v_removed any = pyUnbound
		var v_replacement any = pyUnbound
		var v_result any = pyUnbound
		var v_result_lines any = pyUnbound
		var v_right any = pyUnbound
		var v_separator any = pyUnbound
		var v_shortest any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_tail any = pyUnbound
		var v_target any = pyUnbound
		var v_text any = pyUnbound
		var v_times any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		_ = v_base
		_ = v_changed
		_ = v_chunk
		_ = v_converted
		_ = v_end
		_ = v_end_limit
		_ = v_extra
		_ = v_flag_values
		_ = v_found
		_ = v_found_matches
		_ = v_frequencies
		_ = v_gaps
		_ = v_group_number
		_ = v_group_value
		_ = v_index
		_ = v_label
		_ = v_last
		_ = v_last_match
		_ = v_left
		_ = v_lengths
		_ = v_limit
		_ = v_line
		_ = v_lines
		_ = v_mask
		_ = v_match
		_ = v_matches
		_ = v_matching
		_ = v_middle
		_ = v_name
		_ = v_needle
		_ = v_number
		_ = v_offset
		_ = v_order
		_ = v_ordered
		_ = v_pattern
		_ = v_position
		_ = v_removed
		_ = v_replacement
		_ = v_result
		_ = v_result_lines
		_ = v_right
		_ = v_self
		_ = v_separator
		_ = v_shortest
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_tail
		_ = v_target
		_ = v_text
		_ = v_times
		_ = v_total
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "pattern_escape")) {
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(0)), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは文字列だけです")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pySubscript(v_values, pyInt(0))}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_TEXT_LIMIT, "_PATTERN_TEXT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_TEXT_LIMIT, "_PATTERN_TEXT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "escape"), []any{pySubscript(v_values, pyInt(0))}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_valid_pattern")) {
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(0)), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンは文字列で書いてください")}, nil))
				}
				if pyTruthy(pyAnd(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(1)), func() any {
					return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(1)), pyBuiltin("str")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の指定は文字列で書いてください")}, nil))
				}
				func() {
					defer func() {
						t4_exc := recover()
						if t4_exc == nil {
							return
						}
						if pyExcMatches(t4_exc, pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError")) {
							pyCurrentExc = append(pyCurrentExc, t4_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t4_exc)
					}()
					_ = pyCall(pyAttr(v_self, "_compile_pattern"), []any{v_name, pySubscript(v_values, pyInt(0)), pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil}), v_line}, nil)
				}()
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_group_count", "pattern_group_names"}}, v_name)) {
				v_pattern = pyCall(pyAttr(v_self, "_compile_pattern"), []any{v_name, pySubscript(v_values, pyInt(0)), pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil}), v_line}, nil)
				if pyTruthy(pyEq(v_name, "pattern_group_count")) {
					panic(pyReturnSignal{value: pyAttr(pyLoadLocal(v_pattern, "pattern"), "groups")})
				}
				panic(pyReturnSignal{value: func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_group_name any = pyUnbound
					_ = v_group_name
					var items []any
					t5_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyAttr(pyLoadLocal(v_pattern, "pattern"), "groupindex"), "items"), nil, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t6_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t6_bound
						v_item := t6_bound[0]
						_ = v_item
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: pySubscript(v_item, pyInt(1))})
						})
					}})))
					for {
						t7_item, t8_ok := t5_iter.next()
						if !t8_ok {
							break
						}
						t9_unpack := pyUnpack(t7_item, 2)
						v_group_name = t9_unpack[0]
						v__ = t9_unpack[1]
						items = append(items, pyLoadLocal(v_group_name, "group_name"))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "pattern_has_group")) {
				v_group_value = pySubscript(v_values, pyInt(1))
				_ = pyCall(pyAttr(v_self, "_check_pattern_group_shape"), []any{v_name, pyLoadLocal(v_group_value, "group_value"), v_line}, nil)
				v_pattern = pyCall(pyAttr(v_self, "_compile_pattern"), []any{v_name, pySubscript(v_values, pyInt(0)), pySubscript(v_values, &pySlice{start: pyInt(2), stop: nil, step: nil}), v_line}, nil)
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_group_value, "group_value"), pyBuiltin("str")}, nil)) {
					panic(pyReturnSignal{value: pyContains(pyAttr(pyLoadLocal(v_pattern, "pattern"), "groupindex"), pyLoadLocal(v_group_value, "group_value"))})
				}
				panic(pyReturnSignal{value: pyCompareOp("<=", pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_group_value, "group_value")}, nil), pyAttr(pyLoadLocal(v_pattern, "pattern"), "groups"))})
			}
			if pyTruthy(pyEq(v_name, "pattern_matches_empty")) {
				v_pattern = pyCall(pyAttr(v_self, "_compile_pattern"), []any{v_name, pySubscript(v_values, pyInt(0)), pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil}), v_line}, nil)
				panic(pyReturnSignal{value: (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{""}, nil), nil))})
			}
			v_text = pySubscript(v_values, pyInt(0))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_text, "text"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは文字列だけです")}, nil))
			}
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_TEXT_LIMIT, "_PATTERN_TEXT_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_TEXT_LIMIT, "_PATTERN_TEXT_LIMIT"), 0, ""), " 文字までです")}, nil))
			}
			v_replacement = nil
			v_limit = nil
			v_end_limit = nil
			v_position = pyInt(0)
			v_group_value = nil
			v_mask = "*"
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_replace", "pattern_replace_first", "pattern_replace_last", "pattern_replace_times", "pattern_replace_nth"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(2)), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列は文字列で書いてください")}, nil))
				}
				v_replacement = pySubscript(v_values, pyInt(2))
				if pyTruthy(pyEq(v_name, "pattern_replace_times")) {
					v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(3)), "置き換える回数", pyInt(0), v_line}, nil)
					v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(4), stop: nil, step: nil})
				} else {
					if pyTruthy(pyEq(v_name, "pattern_replace_nth")) {
						v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(3)), "何番目か", pyInt(1), v_line}, nil)
						v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(4), stop: nil, step: nil})
					} else {
						v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
					}
				}
			} else {
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_take_matches", "pattern_drop_matches", "pattern_has_at_least", "pattern_has_at_most", "pattern_has_exactly", "pattern_matches_min_length", "pattern_matches_max_length", "pattern_matches_of_length"}}, v_name)) {
					v_label = pyCond(pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_min_length", "pattern_matches_max_length", "pattern_matches_of_length"}}, v_name)), func() any { return "長さ" }, func() any { return "件数" })
					v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), pyLoadLocal(v_label, "label"), pyInt(0), v_line}, nil)
					v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
				} else {
					if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_between", "pattern_remove_between", "pattern_replace_between"}}, v_name)) {
						v_offset = pyInt(0)
						if pyTruthy(pyEq(v_name, "pattern_replace_between")) {
							if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(2)), pyBuiltin("str")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列は文字列で書いてください")}, nil))
							}
							v_replacement = pySubscript(v_values, pyInt(2))
							v_offset = pyInt(1)
						}
						v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyBinOp("+", pyInt(2), pyLoadLocal(v_offset, "offset"))), "開始の何番目か", pyInt(1), v_line}, nil)
						v_end_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyBinOp("+", pyInt(3), pyLoadLocal(v_offset, "offset"))), "終了の何番目か", pyInt(1), v_line}, nil)
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_end_limit, "end_limit"), pyLoadLocal(v_limit, "limit"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了の何番目かは開始の何番目か以上で書いてください")}, nil))
						}
						v_flag_values = pySubscript(v_values, &pySlice{start: pyBinOp("+", pyInt(4), pyLoadLocal(v_offset, "offset")), stop: nil, step: nil})
					} else {
						if pyTruthy(pyEq(v_name, "pattern_replace_group")) {
							v_group_value = pySubscript(v_values, pyInt(2))
							_ = pyCall(pyAttr(v_self, "_check_pattern_group_shape"), []any{v_name, pyLoadLocal(v_group_value, "group_value"), v_line}, nil)
							if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(3)), pyBuiltin("str")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列は文字列で書いてください")}, nil))
							}
							v_replacement = pySubscript(v_values, pyInt(3))
							v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(4), stop: nil, step: nil})
						} else {
							if pyTruthy(pyEq(v_name, "pattern_split_limit")) {
								v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "分ける件数", pyInt(1), v_line}, nil)
								v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
							} else {
								if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_at", "pattern_find_nth"}}, v_name)) {
									if pyTruthy(pyEq(v_name, "pattern_matches_at")) {
										v_position = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "位置", pyInt(0), v_line}, nil)
										if pyTruthy(pyCompareOp(">", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))) {
											pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置は 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), 0, ""), " までの整数で書いてください")}, nil))
										}
									} else {
										v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "何番目か", pyInt(1), v_line}, nil)
									}
									v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
								} else {
									if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_wrap_matches", "pattern_wrap_first_match", "pattern_wrap_last_match"}}, v_name)) {
										t10_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{"前に付ける文字列", pySubscript(v_values, pyInt(2))}}, &pyTuple{items: []any{"後ろに付ける文字列", pySubscript(v_values, pyInt(3))}}}})
										for {
											t12_item, t13_ok := t10_iter.next()
											if !t13_ok {
												break
											}
											t14_unpack := pyUnpack(t12_item, 2)
											v_label = t14_unpack[0]
											v_value = t14_unpack[1]
											t15_code := pyRunLoopBody(func() {
												if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
													pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は文字列で書いてください")}, nil))
												}
											})
											if t15_code == 1 {
												break
											}
										}
										v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(4), stop: nil, step: nil})
									} else {
										if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_find_from", "pattern_find_all_from", "pattern_count_from"}}, v_name)) {
											v_position = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "開始位置", pyInt(0), v_line}, nil)
											if pyTruthy(pyCompareOp(">", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))) {
												pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), 0, ""), " までの整数で書いてください")}, nil))
											}
											v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
										} else {
											if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_group", "pattern_group_all", "pattern_group_span", "pattern_group_spans_all", "pattern_named_group_all"}}, v_name)) {
												v_group_value = pySubscript(v_values, pyInt(2))
												_ = pyCall(pyAttr(v_self, "_check_pattern_group_shape"), []any{v_name, pyLoadLocal(v_group_value, "group_value"), v_line}, nil)
												if pyTruthy(pyAnd(pyEq(v_name, "pattern_named_group_all"), func() any {
													return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_group_value, "group_value"), pyBuiltin("str")}, nil)))
												})) {
													pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のグループは名前で書いてください")}, nil))
												}
												v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
											} else {
												if pyTruthy(pyEq(v_name, "pattern_join_matches")) {
													if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(2)), pyBuiltin("str")}, nil)))) {
														pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の区切りは文字列で書いてください")}, nil))
													}
													v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
												} else {
													if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_containing", "pattern_matches_starting_with", "pattern_matches_ending_with", "pattern_matches_not_containing", "pattern_matches_not_starting_with", "pattern_matches_not_ending_with"}}, v_name)) {
														v_label = pySubscript(pyDictLiteral("pattern_matches_containing", "部分", "pattern_matches_starting_with", "接頭辞", "pattern_matches_ending_with", "接尾辞", "pattern_matches_not_containing", "部分", "pattern_matches_not_starting_with", "接頭辞", "pattern_matches_not_ending_with", "接尾辞"), v_name)
														if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(2)), pyBuiltin("str")}, nil)))) {
															pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は文字列で書いてください")}, nil))
														}
														v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
													} else {
														if pyTruthy(pyEq(v_name, "pattern_remove_nth")) {
															v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "何番目か", pyInt(1), v_line}, nil)
															v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
														} else {
															if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_every_nth_match", "pattern_nth_from_end_match"}}, v_name)) {
																v_label = pyCond(pyTruthy(pyEq(v_name, "pattern_every_nth_match")), func() any { return "間隔" }, func() any { return "何番目か" })
																v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), pyLoadLocal(v_label, "label"), pyInt(1), v_line}, nil)
																v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
															} else {
																if pyTruthy(pyEq(v_name, "pattern_matches_length_between")) {
																	v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "短い側の長さ", pyInt(0), v_line}, nil)
																	v_end_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(3)), "長い側の長さ", pyInt(0), v_line}, nil)
																	if pyTruthy(pyCompareOp("<", pyLoadLocal(v_end_limit, "end_limit"), pyLoadLocal(v_limit, "limit"))) {
																		pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の長い側の長さは短い側の長さ以上で書いてください")}, nil))
																	}
																	v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(4), stop: nil, step: nil})
																} else {
																	if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_longer_than", "pattern_matches_shorter_than"}}, v_name)) {
																		v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "長さ", pyInt(0), v_line}, nil)
																		v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
																	} else {
																		if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_drop_shortest_matches", "pattern_drop_longest_matches", "pattern_keep_shortest_matches", "pattern_keep_longest_matches", "pattern_count_matches_longer_than", "pattern_count_matches_shorter_than"}}, v_name)) {
																			v_label = pyCond(pyTruthy(pyContains(&pyTuple{items: []any{"pattern_count_matches_longer_than", "pattern_count_matches_shorter_than"}}, v_name)), func() any { return "境界" }, func() any { return "個数" })
																			v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), pyLoadLocal(v_label, "label"), pyInt(0), v_line}, nil)
																			v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
																		} else {
																			if pyTruthy(pyEq(v_name, "pattern_reverse_sort_range_matches")) {
																				v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "開始位置", pyInt(0), v_line}, nil)
																				v_end_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(3)), "終了位置", pyInt(0), v_line}, nil)
																				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_end_limit, "end_limit"), pyLoadLocal(v_limit, "limit"))) {
																					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
																				}
																				v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(4), stop: nil, step: nil})
																			} else {
																				if pyTruthy(pyEq(v_name, "pattern_wrap_nth_match")) {
																					v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "何番目か", pyInt(1), v_line}, nil)
																					t16_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{"前に付ける文字列", pySubscript(v_values, pyInt(3))}}, &pyTuple{items: []any{"後ろに付ける文字列", pySubscript(v_values, pyInt(4))}}}})
																					for {
																						t18_item, t19_ok := t16_iter.next()
																						if !t19_ok {
																							break
																						}
																						t20_unpack := pyUnpack(t18_item, 2)
																						v_label = t20_unpack[0]
																						v_value = t20_unpack[1]
																						t21_code := pyRunLoopBody(func() {
																							if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
																								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は文字列で書いてください")}, nil))
																							}
																						})
																						if t21_code == 1 {
																							break
																						}
																					}
																					v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(5), stop: nil, step: nil})
																				} else {
																					if pyTruthy(pyEq(v_name, "pattern_mask_between")) {
																						v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "開始の何番目か", pyInt(1), v_line}, nil)
																						v_end_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(3)), "終了の何番目か", pyInt(1), v_line}, nil)
																						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_end_limit, "end_limit"), pyLoadLocal(v_limit, "limit"))) {
																							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了の何番目かは開始の何番目か以上で書いてください")}, nil))
																						}
																						if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(4))) {
																							if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(4)), pyBuiltin("str")}, nil))), func() any {
																								return (!pyEq(pyCall(pyBuiltin("len"), []any{pySubscript(v_values, pyInt(4))}, nil), pyInt(1)))
																							})) {
																								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の伏せる文字は 1 文字で書いてください")}, nil))
																							}
																							v_mask = pySubscript(v_values, pyInt(4))
																						}
																						v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(5), stop: nil, step: nil})
																					} else {
																						if pyTruthy(pyEq(v_name, "pattern_mask_nth")) {
																							v_limit = pyCall(pyAttr(v_self, "_pattern_limit"), []any{v_name, pySubscript(v_values, pyInt(2)), "何番目か", pyInt(1), v_line}, nil)
																							if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(3))) {
																								if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(3)), pyBuiltin("str")}, nil))), func() any {
																									return (!pyEq(pyCall(pyBuiltin("len"), []any{pySubscript(v_values, pyInt(3))}, nil), pyInt(1)))
																								})) {
																									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の伏せる文字は 1 文字で書いてください")}, nil))
																								}
																								v_mask = pySubscript(v_values, pyInt(3))
																							}
																							v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(4), stop: nil, step: nil})
																						} else {
																							if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_mask", "pattern_mask_first", "pattern_mask_last"}}, v_name)) {
																								if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))) {
																									if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_values, pyInt(2)), pyBuiltin("str")}, nil))), func() any {
																										return (!pyEq(pyCall(pyBuiltin("len"), []any{pySubscript(v_values, pyInt(2))}, nil), pyInt(1)))
																									})) {
																										pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の伏せる文字は 1 文字で書いてください")}, nil))
																									}
																									v_mask = pySubscript(v_values, pyInt(2))
																								}
																								v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(3), stop: nil, step: nil})
																							} else {
																								v_flag_values = pySubscript(v_values, &pySlice{start: pyInt(2), stop: nil, step: nil})
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
			v_pattern = pyCall(pyAttr(v_self, "_compile_pattern"), []any{v_name, pySubscript(v_values, pyInt(1)), pyLoadLocal(v_flag_values, "flag_values"), v_line}, pyKwargs("end_anchor", pyEq(v_name, "pattern_ends_with")))
			if pyTruthy(pyEq(v_name, "pattern_matches")) {
				panic(pyReturnSignal{value: (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil), nil))})
			}
			if pyTruthy(pyEq(v_name, "pattern_full_matches")) {
				panic(pyReturnSignal{value: (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "fullmatch"), []any{pyLoadLocal(v_text, "text")}, nil), nil))})
			}
			if pyTruthy(pyEq(v_name, "pattern_starts_with")) {
				panic(pyReturnSignal{value: (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "match"), []any{pyLoadLocal(v_text, "text")}, nil), nil))})
			}
			if pyTruthy(pyEq(v_name, "pattern_ends_with")) {
				panic(pyReturnSignal{value: (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil), nil))})
			}
			if pyTruthy(pyEq(v_name, "pattern_find")) {
				v_found = pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)), func() any { return "" }, func() any { return pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil) })})
			}
			if pyTruthy(pyEq(v_name, "pattern_find_from")) {
				v_found = pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text"), pyLoadLocal(v_position, "position")}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)), func() any { return "" }, func() any { return pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil) })})
			}
			if pyTruthy(pyEq(v_name, "pattern_find_all")) {
				v_result = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t22_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t23_item, t24_ok := t22_iter.next()
						if !t24_ok {
							break
						}
						v_found = t23_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "pattern_groups")) {
				v_found = pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				panic(pyReturnSignal{value: pyBinOp("+", &pyList{items: []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}}, func() any {
					var v_group any = pyUnbound
					_ = v_group
					var items []any
					t25_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "groups"), nil, nil))
					for {
						t26_item, t27_ok := t25_iter.next()
						if !t27_ok {
							break
						}
						v_group = t26_item
						items = append(items, pyCond(pyTruthy(pyIs(pyLoadLocal(v_group, "group"), nil)), func() any { return "" }, func() any { return pyLoadLocal(v_group, "group") }))
					}
					return &pyList{items: items}
				}())})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_count", "pattern_find_last", "pattern_position", "pattern_last_position", "pattern_groups_all", "pattern_positions", "pattern_spans", "pattern_named_groups_all"}}, v_name)) {
				v_matches = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				if pyTruthy(pyEq(v_name, "pattern_count")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_find_last")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matches, "matches")), func() any {
						return pyCall(pyAttr(pySubscript(pyLoadLocal(v_matches, "matches"), pyUnary("-", pyInt(1))), "group"), nil, nil)
					}, func() any { return "" })})
				}
				if pyTruthy(pyEq(v_name, "pattern_position")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matches, "matches")), func() any {
						return pyCall(pyAttr(pySubscript(pyLoadLocal(v_matches, "matches"), pyInt(0)), "start"), nil, nil)
					}, func() any { return pyUnary("-", pyInt(1)) })})
				}
				if pyTruthy(pyEq(v_name, "pattern_last_position")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matches, "matches")), func() any {
						return pyCall(pyAttr(pySubscript(pyLoadLocal(v_matches, "matches"), pyUnary("-", pyInt(1))), "start"), nil, nil)
					}, func() any { return pyUnary("-", pyInt(1)) })})
				}
				if pyTruthy(pyEq(v_name, "pattern_positions")) {
					panic(pyReturnSignal{value: func() any {
						var v_found any = pyUnbound
						_ = v_found
						var items []any
						t28_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t29_item, t30_ok := t28_iter.next()
							if !t30_ok {
								break
							}
							v_found = t29_item
							items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_spans")) {
					panic(pyReturnSignal{value: func() any {
						var v_found any = pyUnbound
						_ = v_found
						var items []any
						t31_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t32_item, t33_ok := t31_iter.next()
							if !t33_ok {
								break
							}
							v_found = t32_item
							items = append(items, &pyList{items: []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)}})
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_named_groups_all")) {
					panic(pyReturnSignal{value: func() any {
						var v_found any = pyUnbound
						_ = v_found
						var items []any
						t34_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t35_item, t36_ok := t34_iter.next()
							if !t36_ok {
								break
							}
							v_found = t35_item
							items = append(items, func() any {
								var v_key any = pyUnbound
								_ = v_key
								var v_value any = pyUnbound
								_ = v_value
								result := pyNewDict()
								t37_iter := pyIterate(pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "groupdict"), nil, nil), "items"), nil, nil))
								for {
									t38_item, t39_ok := t37_iter.next()
									if !t39_ok {
										break
									}
									t40_unpack := pyUnpack(t38_item, 2)
									v_key = t40_unpack[0]
									v_value = t40_unpack[1]
									pyDictSet(result, pyLoadLocal(v_key, "key"), pyCond(pyTruthy(pyIs(pyLoadLocal(v_value, "value"), nil)), func() any { return "" }, func() any { return pyLoadLocal(v_value, "value") }))
								}
								return result
							}())
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t41_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
					for {
						t42_item, t43_ok := t41_iter.next()
						if !t43_ok {
							break
						}
						v_found = t42_item
						items = append(items, pyBinOp("+", &pyList{items: []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}}, func() any {
							var v_group any = pyUnbound
							_ = v_group
							var items []any
							t44_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "groups"), nil, nil))
							for {
								t45_item, t46_ok := t44_iter.next()
								if !t46_ok {
									break
								}
								v_group = t45_item
								items = append(items, pyCond(pyTruthy(pyIs(pyLoadLocal(v_group, "group"), nil)), func() any { return "" }, func() any { return pyLoadLocal(v_group, "group") }))
							}
							return &pyList{items: items}
						}()))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "pattern_matches_at")) {
				panic(pyReturnSignal{value: (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "match"), []any{pyLoadLocal(v_text, "text"), pyLoadLocal(v_position, "position")}, nil), nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_any_line_matches", "pattern_all_lines_match"}}, v_name)) {
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_lines, "lines")))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(v_name, "pattern_any_line_matches")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
						var v_line_text any = pyUnbound
						_ = v_line_text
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
									t47_item, t48_ok := it0.next()
									if !t48_ok {
										it0 = nil
										return nil, false
									}
									v_line_text = t47_item
									return (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil)), true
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
					var v_line_text any = pyUnbound
					_ = v_line_text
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
								t49_item, t50_ok := it0.next()
								if !t50_ok {
									it0 = nil
									return nil, false
								}
								v_line_text = t49_item
								return (!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil)), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_before", "pattern_after"}}, v_name)) {
				v_found = pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "pattern_before")), func() any { return pyLoadLocal(v_text, "text") }, func() any { return "" })})
				}
				if pyTruthy(pyEq(v_name, "pattern_before")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil})})
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil), stop: nil, step: nil})})
			}
			if pyTruthy(pyEq(v_name, "pattern_group_all")) {
				v_group_number = pyCall(pyAttr(v_self, "_pattern_group_number"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_group_value, "group_value"), v_name, v_line}, nil)
				v_result = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t51_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t52_item, t53_ok := t51_iter.next()
						if !t53_ok {
							break
						}
						v_found = t52_item
						items = append(items, pyOr(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), []any{pyLoadLocal(v_group_number, "group_number")}, nil), func() any { return "" }))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "pattern_find_nth")) {
				pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
				t54_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil), pyInt(1)}, nil))
				for {
					t56_item, t57_ok := t54_iter.next()
					if !t57_ok {
						break
					}
					t58_unpack := pyUnpack(t56_item, 2)
					v_index = t58_unpack[0]
					v_found = t58_unpack[1]
					t59_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyLoadLocal(v_index, "index"), pyLoadLocal(v_limit, "limit"))) {
							panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)})
						}
					})
					if t59_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: ""})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_longest_match", "pattern_shortest_match", "pattern_unique_matches", "pattern_match_lengths", "pattern_total_match_length", "pattern_match_ratio", "pattern_join_matches"}}, v_name)) {
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t60_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t61_item, t62_ok := t60_iter.next()
						if !t62_ok {
							break
						}
						v_found = t61_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "pattern_longest_match")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matches, "matches")), func() any {
						return pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_matches, "matches")}, pyKwargs("key", pyBuiltin("len")))
					}, func() any { return "" })})
				}
				if pyTruthy(pyEq(v_name, "pattern_shortest_match")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matches, "matches")), func() any {
						return pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_matches, "matches")}, pyKwargs("key", pyBuiltin("len")))
					}, func() any { return "" })})
				}
				if pyTruthy(pyEq(v_name, "pattern_total_match_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t63_item, t64_ok := it0.next()
									if !t64_ok {
										it0 = nil
										return nil, false
									}
									v_match = t63_item
									return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), true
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
				if pyTruthy(pyEq(v_name, "pattern_match_ratio")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_text, "text")))) {
						panic(pyReturnSignal{value: 0.0})
					}
					panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyBuiltin("sum"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t65_item, t66_ok := it0.next()
									if !t66_ok {
										it0 = nil
										return nil, false
									}
									v_match = t65_item
									return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))})
				}
				if pyTruthy(pyEq(v_name, "pattern_join_matches")) {
					v_separator = pySubscript(v_values, pyInt(2))
					pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_separator, "separator"), pyBuiltin("str")}, nil)), nil)
					v_total = pyBinOp("+", pyCall(pyBuiltin("sum"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t67_item, t68_ok := it0.next()
									if !t68_ok {
										it0 = nil
										return nil, false
									}
									v_match = t67_item
									return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), true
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
					}()}, nil), pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_separator, "separator")}, nil), pyCall(pyBuiltin("max"), []any{pyInt(0), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyInt(1))}, nil)))
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_separator, "separator"), "join"), []any{pyLoadLocal(v_matches, "matches")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_unique_matches")) {
					v_result = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyBuiltin("dict"), "fromkeys"), []any{pyLoadLocal(v_matches, "matches")}, nil)}, nil)
				} else {
					v_result = func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t69_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t70_item, t71_ok := t69_iter.next()
							if !t71_ok {
								break
							}
							v_match = t70_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil))
						}
						return &pyList{items: items}
					}()
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "pattern_lines_without_matching")) {
				v_result = func() any {
					var v_line_text any = pyUnbound
					_ = v_line_text
					var items []any
					t72_iter := pyIterate(pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t73_item, t74_ok := t72_iter.next()
						if !t74_ok {
							break
						}
						v_line_text = t73_item
						if pyTruthy(pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil)) {
							items = append(items, pyLoadLocal(v_line_text, "line_text"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_find_all_from", "pattern_count_from"}}, v_name)) {
				v_result = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t75_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text"), pyLoadLocal(v_position, "position")}, nil))
					for {
						t76_item, t77_ok := t75_iter.next()
						if !t77_ok {
							break
						}
						v_found = t76_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "pattern_count_from")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil)})
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "pattern_group_span")) {
				v_group_number = pyCall(pyAttr(v_self, "_pattern_group_number"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_group_value, "group_value"), v_name, v_line}, nil)
				v_found = pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				t78_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "span"), []any{pyLoadLocal(v_group_number, "group_number")}, nil), 2)
				v_start = t78_unpack[0]
				v_end = t78_unpack[1]
				if pyTruthy(pyEq(pyLoadLocal(v_start, "start"), pyUnary("-", pyInt(1)))) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end")}}})
			}
			if pyTruthy(pyEq(v_name, "pattern_remove_nth")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pattern_replace"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_text, "text"), "", v_name, v_line}, pyKwargs("nth", pyLoadLocal(v_limit, "limit")))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_take_matches", "pattern_drop_matches", "pattern_matches_between", "pattern_match_frequencies", "pattern_most_common_match", "pattern_least_common_match"}}, v_name)) {
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t79_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t80_item, t81_ok := t79_iter.next()
						if !t81_ok {
							break
						}
						v_found = t80_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				if pyTruthy(pyEq(v_name, "pattern_take_matches")) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: nil, stop: pyLoadLocal(v_limit, "limit"), step: nil})})
				}
				if pyTruthy(pyEq(v_name, "pattern_drop_matches")) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: pyLoadLocal(v_limit, "limit"), stop: nil, step: nil})})
				}
				if pyTruthy(pyEq(v_name, "pattern_matches_between")) {
					pyAssert(pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_limit, "limit"), nil)), func() any { return (!pyIs(pyLoadLocal(v_end_limit, "end_limit"), nil)) })), nil)
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: pyBinOp("-", pyLoadLocal(v_limit, "limit"), pyInt(1)), stop: pyLoadLocal(v_end_limit, "end_limit"), step: nil})})
				}
				v_frequencies = pyDictLiteral()
				t82_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
				for {
					t84_item, t85_ok := t82_iter.next()
					if !t85_ok {
						break
					}
					v_match = t84_item
					t86_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_frequencies, "frequencies"), pyLoadLocal(v_match, "match"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_frequencies, "frequencies"), "get"), []any{pyLoadLocal(v_match, "match"), pyInt(0)}, nil), pyInt(1)))
					})
					if t86_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "pattern_match_frequencies")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_frequencies, "frequencies")})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_frequencies, "frequencies")))) {
					panic(pyReturnSignal{value: ""})
				}
				if pyTruthy(pyEq(v_name, "pattern_most_common_match")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_frequencies, "frequencies")}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t87_bound := pyBind("<lambda>", []string{"key"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t87_bound
						v_key := t87_bound[0]
						_ = v_key
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_frequencies, "frequencies"), v_key)})
						})
					}}))})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_frequencies, "frequencies")}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t88_bound := pyBind("<lambda>", []string{"key"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t88_bound
					v_key := t88_bound[0]
					_ = v_key
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_frequencies, "frequencies"), v_key)})
					})
				}}))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_count_lines_matching", "pattern_count_lines_without_matching", "pattern_first_line_matching", "pattern_last_line_matching"}}, v_name)) {
				v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
				v_matching = func() any {
					var v_line_text any = pyUnbound
					_ = v_line_text
					var items []any
					t89_iter := pyIterate(pyLoadLocal(v_lines, "lines"))
					for {
						t90_item, t91_ok := t89_iter.next()
						if !t91_ok {
							break
						}
						v_line_text = t90_item
						if pyTruthy((!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil))) {
							items = append(items, pyLoadLocal(v_line_text, "line_text"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "pattern_count_lines_matching")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matching, "matching")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_count_lines_without_matching")) {
					panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lines, "lines")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matching, "matching")}, nil))})
				}
				if pyTruthy(pyEq(v_name, "pattern_first_line_matching")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matching, "matching")), func() any { return pySubscript(pyLoadLocal(v_matching, "matching"), pyInt(0)) }, func() any { return "" })})
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_matching, "matching")), func() any { return pySubscript(pyLoadLocal(v_matching, "matching"), pyUnary("-", pyInt(1))) }, func() any { return "" })})
			}
			if pyTruthy(pyEq(v_name, "pattern_group_spans_all")) {
				v_group_number = pyCall(pyAttr(v_self, "_pattern_group_number"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_group_value, "group_value"), v_name, v_line}, nil)
				v_result = &pyList{items: []any{}}
				t92_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
				for {
					t94_item, t95_ok := t92_iter.next()
					if !t95_ok {
						break
					}
					v_found = t94_item
					t96_code := pyRunLoopBody(func() {
						t97_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "span"), []any{pyLoadLocal(v_group_number, "group_number")}, nil), 2)
						v_start = t97_unpack[0]
						v_end = t97_unpack[1]
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCond(pyTruthy(pyEq(pyLoadLocal(v_start, "start"), pyUnary("-", pyInt(1)))), func() any { return &pyList{items: []any{}} }, func() any { return &pyList{items: []any{pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end")}} })}, nil)
						if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
						}
					})
					if t96_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_remove_between", "pattern_replace_between"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pattern_replace"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_text, "text"), pyCond(pyTruthy(pyEq(v_name, "pattern_remove_between")), func() any { return "" }, func() any { return pyLoadLocal(v_replacement, "replacement") }), v_name, v_line}, pyKwargs("range_start", pyLoadLocal(v_limit, "limit"), "range_end", pyLoadLocal(v_end_limit, "end_limit")))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_has_at_least", "pattern_has_at_most", "pattern_has_exactly", "pattern_sort_matches", "pattern_reverse_matches", "pattern_matches_min_length", "pattern_matches_max_length", "pattern_gaps", "pattern_gap_lengths", "pattern_before_last", "pattern_after_last", "pattern_named_group_all", "pattern_remove_lines_matching"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "pattern_remove_lines_matching")) {
					v_result_lines = func() any {
						var v_line_text any = pyUnbound
						_ = v_line_text
						var items []any
						t98_iter := pyIterate(pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil))
						for {
							t99_item, t100_ok := t98_iter.next()
							if !t100_ok {
								break
							}
							v_line_text = t99_item
							if pyTruthy(pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil)) {
								items = append(items, pyLoadLocal(v_line_text, "line_text"))
							}
						}
						return &pyList{items: items}
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_result_lines, "result_lines")}, nil)})
				}
				v_found_matches = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t101_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t102_item, t103_ok := t101_iter.next()
						if !t103_ok {
							break
						}
						v_found = t102_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_has_at_least", "pattern_has_at_most", "pattern_has_exactly"}}, v_name)) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					if pyTruthy(pyEq(v_name, "pattern_has_at_least")) {
						panic(pyReturnSignal{value: pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyLoadLocal(v_limit, "limit"))})
					}
					if pyTruthy(pyEq(v_name, "pattern_has_at_most")) {
						panic(pyReturnSignal{value: pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyLoadLocal(v_limit, "limit"))})
					}
					panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyLoadLocal(v_limit, "limit"))})
				}
				if pyTruthy(pyEq(v_name, "pattern_sort_matches")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_matches, "matches")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_reverse_matches")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))})})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_min_length", "pattern_matches_max_length"}}, v_name)) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					if pyTruthy(pyEq(v_name, "pattern_matches_min_length")) {
						panic(pyReturnSignal{value: func() any {
							var v_match any = pyUnbound
							_ = v_match
							var items []any
							t104_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
							for {
								t105_item, t106_ok := t104_iter.next()
								if !t106_ok {
									break
								}
								v_match = t105_item
								if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_limit, "limit"))) {
									items = append(items, pyLoadLocal(v_match, "match"))
								}
							}
							return &pyList{items: items}
						}()})
					}
					panic(pyReturnSignal{value: func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t107_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t108_item, t109_ok := t107_iter.next()
							if !t109_ok {
								break
							}
							v_match = t108_item
							if pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_limit, "limit"))) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_gaps", "pattern_gap_lengths"}}, v_name)) {
					v_gaps = func() any {
						var v_index any = pyUnbound
						_ = v_index
						var items []any
						t110_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil), pyInt(1))}, nil))
						for {
							t111_item, t112_ok := t110_iter.next()
							if !t112_ok {
								break
							}
							v_index = t111_item
							items = append(items, pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyLoadLocal(v_index, "index")), "end"), nil, nil), stop: pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), "start"), nil, nil), step: nil}))
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyEq(v_name, "pattern_gaps")) {
						panic(pyReturnSignal{value: pyLoadLocal(v_gaps, "gaps")})
					}
					panic(pyReturnSignal{value: func() any {
						var v_gap any = pyUnbound
						_ = v_gap
						var items []any
						t113_iter := pyIterate(pyLoadLocal(v_gaps, "gaps"))
						for {
							t114_item, t115_ok := t113_iter.next()
							if !t115_ok {
								break
							}
							v_gap = t114_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_gap, "gap")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_before_last", "pattern_after_last"}}, v_name)) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_found_matches, "found_matches")))) {
						panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "pattern_before_last")), func() any { return pyLoadLocal(v_text, "text") }, func() any { return "" })})
					}
					v_last_match = pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyUnary("-", pyInt(1)))
					if pyTruthy(pyEq(v_name, "pattern_before_last")) {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyCall(pyAttr(pyLoadLocal(v_last_match, "last_match"), "start"), nil, nil), step: nil})})
					}
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_last_match, "last_match"), "end"), nil, nil), stop: nil, step: nil})})
				}
				v_group_number = pyCall(pyAttr(v_self, "_pattern_group_number"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_group_value, "group_value"), v_name, v_line}, nil)
				panic(pyReturnSignal{value: func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t116_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t117_item, t118_ok := t116_iter.next()
						if !t118_ok {
							break
						}
						v_found = t117_item
						items = append(items, pyOr(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), []any{pyLoadLocal(v_group_number, "group_number")}, nil), func() any { return "" }))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_are_unique", "pattern_all_matches_same", "pattern_longest_matches", "pattern_shortest_matches", "pattern_matches_of_length", "pattern_matches_containing", "pattern_matches_starting_with", "pattern_matches_ending_with", "pattern_mask_first", "pattern_mask_last", "pattern_remove_lines_without_matching", "pattern_line_numbers_matching", "pattern_average_match_length"}}, v_name)) {
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_remove_lines_without_matching", "pattern_line_numbers_matching"}}, v_name)) {
					v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
					if pyTruthy(pyEq(v_name, "pattern_remove_lines_without_matching")) {
						panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{func() any {
							var v_line_text any = pyUnbound
							_ = v_line_text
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
										t119_item, t120_ok := it0.next()
										if !t120_ok {
											it0 = nil
											return nil, false
										}
										v_line_text = t119_item
										if !(pyTruthy((!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil)))) {
											continue
										}
										return pyLoadLocal(v_line_text, "line_text"), true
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
					v_result = func() any {
						var v_line_text any = pyUnbound
						_ = v_line_text
						var v_number any = pyUnbound
						_ = v_number
						var items []any
						t121_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_lines, "lines"), pyInt(1)}, nil))
						for {
							t122_item, t123_ok := t121_iter.next()
							if !t123_ok {
								break
							}
							t124_unpack := pyUnpack(t122_item, 2)
							v_number = t124_unpack[0]
							v_line_text = t124_unpack[1]
							if pyTruthy((!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil))) {
								items = append(items, pyLoadLocal(v_number, "number"))
							}
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}
				v_found_matches = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t125_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t126_item, t127_ok := t125_iter.next()
						if !t127_ok {
							break
						}
						v_found = t126_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "pattern_matches_are_unique")) {
					panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_matches, "matches")}, nil)}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil))})
				}
				if pyTruthy(pyEq(v_name, "pattern_all_matches_same")) {
					panic(pyReturnSignal{value: pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_matches, "matches")}, nil)}, nil), pyInt(1))})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_longest_matches", "pattern_shortest_matches"}}, v_name)) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matches, "matches")))) {
						panic(pyReturnSignal{value: &pyList{items: []any{}}})
					}
					v_lengths = func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t128_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t129_item, t130_ok := t128_iter.next()
							if !t130_ok {
								break
							}
							v_match = t129_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil))
						}
						return &pyList{items: items}
					}()
					v_target = pyCond(pyTruthy(pyEq(v_name, "pattern_longest_matches")), func() any { return pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lengths, "lengths")}, nil) }, func() any { return pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lengths, "lengths")}, nil) })
					panic(pyReturnSignal{value: func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t131_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t132_item, t133_ok := t131_iter.next()
							if !t133_ok {
								break
							}
							v_match = t132_item
							if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_target, "target"))) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_matches_of_length")) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					panic(pyReturnSignal{value: func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t134_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t135_item, t136_ok := t134_iter.next()
							if !t136_ok {
								break
							}
							v_match = t135_item
							if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_limit, "limit"))) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_containing", "pattern_matches_starting_with", "pattern_matches_ending_with"}}, v_name)) {
					v_needle = pySubscript(v_values, pyInt(2))
					pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_needle, "needle"), pyBuiltin("str")}, nil)), nil)
					if pyTruthy(pyEq(v_name, "pattern_matches_containing")) {
						panic(pyReturnSignal{value: func() any {
							var v_match any = pyUnbound
							_ = v_match
							var items []any
							t137_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
							for {
								t138_item, t139_ok := t137_iter.next()
								if !t139_ok {
									break
								}
								v_match = t138_item
								if pyTruthy(pyContains(pyLoadLocal(v_match, "match"), pyLoadLocal(v_needle, "needle"))) {
									items = append(items, pyLoadLocal(v_match, "match"))
								}
							}
							return &pyList{items: items}
						}()})
					}
					if pyTruthy(pyEq(v_name, "pattern_matches_starting_with")) {
						panic(pyReturnSignal{value: func() any {
							var v_match any = pyUnbound
							_ = v_match
							var items []any
							t140_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
							for {
								t141_item, t142_ok := t140_iter.next()
								if !t142_ok {
									break
								}
								v_match = t141_item
								if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_match, "match"), "startswith"), []any{pyLoadLocal(v_needle, "needle")}, nil)) {
									items = append(items, pyLoadLocal(v_match, "match"))
								}
							}
							return &pyList{items: items}
						}()})
					}
					panic(pyReturnSignal{value: func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t143_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t144_item, t145_ok := t143_iter.next()
							if !t145_ok {
								break
							}
							v_match = t144_item
							if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_match, "match"), "endswith"), []any{pyLoadLocal(v_needle, "needle")}, nil)) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_average_match_length")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matches, "matches")))) {
						panic(pyReturnSignal{value: 0.0})
					}
					panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyBuiltin("sum"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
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
									v_match = t146_item
									return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil))})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_found_matches, "found_matches")))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
				}
				v_found = pyCond(pyTruthy(pyEq(v_name, "pattern_mask_first")), func() any { return pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyInt(0)) }, func() any { return pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyUnary("-", pyInt(1))) })
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil}), pyBinOp("*", pyLoadLocal(v_mask, "mask"), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}, nil))), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil), stop: nil, step: nil}))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_has_empty_match", "pattern_has_nonempty_match", "pattern_matches_not_containing", "pattern_matches_not_starting_with", "pattern_matches_not_ending_with", "pattern_count_unique_matches", "pattern_median_match_length", "pattern_first_match_length", "pattern_last_match_length", "pattern_line_numbers_without_matching", "pattern_mask_nth", "pattern_wrap_first_match", "pattern_wrap_last_match"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "pattern_line_numbers_without_matching")) {
					v_lines = pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)
					v_result = func() any {
						var v_line_text any = pyUnbound
						_ = v_line_text
						var v_number any = pyUnbound
						_ = v_number
						var items []any
						t148_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_lines, "lines"), pyInt(1)}, nil))
						for {
							t149_item, t150_ok := t148_iter.next()
							if !t150_ok {
								break
							}
							t151_unpack := pyUnpack(t149_item, 2)
							v_number = t151_unpack[0]
							v_line_text = t151_unpack[1]
							if pyTruthy(pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil)) {
								items = append(items, pyLoadLocal(v_number, "number"))
							}
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}
				v_found_matches = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t152_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t153_item, t154_ok := t152_iter.next()
						if !t154_ok {
							break
						}
						v_found = t153_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "pattern_has_empty_match")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t155_item, t156_ok := it0.next()
									if !t156_ok {
										it0 = nil
										return nil, false
									}
									v_match = t155_item
									return pyEq(pyLoadLocal(v_match, "match"), ""), true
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
				if pyTruthy(pyEq(v_name, "pattern_has_nonempty_match")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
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
									v_match = t157_item
									return (!pyEq(pyLoadLocal(v_match, "match"), "")), true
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
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_not_containing", "pattern_matches_not_starting_with", "pattern_matches_not_ending_with"}}, v_name)) {
					v_needle = pySubscript(v_values, pyInt(2))
					pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_needle, "needle"), pyBuiltin("str")}, nil)), nil)
					if pyTruthy(pyEq(v_name, "pattern_matches_not_containing")) {
						panic(pyReturnSignal{value: func() any {
							var v_match any = pyUnbound
							_ = v_match
							var items []any
							t159_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
							for {
								t160_item, t161_ok := t159_iter.next()
								if !t161_ok {
									break
								}
								v_match = t160_item
								if pyTruthy((!pyContains(pyLoadLocal(v_match, "match"), pyLoadLocal(v_needle, "needle")))) {
									items = append(items, pyLoadLocal(v_match, "match"))
								}
							}
							return &pyList{items: items}
						}()})
					}
					if pyTruthy(pyEq(v_name, "pattern_matches_not_starting_with")) {
						panic(pyReturnSignal{value: func() any {
							var v_match any = pyUnbound
							_ = v_match
							var items []any
							t162_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
							for {
								t163_item, t164_ok := t162_iter.next()
								if !t164_ok {
									break
								}
								v_match = t163_item
								if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_match, "match"), "startswith"), []any{pyLoadLocal(v_needle, "needle")}, nil)))) {
									items = append(items, pyLoadLocal(v_match, "match"))
								}
							}
							return &pyList{items: items}
						}()})
					}
					panic(pyReturnSignal{value: func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t165_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t166_item, t167_ok := t165_iter.next()
							if !t167_ok {
								break
							}
							v_match = t166_item
							if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_match, "match"), "endswith"), []any{pyLoadLocal(v_needle, "needle")}, nil)))) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_count_unique_matches")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_matches, "matches")}, nil)}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_median_match_length")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matches, "matches")))) {
						panic(pyReturnSignal{value: 0.0})
					}
					v_lengths = pyCall(pyBuiltin("sorted"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t168_item, t169_ok := it0.next()
									if !t169_ok {
										it0 = nil
										return nil, false
									}
									v_match = t168_item
									return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), true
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
					v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lengths, "lengths")}, nil), pyInt(2))
					if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lengths, "lengths")}, nil), pyInt(2))) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("float"), []any{pySubscript(pyLoadLocal(v_lengths, "lengths"), pyLoadLocal(v_middle, "middle"))}, nil)})
					}
					panic(pyReturnSignal{value: pyBinOp("/", pyBinOp("+", pySubscript(pyLoadLocal(v_lengths, "lengths"), pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1))), pySubscript(pyLoadLocal(v_lengths, "lengths"), pyLoadLocal(v_middle, "middle"))), pyInt(2))})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_first_match_length", "pattern_last_match_length"}}, v_name)) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matches, "matches")))) {
						panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
					}
					if pyTruthy(pyEq(v_name, "pattern_first_match_length")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_matches, "matches"), pyInt(0))}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_matches, "matches"), pyUnary("-", pyInt(1)))}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_mask_nth")) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_limit, "limit"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil))) {
						panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
					}
					v_found = pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyBinOp("-", pyLoadLocal(v_limit, "limit"), pyInt(1)))
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil}), pyBinOp("*", pyLoadLocal(v_mask, "mask"), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}, nil))), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil), stop: nil, step: nil}))})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_found_matches, "found_matches")))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
				}
				t170_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(v_values, pyInt(2)), pySubscript(v_values, pyInt(3))}}, 2)
				v_left = t170_unpack[0]
				v_right = t170_unpack[1]
				pyAssert(pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_left, "left"), pyBuiltin("str")}, nil), func() any {
					return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_right, "right"), pyBuiltin("str")}, nil)
				})), nil)
				if pyTruthy(pyCompareOp(">", pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_left, "left")}, nil)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_right, "right")}, nil)), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				v_found = pyCond(pyTruthy(pyEq(v_name, "pattern_wrap_first_match")), func() any { return pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyInt(0)) }, func() any { return pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyUnary("-", pyInt(1))) })
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil}), pyLoadLocal(v_left, "left")), pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)), pyLoadLocal(v_right, "right")), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil), stop: nil, step: nil}))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_center_matches", "pattern_every_nth_match", "pattern_matches_length_between", "pattern_nth_from_end_match", "pattern_reverse_each_match", "pattern_sort_matches_by_length", "pattern_wrap_nth_match", "pattern_mask_between", "pattern_count_empty_matches", "pattern_count_nonempty_matches", "pattern_max_match_length", "pattern_min_match_length", "pattern_total_gap_length"}}, v_name)) {
				v_found_matches = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t171_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t172_item, t173_ok := t171_iter.next()
						if !t173_ok {
							break
						}
						v_found = t172_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "pattern_center_matches")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matches, "matches")))) {
						panic(pyReturnSignal{value: &pyList{items: []any{}}})
					}
					v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyInt(2))
					if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyInt(2))) {
						panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_matches, "matches"), pyLoadLocal(v_middle, "middle"))}}})
					}
					panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_matches, "matches"), pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1))), pySubscript(pyLoadLocal(v_matches, "matches"), pyLoadLocal(v_middle, "middle"))}}})
				}
				if pyTruthy(pyEq(v_name, "pattern_every_nth_match")) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: nil, stop: nil, step: pyLoadLocal(v_limit, "limit")})})
				}
				if pyTruthy(pyEq(v_name, "pattern_matches_length_between")) {
					pyAssert(pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_limit, "limit"), nil)), func() any { return (!pyIs(pyLoadLocal(v_end_limit, "end_limit"), nil)) })), nil)
					panic(pyReturnSignal{value: func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t174_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t175_item, t176_ok := t174_iter.next()
							if !t176_ok {
								break
							}
							v_match = t175_item
							if pyTruthy(func() bool {
								t177_cmp := pyLoadLocal(v_limit, "limit")
								t178_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil)
								if !pyCompareOp("<=", t177_cmp, t178_cmp) {
									return false
								}
								t179_cmp := pyLoadLocal(v_end_limit, "end_limit")
								if !pyCompareOp("<=", t178_cmp, t179_cmp) {
									return false
								}
								return true
							}()) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_nth_from_end_match")) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_limit, "limit"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil))) {
						panic(pyReturnSignal{value: ""})
					}
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), pyUnary("-", pyLoadLocal(v_limit, "limit")))})
				}
				if pyTruthy(pyEq(v_name, "pattern_sort_matches_by_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_matches, "matches")}, pyKwargs("key", pyBuiltin("len")))})
				}
				if pyTruthy(pyEq(v_name, "pattern_count_empty_matches")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t180_item, t181_ok := it0.next()
									if !t181_ok {
										it0 = nil
										return nil, false
									}
									v_match = t180_item
									if !(pyTruthy(pyEq(pyLoadLocal(v_match, "match"), ""))) {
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
				if pyTruthy(pyEq(v_name, "pattern_count_nonempty_matches")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t182_item, t183_ok := it0.next()
									if !t183_ok {
										it0 = nil
										return nil, false
									}
									v_match = t182_item
									if !(pyTruthy((!pyEq(pyLoadLocal(v_match, "match"), "")))) {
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
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_max_match_length", "pattern_min_match_length"}}, v_name)) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matches, "matches")))) {
						panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
					}
					v_lengths = func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t184_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t185_item, t186_ok := t184_iter.next()
							if !t186_ok {
								break
							}
							v_match = t185_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil))
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyEq(v_name, "pattern_max_match_length")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lengths, "lengths")}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lengths, "lengths")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_total_gap_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_index any = pyUnbound
						_ = v_index
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil)}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t187_item, t188_ok := it0.next()
									if !t188_ok {
										it0 = nil
										return nil, false
									}
									v_index = t187_item
									return pyBinOp("-", pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyLoadLocal(v_index, "index")), "start"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1))), "end"), nil, nil)), true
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
				if pyTruthy(pyEq(v_name, "pattern_reverse_each_match")) {
					v_result = &pyList{items: []any{}}
					v_last = pyInt(0)
					t189_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t191_item, t192_ok := t189_iter.next()
						if !t192_ok {
							break
						}
						v_found = t191_item
						t193_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil})}, nil)
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))})}, nil)
							v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
						})
						if t193_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "pattern_mask_between")) {
					pyAssert(pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_limit, "limit"), nil)), func() any { return (!pyIs(pyLoadLocal(v_end_limit, "end_limit"), nil)) })), nil)
					v_result = &pyList{items: []any{}}
					v_last = pyInt(0)
					t194_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_found_matches, "found_matches"), pyInt(1)}, nil))
					for {
						t196_item, t197_ok := t194_iter.next()
						if !t197_ok {
							break
						}
						t198_unpack := pyUnpack(t196_item, 2)
						v_number = t198_unpack[0]
						v_found = t198_unpack[1]
						t199_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil})}, nil)
							if pyTruthy(func() bool {
								t200_cmp := pyLoadLocal(v_limit, "limit")
								t201_cmp := pyLoadLocal(v_number, "number")
								if !pyCompareOp("<=", t200_cmp, t201_cmp) {
									return false
								}
								t202_cmp := pyLoadLocal(v_end_limit, "end_limit")
								if !pyCompareOp("<=", t201_cmp, t202_cmp) {
									return false
								}
								return true
							}()) {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyBinOp("*", pyLoadLocal(v_mask, "mask"), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}, nil))}, nil)
							} else {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}, nil)
							}
							v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
						})
						if t199_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
				}
				pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_limit, "limit"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
				}
				t203_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(v_values, pyInt(3)), pySubscript(v_values, pyInt(4))}}, 2)
				v_left = t203_unpack[0]
				v_right = t203_unpack[1]
				pyAssert(pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_left, "left"), pyBuiltin("str")}, nil), func() any {
					return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_right, "right"), pyBuiltin("str")}, nil)
				})), nil)
				if pyTruthy(pyCompareOp(">", pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_left, "left")}, nil)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_right, "right")}, nil)), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				v_found = pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyBinOp("-", pyLoadLocal(v_limit, "limit"), pyInt(1)))
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil}), pyLoadLocal(v_left, "left")), pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)), pyLoadLocal(v_right, "right")), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil), stop: nil, step: nil}))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_first_half_matches", "pattern_second_half_matches", "pattern_even_index_matches", "pattern_odd_index_matches", "pattern_matches_longer_than", "pattern_matches_shorter_than", "pattern_upper_each_match", "pattern_lower_each_match", "pattern_sort_matches_by_length_desc", "pattern_match_length_range", "pattern_longest_gap_length", "pattern_shortest_gap_length", "pattern_average_gap_length"}}, v_name)) {
				v_found_matches = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t204_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t205_item, t206_ok := t204_iter.next()
						if !t206_ok {
							break
						}
						v_found = t205_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_first_half_matches", "pattern_second_half_matches"}}, v_name)) {
					v_middle = pyBinOp("//", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyInt(1)), pyInt(2))
					if pyTruthy(pyEq(v_name, "pattern_first_half_matches")) {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: nil, stop: pyLoadLocal(v_middle, "middle"), step: nil})})
					}
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: nil, step: nil})})
				}
				if pyTruthy(pyEq(v_name, "pattern_even_index_matches")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: nil, stop: nil, step: pyInt(2)})})
				}
				if pyTruthy(pyEq(v_name, "pattern_odd_index_matches")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: pyInt(1), stop: nil, step: pyInt(2)})})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_matches_longer_than", "pattern_matches_shorter_than"}}, v_name)) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					if pyTruthy(pyEq(v_name, "pattern_matches_longer_than")) {
						panic(pyReturnSignal{value: func() any {
							var v_match any = pyUnbound
							_ = v_match
							var items []any
							t207_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
							for {
								t208_item, t209_ok := t207_iter.next()
								if !t209_ok {
									break
								}
								v_match = t208_item
								if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_limit, "limit"))) {
									items = append(items, pyLoadLocal(v_match, "match"))
								}
							}
							return &pyList{items: items}
						}()})
					}
					panic(pyReturnSignal{value: func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t210_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t211_item, t212_ok := t210_iter.next()
							if !t212_ok {
								break
							}
							v_match = t211_item
							if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_limit, "limit"))) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_sort_matches_by_length_desc")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_matches, "matches")}, pyKwargs("key", pyBuiltin("len"), "reverse", true))})
				}
				if pyTruthy(pyEq(v_name, "pattern_match_length_range")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matches, "matches")))) {
						panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
					}
					v_lengths = func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t213_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t214_item, t215_ok := t213_iter.next()
							if !t215_ok {
								break
							}
							v_match = t214_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil))
						}
						return &pyList{items: items}
					}()
					panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lengths, "lengths")}, nil), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lengths, "lengths")}, nil))})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_longest_gap_length", "pattern_shortest_gap_length", "pattern_average_gap_length"}}, v_name)) {
					v_gaps = func() any {
						var v_index any = pyUnbound
						_ = v_index
						var items []any
						t216_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil)}, nil))
						for {
							t217_item, t218_ok := t216_iter.next()
							if !t218_ok {
								break
							}
							v_index = t217_item
							items = append(items, pyBinOp("-", pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyLoadLocal(v_index, "index")), "start"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1))), "end"), nil, nil)))
						}
						return &pyList{items: items}
					}()
					if pyTruthy((!pyTruthy(pyLoadLocal(v_gaps, "gaps")))) {
						if pyTruthy(pyEq(v_name, "pattern_average_gap_length")) {
							panic(pyReturnSignal{value: 0.0})
						}
						panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
					}
					if pyTruthy(pyEq(v_name, "pattern_longest_gap_length")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_gaps, "gaps")}, nil)})
					}
					if pyTruthy(pyEq(v_name, "pattern_shortest_gap_length")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_gaps, "gaps")}, nil)})
					}
					panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_gaps, "gaps")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_gaps, "gaps")}, nil))})
				}
				v_result = &pyList{items: []any{}}
				v_last = pyInt(0)
				t219_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
				for {
					t221_item, t222_ok := t219_iter.next()
					if !t222_ok {
						break
					}
					v_found = t221_item
					t223_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil})}, nil)
						if pyTruthy(pyEq(v_name, "pattern_upper_each_match")) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil), "upper"), nil, nil)}, nil)
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil), "lower"), nil, nil)}, nil)
						}
						v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
					})
					if t223_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})}, nil)
				v_converted = pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_converted, "converted")}, nil), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_converted, "converted")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_first_third_matches", "pattern_middle_third_matches", "pattern_last_third_matches", "pattern_drop_shortest_matches", "pattern_drop_longest_matches", "pattern_keep_shortest_matches", "pattern_keep_longest_matches", "pattern_adjacent_match_length_differences", "pattern_reverse_sort_range_matches", "pattern_count_matches_longer_than", "pattern_count_matches_shorter_than", "pattern_gap_length_range", "pattern_median_gap_length"}}, v_name)) {
				v_found_matches = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil)}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				v_matches = func() any {
					var v_found any = pyUnbound
					_ = v_found
					var items []any
					t224_iter := pyIterate(pyLoadLocal(v_found_matches, "found_matches"))
					for {
						t225_item, t226_ok := t224_iter.next()
						if !t226_ok {
							break
						}
						v_found = t225_item
						items = append(items, pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_first_third_matches", "pattern_middle_third_matches", "pattern_last_third_matches"}}, v_name)) {
					t227_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyInt(3)}, nil), 2)
					v_base = t227_unpack[0]
					v_extra = t227_unpack[1]
					v_sizes = func() any {
						var v_index any = pyUnbound
						_ = v_index
						var items []any
						t228_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3)}, nil))
						for {
							t229_item, t230_ok := t228_iter.next()
							if !t230_ok {
								break
							}
							v_index = t229_item
							items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
						}
						return &pyList{items: items}
					}()
					v_starts = &pyList{items: []any{pyInt(0), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pyBinOp("+", pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(1)))}}
					v_index = pyCall(pyAttr(&pyTuple{items: []any{"pattern_first_third_matches", "pattern_middle_third_matches", "pattern_last_third_matches"}}, "index"), []any{v_name}, nil)
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_drop_shortest_matches", "pattern_drop_longest_matches", "pattern_keep_shortest_matches", "pattern_keep_longest_matches"}}, v_name)) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_limit, "limit"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 から一致の個数（", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), 0, ""), " 個）までで書いてください")}, nil))
					}
					v_shortest = pyContains(&pyTuple{items: []any{"pattern_drop_shortest_matches", "pattern_keep_shortest_matches"}}, v_name)
					v_order = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t231_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t231_bound
						v_i := t231_bound[0]
						_ = v_i
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: &pyTuple{items: []any{pyCond(pyTruthy(pyLoadLocal(v_shortest, "shortest")), func() any {
								return pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_matches, "matches"), v_i)}, nil)
							}, func() any {
								return pyUnary("-", pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_matches, "matches"), v_i)}, nil))
							}), v_i}}})
						})
					}}))
					if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"pattern_keep_"}, nil)) {
						panic(pyReturnSignal{value: func() any {
							var v_i any = pyUnbound
							_ = v_i
							var items []any
							t232_iter := pyIterate(pySubscript(pyLoadLocal(v_order, "order"), &pySlice{start: nil, stop: pyLoadLocal(v_limit, "limit"), step: nil}))
							for {
								t233_item, t234_ok := t232_iter.next()
								if !t234_ok {
									break
								}
								v_i = t233_item
								items = append(items, pySubscript(pyLoadLocal(v_matches, "matches"), pyLoadLocal(v_i, "i")))
							}
							return &pyList{items: items}
						}()})
					}
					v_removed = pyCall(pyBuiltin("set"), []any{pySubscript(pyLoadLocal(v_order, "order"), &pySlice{start: nil, stop: pyLoadLocal(v_limit, "limit"), step: nil})}, nil)
					panic(pyReturnSignal{value: func() any {
						var v_i any = pyUnbound
						_ = v_i
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t235_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_matches, "matches")}, nil))
						for {
							t236_item, t237_ok := t235_iter.next()
							if !t237_ok {
								break
							}
							t238_unpack := pyUnpack(t236_item, 2)
							v_i = t238_unpack[0]
							v_match = t238_unpack[1]
							if pyTruthy((!pyContains(pyLoadLocal(v_removed, "removed"), pyLoadLocal(v_i, "i")))) {
								items = append(items, pyLoadLocal(v_match, "match"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_adjacent_match_length_differences")) {
					v_lengths = func() any {
						var v_match any = pyUnbound
						_ = v_match
						var items []any
						t239_iter := pyIterate(pyLoadLocal(v_matches, "matches"))
						for {
							t240_item, t241_ok := t239_iter.next()
							if !t241_ok {
								break
							}
							v_match = t240_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil))
						}
						return &pyList{items: items}
					}()
					panic(pyReturnSignal{value: func() any {
						var v_index any = pyUnbound
						_ = v_index
						var items []any
						t242_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lengths, "lengths")}, nil), pyInt(1))}, nil))
						for {
							t243_item, t244_ok := t242_iter.next()
							if !t244_ok {
								break
							}
							v_index = t243_item
							items = append(items, pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pySubscript(pyLoadLocal(v_lengths, "lengths"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), pySubscript(pyLoadLocal(v_lengths, "lengths"), pyLoadLocal(v_index, "index")))}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "pattern_reverse_sort_range_matches")) {
					pyAssert(pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_limit, "limit"), nil)), func() any { return (!pyIs(pyLoadLocal(v_end_limit, "end_limit"), nil)) })), nil)
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end_limit, "end_limit"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end_limit, "end_limit"), 0, ""), " は範囲外です（一致は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), 0, ""), " 件です）")}, nil))
					}
					v_changed = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_matches, "matches")}, nil)
					pySetItem(pyLoadLocal(v_changed, "changed"), &pySlice{start: pyLoadLocal(v_limit, "limit"), stop: pyLoadLocal(v_end_limit, "end_limit"), step: nil}, pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_matches, "matches"), &pySlice{start: pyLoadLocal(v_limit, "limit"), stop: pyLoadLocal(v_end_limit, "end_limit"), step: nil})}, pyKwargs("reverse", true)))
					panic(pyReturnSignal{value: pyLoadLocal(v_changed, "changed")})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_count_matches_longer_than", "pattern_count_matches_shorter_than"}}, v_name)) {
					pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_limit, "limit"), nil))), nil)
					if pyTruthy(pyEq(v_name, "pattern_count_matches_longer_than")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
							var v_match any = pyUnbound
							_ = v_match
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t245_item, t246_ok := it0.next()
										if !t246_ok {
											it0 = nil
											return nil, false
										}
										v_match = t245_item
										if !(pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_limit, "limit")))) {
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
						var v_match any = pyUnbound
						_ = v_match
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_matches, "matches"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t247_item, t248_ok := it0.next()
									if !t248_ok {
										it0 = nil
										return nil, false
									}
									v_match = t247_item
									if !(pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_match, "match")}, nil), pyLoadLocal(v_limit, "limit")))) {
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
				v_gaps = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t249_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found_matches, "found_matches")}, nil)}, nil))
					for {
						t250_item, t251_ok := t249_iter.next()
						if !t251_ok {
							break
						}
						v_index = t250_item
						items = append(items, pyBinOp("-", pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyLoadLocal(v_index, "index")), "start"), nil, nil), pyCall(pyAttr(pySubscript(pyLoadLocal(v_found_matches, "found_matches"), pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1))), "end"), nil, nil)))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "pattern_gap_length_range")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_gaps, "gaps")))) {
						panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
					}
					panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_gaps, "gaps")}, nil), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_gaps, "gaps")}, nil))})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_gaps, "gaps")))) {
					panic(pyReturnSignal{value: 0.0})
				}
				v_ordered = pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_gaps, "gaps")}, nil)
				v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyInt(2))
				if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyInt(2))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("float"), []any{pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_middle, "middle"))}, nil)})
				}
				panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{&pyList{items: []any{pySubscript(pyLoadLocal(v_ordered, "ordered"), pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_middle, "middle"))}}}, nil), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "pattern_named_groups")) {
				v_found = pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)) {
					panic(pyReturnSignal{value: pyDictLiteral()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t252_iter := pyIterate(pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "groupdict"), nil, nil), "items"), nil, nil))
					for {
						t253_item, t254_ok := t252_iter.next()
						if !t254_ok {
							break
						}
						t255_unpack := pyUnpack(t253_item, 2)
						v_key = t255_unpack[0]
						v_value = t255_unpack[1]
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyCond(pyTruthy(pyIs(pyLoadLocal(v_value, "value"), nil)), func() any { return "" }, func() any { return pyLoadLocal(v_value, "value") }))
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "pattern_group")) {
				v_group_number = pyCall(pyAttr(v_self, "_pattern_group_number"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_group_value, "group_value"), v_name, v_line}, nil)
				v_found = pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_text, "text")}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)) {
					panic(pyReturnSignal{value: ""})
				}
				panic(pyReturnSignal{value: pyOr(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), []any{pyLoadLocal(v_group_number, "group_number")}, nil), func() any { return "" })})
			}
			if pyTruthy(pyEq(v_name, "pattern_lines_matching")) {
				v_result = func() any {
					var v_line_text any = pyUnbound
					_ = v_line_text
					var items []any
					t256_iter := pyIterate(pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil))
					for {
						t257_item, t258_ok := t256_iter.next()
						if !t258_ok {
							break
						}
						v_line_text = t257_item
						if pyTruthy((!pyIs(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "search"), []any{pyLoadLocal(v_line_text, "line_text")}, nil), nil))) {
							items = append(items, pyLoadLocal(v_line_text, "line_text"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "pattern_split_keep")) {
				v_result = &pyList{items: []any{}}
				v_last = pyInt(0)
				t259_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
				for {
					t261_item, t262_ok := t259_iter.next()
					if !t262_ok {
						break
					}
					v_found = t261_item
					t263_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil})}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}, nil)
						v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
						if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
						}
					})
					if t263_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_split", "pattern_split_limit"}}, v_name)) {
				v_result = &pyList{items: []any{}}
				v_last = pyInt(0)
				t264_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
				for {
					t266_item, t267_ok := t264_iter.next()
					if !t267_ok {
						break
					}
					v_found = t266_item
					t268_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_limit, "limit"), nil)), func() any {
							return pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyBinOp("-", pyLoadLocal(v_limit, "limit"), pyInt(1)))
						})) {
							panic(pyBreakSignal{})
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil})}, nil)
						v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
					})
					if t268_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})}, nil)
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT"), 0, ""), " 件までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pattern_remove_first", "pattern_remove_last"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pattern_replace"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_text, "text"), "", v_name, v_line, pyCond(pyTruthy(pyEq(v_name, "pattern_remove_first")), func() any { return pyInt(1) }, func() any { return nil })}, pyKwargs("last", pyEq(v_name, "pattern_remove_last")))})
			}
			if pyTruthy(pyEq(v_name, "pattern_wrap_matches")) {
				t269_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(v_values, pyInt(2)), pySubscript(v_values, pyInt(3))}}, 2)
				v_left = t269_unpack[0]
				v_right = t269_unpack[1]
				pyAssert(pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_left, "left"), pyBuiltin("str")}, nil), func() any {
					return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_right, "right"), pyBuiltin("str")}, nil)
				})), nil)
				v_result = &pyList{items: []any{}}
				v_total = pyInt(0)
				v_last = pyInt(0)
				t270_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
				for {
					t272_item, t273_ok := t270_iter.next()
					if !t273_ok {
						break
					}
					v_found = t272_item
					t274_code := pyRunLoopBody(func() {
						v_chunk = pyBinOp("+", pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil}), pyLoadLocal(v_left, "left")), pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)), pyLoadLocal(v_right, "right"))
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_chunk, "chunk")}, nil))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_chunk, "chunk")}, nil)
						v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
					})
					if t274_code == 1 {
						break
					}
				}
				v_tail = pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})
				if pyTruthy(pyCompareOp(">", pyBinOp("+", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_tail, "tail")}, nil)), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_tail, "tail")}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "pattern_remove")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pattern_replace"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_text, "text"), "", v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "pattern_mask")) {
				v_result = &pyList{items: []any{}}
				v_last = pyInt(0)
				t275_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_pattern, "pattern"), "finditer"), []any{pyLoadLocal(v_text, "text")}, nil))
				for {
					t277_item, t278_ok := t275_iter.next()
					if !t278_ok {
						break
					}
					v_found = t277_item
					t279_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil})}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyBinOp("*", pyLoadLocal(v_mask, "mask"), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil)}, nil))}, nil)
						v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
					})
					if t279_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
			}
			pyAssert(pyTruthy((!pyIs(pyLoadLocal(v_replacement, "replacement"), nil))), nil)
			if pyTruthy(pyEq(v_name, "pattern_replace_group")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pattern_replace_group"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_text, "text"), pyLoadLocal(v_group_value, "group_value"), pyLoadLocal(v_replacement, "replacement"), v_name, v_line}, nil)})
			}
			v_times = nil
			if pyTruthy(pyEq(v_name, "pattern_replace_first")) {
				v_times = pyInt(1)
			} else {
				if pyTruthy(pyEq(v_name, "pattern_replace_times")) {
					v_times = pyLoadLocal(v_limit, "limit")
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pattern_replace"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_text, "text"), pyLoadLocal(v_replacement, "replacement"), v_name, v_line, pyLoadLocal(v_times, "times")}, pyKwargs("last", pyEq(v_name, "pattern_replace_last"), "nth", pyCond(pyTruthy(pyEq(v_name, "pattern_replace_nth")), func() any { return pyLoadLocal(v_limit, "limit") }, func() any { return nil })))})
		})
	}}, "_pattern_limit": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t280_bound := pyBind("_pattern_limit", []string{"name", "value", "label", "minimum", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t280_bound
		v_name := t280_bound[0]
		v_value := t280_bound[1]
		v_label := t280_bound[2]
		v_minimum := t280_bound[3]
		v_line := t280_bound[4]
		_ = v_label
		_ = v_line
		_ = v_minimum
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_pattern__is_number, "_is_number"), []any{v_value}, nil))), func() any {
				return pyOr(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_value, "is_integer"), nil, nil))) }), func() any { return pyCompareOp("<", v_value, v_minimum) })
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_label, 0, ""), "は", pyFStrValue(v_minimum, 0, ""), " 以上の整数で書いてください")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{v_value}, nil)})
		})
	}}, "_check_pattern_group_shape": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t281_bound := pyBind("_check_pattern_group_shape", []string{"name", "value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t281_bound
		v_name := t281_bound[0]
		v_value := t281_bound[1]
		v_line := t281_bound[2]
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)) {
				if pyTruthy(v_value) {
					panic(pyReturnSignal{value: nil})
				}
			} else {
				if pyTruthy(pyAnd(pyCall(pyLoadGlobal(asl__evaluator_pattern__is_number, "_is_number"), []any{v_value}, nil), func() any {
					return pyAnd(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil))), func() any { return pyCall(pyAttr(v_value, "is_integer"), nil, nil) }), func() any { return pyCompareOp(">=", v_value, pyInt(0)) })
				})) {
					panic(pyReturnSignal{value: nil})
				}
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のグループは 0 以上の整数か名前で書いてください")}, nil))
		})
	}}, "_pattern_group_number": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t282_bound := pyBind("_pattern_group_number", []string{"pattern", "value", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t282_bound
		v_pattern := t282_bound[0]
		v_value := t282_bound[1]
		v_name := t282_bound[2]
		v_line := t282_bound[3]
		_ = v_line
		_ = v_name
		_ = v_pattern
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)) {
				if pyTruthy(pyContains(pyAttr(v_pattern, "groupindex"), v_value)) {
					panic(pyReturnSignal{value: pySubscript(pyAttr(v_pattern, "groupindex"), v_value)})
				}
			} else {
				if pyTruthy(pyAnd(pyCall(pyLoadGlobal(asl__evaluator_pattern__is_number, "_is_number"), []any{v_value}, nil), func() any {
					return pyCompareOp("<=", pyCall(pyBuiltin("int"), []any{v_value}, nil), pyAttr(v_pattern, "groups"))
				})) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{v_value}, nil)})
				}
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に対応するグループがありません")}, nil))
		})
	}}, "_compile_pattern": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t283_bound := pyBind("_compile_pattern", []string{"name", "value", "flag_values", "line", "end_anchor"}, []any{false}, []string{}, []any{}, args, kwargs)
		_ = t283_bound
		v_name := t283_bound[0]
		v_value := t283_bound[1]
		v_flag_values := t283_bound[2]
		v_line := t283_bound[3]
		v_end_anchor := t283_bound[4]
		var v_char any = pyUnbound
		var v_compiled any = pyUnbound
		var v_error any = pyUnbound
		var v_flag_text any = pyUnbound
		var v_flags any = pyUnbound
		var v_known any = pyUnbound
		var v_position any = pyUnbound
		_ = v_char
		_ = v_compiled
		_ = v_end_anchor
		_ = v_error
		_ = v_flag_text
		_ = v_flag_values
		_ = v_flags
		_ = v_known
		_ = v_line
		_ = v_name
		_ = v_position
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンは文字列で書いてください")}, nil))
			}
			if pyTruthy((!pyTruthy(v_value))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンは空にできません")}, nil))
			}
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_value}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_LIMIT, "_PATTERN_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンは ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_LIMIT, "_PATTERN_LIMIT"), 0, ""), " 文字までです")}, nil))
			}
			v_flags = pyInt(0)
			if pyTruthy(v_flag_values) {
				v_flag_text = pySubscript(v_flag_values, pyInt(0))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_flag_text, "flag_text"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の指定は文字列で書いてください")}, nil))
				}
				v_known = pyDictLiteral("i", pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "IGNORECASE"), "m", pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "MULTILINE"), "s", pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "DOTALL"))
				t284_iter := pyIterate(pyLoadLocal(v_flag_text, "flag_text"))
				for {
					t286_item, t287_ok := t284_iter.next()
					if !t287_ok {
						break
					}
					v_char = t286_item
					t288_code := pyRunLoopBody(func() {
						if pyTruthy((!pyContains(pyLoadLocal(v_known, "known"), pyLoadLocal(v_char, "char")))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の指定 '", pyFStrValue(pyLoadLocal(v_char, "char"), 0, ""), "' は使えません（i / m / s だけです）")}, nil))
						}
						if pyTruthy(pyBinOp("&", pyLoadLocal(v_flags, "flags"), pySubscript(pyLoadLocal(v_known, "known"), pyLoadLocal(v_char, "char")))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の指定 '", pyFStrValue(pyLoadLocal(v_char, "char"), 0, ""), "' が重なっています")}, nil))
						}
						v_flags = pyAugAssign("|", pyLoadLocal(v_flags, "flags"), pySubscript(pyLoadLocal(v_known, "known"), pyLoadLocal(v_char, "char")))
					})
					if t288_code == 1 {
						break
					}
				}
			}
			_ = pyCall(pyAttr(v_self, "_check_pattern_weight"), []any{v_value, v_name, v_line}, nil)
			func() {
				defer func() {
					t290_exc := recover()
					if t290_exc == nil {
						return
					}
					if pyExcMatches(t290_exc, pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "error")) {
						pyCurrentExc = append(pyCurrentExc, t290_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t290_exc
						defer func() {
							v_error = pyUnbound
						}()
						v_position = pyBinOp("+", pyOr(pyAttr(pyLoadLocal(v_error, "error"), "pos"), func() any { return pyInt(0) }), pyInt(1))
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンが正しくありません（パターンの ", pyFStrValue(pyLoadLocal(v_position, "position"), 0, ""), " 文字目付近: ", pyFStrValue(pyAttr(pyLoadLocal(v_error, "error"), "msg"), 0, ""), "）")}, nil))
						return
					}
					panic(t290_exc)
				}()
				v_compiled = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "compile"), []any{v_value, pyLoadLocal(v_flags, "flags")}, nil)
			}()
			if pyTruthy((!pyTruthy(v_end_anchor))) {
				panic(pyReturnSignal{value: pyLoadLocal(v_compiled, "compiled")})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "compile"), []any{pyCall(pyAttr(v_self, "_end_anchored_pattern"), []any{v_value}, nil), pyLoadLocal(v_flags, "flags")}, nil)})
		})
	}}, "_end_anchored_pattern": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t291_bound := pyBind("_end_anchored_pattern", []string{"value"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t291_bound
		v_value := t291_bound[0]
		var v_char any = pyUnbound
		var v_end any = pyUnbound
		var v_flag_chars any = pyUnbound
		var v_found any = pyUnbound
		var v_prefix any = pyUnbound
		var v_rest any = pyUnbound
		_ = v_char
		_ = v_end
		_ = v_flag_chars
		_ = v_found
		_ = v_prefix
		_ = v_rest
		_ = v_value
		return pyRunFunc(func() {
			v_prefix = ""
			v_rest = v_value
			for pyTruthy(pyCall(pyAttr(pyLoadLocal(v_rest, "rest"), "startswith"), []any{"(?#"}, nil)) {
				t293_code := pyRunLoopBody(func() {
					v_end = pyCall(pyAttr(pyLoadLocal(v_rest, "rest"), "find"), []any{")"}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_end, "end"), pyUnary("-", pyInt(1)))) {
						panic(pyBreakSignal{})
					}
					v_prefix = pyAugAssign("+", pyLoadLocal(v_prefix, "prefix"), pySubscript(pyLoadLocal(v_rest, "rest"), &pySlice{start: nil, stop: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), step: nil}))
					v_rest = pySubscript(pyLoadLocal(v_rest, "rest"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), stop: nil, step: nil})
				})
				if t293_code == 1 {
					break
				}
			}
			v_flag_chars = &pyList{items: []any{}}
			for pyTruthy(true) {
				t295_code := pyRunLoopBody(func() {
					v_found = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "match"), []any{"\\(\\?([aiLmsux]+)\\)", pyLoadLocal(v_rest, "rest")}, nil)
					if pyTruthy(pyIs(pyLoadLocal(v_found, "found"), nil)) {
						panic(pyBreakSignal{})
					}
					t296_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), []any{pyInt(1)}, nil))
					for {
						t298_item, t299_ok := t296_iter.next()
						if !t299_ok {
							break
						}
						v_char = t298_item
						t300_code := pyRunLoopBody(func() {
							if pyTruthy((!pyContains(pyLoadLocal(v_flag_chars, "flag_chars"), pyLoadLocal(v_char, "char")))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_flag_chars, "flag_chars"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
							}
						})
						if t300_code == 1 {
							break
						}
					}
					v_rest = pySubscript(pyLoadLocal(v_rest, "rest"), &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil), stop: nil, step: nil})
				})
				if t295_code == 1 {
					break
				}
			}
			if pyTruthy(pyLoadLocal(v_flag_chars, "flag_chars")) {
				v_rest = pyFStr("(?", pyFStrValue(pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_flag_chars, "flag_chars")}, nil), 0, ""), ":", pyFStrValue(pyLoadLocal(v_rest, "rest"), 0, ""), ")")
			}
			panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyLoadLocal(v_prefix, "prefix"), 0, ""), "(?:", pyFStrValue(pyLoadLocal(v_rest, "rest"), 0, ""), ")\\Z")})
		})
	}}, "_check_pattern_weight": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t301_bound := pyBind("_check_pattern_weight", []string{"pattern", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t301_bound
		v_pattern := t301_bound[0]
		v_name := t301_bound[1]
		v_line := t301_bound[2]
		var v_bound any = pyUnbound
		var v_bounds any = pyUnbound
		var v_char any = pyUnbound
		var v_closed any = pyUnbound
		var v_following any = pyUnbound
		var v_last_group any = pyUnbound
		var v_opened any = pyUnbound
		var v_position any = pyUnbound
		var v_quantified any = pyUnbound
		var v_repeats any = pyUnbound
		var v_stack any = pyUnbound
		var v_upper any = pyUnbound
		_ = v_bound
		_ = v_bounds
		_ = v_char
		_ = v_closed
		_ = v_cls
		_ = v_following
		_ = v_last_group
		_ = v_line
		_ = v_name
		_ = v_opened
		_ = v_pattern
		_ = v_position
		_ = v_quantified
		_ = v_repeats
		_ = v_stack
		_ = v_upper
		return pyRunFunc(func() {
			v_stack = &pyList{items: []any{&pyList{items: []any{false, false}}}}
			v_last_group = nil
			v_quantified = false
			v_position = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{v_pattern}, nil))) {
				t303_code := pyRunLoopBody(func() {
					v_char = pySubscript(v_pattern, pyLoadLocal(v_position, "position"))
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "\\")) {
						v_following = pySubscript(v_pattern, &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(2)), step: nil})
						if pyTruthy(pyAnd(pyLoadLocal(v_following, "following"), func() any { return pyContains("123456789", pyLoadLocal(v_following, "following")) })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンでは後方参照（\\1 など）は使えません")}, nil))
						}
						v_last_group = nil
						v_quantified = false
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(2))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "[")) {
						v_position = pyCall(pyAttr(v_cls, "_skip_character_class"), []any{v_pattern, pyLoadLocal(v_position, "position")}, nil)
						v_last_group = nil
						v_quantified = false
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "(")) {
						t304_unpack := pyUnpack(pyCall(pyAttr(v_cls, "_pattern_group_open"), []any{v_pattern, pyLoadLocal(v_position, "position"), v_name, v_line}, nil), 2)
						v_position = t304_unpack[0]
						v_opened = t304_unpack[1]
						if pyTruthy(pyLoadLocal(v_opened, "opened")) {
							_ = pyCall(pyAttr(pyLoadLocal(v_stack, "stack"), "append"), []any{&pyList{items: []any{false, false}}}, nil)
						}
						v_last_group = nil
						v_quantified = false
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), ")")) {
						v_closed = pyCond(pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stack, "stack")}, nil), pyInt(1))), func() any { return pyCall(pyAttr(pyLoadLocal(v_stack, "stack"), "pop"), nil, nil) }, func() any { return &pyList{items: []any{false, false}} })
						pySetItem(pySubscript(pyLoadLocal(v_stack, "stack"), pyUnary("-", pyInt(1))), pyInt(0), pyOr(pySubscript(pySubscript(pyLoadLocal(v_stack, "stack"), pyUnary("-", pyInt(1))), pyInt(0)), func() any { return pySubscript(pyLoadLocal(v_closed, "closed"), pyInt(0)) }))
						pySetItem(pySubscript(pyLoadLocal(v_stack, "stack"), pyUnary("-", pyInt(1))), pyInt(1), pyOr(pySubscript(pySubscript(pyLoadLocal(v_stack, "stack"), pyUnary("-", pyInt(1))), pyInt(1)), func() any { return pySubscript(pyLoadLocal(v_closed, "closed"), pyInt(1)) }))
						v_last_group = pyLoadLocal(v_closed, "closed")
						v_quantified = false
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "|")) {
						pySetItem(pySubscript(pyLoadLocal(v_stack, "stack"), pyUnary("-", pyInt(1))), pyInt(1), true)
						v_last_group = nil
						v_quantified = false
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyContains("*+?", pyLoadLocal(v_char, "char"))) {
						if pyTruthy(pyAnd(pyLoadLocal(v_quantified, "quantified"), func() any { return pyContains("+?", pyLoadLocal(v_char, "char")) })) {
							v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyContains("*+", pyLoadLocal(v_char, "char"))) {
							_ = pyCall(pyAttr(v_cls, "_check_quantified_group"), []any{pyLoadLocal(v_last_group, "last_group"), v_name, v_line}, nil)
						}
						pySetItem(pySubscript(pyLoadLocal(v_stack, "stack"), pyUnary("-", pyInt(1))), pyInt(0), true)
						v_quantified = true
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "{")) {
						v_bounds = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "match"), []any{"\\{([0-9]*)(?:,([0-9]*))?\\}", pySubscript(v_pattern, &pySlice{start: pyLoadLocal(v_position, "position"), stop: nil, step: nil})}, nil)
						if pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_bounds, "bounds"), nil)), func() any {
							return pyOr(pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "group"), []any{pyInt(1)}, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "group"), []any{pyInt(2)}, nil) })
						})) {
							t305_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "groups"), nil, nil))
							for {
								t307_item, t308_ok := t305_iter.next()
								if !t308_ok {
									break
								}
								v_bound = t307_item
								t309_code := pyRunLoopBody(func() {
									if pyTruthy(pyAnd(pyLoadLocal(v_bound, "bound"), func() any {
										return pyCompareOp(">", pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_bound, "bound")}, nil), pyLoadGlobal(asl__evaluator_pattern__PATTERN_REPEAT_LIMIT, "_PATTERN_REPEAT_LIMIT"))
									})) {
										pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンの繰り返し回数は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__PATTERN_REPEAT_LIMIT, "_PATTERN_REPEAT_LIMIT"), 0, ""), " までです")}, nil))
									}
								})
								if t309_code == 1 {
									break
								}
							}
							v_upper = pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "group"), []any{pyInt(2)}, nil)
							if pyTruthy(pyContains(pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "group"), []any{pyInt(0)}, nil), ",")) {
								v_repeats = pyCond(pyTruthy(pyLoadLocal(v_upper, "upper")), func() any { return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_upper, "upper")}, nil) }, func() any { return nil })
							} else {
								v_repeats = pyCall(pyBuiltin("int"), []any{pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "group"), []any{pyInt(1)}, nil)}, nil)
							}
							if pyTruthy(pyOr(pyIs(pyLoadLocal(v_repeats, "repeats"), nil), func() any { return pyCompareOp(">", pyLoadLocal(v_repeats, "repeats"), pyInt(1)) })) {
								_ = pyCall(pyAttr(v_cls, "_check_quantified_group"), []any{pyLoadLocal(v_last_group, "last_group"), v_name, v_line}, nil)
							}
							pySetItem(pySubscript(pyLoadLocal(v_stack, "stack"), pyUnary("-", pyInt(1))), pyInt(0), true)
							v_quantified = true
							v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "end"), nil, nil))
							panic(pyContinueSignal{})
						}
					}
					v_last_group = nil
					v_quantified = false
					v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
				})
				if t303_code == 1 {
					break
				}
			}
		})
	}}, "_check_quantified_group": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t310_bound := pyBind("_check_quantified_group", []string{"group", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t310_bound
		v_group := t310_bound[0]
		v_name := t310_bound[1]
		v_line := t310_bound[2]
		_ = v_group
		_ = v_line
		_ = v_name
		return pyRunFunc(func() {
			if pyTruthy(pyAnd((!pyIs(v_group, nil)), func() any {
				return pyOr(pySubscript(v_group, pyInt(0)), func() any { return pySubscript(v_group, pyInt(1)) })
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンは重すぎるため使えません（2 回以上繰り返すグループの中に繰り返しや | は書けません）")}, nil))
			}
		})
	}}, "_skip_character_class": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t311_bound := pyBind("_skip_character_class", []string{"pattern", "position"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t311_bound
		v_pattern := t311_bound[0]
		v_position := t311_bound[1]
		_ = v_pattern
		_ = v_position
		return pyRunFunc(func() {
			v_position = pyAugAssign("+", v_position, pyInt(1))
			if pyTruthy(pyEq(pySubscript(v_pattern, &pySlice{start: v_position, stop: pyBinOp("+", v_position, pyInt(1)), step: nil}), "^")) {
				v_position = pyAugAssign("+", v_position, pyInt(1))
			}
			if pyTruthy(pyEq(pySubscript(v_pattern, &pySlice{start: v_position, stop: pyBinOp("+", v_position, pyInt(1)), step: nil}), "]")) {
				v_position = pyAugAssign("+", v_position, pyInt(1))
			}
			for pyTruthy(pyCompareOp("<", v_position, pyCall(pyBuiltin("len"), []any{v_pattern}, nil))) {
				t313_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(pySubscript(v_pattern, v_position), "\\")) {
						v_position = pyAugAssign("+", v_position, pyInt(2))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pySubscript(v_pattern, v_position), "]")) {
						panic(pyReturnSignal{value: pyBinOp("+", v_position, pyInt(1))})
					}
					v_position = pyAugAssign("+", v_position, pyInt(1))
				})
				if t313_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: v_position})
		})
	}}, "_pattern_group_open": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t314_bound := pyBind("_pattern_group_open", []string{"pattern", "position", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t314_bound
		v_pattern := t314_bound[0]
		v_position := t314_bound[1]
		v_name := t314_bound[2]
		v_line := t314_bound[3]
		var v_end any = pyUnbound
		var v_flags_only any = pyUnbound
		var v_label any = pyUnbound
		var v_prefix any = pyUnbound
		var v_rest any = pyUnbound
		var v_scoped any = pyUnbound
		_ = v_end
		_ = v_flags_only
		_ = v_label
		_ = v_line
		_ = v_name
		_ = v_pattern
		_ = v_position
		_ = v_prefix
		_ = v_rest
		_ = v_scoped
		return pyRunFunc(func() {
			v_rest = pySubscript(v_pattern, &pySlice{start: v_position, stop: nil, step: nil})
			t315_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{"(?=", "先読み（(?=...)）"}}, &pyTuple{items: []any{"(?!", "先読み（(?!...)）"}}, &pyTuple{items: []any{"(?<=", "後読み（(?<=...)）"}}, &pyTuple{items: []any{"(?<!", "後読み（(?<!...)）"}}, &pyTuple{items: []any{"(?P=", "後方参照（(?P=...)）"}}, &pyTuple{items: []any{"(?(", "条件分岐（(?(...)...)）"}}}})
			for {
				t317_item, t318_ok := t315_iter.next()
				if !t318_ok {
					break
				}
				t319_unpack := pyUnpack(t317_item, 2)
				v_prefix = t319_unpack[0]
				v_label = t319_unpack[1]
				t320_code := pyRunLoopBody(func() {
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_rest, "rest"), "startswith"), []any{pyLoadLocal(v_prefix, "prefix")}, nil)) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパターンでは", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は使えません")}, nil))
					}
				})
				if t320_code == 1 {
					break
				}
			}
			if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_rest, "rest"), "startswith"), []any{"(?#"}, nil)) {
				v_end = pyCall(pyAttr(v_pattern, "find"), []any{")", v_position}, nil)
				panic(pyReturnSignal{value: &pyTuple{items: []any{pyCond(pyTruthy(pyEq(pyLoadLocal(v_end, "end"), pyUnary("-", pyInt(1)))), func() any { return pyCall(pyBuiltin("len"), []any{v_pattern}, nil) }, func() any { return pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)) }), false}}})
			}
			v_flags_only = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "match"), []any{"\\(\\?[aiLmsux-]+\\)", pyLoadLocal(v_rest, "rest")}, nil)
			if pyTruthy((!pyIs(pyLoadLocal(v_flags_only, "flags_only"), nil))) {
				panic(pyReturnSignal{value: &pyTuple{items: []any{pyBinOp("+", v_position, pyCall(pyAttr(pyLoadLocal(v_flags_only, "flags_only"), "end"), nil, nil)), false}}})
			}
			t321_iter := pyIterate(&pyTuple{items: []any{"(?:", "(?>", "(?P<", "(?<"}})
			for {
				t323_item, t324_ok := t321_iter.next()
				if !t324_ok {
					break
				}
				v_prefix = t323_item
				t325_code := pyRunLoopBody(func() {
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_rest, "rest"), "startswith"), []any{pyLoadLocal(v_prefix, "prefix")}, nil)) {
						if pyTruthy(pyContains(&pyTuple{items: []any{"(?P<", "(?<"}}, pyLoadLocal(v_prefix, "prefix"))) {
							v_end = pyCall(pyAttr(v_pattern, "find"), []any{">", v_position}, nil)
							if pyTruthy(pyEq(pyLoadLocal(v_end, "end"), pyUnary("-", pyInt(1)))) {
								panic(pyReturnSignal{value: &pyTuple{items: []any{pyCall(pyBuiltin("len"), []any{v_pattern}, nil), true}}})
							}
							panic(pyReturnSignal{value: &pyTuple{items: []any{pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), true}}})
						}
						panic(pyReturnSignal{value: &pyTuple{items: []any{pyBinOp("+", v_position, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_prefix, "prefix")}, nil)), true}}})
					}
				})
				if t325_code == 1 {
					break
				}
			}
			v_scoped = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_pattern_re, "re"), "match"), []any{"\\(\\?[aiLmsux-]+:", pyLoadLocal(v_rest, "rest")}, nil)
			if pyTruthy((!pyIs(pyLoadLocal(v_scoped, "scoped"), nil))) {
				panic(pyReturnSignal{value: &pyTuple{items: []any{pyBinOp("+", v_position, pyCall(pyAttr(pyLoadLocal(v_scoped, "scoped"), "end"), nil, nil)), true}}})
			}
			panic(pyReturnSignal{value: &pyTuple{items: []any{pyBinOp("+", v_position, pyInt(1)), true}}})
		})
	}}, "_pattern_replace": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t326_bound := pyBind("_pattern_replace", []string{"pattern", "text", "replacement", "name", "line", "times", "last", "nth", "range_start", "range_end"}, []any{nil, false, nil, nil, nil}, []string{}, []any{}, args, kwargs)
		_ = t326_bound
		v_pattern := t326_bound[0]
		v_text := t326_bound[1]
		v_replacement := t326_bound[2]
		v_name := t326_bound[3]
		v_line := t326_bound[4]
		v_times := t326_bound[5]
		v_last := t326_bound[6]
		v_nth := t326_bound[7]
		v_range_start := t326_bound[8]
		v_range_end := t326_bound[9]
		var v_chunk any = pyUnbound
		var v_done any = pyUnbound
		var v_found any = pyUnbound
		var v_found_last any = pyUnbound
		var v_pieces any = pyUnbound
		var v_result any = pyUnbound
		var v_result_text any = pyUnbound
		var v_selected any = pyUnbound
		var v_tail any = pyUnbound
		var v_total any = pyUnbound
		_ = v_chunk
		_ = v_done
		_ = v_found
		_ = v_found_last
		_ = v_last
		_ = v_line
		_ = v_name
		_ = v_nth
		_ = v_pattern
		_ = v_pieces
		_ = v_range_end
		_ = v_range_start
		_ = v_replacement
		_ = v_result
		_ = v_result_text
		_ = v_selected
		_ = v_self
		_ = v_tail
		_ = v_text
		_ = v_times
		_ = v_total
		return pyRunFunc(func() {
			v_pieces = pyCall(pyAttr(v_self, "_replacement_pieces"), []any{v_pattern, v_replacement, v_name, v_line}, nil)
			if pyTruthy(v_last) {
				v_found_last = nil
				t327_iter := pyIterate(pyCall(pyAttr(v_pattern, "finditer"), []any{v_text}, nil))
				for {
					t329_item, t330_ok := t327_iter.next()
					if !t330_ok {
						break
					}
					v_found = t329_item
					t331_code := pyRunLoopBody(func() {
						v_found_last = pyLoadLocal(v_found, "found")
					})
					if t331_code == 1 {
						break
					}
				}
				if pyTruthy(pyIs(pyLoadLocal(v_found_last, "found_last"), nil)) {
					panic(pyReturnSignal{value: v_text})
				}
				v_result_text = pyBinOp("+", pyBinOp("+", pySubscript(v_text, &pySlice{start: nil, stop: pyCall(pyAttr(pyLoadLocal(v_found_last, "found_last"), "start"), nil, nil), step: nil}), pyCall(pyAttr(v_self, "_expanded_replacement"), []any{pyLoadLocal(v_found_last, "found_last"), pyLoadLocal(v_pieces, "pieces")}, nil)), pySubscript(v_text, &pySlice{start: pyCall(pyAttr(pyLoadLocal(v_found_last, "found_last"), "end"), nil, nil), stop: nil, step: nil}))
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_result_text, "result_text")}, nil), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result_text, "result_text")})
			}
			v_result = &pyList{items: []any{}}
			v_total = pyInt(0)
			v_last = pyInt(0)
			v_done = pyInt(0)
			t332_iter := pyIterate(pyCall(pyAttr(v_pattern, "finditer"), []any{v_text}, nil))
			for {
				t334_item, t335_ok := t332_iter.next()
				if !t335_ok {
					break
				}
				v_found = t334_item
				t336_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd((!pyIs(v_times, nil)), func() any { return pyCompareOp(">=", pyLoadLocal(v_done, "done"), v_times) })) {
						panic(pyBreakSignal{})
					}
					v_done = pyAugAssign("+", pyLoadLocal(v_done, "done"), pyInt(1))
					v_selected = true
					if pyTruthy(pyAnd((!pyIs(v_nth, nil)), func() any { return (!pyEq(pyLoadLocal(v_done, "done"), v_nth)) })) {
						v_selected = false
					}
					if pyTruthy(pyAnd((!pyIs(v_range_start, nil)), func() any {
						return (!pyTruthy(func() bool {
							t337_cmp := v_range_start
							t338_cmp := pyLoadLocal(v_done, "done")
							if !pyCompareOp("<=", t337_cmp, t338_cmp) {
								return false
							}
							t339_cmp := pyOr(v_range_end, func() any { return pyLoadLocal(v_done, "done") })
							if !pyCompareOp("<=", t338_cmp, t339_cmp) {
								return false
							}
							return true
						}()))
					})) {
						v_selected = false
					}
					v_chunk = pyBinOp("+", pySubscript(v_text, &pySlice{start: v_last, stop: pyCall(pyAttr(pyLoadLocal(v_found, "found"), "start"), nil, nil), step: nil}), pyCond(pyTruthy(pyLoadLocal(v_selected, "selected")), func() any {
						return pyCall(pyAttr(v_self, "_expanded_replacement"), []any{pyLoadLocal(v_found, "found"), pyLoadLocal(v_pieces, "pieces")}, nil)
					}, func() any { return pyCall(pyAttr(pyLoadLocal(v_found, "found"), "group"), nil, nil) }))
					v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_chunk, "chunk")}, nil))
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_chunk, "chunk")}, nil)
					v_last = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "end"), nil, nil)
				})
				if t336_code == 1 {
					break
				}
			}
			v_tail = pySubscript(v_text, &pySlice{start: v_last, stop: nil, step: nil})
			if pyTruthy(pyCompareOp(">", pyBinOp("+", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_tail, "tail")}, nil)), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
			}
			_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_tail, "tail")}, nil)
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
		})
	}}, "_pattern_replace_group": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t340_bound := pyBind("_pattern_replace_group", []string{"pattern", "text", "group_value", "replacement", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t340_bound
		v_pattern := t340_bound[0]
		v_text := t340_bound[1]
		v_group_value := t340_bound[2]
		v_replacement := t340_bound[3]
		v_name := t340_bound[4]
		v_line := t340_bound[5]
		var v_chunk any = pyUnbound
		var v_end any = pyUnbound
		var v_found any = pyUnbound
		var v_group_number any = pyUnbound
		var v_last any = pyUnbound
		var v_pieces any = pyUnbound
		var v_result any = pyUnbound
		var v_start any = pyUnbound
		var v_tail any = pyUnbound
		var v_total any = pyUnbound
		_ = v_chunk
		_ = v_end
		_ = v_found
		_ = v_group_number
		_ = v_group_value
		_ = v_last
		_ = v_line
		_ = v_name
		_ = v_pattern
		_ = v_pieces
		_ = v_replacement
		_ = v_result
		_ = v_self
		_ = v_start
		_ = v_tail
		_ = v_text
		_ = v_total
		return pyRunFunc(func() {
			v_group_number = pyCall(pyAttr(v_self, "_pattern_group_number"), []any{v_pattern, v_group_value, v_name, v_line}, nil)
			v_pieces = pyCall(pyAttr(v_self, "_replacement_pieces"), []any{v_pattern, v_replacement, v_name, v_line}, nil)
			v_result = &pyList{items: []any{}}
			v_total = pyInt(0)
			v_last = pyInt(0)
			t341_iter := pyIterate(pyCall(pyAttr(v_pattern, "finditer"), []any{v_text}, nil))
			for {
				t343_item, t344_ok := t341_iter.next()
				if !t344_ok {
					break
				}
				v_found = t343_item
				t345_code := pyRunLoopBody(func() {
					t346_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_found, "found"), "span"), []any{pyLoadLocal(v_group_number, "group_number")}, nil), 2)
					v_start = t346_unpack[0]
					v_end = t346_unpack[1]
					if pyTruthy(pyEq(pyLoadLocal(v_start, "start"), pyUnary("-", pyInt(1)))) {
						panic(pyContinueSignal{})
					}
					v_chunk = pyBinOp("+", pySubscript(v_text, &pySlice{start: pyLoadLocal(v_last, "last"), stop: pyLoadLocal(v_start, "start"), step: nil}), pyCall(pyAttr(v_self, "_expanded_replacement"), []any{pyLoadLocal(v_found, "found"), pyLoadLocal(v_pieces, "pieces")}, nil))
					v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_chunk, "chunk")}, nil))
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_chunk, "chunk")}, nil)
					v_last = pyLoadLocal(v_end, "end")
				})
				if t345_code == 1 {
					break
				}
			}
			v_tail = pySubscript(v_text, &pySlice{start: pyLoadLocal(v_last, "last"), stop: nil, step: nil})
			if pyTruthy(pyCompareOp(">", pyBinOp("+", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_tail, "tail")}, nil)), pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_pattern__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
			}
			_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_tail, "tail")}, nil)
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
		})
	}}, "_expanded_replacement": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t347_bound := pyBind("_expanded_replacement", []string{"found", "pieces"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t347_bound
		v_found := t347_bound[0]
		v_pieces := t347_bound[1]
		_ = v_found
		_ = v_pieces
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
				var v_piece any = pyUnbound
				_ = v_piece
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(v_pieces)
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t348_item, t349_ok := it0.next()
							if !t349_ok {
								it0 = nil
								return nil, false
							}
							v_piece = t348_item
							return pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_piece, "piece"), pyBuiltin("str")}, nil)), func() any { return pyLoadLocal(v_piece, "piece") }, func() any {
								return pyOr(pyCall(pyAttr(v_found, "group"), []any{pyLoadLocal(v_piece, "piece")}, nil), func() any { return "" })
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
		})
	}}, "_replacement_pieces": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t350_bound := pyBind("_replacement_pieces", []string{"pattern", "replacement", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t350_bound
		v_pattern := t350_bound[0]
		v_replacement := t350_bound[1]
		v_name := t350_bound[2]
		v_line := t350_bound[3]
		var v_char any = pyUnbound
		var v_end any = pyUnbound
		var v_following any = pyUnbound
		var v_key any = pyUnbound
		var v_number any = pyUnbound
		var v_pieces any = pyUnbound
		var v_position any = pyUnbound
		_ = v_char
		_ = v_end
		_ = v_following
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_pattern
		_ = v_pieces
		_ = v_position
		_ = v_replacement
		return pyRunFunc(func() {
			v_pieces = &pyList{items: []any{}}
			v_position = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{v_replacement}, nil))) {
				t352_code := pyRunLoopBody(func() {
					v_char = pySubscript(v_replacement, pyLoadLocal(v_position, "position"))
					if pyTruthy((!pyEq(pyLoadLocal(v_char, "char"), "$"))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						panic(pyContinueSignal{})
					}
					v_following = pySubscript(v_replacement, &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(2)), step: nil})
					if pyTruthy(pyEq(pyLoadLocal(v_following, "following"), "$")) {
						_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{"$"}, nil)
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(2))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_following, "following"), "{")) {
						v_end = pyCall(pyAttr(v_replacement, "find"), []any{"}", pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(2))}, nil)
						if pyTruthy(pyEq(pyLoadLocal(v_end, "end"), pyUnary("-", pyInt(1)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列の ${...} が閉じていません")}, nil))
						}
						v_key = pySubscript(v_replacement, &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(2)), stop: pyLoadLocal(v_end, "end"), step: nil})
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_key, "key"), "isascii"), nil, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_key, "key"), "isdigit"), nil, nil) })) {
							v_number = pyCond(pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_key, "key")}, nil), pyInt(9))), func() any { return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_key, "key")}, nil) }, func() any { return pyUnary("-", pyInt(1)) })
							if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_number, "number"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_number, "number"), pyAttr(v_pattern, "groups")) })) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列の ${", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "} に対応するグループがありません")}, nil))
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pyLoadLocal(v_number, "number")}, nil)
						} else {
							if pyTruthy(pyContains(pyAttr(v_pattern, "groupindex"), pyLoadLocal(v_key, "key"))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyAttr(v_pattern, "groupindex"), pyLoadLocal(v_key, "key"))}, nil)
							} else {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列の ${", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "} に対応するグループがありません")}, nil))
							}
						}
						v_position = pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyAnd(pyLoadLocal(v_following, "following"), func() any { return pyContains("0123456789", pyLoadLocal(v_following, "following")) })) {
						v_number = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_following, "following")}, nil)
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_number, "number"), pyAttr(v_pattern, "groups"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列の $", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " に対応するグループがありません")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pyLoadLocal(v_number, "number")}, nil)
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(2))
						panic(pyContinueSignal{})
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_pattern_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の置き換える文字列では $ の後ろに数字か {名前} か $ を書いてください")}, nil))
				})
				if t352_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_pieces, "pieces")})
		})
	}}}, t1_classVars)
	asl__evaluator_pattern__PatternMixin = t353_class
}
