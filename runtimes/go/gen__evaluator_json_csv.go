// 📌 生成コード: src/asl/_evaluator_json_csv.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_json_csv_AslRuntimeError any = pyUnbound
var asl__evaluator_json_csv__JsonCsvMixin any = pyUnbound
var asl__evaluator_json_csv__is_number any = pyUnbound
var asl__evaluator_json_csv_csv any = pyUnbound
var asl__evaluator_json_csv_io any = pyUnbound
var asl__evaluator_json_csv_json any = pyUnbound
var asl__evaluator_json_csv_math any = pyUnbound

func aslInit__evaluator_json_csv() {
	__name__ := "asl._evaluator_json_csv"
	_ = __name__
	asl__evaluator_json_csv_csv = pyModuleOf("csv")
	asl__evaluator_json_csv_io = pyModuleOf("io")
	asl__evaluator_json_csv_json = pyModuleOf("json")
	asl__evaluator_json_csv_math = pyModuleOf("math")
	asl__evaluator_json_csv_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_json_csv__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t121_class := pyMakeClass("_JsonCsvMixin", []any{}, map[string]*pyMethod{"_json_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_json_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_error any = pyUnbound
		var v_indent any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_items any = pyUnbound
		var v_lines any = pyUnbound
		var v_text any = pyUnbound
		var v_value any = pyUnbound
		_ = v_error
		_ = v_indent
		_ = v_index
		_ = v_item
		_ = v_items
		_ = v_line
		_ = v_lines
		_ = v_name
		_ = v_self
		_ = v_text
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_valid_json", "is_valid_json_lines"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				func() {
					defer func() {
						t4_exc := recover()
						if t4_exc == nil {
							return
						}
						if pyExcMatches(t4_exc, pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError")) {
							pyCurrentExc = append(pyCurrentExc, t4_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t4_exc)
					}()
					if pyTruthy(pyEq(v_name, "is_valid_json")) {
						_ = pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					} else {
						_ = pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
					}
				}()
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"parse_json", "format_json", "minify_json", "sort_json", "json_keys"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_value = pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)
				if pyTruthy(pyEq(v_name, "parse_json")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
				}
				if pyTruthy(pyEq(v_name, "json_keys")) {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": json_keys に渡せるのは辞書の JSON だけです")}, nil))
					}
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_value, "value"), "keys"), nil, nil)}, nil)})
				}
				if pyTruthy(pyEq(v_name, "minify_json")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_value, "value"), v_line}, pyKwargs("compact", true))})
				}
				v_indent = pyCall(pyAttr(v_self, "_json_indent"), []any{v_name, v_values, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_value, "value"), v_line}, pyKwargs("indent", pyLoadLocal(v_indent, "indent"), "sort_keys", pyEq(v_name, "sort_json")))})
			}
			if pyTruthy(pyEq(v_name, "parse_json_lines")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_parse_json_lines_text"), []any{pyLoadLocal(v_text, "text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "to_json_lines")) {
				v_items = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_lines = &pyList{items: []any{}}
				t5_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_items, "items")}, pyKwargs("start", pyInt(1))))
				for {
					t7_item, t8_ok := t5_iter.next()
					if !t8_ok {
						break
					}
					t9_unpack := pyUnpack(t7_item, 2)
					v_index = t9_unpack[0]
					v_item = t9_unpack[1]
					t10_code := pyRunLoopBody(func() {
						func() {
							defer func() {
								t12_exc := recover()
								if t12_exc == nil {
									return
								}
								if pyExcMatches(t12_exc, pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError")) {
									pyCurrentExc = append(pyCurrentExc, t12_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									v_error = t12_exc
									defer func() {
										v_error = pyUnbound
									}()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr(pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), "（", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目の要素）")}, nil))
									return
								}
								panic(t12_exc)
							}()
							_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyCall(pyAttr(v_self, "_dump_json"), []any{pyLoadLocal(v_item, "item"), v_line}, nil)}, nil)
						}()
					})
					if t10_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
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
								t13_item, t14_ok := it0.next()
								if !t14_ok {
									it0 = nil
									return nil, false
								}
								v_text = t13_item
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
				}()}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"to_json_pretty", "to_json_sorted"}}, v_name)) {
				v_indent = pyCall(pyAttr(v_self, "_json_indent"), []any{v_name, v_values, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pySubscript(v_values, pyInt(0)), v_line}, pyKwargs("indent", pyLoadLocal(v_indent, "indent"), "sort_keys", pyEq(v_name, "to_json_sorted")))})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_dump_json"), []any{pySubscript(v_values, pyInt(0)), v_line}, nil)})
		})
	}}, "_parse_json_lines_text": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t15_bound := pyBind("_parse_json_lines_text", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t15_bound
		v_text := t15_bound[0]
		v_line := t15_bound[1]
		var v_error any = pyUnbound
		var v_number any = pyUnbound
		var v_result any = pyUnbound
		var v_row any = pyUnbound
		_ = v_error
		_ = v_line
		_ = v_number
		_ = v_result
		_ = v_row
		_ = v_self
		_ = v_text
		return pyRunFunc(func() {
			v_result = &pyList{items: []any{}}
			t16_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_text, "splitlines"), nil, nil)}, pyKwargs("start", pyInt(1))))
			for {
				t18_item, t19_ok := t16_iter.next()
				if !t19_ok {
					break
				}
				t20_unpack := pyUnpack(t18_item, 2)
				v_number = t20_unpack[0]
				v_row = t20_unpack[1]
				t21_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_row, "row"), "strip"), nil, nil)))) {
						panic(pyContinueSignal{})
					}
					func() {
						defer func() {
							t23_exc := recover()
							if t23_exc == nil {
								return
							}
							if pyExcMatches(t23_exc, pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError")) {
								pyCurrentExc = append(pyCurrentExc, t23_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t23_exc
								defer func() {
									v_error = pyUnbound
								}()
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr(pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), "（JSON Lines の ", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), " 行目）")}, nil))
								return
							}
							panic(t23_exc)
						}()
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_parse_json_text"), []any{pyLoadLocal(v_row, "row"), v_line}, nil)}, nil)
					}()
				})
				if t21_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_parse_json_text": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t24_bound := pyBind("_parse_json_text", []string{"text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t24_bound
		v_text := t24_bound[0]
		v_line := t24_bound[1]
		var v_error any = pyUnbound
		var v_value any = pyUnbound
		_ = v_error
		_ = v_line
		_ = v_self
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			func() {
				defer func() {
					t26_exc := recover()
					if t26_exc == nil {
						return
					}
					if pyExcMatches(t26_exc, pyAttr(pyLoadGlobal(asl__evaluator_json_csv_json, "json"), "JSONDecodeError")) {
						pyCurrentExc = append(pyCurrentExc, t26_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t26_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": JSON として読めません（JSON の ", pyFStrValue(pyAttr(pyLoadLocal(v_error, "error"), "lineno"), 0, ""), " 行目 ", pyFStrValue(pyAttr(pyLoadLocal(v_error, "error"), "colno"), 0, ""), " 列目付近）")}, nil))
						return
					}
					if pyExcMatches(t26_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t26_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": JSON の数値が大きすぎます")}, nil))
						return
					}
					if pyExcMatches(t26_exc, pyBuiltin("RecursionError")) {
						pyCurrentExc = append(pyCurrentExc, t26_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": JSON の入れ子が深すぎます")}, nil))
						return
					}
					panic(t26_exc)
				}()
				v_value = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_json_csv_json, "json"), "loads"), []any{v_text}, nil)
			}()
			_ = pyCall(pyAttr(v_self, "_check_json_value"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)
			panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
		})
	}}, "_dump_json": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t27_bound := pyBind("_dump_json", []string{"value", "line"}, []any{}, []string{"indent", "compact", "sort_keys"}, []any{nil, false, false}, args, kwargs)
		_ = t27_bound
		v_value := t27_bound[0]
		v_line := t27_bound[1]
		v_indent := t27_bound[2]
		v_compact := t27_bound[3]
		v_sort_keys := t27_bound[4]
		_ = v_compact
		_ = v_indent
		_ = v_line
		_ = v_self
		_ = v_sort_keys
		_ = v_value
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(v_self, "_check_json_value"), []any{v_value, v_line}, pyKwargs("for_write", true))
			func() {
				defer func() {
					t29_exc := recover()
					if t29_exc == nil {
						return
					}
					if pyExcMatches(t29_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t29_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎて JSON にできません")}, nil))
						return
					}
					if pyExcMatches(t29_exc, pyBuiltin("RecursionError")) {
						pyCurrentExc = append(pyCurrentExc, t29_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 入れ子が深すぎて JSON にできません")}, nil))
						return
					}
					panic(t29_exc)
				}()
				if pyTruthy(v_compact) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_json_csv_json, "json"), "dumps"), []any{v_value}, pyKwargs("ensure_ascii", false, "separators", &pyTuple{items: []any{",", ":"}}, "sort_keys", v_sort_keys))})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_json_csv_json, "json"), "dumps"), []any{v_value}, pyKwargs("ensure_ascii", false, "indent", v_indent, "sort_keys", v_sort_keys))})
			}()
		})
	}}, "_json_indent": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t30_bound := pyBind("_json_indent", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t30_bound
		v_name := t30_bound[0]
		v_values := t30_bound[1]
		v_line := t30_bound[2]
		var v_width any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_values
		_ = v_width
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))) {
				panic(pyReturnSignal{value: pyInt(2)})
			}
			v_width = pySubscript(v_values, pyInt(1))
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_json_csv__is_number, "_is_number"), []any{pyLoadLocal(v_width, "width")}, nil))), func() any {
				return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_width, "width"), pyBuiltin("float")}, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_width, "width"), "is_integer"), nil, nil))) })
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の字下げの幅は整数で書いてください")}, nil))
			}
			if pyTruthy((!pyTruthy(func() bool {
				t31_cmp := pyInt(0)
				t32_cmp := pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_width, "width")}, nil)
				if !pyCompareOp("<=", t31_cmp, t32_cmp) {
					return false
				}
				t33_cmp := pyInt(8)
				if !pyCompareOp("<=", t32_cmp, t33_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の字下げの幅は0 から 8 までです")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_width, "width")}, nil)})
		})
	}}, "_check_json_value": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t34_bound := pyBind("_check_json_value", []string{"value", "line"}, []any{}, []string{"for_write"}, []any{false}, args, kwargs)
		_ = t34_bound
		v_value := t34_bound[0]
		v_line := t34_bound[1]
		v_for_write := t34_bound[2]
		_ = v_cls
		_ = v_for_write
		_ = v_line
		_ = v_value
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(v_cls, "_check_json_inner"), []any{v_value, v_line, v_for_write, pyCall(pyBuiltin("set"), nil, nil)}, nil)
		})
	}}, "_check_json_inner": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t35_bound := pyBind("_check_json_inner", []string{"value", "line", "for_write", "seen"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t35_bound
		v_value := t35_bound[0]
		v_line := t35_bound[1]
		v_for_write := t35_bound[2]
		v_seen := t35_bound[3]
		var v_item any = pyUnbound
		var v_items any = pyUnbound
		_ = v_cls
		_ = v_for_write
		_ = v_item
		_ = v_items
		_ = v_line
		_ = v_seen
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyIs(v_value, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": JSON の null はこの言語の値にできません")}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_json_csv_math, "math"), "isfinite"), []any{v_value}, nil)))
			})) {
				if pyTruthy(v_for_write) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 大きすぎる数値は JSON にできません")}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": JSON として読めません（数値が大きすぎます）")}, nil))
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil)) {
				if pyTruthy(pyContains(v_seen, pyCall(pyBuiltin("id"), []any{v_value}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 自分自身を含む値は JSON にできません")}, nil))
				}
				_ = pyCall(pyAttr(v_seen, "add"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
				func() {
					defer func() {
						_ = pyCall(pyAttr(v_seen, "discard"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
					}()
					defer func() {
						t37_exc := recover()
						if t37_exc == nil {
							return
						}
						if pyExcMatches(t37_exc, pyBuiltin("RecursionError")) {
							pyCurrentExc = append(pyCurrentExc, t37_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 入れ子が深すぎます")}, nil))
							return
						}
						panic(t37_exc)
					}()
					v_items = pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)), func() any { return pyCall(pyAttr(v_value, "values"), nil, nil) }, func() any { return v_value })
					t38_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t40_item, t41_ok := t38_iter.next()
						if !t41_ok {
							break
						}
						v_item = t40_item
						t42_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(v_cls, "_check_json_inner"), []any{pyLoadLocal(v_item, "item"), v_line, v_for_write, v_seen}, nil)
						})
						if t42_code == 1 {
							break
						}
					}
				}()
			}
		})
	}}, "_csv_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t43_bound := pyBind("_csv_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t43_bound
		v_name := t43_bound[0]
		v_values := t43_bound[1]
		v_line := t43_bound[2]
		var v_delimiter any = pyUnbound
		var v_records any = pyUnbound
		var v_rows any = pyUnbound
		var v_text any = pyUnbound
		_ = v_delimiter
		_ = v_line
		_ = v_name
		_ = v_records
		_ = v_rows
		_ = v_self
		_ = v_text
		_ = v_values
		return pyRunFunc(func() {
			v_delimiter = pyCall(pyAttr(v_self, "_csv_delimiter"), []any{v_name, v_values, v_line}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"parse_csv", "parse_csv_records", "is_valid_csv", "csv_header", "csv_shape"}}, v_name)) {
				v_text = pySubscript(v_values, pyInt(0))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_text, "text"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは文字列だけです")}, nil))
				}
				if pyTruthy(pyEq(v_name, "is_valid_csv")) {
					func() {
						defer func() {
							t45_exc := recover()
							if t45_exc == nil {
								return
							}
							if pyExcMatches(t45_exc, pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError")) {
								pyCurrentExc = append(pyCurrentExc, t45_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								panic(pyReturnSignal{value: false})
							}
							panic(t45_exc)
						}()
						_ = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
					}()
					panic(pyReturnSignal{value: true})
				}
				v_rows = pyCall(pyAttr(v_self, "_parse_csv_rows"), []any{pyLoadLocal(v_text, "text"), v_line, pyLoadLocal(v_delimiter, "delimiter")}, nil)
				if pyTruthy(pyEq(v_name, "parse_csv")) {
					panic(pyReturnSignal{value: func() any {
						var v__ any = pyUnbound
						_ = v__
						var v_row any = pyUnbound
						_ = v_row
						var items []any
						t46_iter := pyIterate(pyLoadLocal(v_rows, "rows"))
						for {
							t47_item, t48_ok := t46_iter.next()
							if !t48_ok {
								break
							}
							t49_unpack := pyUnpack(t47_item, 2)
							v_row = t49_unpack[0]
							v__ = t49_unpack[1]
							items = append(items, pyLoadLocal(v_row, "row"))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "csv_header")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_rows, "rows")), func() any {
						return pyCall(pyBuiltin("list"), []any{pySubscript(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), pyInt(0))}, nil)
					}, func() any { return &pyList{items: []any{}} })})
				}
				if pyTruthy(pyEq(v_name, "csv_shape")) {
					panic(pyReturnSignal{value: pyDictLiteral("rows", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_rows, "rows")}, nil), "columns", pyCond(pyTruthy(pyLoadLocal(v_rows, "rows")), func() any {
						return pyCall(pyBuiltin("len"), []any{pySubscript(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), pyInt(0))}, nil)
					}, func() any { return pyInt(0) }))})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_records"), []any{pyLoadLocal(v_rows, "rows"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "to_csv")) {
				v_rows = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_csv_text"), []any{pyLoadLocal(v_rows, "rows"), v_line, v_name, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
			}
			v_records = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_to_csv_records_text"), []any{pyLoadLocal(v_records, "records"), v_line, v_name, pyLoadLocal(v_delimiter, "delimiter")}, nil)})
		})
	}}, "_csv_delimiter": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t50_bound := pyBind("_csv_delimiter", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t50_bound
		v_name := t50_bound[0]
		v_values := t50_bound[1]
		v_line := t50_bound[2]
		var v_delimiter any = pyUnbound
		_ = v_delimiter
		_ = v_line
		_ = v_name
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))) {
				panic(pyReturnSignal{value: ","})
			}
			v_delimiter = pySubscript(v_values, pyInt(1))
			if pyTruthy(pyEq(pyLoadLocal(v_delimiter, "delimiter"), "tab")) {
				panic(pyReturnSignal{value: "\t"})
			}
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_delimiter, "delimiter"), pyBuiltin("str")}, nil))), func() any {
				return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_delimiter, "delimiter")}, nil), pyInt(1)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の区切り文字は1 文字の文字列か \"tab\" で書いてください")}, nil))
			}
			if pyTruthy(pyContains("\"\r\n\ufeff\x00", pyLoadLocal(v_delimiter, "delimiter"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の区切り文字にその文字は使えません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_delimiter, "delimiter")})
		})
	}}, "_parse_csv_rows": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t51_bound := pyBind("_parse_csv_rows", []string{"text", "line", "delimiter"}, []any{","}, []string{}, []any{}, args, kwargs)
		_ = t51_bound
		v_text := t51_bound[0]
		v_line := t51_bound[1]
		v_delimiter := t51_bound[2]
		var v_reader any = pyUnbound
		var v_row any = pyUnbound
		var v_rows any = pyUnbound
		_ = v_delimiter
		_ = v_line
		_ = v_reader
		_ = v_row
		_ = v_rows
		_ = v_text
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_text, "startswith"), []any{"\ufeff"}, nil)) {
				v_text = pySubscript(v_text, &pySlice{start: pyInt(1), stop: nil, step: nil})
			}
			v_reader = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_json_csv_csv, "csv"), "reader"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_json_csv_io, "io"), "StringIO"), []any{v_text}, pyKwargs("newline", ""))}, pyKwargs("delimiter", v_delimiter, "strict", true))
			v_rows = &pyList{items: []any{}}
			func() {
				defer func() {
					t53_exc := recover()
					if t53_exc == nil {
						return
					}
					if pyExcMatches(t53_exc, pyAttr(pyLoadGlobal(asl__evaluator_json_csv_csv, "csv"), "Error")) {
						pyCurrentExc = append(pyCurrentExc, t53_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": CSV として読めません（CSV の ", pyFStrValue(pyCall(pyBuiltin("max"), []any{pyAttr(pyLoadLocal(v_reader, "reader"), "line_num"), pyInt(1)}, nil), 0, ""), " 行目付近）")}, nil))
						return
					}
					panic(t53_exc)
				}()
				t54_iter := pyIterate(pyLoadLocal(v_reader, "reader"))
				for {
					t56_item, t57_ok := t54_iter.next()
					if !t57_ok {
						break
					}
					v_row = t56_item
					t58_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyLoadLocal(v_row, "row")))) {
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyAnd(pyLoadLocal(v_rows, "rows"), func() any {
							return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyCall(pyBuiltin("len"), []any{pySubscript(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), pyInt(0))}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": CSV として読めません（CSV の ", pyFStrValue(pyAttr(pyLoadLocal(v_reader, "reader"), "line_num"), 0, ""), " 行目は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), 0, ""), " 列ですが、最初の行は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pySubscript(pySubscript(pyLoadLocal(v_rows, "rows"), pyInt(0)), pyInt(0))}, nil), 0, ""), " 列です）")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_rows, "rows"), "append"), []any{&pyTuple{items: []any{pyLoadLocal(v_row, "row"), pyAttr(pyLoadLocal(v_reader, "reader"), "line_num")}}}, nil)
					})
					if t58_code == 1 {
						break
					}
				}
			}()
			panic(pyReturnSignal{value: pyLoadLocal(v_rows, "rows")})
		})
	}}, "_csv_records": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t59_bound := pyBind("_csv_records", []string{"rows", "line", "label"}, []any{"CSV"}, []string{}, []any{}, args, kwargs)
		_ = t59_bound
		v_rows := t59_bound[0]
		v_line := t59_bound[1]
		v_label := t59_bound[2]
		var v_header any = pyUnbound
		var v_header_line any = pyUnbound
		var v_key any = pyUnbound
		var v_seen any = pyUnbound
		_ = v_header
		_ = v_header_line
		_ = v_key
		_ = v_label
		_ = v_line
		_ = v_rows
		_ = v_seen
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(v_rows))) {
				panic(pyReturnSignal{value: &pyList{items: []any{}}})
			}
			t60_unpack := pyUnpack(pySubscript(v_rows, pyInt(0)), 2)
			v_header = t60_unpack[0]
			v_header_line = t60_unpack[1]
			v_seen = pyCall(pyBuiltin("set"), nil, nil)
			t61_iter := pyIterate(pyLoadLocal(v_header, "header"))
			for {
				t63_item, t64_ok := t61_iter.next()
				if !t64_ok {
					break
				}
				v_key = t63_item
				t65_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_label, 0, ""), " の見出しは空にできません（", pyFStrValue(v_label, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_header_line, "header_line"), 0, ""), " 行目）")}, nil))
					}
					if pyTruthy(pyContains(pyLoadLocal(v_seen, "seen"), pyLoadLocal(v_key, "key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_label, 0, ""), " の見出し '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています（", pyFStrValue(v_label, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_header_line, "header_line"), 0, ""), " 行目）")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_seen, "seen"), "add"), []any{pyLoadLocal(v_key, "key")}, nil)
				})
				if t65_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: func() any {
				var v__ any = pyUnbound
				_ = v__
				var v_row any = pyUnbound
				_ = v_row
				var items []any
				t66_iter := pyIterate(pySubscript(v_rows, &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t67_item, t68_ok := t66_iter.next()
					if !t68_ok {
						break
					}
					t69_unpack := pyUnpack(t67_item, 2)
					v_row = t69_unpack[0]
					v__ = t69_unpack[1]
					items = append(items, pyCall(pyBuiltin("dict"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_header, "header"), pyLoadLocal(v_row, "row")}, pyKwargs("strict", true))}, nil))
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_to_csv_text": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t70_bound := pyBind("_to_csv_text", []string{"rows", "line", "name", "delimiter"}, []any{","}, []string{}, []any{}, args, kwargs)
		_ = t70_bound
		v_rows := t70_bound[0]
		v_line := t70_bound[1]
		v_name := t70_bound[2]
		v_delimiter := t70_bound[3]
		var v_fields any = pyUnbound
		var v_index any = pyUnbound
		var v_row any = pyUnbound
		_ = v_delimiter
		_ = v_fields
		_ = v_index
		_ = v_line
		_ = v_name
		_ = v_row
		_ = v_rows
		_ = v_self
		return pyRunFunc(func() {
			v_fields = &pyList{items: []any{}}
			t71_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_rows}, pyKwargs("start", pyInt(1))))
			for {
				t73_item, t74_ok := t71_iter.next()
				if !t74_ok {
					break
				}
				t75_unpack := pyUnpack(t73_item, 2)
				v_index = t75_unpack[0]
				v_row = t75_unpack[1]
				t76_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_row, "row"), pyBuiltin("list")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 行目はリストで書いてください")}, nil))
					}
					if pyTruthy((!pyTruthy(pyLoadLocal(v_row, "row")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 行目は空のリストにできません")}, nil))
					}
					if pyTruthy(pyAnd(pyLoadLocal(v_fields, "fields"), func() any {
						return (!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_fields, "fields"), pyInt(0))}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 行目は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), 0, ""), " 列ですが、最初の行は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_fields, "fields"), pyInt(0))}, nil), 0, ""), " 列です")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "append"), []any{func() any {
						var v_column any = pyUnbound
						_ = v_column
						var v_value any = pyUnbound
						_ = v_value
						var items []any
						t77_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_row, "row")}, pyKwargs("start", pyInt(1))))
						for {
							t78_item, t79_ok := t77_iter.next()
							if !t79_ok {
								break
							}
							t80_unpack := pyUnpack(t78_item, 2)
							v_column = t80_unpack[0]
							v_value = t80_unpack[1]
							items = append(items, pyCall(pyAttr(v_self, "_csv_field"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyLoadLocal(v_index, "index"), pyLoadLocal(v_column, "column")}, nil))
						}
						return &pyList{items: items}
					}()}, nil)
				})
				if t76_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_text"), []any{pyLoadLocal(v_fields, "fields"), v_delimiter}, nil)})
		})
	}}, "_to_csv_records_text": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t81_bound := pyBind("_to_csv_records_text", []string{"records", "line", "name", "delimiter"}, []any{","}, []string{}, []any{}, args, kwargs)
		_ = t81_bound
		v_records := t81_bound[0]
		v_line := t81_bound[1]
		v_name := t81_bound[2]
		v_delimiter := t81_bound[3]
		var v_fields any = pyUnbound
		var v_header any = pyUnbound
		var v_index any = pyUnbound
		var v_key any = pyUnbound
		var v_record any = pyUnbound
		_ = v_delimiter
		_ = v_fields
		_ = v_header
		_ = v_index
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_record
		_ = v_records
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(v_records))) {
				panic(pyReturnSignal{value: ""})
			}
			v_header = &pyList{items: []any{}}
			t82_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_records}, pyKwargs("start", pyInt(1))))
			for {
				t84_item, t85_ok := t82_iter.next()
				if !t85_ok {
					break
				}
				t86_unpack := pyUnpack(t84_item, 2)
				v_index = t86_unpack[0]
				v_record = t86_unpack[1]
				t87_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_record, "record"), pyBuiltin("dict")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 件目は辞書で書いてください")}, nil))
					}
					t88_iter := pyIterate(pyLoadLocal(v_record, "record"))
					for {
						t90_item, t91_ok := t88_iter.next()
						if !t91_ok {
							break
						}
						v_key = t90_item
						t92_code := pyRunLoopBody(func() {
							if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の見出しになるキーは空にできません")}, nil))
							}
							if pyTruthy((!pyContains(pyLoadLocal(v_header, "header"), pyLoadLocal(v_key, "key")))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_header, "header"), "append"), []any{pyLoadLocal(v_key, "key")}, nil)
							}
						})
						if t92_code == 1 {
							break
						}
					}
				})
				if t87_code == 1 {
					break
				}
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_header, "header")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には見出しになるキーがありません")}, nil))
			}
			v_fields = &pyList{items: []any{pyLoadLocal(v_header, "header")}}
			t93_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_records}, pyKwargs("start", pyInt(1))))
			for {
				t95_item, t96_ok := t93_iter.next()
				if !t96_ok {
					break
				}
				t97_unpack := pyUnpack(t95_item, 2)
				v_index = t97_unpack[0]
				v_record = t97_unpack[1]
				t98_code := pyRunLoopBody(func() {
					pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_record, "record"), pyBuiltin("dict")}, nil)), nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_fields, "fields"), "append"), []any{func() any {
						var v_column any = pyUnbound
						_ = v_column
						var v_key any = pyUnbound
						_ = v_key
						var items []any
						t99_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_header, "header")}, pyKwargs("start", pyInt(1))))
						for {
							t100_item, t101_ok := t99_iter.next()
							if !t101_ok {
								break
							}
							t102_unpack := pyUnpack(t100_item, 2)
							v_column = t102_unpack[0]
							v_key = t102_unpack[1]
							items = append(items, pyCall(pyAttr(v_self, "_csv_field"), []any{pyCall(pyAttr(pyLoadLocal(v_record, "record"), "get"), []any{pyLoadLocal(v_key, "key"), ""}, nil), v_line, v_name, pyLoadLocal(v_index, "index"), pyLoadLocal(v_column, "column")}, nil))
						}
						return &pyList{items: items}
					}()}, nil)
				})
				if t98_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_csv_text"), []any{pyLoadLocal(v_fields, "fields"), v_delimiter}, nil)})
		})
	}}, "_csv_field": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t103_bound := pyBind("_csv_field", []string{"value", "line", "name", "row", "column"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t103_bound
		v_value := t103_bound[0]
		v_line := t103_bound[1]
		v_name := t103_bound[2]
		v_row := t103_bound[3]
		v_column := t103_bound[4]
		var v_text any = pyUnbound
		_ = v_column
		_ = v_line
		_ = v_name
		_ = v_row
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)) {
				v_text = v_value
			} else {
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("bool")}, nil)) {
					v_text = pyCond(pyTruthy(v_value), func() any { return "true" }, func() any { return "false" })
				} else {
					if pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_json_csv__is_number, "_is_number"), []any{v_value}, nil)) {
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_json_csv_math, "math"), "isfinite"), []any{v_value}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(v_row, 0, ""), " 行目 ", pyFStrValue(v_column, 0, ""), " 列目の数値が大きすぎて CSV にできません")}, nil))
						}
						func() {
							defer func() {
								t105_exc := recover()
								if t105_exc == nil {
									return
								}
								if pyExcMatches(t105_exc, pyBuiltin("ValueError")) {
									pyCurrentExc = append(pyCurrentExc, t105_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(v_row, 0, ""), " 行目 ", pyFStrValue(v_column, 0, ""), " 列目の数値が大きすぎて CSV にできません")}, nil))
									return
								}
								panic(t105_exc)
							}()
							v_text = pyCall(pyBuiltin("str"), []any{v_value}, nil)
						}()
					} else {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(v_row, 0, ""), " 行目 ", pyFStrValue(v_column, 0, ""), " 列目に書けるのは文字列か数値か真偽値だけです")}, nil))
					}
				}
			}
			if pyTruthy(pyContains(pyLoadLocal(v_text, "text"), "\x00")) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_json_csv_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(v_row, 0, ""), " 行目 ", pyFStrValue(v_column, 0, ""), " 列目に書けない文字が含まれています")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
		})
	}}, "_csv_text": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t106_bound := pyBind("_csv_text", []string{"fields", "delimiter"}, []any{","}, []string{}, []any{}, args, kwargs)
		_ = t106_bound
		v_fields := t106_bound[0]
		v_delimiter := t106_bound[1]
		var v_cells any = pyUnbound
		var v_field any = pyUnbound
		var v_lines any = pyUnbound
		var v_row any = pyUnbound
		_ = v_cells
		_ = v_delimiter
		_ = v_field
		_ = v_fields
		_ = v_lines
		_ = v_row
		return pyRunFunc(func() {
			v_lines = &pyList{items: []any{}}
			t107_iter := pyIterate(v_fields)
			for {
				t109_item, t110_ok := t107_iter.next()
				if !t110_ok {
					break
				}
				v_row = t109_item
				t111_code := pyRunLoopBody(func() {
					v_cells = &pyList{items: []any{}}
					t112_iter := pyIterate(pyLoadLocal(v_row, "row"))
					for {
						t114_item, t115_ok := t112_iter.next()
						if !t115_ok {
							break
						}
						v_field = t114_item
						t116_code := pyRunLoopBody(func() {
							if pyTruthy(pyOr((!pyEq(pyLoadLocal(v_field, "field"), pyCall(pyAttr(pyLoadLocal(v_field, "field"), "strip"), nil, nil))), func() any {
								return pyOr(pyCall(pyBuiltin("any"), []any{func() any {
									var v_char any = pyUnbound
									_ = v_char
									var it0 *pyIter
									innerActive0 := false
									_ = innerActive0
									it0 = pyIterate(pyBinOp("+", v_delimiter, "\"\r\n"))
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
												v_char = t117_item
												return pyContains(pyLoadLocal(v_field, "field"), pyLoadLocal(v_char, "char")), true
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
								}()}, nil), func() any {
									return pyOr(pyCall(pyAttr(pyLoadLocal(v_field, "field"), "startswith"), []any{"\ufeff"}, nil), func() any {
										return pyAnd(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), pyInt(1)), func() any { return (!pyTruthy(pyLoadLocal(v_field, "field"))) })
									})
								})
							})) {
								_ = pyCall(pyAttr(pyLoadLocal(v_cells, "cells"), "append"), []any{pyBinOp("+", pyBinOp("+", "\"", pyCall(pyAttr(pyLoadLocal(v_field, "field"), "replace"), []any{"\"", "\"\""}, nil)), "\"")}, nil)
							} else {
								_ = pyCall(pyAttr(pyLoadLocal(v_cells, "cells"), "append"), []any{pyLoadLocal(v_field, "field")}, nil)
							}
						})
						if t116_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyCall(pyAttr(v_delimiter, "join"), []any{pyLoadLocal(v_cells, "cells")}, nil)}, nil)
				})
				if t111_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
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
							t119_item, t120_ok := it0.next()
							if !t120_ok {
								it0 = nil
								return nil, false
							}
							v_text = t119_item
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
			}()}, nil)})
		})
	}}}, t1_classVars)
	asl__evaluator_json_csv__JsonCsvMixin = t121_class
}
