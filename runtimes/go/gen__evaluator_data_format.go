// 📌 生成コード: src/asl/_evaluator_data_format.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_data_format_AslRuntimeError any = pyUnbound
var asl__evaluator_data_format__DataFormatMixin any = pyUnbound
var asl__evaluator_data_format__TEXT_RESULT_LIMIT any = pyUnbound
var asl__evaluator_data_format__is_number any = pyUnbound
var asl__evaluator_data_format_datetime any = pyUnbound
var asl__evaluator_data_format_json any = pyUnbound
var asl__evaluator_data_format_math any = pyUnbound
var asl__evaluator_data_format_quote_plus any = pyUnbound
var asl__evaluator_data_format_re any = pyUnbound
var asl__evaluator_data_format_tomllib any = pyUnbound
var asl__evaluator_data_format_unquote_plus any = pyUnbound

func aslInit__evaluator_data_format() {
	__name__ := "asl._evaluator_data_format"
	_ = __name__
	asl__evaluator_data_format_datetime = pyModuleOf("datetime")
	asl__evaluator_data_format_json = pyModuleOf("json")
	asl__evaluator_data_format_math = pyModuleOf("math")
	asl__evaluator_data_format_re = pyModuleOf("re")
	asl__evaluator_data_format_tomllib = pyModuleOf("tomllib")
	asl__evaluator_data_format_quote_plus = pyAttr(pyModuleOf("urllib.parse"), "quote_plus")
	asl__evaluator_data_format_unquote_plus = pyAttr(pyModuleOf("urllib.parse"), "unquote_plus")
	asl__evaluator_data_format__TEXT_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT")
	asl__evaluator_data_format_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_data_format__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t481_class := pyMakeClass("_DataFormatMixin", []any{}, map[string]*pyMethod{"_data_format_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_data_format_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_base any = pyUnbound
		var v_body any = pyUnbound
		var v_chosen any = pyUnbound
		var v_converted any = pyUnbound
		var v_converted_ini any = pyUnbound
		var v_converted_kv any = pyUnbound
		var v_converted_pair_map any = pyUnbound
		var v_converted_pairs any = pyUnbound
		var v_converted_sections any = pyUnbound
		var v_converted_toml any = pyUnbound
		var v_converted_toml_map any = pyUnbound
		var v_delimiter any = pyUnbound
		var v_dumped any = pyUnbound
		var v_end any = pyUnbound
		var v_entries any = pyUnbound
		var v_extra any = pyUnbound
		var v_extracted any = pyUnbound
		var v_fields any = pyUnbound
		var v_flat_pairs any = pyUnbound
		var v_flat_toml any = pyUnbound
		var v_header any = pyUnbound
		var v_indent any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_key_counts any = pyUnbound
		var v_keys any = pyUnbound
		var v_lines any = pyUnbound
		var v_pair_rows any = pyUnbound
		var v_parsed any = pyUnbound
		var v_parsed_ini any = pyUnbound
		var v_parsed_ini_map any = pyUnbound
		var v_parsed_kv any = pyUnbound
		var v_parsed_pair_map any = pyUnbound
		var v_parsed_pairs any = pyUnbound
		var v_parsed_qs any = pyUnbound
		var v_parsed_rows any = pyUnbound
		var v_parsed_sections any = pyUnbound
		var v_parsed_toml any = pyUnbound
		var v_parsed_toml_map any = pyUnbound
		var v_parsed_value any = pyUnbound
		var v_records any = pyUnbound
		var v_rows any = pyUnbound
		var v_section any = pyUnbound
		var v_section_records any = pyUnbound
		var v_section_rows any = pyUnbound
		var v_segment any = pyUnbound
		var v_sizes any = pyUnbound
		var v_sorted_toml any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_table_rows any = pyUnbound
		var v_target any = pyUnbound
		var v_text any = pyUnbound
		var v_value any = pyUnbound
		_ = v_base
		_ = v_body
		_ = v_chosen
		_ = v_converted
		_ = v_converted_ini
		_ = v_converted_kv
		_ = v_converted_pair_map
		_ = v_converted_pairs
		_ = v_converted_sections
		_ = v_converted_toml
		_ = v_converted_toml_map
		_ = v_delimiter
		_ = v_dumped
		_ = v_end
		_ = v_entries
		_ = v_extra
		_ = v_extracted
		_ = v_fields
		_ = v_flat_pairs
		_ = v_flat_toml
		_ = v_header
		_ = v_indent
		_ = v_index
		_ = v_item
		_ = v_items
		_ = v_key
		_ = v_key_counts
		_ = v_keys
		_ = v_line
		_ = v_lines
		_ = v_name
		_ = v_pair_rows
		_ = v_parsed
		_ = v_parsed_ini
		_ = v_parsed_ini_map
		_ = v_parsed_kv
		_ = v_parsed_pair_map
		_ = v_parsed_pairs
		_ = v_parsed_qs
		_ = v_parsed_rows
		_ = v_parsed_sections
		_ = v_parsed_toml
		_ = v_parsed_toml_map
		_ = v_parsed_value
		_ = v_records
		_ = v_rows
		_ = v_section
		_ = v_section_records
		_ = v_section_rows
		_ = v_segment
		_ = v_self
		_ = v_sizes
		_ = v_sorted_toml
		_ = v_start
		_ = v_starts
		_ = v_table_rows
		_ = v_target
		_ = v_text
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"key_values_to_toml", "query_string_to_toml", "query_string_values", "key_values_values"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_flat_pairs = pyCond(pyTruthy(pyContains(&pyTuple{items: []any{"key_values_to_toml", "key_values_values"}}, v_name)), func() any {
					return pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				}, func() any {
					return pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				})
				if pyTruthy(pyContains(&pyTuple{items: []any{"query_string_values", "key_values_values"}}, v_name)) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_flat_pairs, "flat_pairs"), "values"), nil, nil)}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_flat_pairs, "flat_pairs")}, nil), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"toml_to_key_values", "toml_to_query_string"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_flat_toml = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				t3_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_flat_toml, "flat_toml"), "items"), nil, nil))
				for {
					t5_item, t6_ok := t3_iter.next()
					if !t6_ok {
						break
					}
					t7_unpack := pyUnpack(t5_item, 2)
					v_key = t7_unpack[0]
					v_value = t7_unpack[1]
					t8_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil)) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです")}, nil))
						}
					})
					if t8_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "toml_to_key_values")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyLoadLocal(v_flat_toml, "flat_toml"), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyLoadLocal(v_flat_toml, "flat_toml"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "ini_section_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_section = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_parsed_ini = pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyContains(pyLoadLocal(v_parsed_ini, "parsed_ini"), pyLoadLocal(v_section, "section")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ini_section_values のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' はありません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pySubscript(pyLoadLocal(v_parsed_ini, "parsed_ini"), pyLoadLocal(v_section, "section")), "values"), nil, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "toml_section_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_section = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_parsed_toml = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_entries = pyCall(pyAttr(pyLoadLocal(v_parsed_toml, "parsed_toml"), "get"), []any{pyLoadLocal(v_section, "section")}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entries, "entries"), pyBuiltin("dict")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": toml_section_values の表 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' はありません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "values"), nil, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third_json_lines", "middle_third_json_lines", "last_third_json_lines", "reverse_sort_range_json_lines", "adjacent_json_line_length_differences"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_items = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_dumped = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t9_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t10_item, t11_ok := t9_iter.next()
						if !t11_ok {
							break
						}
						v_item = t10_item
						items = append(items, pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_item, "item"), v_line}, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "adjacent_json_line_length_differences")) {
					panic(pyReturnSignal{value: func() any {
						var v_left any = pyUnbound
						_ = v_left
						var v_right any = pyUnbound
						_ = v_right
						var items []any
						t12_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_dumped, "dumped"), pySubscript(pyLoadLocal(v_dumped, "dumped"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
						for {
							t13_item, t14_ok := t12_iter.next()
							if !t14_ok {
								break
							}
							t15_unpack := pyUnpack(t13_item, 2)
							v_left = t15_unpack[0]
							v_right = t15_unpack[1]
							items = append(items, pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_right, "right")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_left, "left")}, nil))}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "reverse_sort_range_json_lines")) {
					v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
					v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は 0 以上で書いてください")}, nil))
					}
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
					}
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_dumped, "dumped")}, nil))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（件は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_dumped, "dumped")}, nil), 0, ""), " 件です）")}, nil))
					}
					v_segment = pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_dumped, "dumped"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, pyKwargs("reverse", true))
					v_chosen = pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_dumped, "dumped"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyLoadLocal(v_segment, "segment")), pySubscript(pyLoadLocal(v_dumped, "dumped"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil}))
				} else {
					t16_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_dumped, "dumped")}, nil), pyInt(3)}, nil), 2)
					v_base = t16_unpack[0]
					v_extra = t16_unpack[1]
					v_sizes = func() any {
						var v_index any = pyUnbound
						_ = v_index
						var items []any
						t17_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3)}, nil))
						for {
							t18_item, t19_ok := t17_iter.next()
							if !t19_ok {
								break
							}
							v_index = t18_item
							items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
						}
						return &pyList{items: items}
					}()
					v_starts = &pyList{items: []any{pyInt(0), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pyBinOp("+", pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(1)))}}
					v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_third_json_lines", "middle_third_json_lines", "last_third_json_lines"}}, "index"), []any{v_name}, nil)
					v_chosen = pySubscript(pyLoadLocal(v_dumped, "dumped"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
					var v_row any = pyUnbound
					_ = v_row
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_chosen, "chosen"))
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
								v_row = t20_item
								return pyFStr(pyFStrValue(pyLoadLocal(v_row, "row"), 0, ""), "\n"), true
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
				}()}, nil), v_line, v_name}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ini_to_markdown_table", "toml_to_markdown_table", "toml_to_json_lines"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_sections = pyCond(pyTruthy(pyEq(v_name, "ini_to_markdown_table")), func() any {
					return pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				}, func() any {
					return pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				})
				v_section_rows = &pyList{items: []any{&pyList{items: []any{"section", "key", "value"}}}}
				v_section_records = &pyList{items: []any{}}
				t22_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_sections, "parsed_sections"), "items"), nil, nil))
				for {
					t24_item, t25_ok := t22_iter.next()
					if !t25_ok {
						break
					}
					t26_unpack := pyUnpack(t24_item, 2)
					v_section = t26_unpack[0]
					v_entries = t26_unpack[1]
					t27_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entries, "entries"), pyBuiltin("dict")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は表（辞書）で書いてください")}, nil))
						}
						if pyTruthy((!pyTruthy(pyLoadLocal(v_entries, "entries")))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_section_rows, "section_rows"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_section, "section"), "", ""}}}, nil)
							_ = pyCall(pyAttr(pyLoadLocal(v_section_records, "section_records"), "append"), []any{pyDictLiteral("section", pyLoadLocal(v_section, "section"), "key", "", "value", "")}, nil)
						}
						t28_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "items"), nil, nil))
						for {
							t30_item, t31_ok := t28_iter.next()
							if !t31_ok {
								break
							}
							t32_unpack := pyUnpack(t30_item, 2)
							v_key = t32_unpack[0]
							v_value = t32_unpack[1]
							t33_code := pyRunLoopBody(func() {
								if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil)) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです")}, nil))
								}
								_ = pyCall(pyAttr(pyLoadLocal(v_section_rows, "section_rows"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_section, "section"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value")}}}, nil)
								_ = pyCall(pyAttr(pyLoadLocal(v_section_records, "section_records"), "append"), []any{pyDictLiteral("section", pyLoadLocal(v_section, "section"), "key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value"))}, nil)
							})
							if t33_code == 1 {
								break
							}
						}
					})
					if t27_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "toml_to_json_lines")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
						var v_record any = pyUnbound
						_ = v_record
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_section_records, "section_records"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t34_item, t35_ok := it0.next()
									if !t35_ok {
										it0 = nil
										return nil, false
									}
									v_record = t34_item
									return pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_record, "record"), v_line}, nil), 0, ""), "\n"), true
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
					}()}, nil), v_line, v_name}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_section_rows, "section_rows"), v_line}, pyKwargs("name", v_name))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"markdown_table_to_ini", "markdown_table_to_toml"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_table_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyEq(pySubscript(pyLoadLocal(v_table_rows, "table_rows"), pyInt(0)), &pyList{items: []any{"section", "key", "value"}}))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の見出しは section,key,value で書いてください")}, nil))
				}
				v_converted_sections = pyDictLiteral()
				t36_iter := pyIterate(pySubscript(pyLoadLocal(v_table_rows, "table_rows"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t38_item, t39_ok := t36_iter.next()
					if !t39_ok {
						break
					}
					t40_unpack := pyUnpack(t38_item, 3)
					v_section = t40_unpack[0]
					v_key = t40_unpack[1]
					v_value = t40_unpack[2]
					t41_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_ini_section"), []any{pyLoadLocal(v_section, "section")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のセクション名 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は使えません")}, nil))
						}
						v_entries = pyCall(pyAttr(pyLoadLocal(v_converted_sections, "converted_sections"), "setdefault"), []any{pyLoadLocal(v_section, "section"), pyDictLiteral()}, nil)
						if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
							if pyTruthy(pyLoadLocal(v_value, "value")) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキーが空の行は値も空にしてください")}, nil))
							}
							panic(pyContinueSignal{})
						}
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t41_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "markdown_table_to_ini")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_ini"), []any{pyLoadLocal(v_converted_sections, "converted_sections"), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyLoadLocal(v_converted_sections, "converted_sections"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"key_values_to_markdown_table", "query_string_to_markdown_table"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_pair_map = pyCond(pyTruthy(pyEq(v_name, "key_values_to_markdown_table")), func() any {
					return pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				}, func() any {
					return pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				})
				v_pair_rows = &pyList{items: []any{&pyList{items: []any{"key", "value"}}}}
				_ = pyCall(pyAttr(pyLoadLocal(v_pair_rows, "pair_rows"), "extend"), []any{func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_pair_map, "parsed_pair_map"), "items"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t42_item, t43_ok := it0.next()
								if !t43_ok {
									it0 = nil
									return nil, false
								}
								t44_unpack := pyUnpack(t42_item, 2)
								v_key = t44_unpack[0]
								v_value = t44_unpack[1]
								return &pyList{items: []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value")}}, true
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
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_pair_rows, "pair_rows"), v_line}, pyKwargs("name", v_name))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"markdown_table_to_key_values", "markdown_table_to_query_string"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_table_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyEq(pySubscript(pyLoadLocal(v_table_rows, "table_rows"), pyInt(0)), &pyList{items: []any{"key", "value"}}))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の見出しは key,value で書いてください")}, nil))
				}
				v_converted_pair_map = pyDictLiteral()
				t45_iter := pyIterate(pySubscript(pyLoadLocal(v_table_rows, "table_rows"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t47_item, t48_ok := t45_iter.next()
					if !t48_ok {
						break
					}
					t49_unpack := pyUnpack(t47_item, 2)
					v_key = t49_unpack[0]
					v_value = t49_unpack[1]
					t50_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "markdown_table_to_key_values")) {
							if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
							}
						} else {
							if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_key, "key"))), func() any {
								return pyCall(pyBuiltin("any"), []any{func() any {
									var v_char any = pyUnbound
									_ = v_char
									var it0 *pyIter
									innerActive0 := false
									_ = innerActive0
									it0 = pyIterate(pyLoadLocal(v_key, "key"))
									done := false
									var pull func(level int) (any, bool)
									pull = func(level int) (any, bool) {
										switch level {
										case 0:
											for {
												t51_item, t52_ok := it0.next()
												if !t52_ok {
													it0 = nil
													return nil, false
												}
												v_char = t51_item
												return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) }), true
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
							})) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキーは空や書けない文字にできません")}, nil))
							}
						}
						if pyTruthy(pyContains(pyLoadLocal(v_converted_pair_map, "converted_pair_map"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_converted_pair_map, "converted_pair_map"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t50_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "markdown_table_to_key_values")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyLoadLocal(v_converted_pair_map, "converted_pair_map"), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyLoadLocal(v_converted_pair_map, "converted_pair_map"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "json_lines_to_toml")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_converted_toml_map = pyDictLiteral()
				t53_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)}, pyKwargs("start", pyInt(1))))
				for {
					t55_item, t56_ok := t53_iter.next()
					if !t56_ok {
						break
					}
					t57_unpack := pyUnpack(t55_item, 2)
					v_index = t57_unpack[0]
					v_item = t57_unpack[1]
					t58_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil))), func() any {
							return (!pyEq(pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_item, "item")}, nil), pySetLiteral("section", "key", "value")))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_toml の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目は section・key・value の辞書で書いてください")}, nil))
						}
						v_section = pySubscript(pyLoadLocal(v_item, "item"), "section")
						v_key = pySubscript(pyLoadLocal(v_item, "item"), "key")
						v_value = pySubscript(pyLoadLocal(v_item, "item"), "value")
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_section, "section"), pyBuiltin("str")}, nil))), func() any {
							return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_toml の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目の section・key は文字列で書いてください")}, nil))
						}
						if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_section, "section"))), func() any {
							return pyCall(pyBuiltin("any"), []any{func() any {
								var v_char any = pyUnbound
								_ = v_char
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyBinOp("+", pyLoadLocal(v_section, "section"), pyLoadLocal(v_key, "key")))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t59_item, t60_ok := it0.next()
											if !t60_ok {
												it0 = nil
												return nil, false
											}
											v_char = t59_item
											return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) }), true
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
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_toml の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目の section・key は空や書けない文字にできません")}, nil))
						}
						v_entries = pyCall(pyAttr(pyLoadLocal(v_converted_toml_map, "converted_toml_map"), "setdefault"), []any{pyLoadLocal(v_section, "section"), pyDictLiteral()}, nil)
						if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
							if pyTruthy((!pyEq(pyLoadLocal(v_value, "value"), ""))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_toml のキーが空の件は値も空の文字列にしてください")}, nil))
							}
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil), func() any { return pyIs(pyLoadLocal(v_value, "value"), nil) })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_toml のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_toml のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t58_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyLoadLocal(v_converted_toml_map, "converted_toml_map"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "ini_section_keys")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_section = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_parsed_ini_map = pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyContains(pyLoadLocal(v_parsed_ini_map, "parsed_ini_map"), pyLoadLocal(v_section, "section")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ini_section_keys のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' はありません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pySubscript(pyLoadLocal(v_parsed_ini_map, "parsed_ini_map"), pyLoadLocal(v_section, "section")), "keys"), nil, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"toml_key_counts", "count_toml_entries"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_toml_map = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_key_counts = func() any {
					var v_entries any = pyUnbound
					_ = v_entries
					var v_section any = pyUnbound
					_ = v_section
					result := pyNewDict()
					t61_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_toml_map, "parsed_toml_map"), "items"), nil, nil))
					for {
						t62_item, t63_ok := t61_iter.next()
						if !t63_ok {
							break
						}
						t64_unpack := pyUnpack(t62_item, 2)
						v_section = t64_unpack[0]
						v_entries = t64_unpack[1]
						if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entries, "entries"), pyBuiltin("dict")}, nil)) {
							pyDictSet(result, pyLoadLocal(v_section, "section"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entries, "entries")}, nil))
						}
					}
					return result
				}()
				if pyTruthy(pyEq(v_name, "toml_key_counts")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_key_counts, "key_counts")})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{pyCall(pyAttr(pyLoadLocal(v_key_counts, "key_counts"), "values"), nil, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"key_values_to_json_lines", "query_string_to_json_lines", "query_string_keys", "key_values_keys", "count_query_string_pairs", "count_key_values"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_pairs = pyCond(pyTruthy(pyContains(&pyTuple{items: []any{"key_values_to_json_lines", "key_values_keys", "count_key_values"}}, v_name)), func() any {
					return pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				}, func() any {
					return pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				})
				if pyTruthy(pyContains(&pyTuple{items: []any{"query_string_keys", "key_values_keys"}}, v_name)) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_parsed_pairs, "parsed_pairs"), "keys"), nil, nil)}, nil)})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"count_query_string_pairs", "count_key_values"}}, v_name)) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parsed_pairs, "parsed_pairs")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
					var v_record any = pyUnbound
					_ = v_record
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(func() any {
						var v_key any = pyUnbound
						_ = v_key
						var v_value any = pyUnbound
						_ = v_value
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_pairs, "parsed_pairs"), "items"), nil, nil))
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
									t67_unpack := pyUnpack(t65_item, 2)
									v_key = t67_unpack[0]
									v_value = t67_unpack[1]
									return pyDictLiteral("key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value")), true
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
					}())
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t68_item, t69_ok := it0.next()
								if !t69_ok {
									it0 = nil
									return nil, false
								}
								v_record = t68_item
								return pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_record, "record"), v_line}, nil), 0, ""), "\n"), true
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
				}()}, nil), v_line, v_name}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"json_lines_to_key_values", "json_lines_to_query_string"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_converted_pairs = pyDictLiteral()
				t70_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)}, pyKwargs("start", pyInt(1))))
				for {
					t72_item, t73_ok := t70_iter.next()
					if !t73_ok {
						break
					}
					t74_unpack := pyUnpack(t72_item, 2)
					v_index = t74_unpack[0]
					v_item = t74_unpack[1]
					t75_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil))), func() any {
							return (!pyEq(pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_item, "item")}, nil), pySetLiteral("key", "value")))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目はkey・value の辞書で書いてください")}, nil))
						}
						v_key = pySubscript(pyLoadLocal(v_item, "item"), "key")
						v_value = pySubscript(pyLoadLocal(v_item, "item"), "value")
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil))), func() any {
							return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目のkey・value は文字列で書いてください")}, nil))
						}
						if pyTruthy(pyEq(v_name, "json_lines_to_key_values")) {
							if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
							}
							if pyTruthy((!pyEq(pyLoadLocal(v_value, "value"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値の前後に空白は入れられません")}, nil))
							}
						} else {
							if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_key, "key"))), func() any {
								return pyCall(pyBuiltin("any"), []any{func() any {
									var v_char any = pyUnbound
									_ = v_char
									var it0 *pyIter
									innerActive0 := false
									_ = innerActive0
									it0 = pyIterate(pyLoadLocal(v_key, "key"))
									done := false
									var pull func(level int) (any, bool)
									pull = func(level int) (any, bool) {
										switch level {
										case 0:
											for {
												t76_item, t77_ok := it0.next()
												if !t77_ok {
													it0 = nil
													return nil, false
												}
												v_char = t76_item
												return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) }), true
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
							})) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキーは空や書けない文字にできません")}, nil))
							}
						}
						if pyTruthy(pyContains(pyLoadLocal(v_converted_pairs, "converted_pairs"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_converted_pairs, "converted_pairs"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t75_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "json_lines_to_key_values")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyLoadLocal(v_converted_pairs, "converted_pairs"), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyLoadLocal(v_converted_pairs, "converted_pairs"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"toml_to_csv", "csv_to_toml"}}, v_name)) {
				v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "toml_to_csv")) {
					v_parsed_toml = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					v_fields = &pyList{items: []any{&pyList{items: []any{"section", "key", "value"}}}}
					t78_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_toml, "parsed_toml"), "items"), nil, nil))
					for {
						t80_item, t81_ok := t78_iter.next()
						if !t81_ok {
							break
						}
						t82_unpack := pyUnpack(t80_item, 2)
						v_section = t82_unpack[0]
						v_entries = t82_unpack[1]
						t83_code := pyRunLoopBody(func() {
							if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entries, "entries"), pyBuiltin("dict")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": toml_to_csv の '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は表（辞書）で書いてください")}, nil))
							}
							if pyTruthy((!pyTruthy(pyLoadLocal(v_entries, "entries")))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_section, "section"), "", ""}}}, nil)
							}
							t84_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "items"), nil, nil))
							for {
								t86_item, t87_ok := t84_iter.next()
								if !t87_ok {
									break
								}
								t88_unpack := pyUnpack(t86_item, 2)
								v_key = t88_unpack[0]
								v_value = t88_unpack[1]
								t89_code := pyRunLoopBody(func() {
									if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil)) {
										pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": toml_to_csv のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです")}, nil))
									}
									_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_section, "section"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_csv_field"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_fields, "fields")}, nil), pyInt(1)), pyInt(3)}, nil)}}}, nil)
								})
								if t89_code == 1 {
									break
								}
							}
						})
						if t83_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr(v_self, "_csv_text"), []any{pyLoadLocal(v_fields, "fields"), pyLoadLocal(v_delimiter, "delimiter")}, nil), v_line, v_name}, nil)})
				}
				v_rows = func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t90_iter := pyIterate(pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil))
					for {
						t91_item, t92_ok := t90_iter.next()
						if !t92_ok {
							break
						}
						t93_unpack := pyUnpack(t91_item, 2)
						v_row = t93_unpack[0]
						v__ = t93_unpack[1]
						items = append(items, pyLoadLocal(v_row, "row"))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_rows, "rows"))), func() any {
					return (!pyEq(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), &pyList{items: []any{"section", "key", "value"}}))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_toml の見出しはsection,key,value で書いてください")}, nil))
				}
				v_converted_toml = pyDictLiteral()
				t94_iter := pyIterate(pySubscript(pyLoadLocal(v_rows, "rows"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t96_item, t97_ok := t94_iter.next()
					if !t97_ok {
						break
					}
					t98_unpack := pyUnpack(t96_item, 3)
					v_section = t98_unpack[0]
					v_key = t98_unpack[1]
					v_value = t98_unpack[2]
					t99_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_ini_section"), []any{pyLoadLocal(v_section, "section")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_toml のセクション名 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は使えません")}, nil))
						}
						v_entries = pyCall(pyAttr(pyLoadLocal(v_converted_toml, "converted_toml"), "setdefault"), []any{pyLoadLocal(v_section, "section"), pyDictLiteral()}, nil)
						if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
							if pyTruthy(pyLoadLocal(v_value, "value")) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_toml のキーが空の行は値も空にしてください")}, nil))
							}
							panic(pyContinueSignal{})
						}
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_toml のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_toml のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t99_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyLoadLocal(v_converted_toml, "converted_toml"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "toml_section_keys")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_section = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_parsed_toml = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_entries = pyCall(pyAttr(pyLoadLocal(v_parsed_toml, "parsed_toml"), "get"), []any{pyLoadLocal(v_section, "section")}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entries, "entries"), pyBuiltin("dict")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": toml_section_keys の表 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' はありません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "keys"), nil, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "json_lines_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_key = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_values のキーは空にできません")}, nil))
				}
				v_extracted = &pyList{items: []any{}}
				t100_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)}, pyKwargs("start", pyInt(1))))
				for {
					t102_item, t103_ok := t100_iter.next()
					if !t103_ok {
						break
					}
					t104_unpack := pyUnpack(t102_item, 2)
					v_index = t104_unpack[0]
					v_item = t104_unpack[1]
					t105_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_values の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目は辞書で書いてください")}, nil))
						}
						if pyTruthy((!pyContains(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key")))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_values の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目にキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' はありません")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_extracted, "extracted"), "append"), []any{pySubscript(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key"))}, nil)
					})
					if t105_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_extracted, "extracted")})
			}
			if pyTruthy(pyEq(v_name, "count_toml_sections")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), "values"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t106_item, t107_ok := it0.next()
								if !t107_ok {
									it0 = nil
									return nil, false
								}
								v_value = t106_item
								if !(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil))) {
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"key_values_to_csv", "csv_to_key_values", "query_string_to_csv", "csv_to_query_string", "count_csv_columns"}}, v_name)) {
				v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "count_csv_columns")) {
					v_rows = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_rows, "rows")), func() any {
						return pyCall(pyBuiltin("len"), []any{pySubscript(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), pyInt(0))}, nil)
					}, func() any { return pyInt(0) })})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"key_values_to_csv", "query_string_to_csv"}}, v_name)) {
					v_parsed = pyCond(pyTruthy(pyEq(v_name, "key_values_to_csv")), func() any {
						return pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					}, func() any {
						return pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					})
					v_fields = &pyList{items: []any{&pyList{items: []any{"key", "value"}}}}
					_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "extend"), []any{func() any {
						var v_key any = pyUnbound
						_ = v_key
						var v_value any = pyUnbound
						_ = v_value
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed, "parsed"), "items"), nil, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t108_item, t109_ok := it0.next()
									if !t109_ok {
										it0 = nil
										return nil, false
									}
									t110_unpack := pyUnpack(t108_item, 2)
									v_key = t110_unpack[0]
									v_value = t110_unpack[1]
									return &pyList{items: []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value")}}, true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr(v_self, "_csv_text"), []any{pyLoadLocal(v_fields, "fields"), pyLoadLocal(v_delimiter, "delimiter")}, nil), v_line, v_name}, nil)})
				}
				v_rows = func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t111_iter := pyIterate(pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil))
					for {
						t112_item, t113_ok := t111_iter.next()
						if !t113_ok {
							break
						}
						t114_unpack := pyUnpack(t112_item, 2)
						v_row = t114_unpack[0]
						v__ = t114_unpack[1]
						items = append(items, pyLoadLocal(v_row, "row"))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_rows, "rows"))), func() any {
					return (!pyEq(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), &pyList{items: []any{"key", "value"}}))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の見出しはkey,value で書いてください")}, nil))
				}
				v_converted_kv = pyDictLiteral()
				t115_iter := pyIterate(pySubscript(pyLoadLocal(v_rows, "rows"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t117_item, t118_ok := t115_iter.next()
					if !t118_ok {
						break
					}
					t119_unpack := pyUnpack(t117_item, 2)
					v_key = t119_unpack[0]
					v_value = t119_unpack[1]
					t120_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "csv_to_key_values")) {
							if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_key_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
							}
							if pyTruthy((!pyEq(pyLoadLocal(v_value, "value"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_key_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値の前後に空白は入れられません")}, nil))
							}
						} else {
							if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_key, "key"))), func() any {
								return pyCall(pyBuiltin("any"), []any{func() any {
									var v_char any = pyUnbound
									_ = v_char
									var it0 *pyIter
									innerActive0 := false
									_ = innerActive0
									it0 = pyIterate(pyLoadLocal(v_key, "key"))
									done := false
									var pull func(level int) (any, bool)
									pull = func(level int) (any, bool) {
										switch level {
										case 0:
											for {
												t121_item, t122_ok := it0.next()
												if !t122_ok {
													it0 = nil
													return nil, false
												}
												v_char = t121_item
												return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) }), true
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
							})) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_query_string のキーは空や書けない文字にできません")}, nil))
							}
						}
						if pyTruthy(pyContains(pyLoadLocal(v_converted_kv, "converted_kv"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_converted_kv, "converted_kv"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t120_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "csv_to_key_values")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyLoadLocal(v_converted_kv, "converted_kv"), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyLoadLocal(v_converted_kv, "converted_kv"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "ini_to_json_lines")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_records = &pyList{items: []any{}}
				t123_iter := pyIterate(pyCall(pyAttr(pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), "items"), nil, nil))
				for {
					t125_item, t126_ok := t123_iter.next()
					if !t126_ok {
						break
					}
					t127_unpack := pyUnpack(t125_item, 2)
					v_section = t127_unpack[0]
					v_entries = t127_unpack[1]
					t128_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyLoadLocal(v_entries, "entries")))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_records, "records"), "append"), []any{pyDictLiteral("section", pyLoadLocal(v_section, "section"), "key", "", "value", "")}, nil)
						}
						t129_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "items"), nil, nil))
						for {
							t131_item, t132_ok := t129_iter.next()
							if !t132_ok {
								break
							}
							t133_unpack := pyUnpack(t131_item, 2)
							v_key = t133_unpack[0]
							v_value = t133_unpack[1]
							t134_code := pyRunLoopBody(func() {
								_ = pyCall(pyAttr(pyLoadLocal(v_records, "records"), "append"), []any{pyDictLiteral("section", pyLoadLocal(v_section, "section"), "key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value"))}, nil)
							})
							if t134_code == 1 {
								break
							}
						}
					})
					if t128_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
					var v_record any = pyUnbound
					_ = v_record
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_records, "records"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t135_item, t136_ok := it0.next()
								if !t136_ok {
									it0 = nil
									return nil, false
								}
								v_record = t135_item
								return pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_record, "record"), v_line}, nil), 0, ""), "\n"), true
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
				}()}, nil), v_line, v_name}, nil)})
			}
			if pyTruthy(pyEq(v_name, "json_lines_to_ini")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_items = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_converted_ini = pyDictLiteral()
				t137_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_items, "items")}, pyKwargs("start", pyInt(1))))
				for {
					t139_item, t140_ok := t137_iter.next()
					if !t140_ok {
						break
					}
					t141_unpack := pyUnpack(t139_item, 2)
					v_index = t141_unpack[0]
					v_item = t141_unpack[1]
					t142_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil))), func() any {
							return (!pyEq(pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_item, "item")}, nil), pySetLiteral("section", "key", "value")))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_ini の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目は section・key・value の辞書で書いてください")}, nil))
						}
						v_section = pySubscript(pyLoadLocal(v_item, "item"), "section")
						v_key = pySubscript(pyLoadLocal(v_item, "item"), "key")
						v_value = pySubscript(pyLoadLocal(v_item, "item"), "value")
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
							var v_part any = pyUnbound
							_ = v_part
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(&pyTuple{items: []any{pyLoadLocal(v_section, "section"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value")}})
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t143_item, t144_ok := it0.next()
										if !t144_ok {
											it0 = nil
											return nil, false
										}
										v_part = t143_item
										return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_part, "part"), pyBuiltin("str")}, nil), true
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
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_ini の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目の section・key・value は文字列で書いてください")}, nil))
						}
						pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_section, "section"), pyBuiltin("str")}, nil)), nil)
						pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)), nil)
						pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)), nil)
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_ini_section"), []any{pyLoadLocal(v_section, "section")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_ini のセクション名 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は使えません")}, nil))
						}
						v_entries = pyCall(pyAttr(pyLoadLocal(v_converted_ini, "converted_ini"), "setdefault"), []any{pyLoadLocal(v_section, "section"), pyDictLiteral()}, nil)
						if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
							if pyTruthy(pyLoadLocal(v_value, "value")) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_ini のキーが空の件は値も空にしてください")}, nil))
							}
							panic(pyContinueSignal{})
						}
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_ini のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_ini のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						if pyTruthy((!pyEq(pyLoadLocal(v_value, "value"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_ini のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値の前後に空白は入れられません")}, nil))
						}
						pySetItem(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t142_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_ini"), []any{pyLoadLocal(v_converted_ini, "converted_ini"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "json_lines_keys")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_keys = &pyList{items: []any{}}
				t145_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)}, pyKwargs("start", pyInt(1))))
				for {
					t147_item, t148_ok := t145_iter.next()
					if !t148_ok {
						break
					}
					t149_unpack := pyUnpack(t147_item, 2)
					v_index = t149_unpack[0]
					v_item = t149_unpack[1]
					t150_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_keys の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目は辞書で書いてください")}, nil))
						}
						t151_iter := pyIterate(pyLoadLocal(v_item, "item"))
						for {
							t153_item, t154_ok := t151_iter.next()
							if !t154_ok {
								break
							}
							v_key = t153_item
							t155_code := pyRunLoopBody(func() {
								if pyTruthy((!pyContains(pyLoadLocal(v_keys, "keys"), pyLoadLocal(v_key, "key")))) {
									_ = pyCall(pyAttr(pyLoadLocal(v_keys, "keys"), "append"), []any{pyLoadLocal(v_key, "key")}, nil)
								}
							})
							if t155_code == 1 {
								break
							}
						}
					})
					if t150_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_keys, "keys")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"markdown_table_header", "count_markdown_table_columns"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_header = pySubscript(pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), pyInt(0))
				if pyTruthy(pyEq(v_name, "markdown_table_header")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_header, "header")})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_header, "header")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "count_ini_sections")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_toml_keys", "toml_sections"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_toml = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy(pyEq(v_name, "count_toml_keys")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parsed_toml, "parsed_toml")}, nil)})
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t156_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_toml, "parsed_toml"), "items"), nil, nil))
					for {
						t157_item, t158_ok := t156_iter.next()
						if !t158_ok {
							break
						}
						t159_unpack := pyUnpack(t157_item, 2)
						v_key = t159_unpack[0]
						v_value = t159_unpack[1]
						if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil)) {
							items = append(items, pyLoadLocal(v_key, "key"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"csv_to_json_lines", "json_lines_to_csv", "ini_to_csv", "csv_to_ini"}}, v_name)) {
				v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "csv_to_json_lines")) {
					v_rows = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
					v_records = pyCall(pyAttr(v_self, "_csv_records"), []any{pyLoadLocal(v_rows, "rows"), v_line}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
						var v_record any = pyUnbound
						_ = v_record
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_records, "records"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t160_item, t161_ok := it0.next()
									if !t161_ok {
										it0 = nil
										return nil, false
									}
									v_record = t160_item
									return pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_record, "record"), v_line}, nil), 0, ""), "\n"), true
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
					}()}, nil), v_line, v_name}, nil)})
				}
				if pyTruthy(pyEq(v_name, "json_lines_to_csv")) {
					v_items = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
						panic(pyReturnSignal{value: ""})
					}
					if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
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
									t162_item, t163_ok := it0.next()
									if !t163_ok {
										it0 = nil
										return nil, false
									}
									v_item = t162_item
									return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil), true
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
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_csv_records_text"), []any{pyLoadLocal(v_items, "items"), v_line, v_name, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
					}
					if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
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
									t164_item, t165_ok := it0.next()
									if !t165_ok {
										it0 = nil
										return nil, false
									}
									v_item = t164_item
									return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil), true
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
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_csv_text"), []any{pyLoadLocal(v_items, "items"), v_line, v_name, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_csv の要素は辞書だけかリストだけにそろえてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "ini_to_csv")) {
					v_parsed_ini = pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					v_fields = &pyList{items: []any{&pyList{items: []any{"section", "key", "value"}}}}
					t166_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_ini, "parsed_ini"), "items"), nil, nil))
					for {
						t168_item, t169_ok := t166_iter.next()
						if !t169_ok {
							break
						}
						t170_unpack := pyUnpack(t168_item, 2)
						v_section = t170_unpack[0]
						v_entries = t170_unpack[1]
						t171_code := pyRunLoopBody(func() {
							if pyTruthy((!pyTruthy(pyLoadLocal(v_entries, "entries")))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_section, "section"), "", ""}}}, nil)
							}
							t172_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "items"), nil, nil))
							for {
								t174_item, t175_ok := t172_iter.next()
								if !t175_ok {
									break
								}
								t176_unpack := pyUnpack(t174_item, 2)
								v_key = t176_unpack[0]
								v_value = t176_unpack[1]
								t177_code := pyRunLoopBody(func() {
									_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_section, "section"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value")}}}, nil)
								})
								if t177_code == 1 {
									break
								}
							}
						})
						if t171_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_text"), []any{pyLoadLocal(v_fields, "fields"), pyLoadLocal(v_delimiter, "delimiter")}, nil)})
				}
				v_rows = func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t178_iter := pyIterate(pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil))
					for {
						t179_item, t180_ok := t178_iter.next()
						if !t180_ok {
							break
						}
						t181_unpack := pyUnpack(t179_item, 2)
						v_row = t181_unpack[0]
						v__ = t181_unpack[1]
						items = append(items, pyLoadLocal(v_row, "row"))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_rows, "rows"))), func() any {
					return (!pyEq(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), &pyList{items: []any{"section", "key", "value"}}))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_ini の見出しはsection,key,value で書いてください")}, nil))
				}
				v_converted = pyDictLiteral()
				t182_iter := pyIterate(pySubscript(pyLoadLocal(v_rows, "rows"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t184_item, t185_ok := t182_iter.next()
					if !t185_ok {
						break
					}
					t186_unpack := pyUnpack(t184_item, 3)
					v_section = t186_unpack[0]
					v_key = t186_unpack[1]
					v_value = t186_unpack[2]
					t187_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_ini_section"), []any{pyLoadLocal(v_section, "section")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_ini のセクション名 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は使えません")}, nil))
						}
						v_entries = pyCall(pyAttr(pyLoadLocal(v_converted, "converted"), "setdefault"), []any{pyLoadLocal(v_section, "section"), pyDictLiteral()}, nil)
						if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
							if pyTruthy(pyLoadLocal(v_value, "value")) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_ini のキーが空の行は値も空にしてください")}, nil))
							}
							panic(pyContinueSignal{})
						}
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_ini のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_ini のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						if pyTruthy((!pyEq(pyLoadLocal(v_value, "value"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_to_ini のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値の前後に空白は入れられません")}, nil))
						}
						pySetItem(pyLoadLocal(v_entries, "entries"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					})
					if t187_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_ini"), []any{pyLoadLocal(v_converted, "converted"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "markdown_table_to_json_lines")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_table_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_records = pyCall(pyAttr(v_self, "_csv_records"), []any{func() any {
					var v_number any = pyUnbound
					_ = v_number
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t188_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_table_rows, "table_rows")}, pyKwargs("start", pyInt(1))))
					for {
						t189_item, t190_ok := t188_iter.next()
						if !t190_ok {
							break
						}
						t191_unpack := pyUnpack(t189_item, 2)
						v_number = t191_unpack[0]
						v_row = t191_unpack[1]
						items = append(items, &pyTuple{items: []any{pyLoadLocal(v_row, "row"), pyLoadLocal(v_number, "number")}})
					}
					return &pyList{items: items}
				}(), v_line}, pyKwargs("label", "Markdown 表"))
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
					var v_record any = pyUnbound
					_ = v_record
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_records, "records"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t192_item, t193_ok := it0.next()
								if !t193_ok {
									it0 = nil
									return nil, false
								}
								v_record = t192_item
								return pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_record, "record"), v_line}, nil), 0, ""), "\n"), true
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
				}()}, nil), v_line, v_name}, nil)})
			}
			if pyTruthy(pyEq(v_name, "json_lines_to_markdown_table")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_items = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					panic(pyReturnSignal{value: ""})
				}
				if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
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
								t194_item, t195_ok := it0.next()
								if !t195_ok {
									it0 = nil
									return nil, false
								}
								v_item = t194_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_records_to_markdown_table"), []any{pyLoadLocal(v_items, "items"), v_line}, pyKwargs("name", v_name))})
				}
				if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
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
								t196_item, t197_ok := it0.next()
								if !t197_ok {
									it0 = nil
									return nil, false
								}
								v_item = t196_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_items, "items"), v_line}, pyKwargs("name", v_name))})
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_lines_to_markdown_table の要素は辞書だけかリストだけにそろえてください")}, nil))
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"reverse_json_lines", "count_json_lines"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_items = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy(pyEq(v_name, "count_json_lines")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_items, "items")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t198_item, t199_ok := it0.next()
								if !t199_ok {
									it0 = nil
									return nil, false
								}
								v_item = t198_item
								return pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_item, "item"), v_line}, nil), 0, ""), "\n"), true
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
				}()}, nil), v_line, v_name}, nil)})
			}
			if pyTruthy(pyEq(v_name, "reverse_key_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_kv = pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyCall(pyBuiltin("dict"), []any{pyCall(pyBuiltin("reversed"), []any{pyCall(pyAttr(pyLoadLocal(v_parsed_kv, "parsed_kv"), "items"), nil, nil)}, nil)}, nil), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "reverse_query_string")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_qs = pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyCall(pyBuiltin("dict"), []any{pyCall(pyBuiltin("reversed"), []any{pyCall(pyAttr(pyLoadLocal(v_parsed_qs, "parsed_qs"), "items"), nil, nil)}, nil)}, nil), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_ini_keys", "ini_key_counts"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_ini = pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy(pyEq(v_name, "count_ini_keys")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_entries any = pyUnbound
						_ = v_entries
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_ini, "parsed_ini"), "values"), nil, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t200_item, t201_ok := it0.next()
									if !t201_ok {
										it0 = nil
										return nil, false
									}
									v_entries = t200_item
									return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entries, "entries")}, nil), true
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
				panic(pyReturnSignal{value: func() any {
					var v_entries any = pyUnbound
					_ = v_entries
					var v_section any = pyUnbound
					_ = v_section
					result := pyNewDict()
					t202_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_ini, "parsed_ini"), "items"), nil, nil))
					for {
						t203_item, t204_ok := t202_iter.next()
						if !t204_ok {
							break
						}
						t205_unpack := pyUnpack(t203_item, 2)
						v_section = t205_unpack[0]
						v_entries = t205_unpack[1]
						pyDictSet(result, pyLoadLocal(v_section, "section"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entries, "entries")}, nil))
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "toml_keys")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), "keys"), nil, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "ini_to_toml")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "toml_to_ini")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_toml = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				t206_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_toml, "parsed_toml"), "items"), nil, nil))
				for {
					t208_item, t209_ok := t206_iter.next()
					if !t209_ok {
						break
					}
					t210_unpack := pyUnpack(t208_item, 2)
					v_section = t210_unpack[0]
					v_entries = t210_unpack[1]
					t211_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entries, "entries"), pyBuiltin("dict")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": toml_to_ini の '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は表（辞書）で書いてください")}, nil))
						}
						t212_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "items"), nil, nil))
						for {
							t214_item, t215_ok := t212_iter.next()
							if !t215_ok {
								break
							}
							t216_unpack := pyUnpack(t214_item, 2)
							v_key = t216_unpack[0]
							v_value = t216_unpack[1]
							t217_code := pyRunLoopBody(func() {
								if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil)) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": toml_to_ini のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列か数値か真偽値だけです")}, nil))
								}
							})
							if t217_code == 1 {
								break
							}
						}
					})
					if t211_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_ini"), []any{pyLoadLocal(v_parsed_toml, "parsed_toml"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "query_string_to_key_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_qs = pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				t218_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_parsed_qs, "parsed_qs"), "items"), nil, nil))
				for {
					t220_item, t221_ok := t218_iter.next()
					if !t221_ok {
						break
					}
					t222_unpack := pyUnpack(t220_item, 2)
					v_key = t222_unpack[0]
					v_value = t222_unpack[1]
					t223_code := pyRunLoopBody(func() {
						if pyTruthy((!pyEq(pyLoadLocal(v_value, "value"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": query_string_to_key_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値の前後に空白は入れられません")}, nil))
						}
					})
					if t223_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyLoadLocal(v_parsed_qs, "parsed_qs"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "key_values_to_query_string")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "format_key_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"format_json_lines", "sort_json_lines"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_items = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_lines = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t224_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t225_item, t226_ok := t224_iter.next()
						if !t226_ok {
							break
						}
						v_item = t225_item
						items = append(items, pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_item, "item"), v_line}, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "sort_json_lines")) {
					_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "sort"), nil, nil)
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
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
								t227_item, t228_ok := it0.next()
								if !t228_ok {
									it0 = nil
									return nil, false
								}
								v_item = t227_item
								return pyFStr(pyFStrValue(pyLoadLocal(v_item, "item"), 0, ""), "\n"), true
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
				}()}, nil), v_line, v_name}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"transpose_markdown_table", "reverse_markdown_table_rows", "count_markdown_table_rows"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_table_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy(pyEq(v_name, "count_markdown_table_rows")) {
					panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_table_rows, "table_rows")}, nil), pyInt(1))})
				}
				if pyTruthy(pyEq(v_name, "transpose_markdown_table")) {
					v_table_rows = func() any {
						var v_column any = pyUnbound
						_ = v_column
						var items []any
						t229_iter := pyIterate(pyCall(pyBuiltin("zip"), pyArgList(pyStarArg(pyLoadLocal(v_table_rows, "table_rows"))), pyKwargs("strict", false)))
						for {
							t230_item, t231_ok := t229_iter.next()
							if !t231_ok {
								break
							}
							v_column = t230_item
							items = append(items, pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_column, "column")}, nil))
						}
						return &pyList{items: items}
					}()
				} else {
					v_table_rows = &pyList{items: pyArgList(pyArg(pySubscript(pyLoadLocal(v_table_rows, "table_rows"), pyInt(0))), pyStarArg(pyCall(pyBuiltin("reversed"), []any{pySubscript(pyLoadLocal(v_table_rows, "table_rows"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, nil)))}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_table_rows, "table_rows"), v_line}, pyKwargs("name", v_name))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"reverse_csv_columns", "count_csv_rows"}}, v_name)) {
				v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_rows = func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t232_iter := pyIterate(pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil))
					for {
						t233_item, t234_ok := t232_iter.next()
						if !t234_ok {
							break
						}
						t235_unpack := pyUnpack(t233_item, 2)
						v_row = t235_unpack[0]
						v__ = t235_unpack[1]
						items = append(items, pyLoadLocal(v_row, "row"))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "count_csv_rows")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parsed_rows, "parsed_rows")}, nil), pyInt(1)), pyInt(0)}, nil)})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_parsed_rows, "parsed_rows")))) {
					panic(pyReturnSignal{value: ""})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_text"), []any{func() any {
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t236_iter := pyIterate(pyLoadLocal(v_parsed_rows, "parsed_rows"))
					for {
						t237_item, t238_ok := t236_iter.next()
						if !t238_ok {
							break
						}
						v_row = t237_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_row, "row")}, nil)}, nil))
					}
					return &pyList{items: items}
				}(), pyLoadLocal(v_delimiter, "delimiter")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "ini_sections")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), "keys"), nil, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"toml_to_json", "query_string_to_json"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_indent = pyCall(pyAttr(v_self, "_json_indent"), []any{v_name, v_values, v_line}, nil)
				v_parsed_value = pyCond(pyTruthy(pyEq(v_name, "toml_to_json")), func() any {
					return pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				}, func() any {
					return pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				})
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_parsed_value, "parsed_value"), v_line}, pyKwargs("indent", pyLoadLocal(v_indent, "indent")))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"json_to_toml", "json_to_query_string"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_value = pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは辞書の JSON だけです")}, nil))
				}
				if pyTruthy(pyEq(v_name, "json_to_toml")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"format_toml", "sort_toml"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_toml = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy(pyEq(v_name, "sort_toml")) {
					v_sorted_toml = pyCall(pyAttr(v_self, "_sorted_data_value"), []any{pyLoadLocal(v_parsed_toml, "parsed_toml")}, nil)
					pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_sorted_toml, "sorted_toml"), pyBuiltin("dict")}, nil)), nil)
					v_parsed_toml = pyLoadLocal(v_sorted_toml, "sorted_toml")
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyLoadLocal(v_parsed_toml, "parsed_toml"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "markdown_table_to_json")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_indent = pyCall(pyAttr(v_self, "_json_indent"), []any{v_name, v_values, v_line}, nil)
				v_table_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_records = pyCall(pyAttr(v_self, "_csv_records"), []any{func() any {
					var v_number any = pyUnbound
					_ = v_number
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t239_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_table_rows, "table_rows")}, pyKwargs("start", pyInt(1))))
					for {
						t240_item, t241_ok := t239_iter.next()
						if !t241_ok {
							break
						}
						t242_unpack := pyUnpack(t240_item, 2)
						v_number = t242_unpack[0]
						v_row = t242_unpack[1]
						items = append(items, &pyTuple{items: []any{pyLoadLocal(v_row, "row"), pyLoadLocal(v_number, "number")}})
					}
					return &pyList{items: items}
				}(), v_line}, pyKwargs("label", "Markdown 表"))
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_records, "records"), v_line}, pyKwargs("indent", pyLoadLocal(v_indent, "indent")))})
			}
			if pyTruthy(pyEq(v_name, "json_to_markdown_table")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_value = pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("list")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_to_markdown_table に渡せるのはリストの JSON だけです")}, nil))
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_value, "value")))) {
					panic(pyReturnSignal{value: ""})
				}
				if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_value, "value"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t243_item, t244_ok := it0.next()
								if !t244_ok {
									it0 = nil
									return nil, false
								}
								v_item = t243_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_records_to_markdown_table"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)})
				}
				if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_value, "value"))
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
								v_item = t245_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_value, "value"), v_line}, pyKwargs("name", "json_to_markdown_table"))})
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_to_markdown_table の要素は辞書だけかリストだけにそろえてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "format_markdown_table")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sort_markdown_table", "markdown_table_column"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_table_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_index = pyCall(pyAttr(v_self, "_table_column_index"), []any{pySubscript(pyLoadLocal(v_table_rows, "table_rows"), pyInt(0)), pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "markdown_table_column")) {
					panic(pyReturnSignal{value: func() any {
						var v_row any = pyUnbound
						_ = v_row
						var items []any
						t247_iter := pyIterate(pySubscript(pyLoadLocal(v_table_rows, "table_rows"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
						for {
							t248_item, t249_ok := t247_iter.next()
							if !t249_ok {
								break
							}
							v_row = t248_item
							items = append(items, pySubscript(pyLoadLocal(v_row, "row"), pyLoadLocal(v_index, "index")))
						}
						return &pyList{items: items}
					}()})
				}
				v_body = pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_table_rows, "table_rows"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t250_bound := pyBind("<lambda>", []string{"row"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t250_bound
					v_row := t250_bound[0]
					_ = v_row
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(v_row, pyLoadLocal(v_index, "index"))})
					})
				}}))
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{&pyList{items: pyArgList(pyArg(pySubscript(pyLoadLocal(v_table_rows, "table_rows"), pyInt(0))), pyStarArg(pyLoadLocal(v_body, "body")))}, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"transpose_csv", "reverse_csv_rows"}}, v_name)) {
				v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_rows = func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t251_iter := pyIterate(pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil))
					for {
						t252_item, t253_ok := t251_iter.next()
						if !t253_ok {
							break
						}
						t254_unpack := pyUnpack(t252_item, 2)
						v_row = t254_unpack[0]
						v__ = t254_unpack[1]
						items = append(items, pyLoadLocal(v_row, "row"))
					}
					return &pyList{items: items}
				}()
				if pyTruthy((!pyTruthy(pyLoadLocal(v_parsed_rows, "parsed_rows")))) {
					panic(pyReturnSignal{value: ""})
				}
				if pyTruthy(pyEq(v_name, "transpose_csv")) {
					v_parsed_rows = func() any {
						var v_column any = pyUnbound
						_ = v_column
						var items []any
						t255_iter := pyIterate(pyCall(pyBuiltin("zip"), pyArgList(pyStarArg(pyLoadLocal(v_parsed_rows, "parsed_rows"))), pyKwargs("strict", false)))
						for {
							t256_item, t257_ok := t255_iter.next()
							if !t257_ok {
								break
							}
							v_column = t256_item
							items = append(items, pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_column, "column")}, nil))
						}
						return &pyList{items: items}
					}()
				} else {
					v_parsed_rows = &pyList{items: pyArgList(pyArg(pySubscript(pyLoadLocal(v_parsed_rows, "parsed_rows"), pyInt(0))), pyStarArg(pyCall(pyBuiltin("reversed"), []any{pySubscript(pyLoadLocal(v_parsed_rows, "parsed_rows"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, nil)))}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_text"), []any{pyLoadLocal(v_parsed_rows, "parsed_rows"), pyLoadLocal(v_delimiter, "delimiter")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_valid_toml")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				func() {
					defer func() {
						t259_exc := recover()
						if t259_exc == nil {
							return
						}
						if pyExcMatches(t259_exc, pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError")) {
							pyCurrentExc = append(pyCurrentExc, t259_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t259_exc)
					}()
					_ = pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				}()
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy(pyEq(v_name, "parse_toml")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_parse_toml"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "to_toml")) {
				v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_toml"), []any{pyLoadLocal(v_target, "target"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ini_to_json", "key_values_to_json"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_indent = pyCall(pyAttr(v_self, "_json_indent"), []any{v_name, v_values, v_line}, nil)
				v_parsed = pyCond(pyTruthy(pyEq(v_name, "ini_to_json")), func() any {
					return pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				}, func() any {
					return pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				})
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_parsed, "parsed"), v_line}, pyKwargs("indent", pyLoadLocal(v_indent, "indent")))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"json_to_ini", "json_to_key_values"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_value = pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは辞書の JSON だけです")}, nil))
				}
				if pyTruthy(pyEq(v_name, "json_to_ini")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_ini"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"format_ini", "sort_ini"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_ini = pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy(pyEq(v_name, "sort_ini")) {
					v_parsed_ini = func() any {
						var v_entries any = pyUnbound
						_ = v_entries
						var v_section any = pyUnbound
						_ = v_section
						result := pyNewDict()
						t260_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_parsed_ini, "parsed_ini"), "items"), nil, nil)}, nil))
						for {
							t261_item, t262_ok := t260_iter.next()
							if !t262_ok {
								break
							}
							t263_unpack := pyUnpack(t261_item, 2)
							v_section = t263_unpack[0]
							v_entries = t263_unpack[1]
							pyDictSet(result, pyLoadLocal(v_section, "section"), pyCall(pyBuiltin("dict"), []any{pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "items"), nil, nil)}, nil)}, nil))
						}
						return result
					}()
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_ini"), []any{pyLoadLocal(v_parsed_ini, "parsed_ini"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "sort_key_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_kv = pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyCall(pyBuiltin("dict"), []any{pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_parsed_kv, "parsed_kv"), "items"), nil, nil)}, nil)}, nil), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "format_query_string")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_parsed_qs = pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyCall(pyBuiltin("dict"), []any{pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_parsed_qs, "parsed_qs"), "items"), nil, nil)}, nil)}, nil), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "csv_column")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_column"), []any{v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "markdown_table_shape")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				panic(pyReturnSignal{value: pyDictLiteral("rows", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_rows, "rows")}, nil), "columns", pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0))}, nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_valid_query_string", "is_valid_key_values", "is_valid_markdown_table", "is_valid_ini"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				func() {
					defer func() {
						t265_exc := recover()
						if t265_exc == nil {
							return
						}
						if pyExcMatches(t265_exc, pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError")) {
							pyCurrentExc = append(pyCurrentExc, t265_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t265_exc)
					}()
					if pyTruthy(pyEq(v_name, "is_valid_query_string")) {
						_ = pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "is_valid_key_values")) {
							_ = pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
						} else {
							if pyTruthy(pyEq(v_name, "is_valid_markdown_table")) {
								_ = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
							} else {
								_ = pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
							}
						}
					}
				}()
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy(pyEq(v_name, "parse_ini")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_parse_ini"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "to_ini")) {
				v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_ini"), []any{pyLoadLocal(v_target, "target"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "json_lines_to_json")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_items = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				v_indent = pyCall(pyAttr(v_self, "_json_indent"), []any{v_name, v_values, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_items, "items"), v_line}, pyKwargs("indent", pyLoadLocal(v_indent, "indent")))})
			}
			if pyTruthy(pyEq(v_name, "json_to_json_lines")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_value = pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("list")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_to_json_lines に渡せるのはリストの JSON だけです")}, nil))
				}
				v_lines = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t266_iter := pyIterate(pyLoadLocal(v_value, "value"))
					for {
						t267_item, t268_ok := t266_iter.next()
						if !t268_ok {
							break
						}
						v_item = t267_item
						items = append(items, pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_item, "item"), v_line}, nil))
					}
					return &pyList{items: items}
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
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
								t269_item, t270_ok := it0.next()
								if !t270_ok {
									it0 = nil
									return nil, false
								}
								v_item = t269_item
								return pyFStr(pyFStrValue(pyLoadLocal(v_item, "item"), 0, ""), "\n"), true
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
			if pyTruthy(pyEq(v_name, "json_depth")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_json_depth"), []any{pySubscript(v_values, pyInt(0)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"csv_to_markdown_table", "markdown_table_to_csv", "format_csv"}}, v_name)) {
				v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "markdown_table_to_csv")) {
					v_rows = pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_csv_text"), []any{pyLoadLocal(v_rows, "rows"), v_line, v_name, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
				}
				v_parsed = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
				v_rows = func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_row any = pyUnbound
					_ = v_row
					var items []any
					t271_iter := pyIterate(pyLoadLocal(v_parsed, "parsed"))
					for {
						t272_item, t273_ok := t271_iter.next()
						if !t273_ok {
							break
						}
						t274_unpack := pyUnpack(t272_item, 2)
						v_row = t274_unpack[0]
						v__ = t274_unpack[1]
						items = append(items, pyLoadLocal(v_row, "row"))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "format_csv")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_text"), []any{pyLoadLocal(v_rows, "rows"), pyLoadLocal(v_delimiter, "delimiter")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_rows, "rows"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "sort_csv")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_sort_csv"), []any{v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"csv_to_json", "json_to_csv"}}, v_name)) {
				v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "csv_to_json")) {
					v_rows = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
					v_records = pyCall(pyAttr(v_self, "_csv_records"), []any{pyLoadLocal(v_rows, "rows"), v_line}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_records, "records"), v_line}, pyKwargs("indent", pyInt(2)))})
				}
				v_value = pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("list")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_to_csv に渡せるのはリストの JSON だけです")}, nil))
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_value, "value")))) {
					panic(pyReturnSignal{value: ""})
				}
				if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_value, "value"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t275_item, t276_ok := it0.next()
								if !t276_ok {
									it0 = nil
									return nil, false
								}
								v_item = t275_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_csv_records_text"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
				}
				if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_value, "value"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t277_item, t278_ok := it0.next()
								if !t278_ok {
									it0 = nil
									return nil, false
								}
								v_item = t277_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("list")}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_csv_text"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_to_csv の要素は辞書だけかリストだけにそろえてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "parse_query_string")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_parse_query_string"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "to_query_string")) {
				v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_query_string"), []any{pyLoadLocal(v_target, "target"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "parse_key_values")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_parse_key_values"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "to_key_values")) {
				v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_key_values"), []any{pyLoadLocal(v_target, "target"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "parse_markdown_table")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_parse_markdown_table"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)})
			}
			v_rows = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_rows, "rows"), v_line}, nil)})
		})
	}}, "_check_data_text_result": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t279_bound := pyBind("_check_data_text_result", []string{"text", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t279_bound
		v_text := t279_bound[0]
		v_line := t279_bound[1]
		v_name := t279_bound[2]
		_ = v_line
		_ = v_name
		_ = v_text
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_text}, nil), pyLoadGlobal(asl__evaluator_data_format__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_data_format__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT"), 0, ""), " 文字までです")}, nil))
			}
			panic(pyReturnSignal{value: v_text})
		})
	}}, "_sorted_data_value": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t280_bound := pyBind("_sorted_data_value", []string{"value"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t280_bound
		v_value := t280_bound[0]
		_ = v_cls
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)) {
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					result := pyNewDict()
					t281_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{v_value}, nil))
					for {
						t282_item, t283_ok := t281_iter.next()
						if !t283_ok {
							break
						}
						v_key = t282_item
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_cls, "_sorted_data_value"), []any{pySubscript(v_value, pyLoadLocal(v_key, "key"))}, nil))
					}
					return result
				}()})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)) {
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t284_iter := pyIterate(v_value)
					for {
						t285_item, t286_ok := t284_iter.next()
						if !t286_ok {
							break
						}
						v_item = t285_item
						items = append(items, pyCall(pyAttr(v_cls, "_sorted_data_value"), []any{pyLoadLocal(v_item, "item")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_table_column_index": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t287_bound := pyBind("_table_column_index", []string{"header", "column", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t287_bound
		v_header := t287_bound[0]
		v_column := t287_bound[1]
		v_line := t287_bound[2]
		v_name := t287_bound[3]
		var v_index any = pyUnbound
		_ = v_column
		_ = v_header
		_ = v_index
		_ = v_line
		_ = v_name
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_column, pyBuiltin("str")}, nil)) {
				if pyTruthy((!pyContains(v_header, v_column))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の列 '", pyFStrValue(v_column, 0, ""), "' は見出しにありません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_header, "index"), []any{v_column}, nil)})
			}
			if pyTruthy(pyAnd(pyCall(pyLoadGlobal(asl__evaluator_data_format__is_number, "_is_number"), []any{v_column}, nil), func() any {
				return pyAnd((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_column, pyBuiltin("bool")}, nil))), func() any {
					return pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_column, pyBuiltin("float")}, nil))), func() any { return pyCall(pyAttr(v_column, "is_integer"), nil, nil) })
				})
			})) {
				v_index = pyCall(pyBuiltin("int"), []any{v_column}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t288_cmp := pyInt(0)
					t289_cmp := pyLoadLocal(v_index, "index")
					if !pyCompareOp("<=", t288_cmp, t289_cmp) {
						return false
					}
					t290_cmp := pyCall(pyBuiltin("len"), []any{v_header}, nil)
					if !pyCompareOp("<", t289_cmp, t290_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の列の位置は 0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_header}, nil), pyInt(1)), 0, ""), " までです")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_index, "index")})
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の列は見出しの名前か0 始まりの位置で書いてください")}, nil))
		})
	}}, "_records_to_markdown_table": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t291_bound := pyBind("_records_to_markdown_table", []string{"records", "line", "name"}, []any{"json_to_markdown_table"}, []string{}, []any{}, args, kwargs)
		_ = t291_bound
		v_records := t291_bound[0]
		v_line := t291_bound[1]
		v_name := t291_bound[2]
		var v_header any = pyUnbound
		var v_key any = pyUnbound
		var v_record any = pyUnbound
		var v_rows any = pyUnbound
		_ = v_header
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_record
		_ = v_records
		_ = v_rows
		_ = v_self
		return pyRunFunc(func() {
			v_header = &pyList{items: []any{}}
			t292_iter := pyIterate(v_records)
			for {
				t294_item, t295_ok := t292_iter.next()
				if !t295_ok {
					break
				}
				v_record = t294_item
				t296_code := pyRunLoopBody(func() {
					pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_record, "record"), pyBuiltin("dict")}, nil)), nil)
					t297_iter := pyIterate(pyLoadLocal(v_record, "record"))
					for {
						t299_item, t300_ok := t297_iter.next()
						if !t300_ok {
							break
						}
						v_key = t299_item
						t301_code := pyRunLoopBody(func() {
							if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の見出しになるキーは空にできません")}, nil))
							}
							if pyTruthy((!pyContains(pyLoadLocal(v_header, "header"), pyLoadLocal(v_key, "key")))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_header, "header"), "append"), []any{pyLoadLocal(v_key, "key")}, nil)
							}
						})
						if t301_code == 1 {
							break
						}
					}
				})
				if t296_code == 1 {
					break
				}
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_header, "header")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には見出しになるキーがありません")}, nil))
			}
			v_rows = &pyList{items: []any{pyLoadLocal(v_header, "header")}}
			t302_iter := pyIterate(v_records)
			for {
				t304_item, t305_ok := t302_iter.next()
				if !t305_ok {
					break
				}
				v_record = t304_item
				t306_code := pyRunLoopBody(func() {
					pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_record, "record"), pyBuiltin("dict")}, nil)), nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_rows, "rows"), "append"), []any{func() any {
						var v_key any = pyUnbound
						_ = v_key
						var items []any
						t307_iter := pyIterate(pyLoadLocal(v_header, "header"))
						for {
							t308_item, t309_ok := t307_iter.next()
							if !t309_ok {
								break
							}
							v_key = t308_item
							items = append(items, pyCall(pyAttr(pyLoadLocal(v_record, "record"), "get"), []any{pyLoadLocal(v_key, "key"), ""}, nil))
						}
						return &pyList{items: items}
					}()}, nil)
				})
				if t306_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_markdown_table"), []any{pyLoadLocal(v_rows, "rows"), v_line}, pyKwargs("name", v_name))})
		})
	}}, "_data_scalar_text": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t310_bound := pyBind("_data_scalar_text", []string{"value", "line", "name", "place"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t310_bound
		v_value := t310_bound[0]
		v_line := t310_bound[1]
		v_name := t310_bound[2]
		v_place := t310_bound[3]
		var v_text any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_place
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)) {
				v_text = v_value
			} else {
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("bool")}, nil)) {
					v_text = pyCond(pyTruthy(v_value), func() any { return "true" }, func() any { return "false" })
				} else {
					if pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_data_format__is_number, "_is_number"), []any{v_value}, nil)) {
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_math, "math"), "isfinite"), []any{v_value}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_place, 0, ""), "の数値が大きすぎます")}, nil))
						}
						func() {
							defer func() {
								t312_exc := recover()
								if t312_exc == nil {
									return
								}
								if pyExcMatches(t312_exc, pyBuiltin("ValueError")) {
									pyCurrentExc = append(pyCurrentExc, t312_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_place, 0, ""), "の数値が大きすぎます")}, nil))
									return
								}
								panic(t312_exc)
							}()
							v_text = pyCall(pyBuiltin("str"), []any{v_value}, nil)
						}()
					} else {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_place, 0, ""), "に書けるのは文字列か数値か真偽値だけです")}, nil))
					}
				}
			}
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
							t313_item, t314_ok := it0.next()
							if !t314_ok {
								it0 = nil
								return nil, false
							}
							v_char = t313_item
							return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) }), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_place, 0, ""), "に書けない文字が含まれています")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
		})
	}}, "_parse_query_string": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t315_bound := pyBind("_parse_query_string", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t315_bound
		v_text := t315_bound[0]
		v_line := t315_bound[1]
		var v_key any = pyUnbound
		var v_part any = pyUnbound
		var v_raw_key any = pyUnbound
		var v_raw_value any = pyUnbound
		var v_result any = pyUnbound
		var v_separator any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_part
		_ = v_raw_key
		_ = v_raw_value
		_ = v_result
		_ = v_self
		_ = v_separator
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_text, "startswith"), []any{"?"}, nil)) {
				v_text = pySubscript(v_text, &pySlice{start: pyInt(1), stop: nil, step: nil})
			}
			if pyTruthy((!pyTruthy(v_text))) {
				panic(pyReturnSignal{value: pyDictLiteral()})
			}
			if pyTruthy(pyContains(v_text, "#")) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_query_string に # は入れられません")}, nil))
			}
			v_result = pyDictLiteral()
			t316_iter := pyIterate(pyCall(pyAttr(v_text, "split"), []any{"&"}, nil))
			for {
				t318_item, t319_ok := t316_iter.next()
				if !t319_ok {
					break
				}
				v_part = t318_item
				t320_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_part, "part")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_query_string の組は空にできません")}, nil))
					}
					t321_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_part, "part"), "partition"), []any{"="}, nil), 3)
					v_raw_key = t321_unpack[0]
					v_separator = t321_unpack[1]
					v_raw_value = t321_unpack[2]
					v_key = pyCall(pyAttr(v_self, "_decode_query_part"), []any{pyLoadLocal(v_raw_key, "raw_key"), v_line}, nil)
					v_value = pyCond(pyTruthy(pyLoadLocal(v_separator, "separator")), func() any {
						return pyCall(pyAttr(v_self, "_decode_query_part"), []any{pyLoadLocal(v_raw_value, "raw_value"), v_line}, nil)
					}, func() any { return "" })
					if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_query_string のキーは空にできません")}, nil))
					}
					if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_query_string のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
					}
					pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
				})
				if t320_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_decode_query_part": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t322_bound := pyBind("_decode_query_part", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t322_bound
		v_text := t322_bound[0]
		v_line := t322_bound[1]
		var v_decoded any = pyUnbound
		_ = v_decoded
		_ = v_line
		_ = v_text
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_re, "re"), "search"), []any{"%(?![0-9A-Fa-f]{2})", v_text}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_query_string の % の形が違います")}, nil))
			}
			func() {
				defer func() {
					t324_exc := recover()
					if t324_exc == nil {
						return
					}
					if pyExcMatches(t324_exc, pyBuiltin("UnicodeDecodeError")) {
						pyCurrentExc = append(pyCurrentExc, t324_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_query_string を UTF-8 として読めません")}, nil))
						return
					}
					panic(t324_exc)
				}()
				v_decoded = pyCall(pyLoadGlobal(asl__evaluator_data_format_unquote_plus, "unquote_plus"), []any{v_text}, pyKwargs("errors", "strict"))
			}()
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_decoded, "decoded"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t325_item, t326_ok := it0.next()
							if !t326_ok {
								it0 = nil
								return nil, false
							}
							v_char = t325_item
							return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) }), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_query_string に書けない文字が含まれています")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_decoded, "decoded")})
		})
	}}, "_to_query_string": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t327_bound := pyBind("_to_query_string", []string{"target", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t327_bound
		v_target := t327_bound[0]
		v_line := t327_bound[1]
		var v_key any = pyUnbound
		var v_parts any = pyUnbound
		var v_text any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_parts
		_ = v_self
		_ = v_target
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			v_parts = &pyList{items: []any{}}
			t328_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t330_item, t331_ok := t328_iter.next()
				if !t331_ok {
					break
				}
				t332_unpack := pyUnpack(t330_item, 2)
				v_key = t332_unpack[0]
				v_value = t332_unpack[1]
				t333_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_key, "key"))), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_key, "key"))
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
										v_char = t334_item
										return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) }), true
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
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": to_query_string のキーは空や書けない文字にできません")}, nil))
					}
					v_text = pyCall(pyAttr(v_self, "_data_scalar_text"), []any{pyLoadLocal(v_value, "value"), v_line, "to_query_string", pyFStr("キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値")}, nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_parts, "parts"), "append"), []any{pyFStr(pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_data_format_quote_plus, "quote_plus"), []any{pyLoadLocal(v_key, "key")}, pyKwargs("safe", "")), 0, ""), "=", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_data_format_quote_plus, "quote_plus"), []any{pyLoadLocal(v_text, "text")}, pyKwargs("safe", "")), 0, ""))}, nil)
				})
				if t333_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("&", "join"), []any{pyLoadLocal(v_parts, "parts")}, nil), v_line, "to_query_string"}, nil)})
		})
	}}, "_parse_key_values": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t336_bound := pyBind("_parse_key_values", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t336_bound
		v_text := t336_bound[0]
		v_line := t336_bound[1]
		var v_key any = pyUnbound
		var v_number any = pyUnbound
		var v_raw_key any = pyUnbound
		var v_raw_value any = pyUnbound
		var v_result any = pyUnbound
		var v_row any = pyUnbound
		var v_separator any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_number
		_ = v_raw_key
		_ = v_raw_value
		_ = v_result
		_ = v_row
		_ = v_self
		_ = v_separator
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_result = pyDictLiteral()
			t337_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_text, "splitlines"), nil, nil)}, pyKwargs("start", pyInt(1))))
			for {
				t339_item, t340_ok := t337_iter.next()
				if !t340_ok {
					break
				}
				t341_unpack := pyUnpack(t339_item, 2)
				v_number = t341_unpack[0]
				v_row = t341_unpack[1]
				t342_code := pyRunLoopBody(func() {
					v_stripped = pyCall(pyAttr(pyLoadLocal(v_row, "row"), "strip"), nil, nil)
					if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_stripped, "stripped"))), func() any { return pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "startswith"), []any{"#"}, nil) })) {
						panic(pyContinueSignal{})
					}
					t343_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_row, "row"), "partition"), []any{"="}, nil), 3)
					v_raw_key = t343_unpack[0]
					v_separator = t343_unpack[1]
					v_raw_value = t343_unpack[2]
					v_key = pyCall(pyAttr(pyLoadLocal(v_raw_key, "raw_key"), "strip"), nil, nil)
					if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_separator, "separator"))), func() any {
						return (!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_key_values の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目は「キー=値」の形で書いてください")}, nil))
					}
					if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_key_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています（", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目）")}, nil))
					}
					pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(pyLoadLocal(v_raw_value, "raw_value"), "strip"), nil, nil))
				})
				if t342_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_to_key_values": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t344_bound := pyBind("_to_key_values", []string{"target", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t344_bound
		v_target := t344_bound[0]
		v_line := t344_bound[1]
		var v_key any = pyUnbound
		var v_lines any = pyUnbound
		var v_text any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_lines
		_ = v_self
		_ = v_target
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			v_lines = &pyList{items: []any{}}
			t345_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t347_item, t348_ok := t345_iter.next()
				if !t348_ok {
					break
				}
				t349_unpack := pyUnpack(t347_item, 2)
				v_key = t349_unpack[0]
				v_value = t349_unpack[1]
				t350_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": to_key_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
					}
					v_text = pyCall(pyAttr(v_self, "_data_scalar_text"), []any{pyLoadLocal(v_value, "value"), v_line, "to_key_values", pyFStr("キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値")}, nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyFStr(pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "=", pyFStrValue(pyLoadLocal(v_text, "text"), 0, ""), "\n")}, nil)
				})
				if t350_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_lines, "lines")}, nil), v_line, "to_key_values"}, nil)})
		})
	}}, "_is_data_key": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t351_bound := pyBind("_is_data_key", []string{"key"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t351_bound
		v_key := t351_bound[0]
		_ = v_key
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("bool"), []any{v_key}, nil), func() any {
				return (!pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_key)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t352_item, t353_ok := it0.next()
								if !t353_ok {
									it0 = nil
									return nil, false
								}
								v_char = t352_item
								return pyOr(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isspace"), nil, nil), func() any {
									return pyOr(pyContains("#=", pyLoadLocal(v_char, "char")), func() any {
										return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) })
									})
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
				}()}, nil)))
			})})
		})
	}}, "_parse_markdown_table": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t354_bound := pyBind("_parse_markdown_table", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t354_bound
		v_text := t354_bound[0]
		v_line := t354_bound[1]
		var v_cells any = pyUnbound
		var v_number any = pyUnbound
		var v_parsed any = pyUnbound
		var v_row any = pyUnbound
		var v_rows any = pyUnbound
		_ = v_cells
		_ = v_line
		_ = v_number
		_ = v_parsed
		_ = v_row
		_ = v_rows
		_ = v_self
		_ = v_text
		return pyRunFunc(func() {
			v_rows = pyCall(pyAttr(v_text, "splitlines"), nil, nil)
			for pyTruthy(pyAnd(pyLoadLocal(v_rows, "rows"), func() any {
				return (!pyTruthy(pyCall(pyAttr(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), "strip"), nil, nil)))
			})) {
				t356_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(pyLoadLocal(v_rows, "rows"), "pop"), []any{pyInt(0)}, nil)
				})
				if t356_code == 1 {
					break
				}
			}
			for pyTruthy(pyAnd(pyLoadLocal(v_rows, "rows"), func() any {
				return (!pyTruthy(pyCall(pyAttr(pySubscript(pyLoadLocal(v_rows, "rows"), pyUnary("-", pyInt(1))), "strip"), nil, nil)))
			})) {
				t358_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(pyLoadLocal(v_rows, "rows"), "pop"), nil, nil)
				})
				if t358_code == 1 {
					break
				}
			}
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_rows, "rows")}, nil), pyInt(2))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_markdown_table には見出しと区切りの行が必要です")}, nil))
			}
			v_parsed = &pyList{items: []any{}}
			t359_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_rows, "rows")}, pyKwargs("start", pyInt(1))))
			for {
				t361_item, t362_ok := t359_iter.next()
				if !t362_ok {
					break
				}
				t363_unpack := pyUnpack(t361_item, 2)
				v_number = t363_unpack[0]
				v_row = t363_unpack[1]
				t364_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_row, "row"), "strip"), nil, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_markdown_table の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目は空にできません")}, nil))
					}
					v_cells = pyCall(pyAttr(v_self, "_markdown_cells"), []any{pyLoadLocal(v_row, "row")}, nil)
					if pyTruthy((!pyTruthy(pyLoadLocal(v_cells, "cells")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_markdown_table の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目にセルがありません")}, nil))
					}
					if pyTruthy(pyAnd(pyLoadLocal(v_parsed, "parsed"), func() any {
						return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_cells, "cells")}, nil), pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_parsed, "parsed"), pyInt(0))}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_markdown_table の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_cells, "cells")}, nil), 0, ""), " 列ですが、最初の行は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_parsed, "parsed"), pyInt(0))}, nil), 0, ""), " 列です")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_parsed, "parsed"), "append"), []any{pyLoadLocal(v_cells, "cells")}, nil)
				})
				if t364_code == 1 {
					break
				}
			}
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
				var v_cell any = pyUnbound
				_ = v_cell
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pySubscript(pyLoadLocal(v_parsed, "parsed"), pyInt(1)))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t365_item, t366_ok := it0.next()
							if !t366_ok {
								it0 = nil
								return nil, false
							}
							v_cell = t365_item
							return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_re, "re"), "fullmatch"), []any{":?-{3,}:?", pyLoadLocal(v_cell, "cell")}, nil), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_markdown_table の 2 行目は--- の区切りで書いてください")}, nil))
			}
			panic(pyReturnSignal{value: &pyList{items: pyArgList(pyArg(pySubscript(pyLoadLocal(v_parsed, "parsed"), pyInt(0))), pyStarArg(pySubscript(pyLoadLocal(v_parsed, "parsed"), &pySlice{start: pyInt(2), stop: nil, step: nil})))}})
		})
	}}, "_markdown_cells": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t367_bound := pyBind("_markdown_cells", []string{"row"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t367_bound
		v_row := t367_bound[0]
		var v_cells any = pyUnbound
		var v_char any = pyUnbound
		var v_current any = pyUnbound
		var v_index any = pyUnbound
		var v_text any = pyUnbound
		_ = v_cells
		_ = v_char
		_ = v_current
		_ = v_index
		_ = v_row
		_ = v_text
		return pyRunFunc(func() {
			v_text = pyCall(pyAttr(v_row, "strip"), nil, nil)
			v_cells = &pyList{items: []any{}}
			v_current = &pyList{items: []any{}}
			v_index = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil))) {
				t369_code := pyRunLoopBody(func() {
					v_char = pySubscript(pyLoadLocal(v_text, "text"), pyLoadLocal(v_index, "index"))
					if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_char, "char"), "\\"), func() any {
						return pyAnd(pyCompareOp("<", pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil)), func() any {
							return pyEq(pySubscript(pyLoadLocal(v_text, "text"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), "|")
						})
					})) {
						_ = pyCall(pyAttr(pyLoadLocal(v_current, "current"), "append"), []any{"|"}, nil)
						v_index = pyAugAssign("+", pyLoadLocal(v_index, "index"), pyInt(2))
					} else {
						if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "|")) {
							_ = pyCall(pyAttr(pyLoadLocal(v_cells, "cells"), "append"), []any{pyCall(pyAttr(pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_current, "current")}, nil), "strip"), nil, nil)}, nil)
							v_current = &pyList{items: []any{}}
							v_index = pyAugAssign("+", pyLoadLocal(v_index, "index"), pyInt(1))
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_current, "current"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
							v_index = pyAugAssign("+", pyLoadLocal(v_index, "index"), pyInt(1))
						}
					}
				})
				if t369_code == 1 {
					break
				}
			}
			_ = pyCall(pyAttr(pyLoadLocal(v_cells, "cells"), "append"), []any{pyCall(pyAttr(pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_current, "current")}, nil), "strip"), nil, nil)}, nil)
			if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "startswith"), []any{"|"}, nil), func() any {
				return pyAnd(pyLoadLocal(v_cells, "cells"), func() any { return (!pyTruthy(pySubscript(pyLoadLocal(v_cells, "cells"), pyInt(0)))) })
			})) {
				_ = pyCall(pyAttr(pyLoadLocal(v_cells, "cells"), "pop"), []any{pyInt(0)}, nil)
			}
			if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "endswith"), []any{"|"}, nil), func() any {
				return pyAnd((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "endswith"), []any{"\\|"}, nil))), func() any {
					return pyAnd(pyLoadLocal(v_cells, "cells"), func() any { return (!pyTruthy(pySubscript(pyLoadLocal(v_cells, "cells"), pyUnary("-", pyInt(1))))) })
				})
			})) {
				_ = pyCall(pyAttr(pyLoadLocal(v_cells, "cells"), "pop"), nil, nil)
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_cells, "cells")})
		})
	}}, "_to_markdown_table": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t370_bound := pyBind("_to_markdown_table", []string{"rows", "line", "name"}, []any{"to_markdown_table"}, []string{}, []any{}, args, kwargs)
		_ = t370_bound
		v_rows := t370_bound[0]
		v_line := t370_bound[1]
		v_name := t370_bound[2]
		var v_fields any = pyUnbound
		var v_index any = pyUnbound
		var v_lines any = pyUnbound
		var v_row any = pyUnbound
		_ = v_fields
		_ = v_index
		_ = v_line
		_ = v_lines
		_ = v_name
		_ = v_row
		_ = v_rows
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(v_rows))) {
				panic(pyReturnSignal{value: ""})
			}
			v_fields = &pyList{items: []any{}}
			t371_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_rows}, pyKwargs("start", pyInt(1))))
			for {
				t373_item, t374_ok := t371_iter.next()
				if !t374_ok {
					break
				}
				t375_unpack := pyUnpack(t373_item, 2)
				v_index = t375_unpack[0]
				v_row = t375_unpack[1]
				t376_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_row, "row"), pyBuiltin("list")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 行目はリストで書いてください")}, nil))
					}
					if pyTruthy((!pyTruthy(pyLoadLocal(v_row, "row")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 行目は空のリストにできません")}, nil))
					}
					if pyTruthy(pyAnd(pyLoadLocal(v_fields, "fields"), func() any {
						return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_fields, "fields"), pyInt(0))}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 行目は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), 0, ""), " 列ですが、最初の行は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_fields, "fields"), pyInt(0))}, nil), 0, ""), " 列です")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "append"), []any{func() any {
						var v_column any = pyUnbound
						_ = v_column
						var v_value any = pyUnbound
						_ = v_value
						var items []any
						t377_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_row, "row")}, pyKwargs("start", pyInt(1))))
						for {
							t378_item, t379_ok := t377_iter.next()
							if !t379_ok {
								break
							}
							t380_unpack := pyUnpack(t378_item, 2)
							v_column = t380_unpack[0]
							v_value = t380_unpack[1]
							items = append(items, pyCall(pyAttr(pyCall(pyAttr(v_self, "_data_scalar_text"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyFStr(pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 行目 ", pyFStrValue(pyLoadLocal(v_column, "column"), 0, ""), " 列目")}, nil), "replace"), []any{"|", "\\|"}, nil))
						}
						return &pyList{items: items}
					}()}, nil)
				})
				if t376_code == 1 {
					break
				}
			}
			v_lines = &pyList{items: []any{pyBinOp("+", pyBinOp("+", "| ", pyCall(pyAttr(" | ", "join"), []any{pySubscript(pyLoadLocal(v_fields, "fields"), pyInt(0))}, nil)), " |"), pyBinOp("+", pyBinOp("+", "| ", pyCall(pyAttr(" | ", "join"), []any{func() any {
				var v__ any = pyUnbound
				_ = v__
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pySubscript(pyLoadLocal(v_fields, "fields"), pyInt(0)))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t381_item, t382_ok := it0.next()
							if !t382_ok {
								it0 = nil
								return nil, false
							}
							v__ = t381_item
							return "---", true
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
			}()}, nil)), " |")}}
			_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "extend"), []any{func() any {
				var v_row any = pyUnbound
				_ = v_row
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pySubscript(pyLoadLocal(v_fields, "fields"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t383_item, t384_ok := it0.next()
							if !t384_ok {
								it0 = nil
								return nil, false
							}
							v_row = t383_item
							return pyBinOp("+", pyBinOp("+", "| ", pyCall(pyAttr(" | ", "join"), []any{pyLoadLocal(v_row, "row")}, nil)), " |"), true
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
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("", "join"), []any{func() any {
				var v_text any = pyUnbound
				_ = v_text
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
							t385_item, t386_ok := it0.next()
							if !t386_ok {
								it0 = nil
								return nil, false
							}
							v_text = t385_item
							return pyFStr(pyFStrValue(pyLoadLocal(v_text, "text"), 0, ""), "\n"), true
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
			}()}, nil), v_line, v_name}, nil)})
		})
	}}, "_parse_ini": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t387_bound := pyBind("_parse_ini", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t387_bound
		v_text := t387_bound[0]
		v_line := t387_bound[1]
		var v_current any = pyUnbound
		var v_key any = pyUnbound
		var v_number any = pyUnbound
		var v_raw_key any = pyUnbound
		var v_raw_value any = pyUnbound
		var v_result any = pyUnbound
		var v_row any = pyUnbound
		var v_section any = pyUnbound
		var v_separator any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_current
		_ = v_key
		_ = v_line
		_ = v_number
		_ = v_raw_key
		_ = v_raw_value
		_ = v_result
		_ = v_row
		_ = v_section
		_ = v_self
		_ = v_separator
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_result = pyDictLiteral()
			v_current = nil
			t388_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_text, "splitlines"), nil, nil)}, pyKwargs("start", pyInt(1))))
			for {
				t390_item, t391_ok := t388_iter.next()
				if !t391_ok {
					break
				}
				t392_unpack := pyUnpack(t390_item, 2)
				v_number = t392_unpack[0]
				v_row = t392_unpack[1]
				t393_code := pyRunLoopBody(func() {
					v_stripped = pyCall(pyAttr(pyLoadLocal(v_row, "row"), "strip"), nil, nil)
					if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_stripped, "stripped"))), func() any { return pyContains("#;", pySubscript(pyLoadLocal(v_stripped, "stripped"), pyInt(0))) })) {
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "startswith"), []any{"["}, nil)) {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "endswith"), []any{"]"}, nil))), func() any {
							return pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyInt(3))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_ini の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目は「[セクション]」の形で書いてください")}, nil))
						}
						v_section = pyCall(pyAttr(pySubscript(pyLoadLocal(v_stripped, "stripped"), &pySlice{start: pyInt(1), stop: pyUnary("-", pyInt(1)), step: nil}), "strip"), nil, nil)
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_ini_section"), []any{pyLoadLocal(v_section, "section")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_ini のセクション名 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は使えません（", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目）")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_section, "section"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_ini のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' が重なっています（", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目）")}, nil))
						}
						v_current = pyDictLiteral()
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_section, "section"), pyLoadLocal(v_current, "current"))
						panic(pyContinueSignal{})
					}
					t394_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_row, "row"), "partition"), []any{"="}, nil), 3)
					v_raw_key = t394_unpack[0]
					v_separator = t394_unpack[1]
					v_raw_value = t394_unpack[2]
					v_key = pyCall(pyAttr(pyLoadLocal(v_raw_key, "raw_key"), "strip"), nil, nil)
					if pyTruthy(pyIs(pyLoadLocal(v_current, "current"), nil)) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_ini の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目はセクションの外に書けません")}, nil))
					}
					if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_separator, "separator"))), func() any {
						return (!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_ini の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目は「キー=値」の形で書いてください")}, nil))
					}
					if pyTruthy(pyContains(pyLoadLocal(v_current, "current"), pyLoadLocal(v_key, "key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": parse_ini のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています（", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目）")}, nil))
					}
					pySetItem(pyLoadLocal(v_current, "current"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(pyLoadLocal(v_raw_value, "raw_value"), "strip"), nil, nil))
				})
				if t393_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_to_ini": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t395_bound := pyBind("_to_ini", []string{"target", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t395_bound
		v_target := t395_bound[0]
		v_line := t395_bound[1]
		var v_blocks any = pyUnbound
		var v_entries any = pyUnbound
		var v_key any = pyUnbound
		var v_lines any = pyUnbound
		var v_section any = pyUnbound
		var v_text any = pyUnbound
		var v_value any = pyUnbound
		_ = v_blocks
		_ = v_entries
		_ = v_key
		_ = v_line
		_ = v_lines
		_ = v_section
		_ = v_self
		_ = v_target
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			v_blocks = &pyList{items: []any{}}
			t396_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t398_item, t399_ok := t396_iter.next()
				if !t399_ok {
					break
				}
				t400_unpack := pyUnpack(t398_item, 2)
				v_section = t400_unpack[0]
				v_entries = t400_unpack[1]
				t401_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_ini_section"), []any{pyLoadLocal(v_section, "section")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": to_ini のセクション名 '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' は使えません")}, nil))
					}
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entries, "entries"), pyBuiltin("dict")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": to_ini のセクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' の値は辞書で書いてください")}, nil))
					}
					v_lines = &pyList{items: []any{pyFStr("[", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "]")}}
					t402_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "items"), nil, nil))
					for {
						t404_item, t405_ok := t402_iter.next()
						if !t405_ok {
							break
						}
						t406_unpack := pyUnpack(t404_item, 2)
						v_key = t406_unpack[0]
						v_value = t406_unpack[1]
						t407_code := pyRunLoopBody(func() {
							if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_data_key"), []any{pyLoadLocal(v_key, "key")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": to_ini のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は使えません")}, nil))
							}
							v_text = pyCall(pyAttr(v_self, "_data_scalar_text"), []any{pyLoadLocal(v_value, "value"), v_line, "to_ini", pyFStr("セクション '", pyFStrValue(pyLoadLocal(v_section, "section"), 0, ""), "' のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値")}, nil)
							_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyFStr(pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "=", pyFStrValue(pyLoadLocal(v_text, "text"), 0, ""))}, nil)
						})
						if t407_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_blocks, "blocks"), "append"), []any{pyBinOp("+", pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_lines, "lines")}, nil), "\n")}, nil)
				})
				if t401_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_blocks, "blocks")}, nil), v_line, "to_ini"}, nil)})
		})
	}}, "_is_ini_section": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t408_bound := pyBind("_is_ini_section", []string{"section"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t408_bound
		v_section := t408_bound[0]
		_ = v_section
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("bool"), []any{v_section}, nil), func() any {
				return pyAnd(pyEq(v_section, pyCall(pyAttr(v_section, "strip"), nil, nil)), func() any {
					return (!pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(v_section)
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
									return pyOr(pyContains("[]", pyLoadLocal(v_char, "char")), func() any {
										return pyOr(pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32)), func() any { return pyEq(pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)) })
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
					}()}, nil)))
				})
			})})
		})
	}}, "_parse_toml": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t411_bound := pyBind("_parse_toml", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t411_bound
		v_text := t411_bound[0]
		v_line := t411_bound[1]
		var v_converted any = pyUnbound
		var v_detail any = pyUnbound
		var v_error any = pyUnbound
		var v_match any = pyUnbound
		var v_place any = pyUnbound
		var v_value any = pyUnbound
		_ = v_converted
		_ = v_detail
		_ = v_error
		_ = v_line
		_ = v_match
		_ = v_place
		_ = v_self
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			func() {
				defer func() {
					t413_exc := recover()
					if t413_exc == nil {
						return
					}
					if pyExcMatches(t413_exc, pyAttr(pyLoadGlobal(asl__evaluator_data_format_tomllib, "tomllib"), "TOMLDecodeError")) {
						pyCurrentExc = append(pyCurrentExc, t413_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t413_exc
						defer func() {
							v_error = pyUnbound
						}()
						v_detail = pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil)
						v_match = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_re, "re"), "search"), []any{"\\(at line (\\d+), column (\\d+)\\)", pyLoadLocal(v_detail, "detail")}, nil)
						v_place = pyCond(pyTruthy(pyLoadLocal(v_match, "match")), func() any {
							return pyFStr("（TOML の ", pyFStrValue(pyCall(pyAttr(pyLoadLocal(v_match, "match"), "group"), []any{pyInt(1)}, nil), 0, ""), " 行目 ", pyFStrValue(pyCall(pyAttr(pyLoadLocal(v_match, "match"), "group"), []any{pyInt(2)}, nil), 0, ""), " 列目付近）")
						}, func() any { return "" })
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": TOML として読めません", pyFStrValue(pyLoadLocal(v_place, "place"), 0, ""))}, nil))
						return
					}
					if pyExcMatches(t413_exc, pyBuiltin("RecursionError")) {
						pyCurrentExc = append(pyCurrentExc, t413_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": TOML の入れ子が深すぎます")}, nil))
						return
					}
					panic(t413_exc)
				}()
				v_value = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_tomllib, "tomllib"), "loads"), []any{v_text}, nil)
			}()
			v_converted = pyCall(pyAttr(v_self, "_toml_value"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)
			_ = pyCall(pyAttr(v_self, "_check_json_value"), []any{pyLoadLocal(v_converted, "converted"), v_line}, nil)
			pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_converted, "converted"), pyBuiltin("dict")}, nil)), nil)
			panic(pyReturnSignal{value: pyLoadLocal(v_converted, "converted")})
		})
	}}, "_toml_value": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t414_bound := pyBind("_toml_value", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t414_bound
		v_value := t414_bound[0]
		v_line := t414_bound[1]
		_ = v_line
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)) {
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_key any = pyUnbound
					_ = v_key
					result := pyNewDict()
					t415_iter := pyIterate(pyCall(pyAttr(v_value, "items"), nil, nil))
					for {
						t416_item, t417_ok := t415_iter.next()
						if !t417_ok {
							break
						}
						t418_unpack := pyUnpack(t416_item, 2)
						v_key = t418_unpack[0]
						v_item = t418_unpack[1]
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_toml_value"), []any{pyLoadLocal(v_item, "item"), v_line}, nil))
					}
					return result
				}()})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)) {
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t419_iter := pyIterate(v_value)
					for {
						t420_item, t421_ok := t419_iter.next()
						if !t421_ok {
							break
						}
						v_item = t420_item
						items = append(items, pyCall(pyAttr(v_self, "_toml_value"), []any{pyLoadLocal(v_item, "item"), v_line}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_data_format_datetime, "datetime"), "datetime"), pyAttr(pyLoadGlobal(asl__evaluator_data_format_datetime, "datetime"), "date"), pyAttr(pyLoadGlobal(asl__evaluator_data_format_datetime, "datetime"), "time")}}}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_value, "isoformat"), nil, nil)})
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_to_toml": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t422_bound := pyBind("_to_toml", []string{"target", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t422_bound
		v_target := t422_bound[0]
		v_line := t422_bound[1]
		var v_lines any = pyUnbound
		_ = v_line
		_ = v_lines
		_ = v_self
		_ = v_target
		return pyRunFunc(func() {
			v_lines = &pyList{items: []any{}}
			_ = pyCall(pyAttr(v_self, "_toml_table"), []any{v_target, &pyList{items: []any{}}, pyLoadLocal(v_lines, "lines"), v_line, pyCall(pyBuiltin("set"), nil, nil)}, nil)
			if pyTruthy((!pyTruthy(pyLoadLocal(v_lines, "lines")))) {
				panic(pyReturnSignal{value: ""})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_data_text_result"), []any{pyBinOp("+", pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_lines, "lines")}, nil), "\n"), v_line, "to_toml"}, nil)})
		})
	}}, "_toml_table": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t423_bound := pyBind("_toml_table", []string{"table", "path", "lines", "line", "seen"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t423_bound
		v_table := t423_bound[0]
		v_path := t423_bound[1]
		v_lines := t423_bound[2]
		v_line := t423_bound[3]
		v_seen := t423_bound[4]
		var v_deferred any = pyUnbound
		var v_item any = pyUnbound
		var v_key any = pyUnbound
		var v_value any = pyUnbound
		_ = v_deferred
		_ = v_item
		_ = v_key
		_ = v_line
		_ = v_lines
		_ = v_path
		_ = v_seen
		_ = v_self
		_ = v_table
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyContains(v_seen, pyCall(pyBuiltin("id"), []any{v_table}, nil))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 自分自身を含む値は TOML にできません")}, nil))
			}
			_ = pyCall(pyAttr(v_seen, "add"), []any{pyCall(pyBuiltin("id"), []any{v_table}, nil)}, nil)
			func() {
				defer func() {
					_ = pyCall(pyAttr(v_seen, "discard"), []any{pyCall(pyBuiltin("id"), []any{v_table}, nil)}, nil)
				}()
				v_deferred = &pyList{items: []any{}}
				t425_iter := pyIterate(pyCall(pyAttr(v_table, "items"), nil, nil))
				for {
					t427_item, t428_ok := t425_iter.next()
					if !t428_ok {
						break
					}
					t429_unpack := pyUnpack(t427_item, 2)
					v_key = t429_unpack[0]
					v_value = t429_unpack[1]
					t430_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil), func() any {
							return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("list")}, nil), func() any {
								return pyAnd(pyLoadLocal(v_value, "value"), func() any {
									return pyCall(pyBuiltin("all"), []any{func() any {
										var v_item any = pyUnbound
										_ = v_item
										var it0 *pyIter
										innerActive0 := false
										_ = innerActive0
										it0 = pyIterate(pyLoadLocal(v_value, "value"))
										done := false
										var pull func(level int) (any, bool)
										pull = func(level int) (any, bool) {
											switch level {
											case 0:
												for {
													t431_item, t432_ok := it0.next()
													if !t432_ok {
														it0 = nil
														return nil, false
													}
													v_item = t431_item
													return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil), true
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
								})
							})
						})) {
							_ = pyCall(pyAttr(pyLoadLocal(v_deferred, "deferred"), "append"), []any{&pyTuple{items: []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value")}}}, nil)
						} else {
							_ = pyCall(pyAttr(v_lines, "append"), []any{pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_toml_key"), []any{pyLoadLocal(v_key, "key")}, nil), 0, ""), " = ", pyFStrValue(pyCall(pyAttr(v_self, "_toml_inline"), []any{pyLoadLocal(v_value, "value"), v_line, v_seen}, nil), 0, ""))}, nil)
						}
					})
					if t430_code == 1 {
						break
					}
				}
				t433_iter := pyIterate(pyLoadLocal(v_deferred, "deferred"))
				for {
					t435_item, t436_ok := t433_iter.next()
					if !t436_ok {
						break
					}
					t437_unpack := pyUnpack(t435_item, 2)
					v_key = t437_unpack[0]
					v_value = t437_unpack[1]
					t438_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(v_lines, func() any { return pySubscript(v_lines, pyUnary("-", pyInt(1))) })) {
							_ = pyCall(pyAttr(v_lines, "append"), []any{""}, nil)
						}
						if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil)) {
							_ = pyCall(pyAttr(v_lines, "append"), []any{pyFStr("[", pyFStrValue(pyCall(pyAttr(v_self, "_toml_path"), []any{&pyList{items: pyArgList(pyStarArg(v_path), pyArg(pyLoadLocal(v_key, "key")))}}, nil), 0, ""), "]")}, nil)
							_ = pyCall(pyAttr(v_self, "_toml_table"), []any{pyLoadLocal(v_value, "value"), &pyList{items: pyArgList(pyStarArg(v_path), pyArg(pyLoadLocal(v_key, "key")))}, v_lines, v_line, v_seen}, nil)
						} else {
							pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("list")}, nil)), nil)
							t439_iter := pyIterate(pyLoadLocal(v_value, "value"))
							for {
								t441_item, t442_ok := t439_iter.next()
								if !t442_ok {
									break
								}
								v_item = t441_item
								t443_code := pyRunLoopBody(func() {
									if pyTruthy(pyAnd(v_lines, func() any { return pySubscript(v_lines, pyUnary("-", pyInt(1))) })) {
										_ = pyCall(pyAttr(v_lines, "append"), []any{""}, nil)
									}
									_ = pyCall(pyAttr(v_lines, "append"), []any{pyFStr("[[", pyFStrValue(pyCall(pyAttr(v_self, "_toml_path"), []any{&pyList{items: pyArgList(pyStarArg(v_path), pyArg(pyLoadLocal(v_key, "key")))}}, nil), 0, ""), "]]")}, nil)
									_ = pyCall(pyAttr(v_self, "_toml_table"), []any{pyLoadLocal(v_item, "item"), &pyList{items: pyArgList(pyStarArg(v_path), pyArg(pyLoadLocal(v_key, "key")))}, v_lines, v_line, v_seen}, nil)
								})
								if t443_code == 1 {
									break
								}
							}
						}
					})
					if t438_code == 1 {
						break
					}
				}
			}()
		})
	}}, "_toml_inline": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t444_bound := pyBind("_toml_inline", []string{"value", "line", "seen"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t444_bound
		v_value := t444_bound[0]
		v_line := t444_bound[1]
		v_seen := t444_bound[2]
		var v_inner any = pyUnbound
		_ = v_inner
		_ = v_line
		_ = v_seen
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_toml_string"), []any{v_value}, nil)})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("bool")}, nil)) {
				panic(pyReturnSignal{value: pyCond(pyTruthy(v_value), func() any { return "true" }, func() any { return "false" })})
			}
			if pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_data_format__is_number, "_is_number"), []any{v_value}, nil)) {
				if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_math, "math"), "isfinite"), []any{v_value}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 大きすぎる数値は TOML にできません")}, nil))
				}
				func() {
					defer func() {
						t446_exc := recover()
						if t446_exc == nil {
							return
						}
						if pyExcMatches(t446_exc, pyBuiltin("ValueError")) {
							pyCurrentExc = append(pyCurrentExc, t446_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎて TOML にできません")}, nil))
							return
						}
						panic(t446_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyBuiltin("repr"), []any{v_value}, nil)})
				}()
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil)) {
				if pyTruthy(pyContains(v_seen, pyCall(pyBuiltin("id"), []any{v_value}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 自分自身を含む値は TOML にできません")}, nil))
				}
				_ = pyCall(pyAttr(v_seen, "add"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
				func() {
					defer func() {
						_ = pyCall(pyAttr(v_seen, "discard"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
					}()
					if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)) {
						v_inner = pyCall(pyAttr(", ", "join"), []any{func() any {
							var v_item any = pyUnbound
							_ = v_item
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(v_value)
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t448_item, t449_ok := it0.next()
										if !t449_ok {
											it0 = nil
											return nil, false
										}
										v_item = t448_item
										return pyCall(pyAttr(v_self, "_toml_inline"), []any{pyLoadLocal(v_item, "item"), v_line, v_seen}, nil), true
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
						panic(pyReturnSignal{value: pyFStr("[", pyFStrValue(pyLoadLocal(v_inner, "inner"), 0, ""), "]")})
					}
					v_inner = pyCall(pyAttr(", ", "join"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_key any = pyUnbound
						_ = v_key
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(v_value, "items"), nil, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t450_item, t451_ok := it0.next()
									if !t451_ok {
										it0 = nil
										return nil, false
									}
									t452_unpack := pyUnpack(t450_item, 2)
									v_key = t452_unpack[0]
									v_item = t452_unpack[1]
									return pyFStr(pyFStrValue(pyCall(pyAttr(v_self, "_toml_key"), []any{pyLoadLocal(v_key, "key")}, nil), 0, ""), " = ", pyFStrValue(pyCall(pyAttr(v_self, "_toml_inline"), []any{pyLoadLocal(v_item, "item"), v_line, v_seen}, nil), 0, "")), true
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
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", "{", pyLoadLocal(v_inner, "inner")), "}")})
				}()
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": to_toml に書けるのは文字列か数値か真偽値かリストか辞書だけです")}, nil))
		})
	}}, "_toml_string": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t453_bound := pyBind("_toml_string", []string{"text"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t453_bound
		v_text := t453_bound[0]
		_ = v_text
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_json, "json"), "dumps"), []any{v_text}, pyKwargs("ensure_ascii", false)), "replace"), []any{"\x7f", "\\u007F"}, nil)})
		})
	}}, "_toml_key": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t454_bound := pyBind("_toml_key", []string{"key"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t454_bound
		v_key := t454_bound[0]
		_ = v_cls
		_ = v_key
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_data_format_re, "re"), "fullmatch"), []any{"[A-Za-z0-9_-]+", v_key}, nil)) {
				panic(pyReturnSignal{value: v_key})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_cls, "_toml_string"), []any{v_key}, nil)})
		})
	}}, "_toml_path": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t455_bound := pyBind("_toml_path", []string{"path"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t455_bound
		v_path := t455_bound[0]
		_ = v_cls
		_ = v_path
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr(".", "join"), []any{func() any {
				var v_key any = pyUnbound
				_ = v_key
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(v_path)
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t456_item, t457_ok := it0.next()
							if !t457_ok {
								it0 = nil
								return nil, false
							}
							v_key = t456_item
							return pyCall(pyAttr(v_cls, "_toml_key"), []any{pyLoadLocal(v_key, "key")}, nil), true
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
	}}, "_csv_column": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t458_bound := pyBind("_csv_column", []string{"values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t458_bound
		v_values := t458_bound[0]
		v_line := t458_bound[1]
		var v_column any = pyUnbound
		var v_delimiter any = pyUnbound
		var v_header any = pyUnbound
		var v_index any = pyUnbound
		var v_parsed any = pyUnbound
		var v_text any = pyUnbound
		_ = v_column
		_ = v_delimiter
		_ = v_header
		_ = v_index
		_ = v_line
		_ = v_parsed
		_ = v_self
		_ = v_text
		_ = v_values
		return pyRunFunc(func() {
			v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{"csv_column", &pyList{items: pyArgList(pyArg(pySubscript(v_values, pyInt(0))), pyStarArg(pySubscript(v_values, &pySlice{start: pyInt(2), stop: nil, step: nil})))}, v_line}, nil)
			v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, "csv_column"}, nil)
			v_parsed = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
			if pyTruthy((!pyTruthy(pyLoadLocal(v_parsed, "parsed")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_column には見出しの行が必要です")}, nil))
			}
			v_header = pySubscript(pySubscript(pyLoadLocal(v_parsed, "parsed"), pyInt(0)), pyInt(0))
			v_column = pySubscript(v_values, pyInt(1))
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_column, "column"), pyBuiltin("str")}, nil)) {
				if pyTruthy((!pyContains(pyLoadLocal(v_header, "header"), pyLoadLocal(v_column, "column")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_column の列 '", pyFStrValue(pyLoadLocal(v_column, "column"), 0, ""), "' は見出しにありません")}, nil))
				}
				v_index = pyCall(pyAttr(pyLoadLocal(v_header, "header"), "index"), []any{pyLoadLocal(v_column, "column")}, nil)
			} else {
				if pyTruthy(pyAnd(pyCall(pyLoadGlobal(asl__evaluator_data_format__is_number, "_is_number"), []any{pyLoadLocal(v_column, "column")}, nil), func() any {
					return pyAnd((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_column, "column"), pyBuiltin("bool")}, nil))), func() any {
						return pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_column, "column"), pyBuiltin("float")}, nil))), func() any { return pyCall(pyAttr(pyLoadLocal(v_column, "column"), "is_integer"), nil, nil) })
					})
				})) {
					v_index = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_column, "column")}, nil)
					if pyTruthy((!pyTruthy(func() bool {
						t459_cmp := pyInt(0)
						t460_cmp := pyLoadLocal(v_index, "index")
						if !pyCompareOp("<=", t459_cmp, t460_cmp) {
							return false
						}
						t461_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_header, "header")}, nil)
						if !pyCompareOp("<", t460_cmp, t461_cmp) {
							return false
						}
						return true
					}()))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_column の列の位置は 0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_header, "header")}, nil), pyInt(1)), 0, ""), " までです")}, nil))
					}
				} else {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": csv_column の列は見出しの名前か0 始まりの位置で書いてください")}, nil))
				}
			}
			panic(pyReturnSignal{value: func() any {
				var v__ any = pyUnbound
				_ = v__
				var v_row any = pyUnbound
				_ = v_row
				var items []any
				t462_iter := pyIterate(pySubscript(pyLoadLocal(v_parsed, "parsed"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t463_item, t464_ok := t462_iter.next()
					if !t464_ok {
						break
					}
					t465_unpack := pyUnpack(t463_item, 2)
					v_row = t465_unpack[0]
					v__ = t465_unpack[1]
					items = append(items, pySubscript(pyLoadLocal(v_row, "row"), pyLoadLocal(v_index, "index")))
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_sort_csv": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t466_bound := pyBind("_sort_csv", []string{"values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t466_bound
		v_values := t466_bound[0]
		v_line := t466_bound[1]
		var v_column any = pyUnbound
		var v_delimiter any = pyUnbound
		var v_header any = pyUnbound
		var v_index any = pyUnbound
		var v_parsed any = pyUnbound
		var v_rows any = pyUnbound
		var v_text any = pyUnbound
		_ = v_column
		_ = v_delimiter
		_ = v_header
		_ = v_index
		_ = v_line
		_ = v_parsed
		_ = v_rows
		_ = v_self
		_ = v_text
		_ = v_values
		return pyRunFunc(func() {
			v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{"sort_csv", &pyList{items: pyArgList(pyArg(pySubscript(v_values, pyInt(0))), pyStarArg(pySubscript(v_values, &pySlice{start: pyInt(2), stop: nil, step: nil})))}, v_line}, nil)
			v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, "sort_csv"}, nil)
			v_parsed = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
			if pyTruthy((!pyTruthy(pyLoadLocal(v_parsed, "parsed")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_csv には見出しの行が必要です")}, nil))
			}
			v_header = pySubscript(pySubscript(pyLoadLocal(v_parsed, "parsed"), pyInt(0)), pyInt(0))
			v_column = pySubscript(v_values, pyInt(1))
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_column, "column"), pyBuiltin("str")}, nil)) {
				if pyTruthy((!pyContains(pyLoadLocal(v_header, "header"), pyLoadLocal(v_column, "column")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_csv の列 '", pyFStrValue(pyLoadLocal(v_column, "column"), 0, ""), "' は見出しにありません")}, nil))
				}
				v_index = pyCall(pyAttr(pyLoadLocal(v_header, "header"), "index"), []any{pyLoadLocal(v_column, "column")}, nil)
			} else {
				if pyTruthy(pyAnd(pyCall(pyLoadGlobal(asl__evaluator_data_format__is_number, "_is_number"), []any{pyLoadLocal(v_column, "column")}, nil), func() any {
					return pyAnd((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_column, "column"), pyBuiltin("bool")}, nil))), func() any {
						return pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_column, "column"), pyBuiltin("float")}, nil))), func() any { return pyCall(pyAttr(pyLoadLocal(v_column, "column"), "is_integer"), nil, nil) })
					})
				})) {
					v_index = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_column, "column")}, nil)
					if pyTruthy((!pyTruthy(func() bool {
						t467_cmp := pyInt(0)
						t468_cmp := pyLoadLocal(v_index, "index")
						if !pyCompareOp("<=", t467_cmp, t468_cmp) {
							return false
						}
						t469_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_header, "header")}, nil)
						if !pyCompareOp("<", t468_cmp, t469_cmp) {
							return false
						}
						return true
					}()))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_csv の列の位置は 0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_header, "header")}, nil), pyInt(1)), 0, ""), " までです")}, nil))
					}
				} else {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_data_format_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_csv の列は見出しの名前か0 始まりの位置で書いてください")}, nil))
				}
			}
			v_rows = func() any {
				var v__ any = pyUnbound
				_ = v__
				var v_row any = pyUnbound
				_ = v_row
				var items []any
				t470_iter := pyIterate(pySubscript(pyLoadLocal(v_parsed, "parsed"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t471_item, t472_ok := t470_iter.next()
					if !t472_ok {
						break
					}
					t473_unpack := pyUnpack(t471_item, 2)
					v_row = t473_unpack[0]
					v__ = t473_unpack[1]
					items = append(items, pyLoadLocal(v_row, "row"))
				}
				return &pyList{items: items}
			}()
			_ = pyCall(pyAttr(pyLoadLocal(v_rows, "rows"), "sort"), nil, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t474_bound := pyBind("<lambda>", []string{"row"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t474_bound
				v_row := t474_bound[0]
				_ = v_row
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: pySubscript(v_row, pyLoadLocal(v_index, "index"))})
				})
			}}))
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_text"), []any{&pyList{items: pyArgList(pyArg(pyLoadLocal(v_header, "header")), pyStarArg(pyLoadLocal(v_rows, "rows")))}, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
		})
	}}, "_json_depth": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t475_bound := pyBind("_json_depth", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t475_bound
		v_value := t475_bound[0]
		v_line := t475_bound[1]
		_ = v_line
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(v_self, "_check_json_value"), []any{v_value, v_line}, pyKwargs("for_write", true))
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_json_depth_inner"), []any{v_value, v_line}, nil)})
		})
	}}, "_json_depth_inner": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t476_bound := pyBind("_json_depth_inner", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t476_bound
		v_value := t476_bound[0]
		v_line := t476_bound[1]
		_ = v_line
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)) {
				if pyTruthy((!pyTruthy(v_value))) {
					panic(pyReturnSignal{value: pyInt(1)})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyInt(1), pyCall(pyBuiltin("max"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(v_value, "values"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t477_item, t478_ok := it0.next()
								if !t478_ok {
									it0 = nil
									return nil, false
								}
								v_item = t477_item
								return pyCall(pyAttr(v_self, "_json_depth_inner"), []any{pyLoadLocal(v_item, "item"), v_line}, nil), true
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
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)) {
				if pyTruthy((!pyTruthy(v_value))) {
					panic(pyReturnSignal{value: pyInt(1)})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyInt(1), pyCall(pyBuiltin("max"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_value)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t479_item, t480_ok := it0.next()
								if !t480_ok {
									it0 = nil
									return nil, false
								}
								v_item = t479_item
								return pyCall(pyAttr(v_self, "_json_depth_inner"), []any{pyLoadLocal(v_item, "item"), v_line}, nil), true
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
			panic(pyReturnSignal{value: pyInt(0)})
		})
	}}}, t1_classVars)
	asl__evaluator_data_format__DataFormatMixin = t481_class
}
