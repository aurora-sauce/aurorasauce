// 📌 生成コード: src/asl/_evaluator_dict.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_dict_AslRuntimeError any = pyUnbound
var asl__evaluator_dict__DictMixin any = pyUnbound
var asl__evaluator_dict__is_number any = pyUnbound
var asl__evaluator_dict__suggestion any = pyUnbound
var asl__evaluator_dict_math any = pyUnbound

func aslInit__evaluator_dict() {
	__name__ := "asl._evaluator_dict"
	_ = __name__
	asl__evaluator_dict_math = pyModuleOf("math")
	asl__evaluator_dict_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_dict__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	asl__evaluator_dict__suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	t1_classVars := map[string]any{}
	t329_class := pyMakeClass("_DictMixin", []any{}, map[string]*pyMethod{"_dict_expansion_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_dict_expansion_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_key any = pyUnbound
		var v_omitted any = pyUnbound
		var v_other any = pyUnbound
		var v_target any = pyUnbound
		var v_wanted any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_omitted
		_ = v_other
		_ = v_self
		_ = v_target
		_ = v_values
		_ = v_wanted
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "merge_dicts")) {
				v_other = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyDictLiteral(nil, pyLoadLocal(v_target, "target"), nil, pyLoadLocal(v_other, "other"))})
			}
			if pyTruthy(pyEq(v_name, "get_or")) {
				v_key = pyCall(pyAttr(v_self, "_require_key"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key"))), func() any { return pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")) }, func() any { return pySubscript(v_values, pyInt(2)) })})
			}
			if pyTruthy(pyEq(v_name, "entries")) {
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t3_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t4_item, t5_ok := t3_iter.next()
						if !t5_ok {
							break
						}
						t6_unpack := pyUnpack(t4_item, 2)
						v_key = t6_unpack[0]
						v_value = t6_unpack[1]
						items = append(items, pyDictLiteral("key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value")))
					}
					return &pyList{items: items}
				}()})
			}
			v_wanted = pyCall(pyAttr(v_self, "_require_key_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			t7_iter := pyIterate(pyLoadLocal(v_wanted, "wanted"))
			for {
				t9_item, t10_ok := t7_iter.next()
				if !t10_ok {
					break
				}
				v_key = t9_item
				t11_code := pyRunLoopBody(func() {
					if pyTruthy((!pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_dict__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_target, "target")}, nil), 0, ""))}, nil))
					}
				})
				if t11_code == 1 {
					break
				}
			}
			if pyTruthy(pyEq(v_name, "pick")) {
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					result := pyNewDict()
					t12_iter := pyIterate(pyLoadLocal(v_wanted, "wanted"))
					for {
						t13_item, t14_ok := t12_iter.next()
						if !t14_ok {
							break
						}
						v_key = t13_item
						pyDictSet(result, pyLoadLocal(v_key, "key"), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")))
					}
					return result
				}()})
			}
			v_omitted = pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_wanted, "wanted")}, nil)
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				var v_value any = pyUnbound
				_ = v_value
				result := pyNewDict()
				t15_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t16_item, t17_ok := t15_iter.next()
					if !t17_ok {
						break
					}
					t18_unpack := pyUnpack(t16_item, 2)
					v_key = t18_unpack[0]
					v_value = t18_unpack[1]
					if pyTruthy((!pyContains(pyLoadLocal(v_omitted, "omitted"), pyLoadLocal(v_key, "key")))) {
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					}
				}
				return result
			}()})
		})
	}}, "_from_entries_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t19_bound := pyBind("_from_entries_builtin", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t19_bound
		v_value := t19_bound[0]
		v_line := t19_bound[1]
		var v_entries any = pyUnbound
		var v_entry any = pyUnbound
		var v_index any = pyUnbound
		var v_key any = pyUnbound
		var v_result any = pyUnbound
		_ = v_entries
		_ = v_entry
		_ = v_index
		_ = v_key
		_ = v_line
		_ = v_result
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_entries = pyCall(pyAttr(v_self, "_require_list"), []any{v_value, v_line, "from_entries"}, nil)
			v_result = pyDictLiteral()
			t20_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_entries, "entries")}, pyKwargs("start", pyInt(1))))
			for {
				t22_item, t23_ok := t20_iter.next()
				if !t23_ok {
					break
				}
				t24_unpack := pyUnpack(t22_item, 2)
				v_index = t24_unpack[0]
				v_entry = t24_unpack[1]
				t25_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_entry, "entry"), pyBuiltin("dict")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_entries の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は辞書で書いてください")}, nil))
					}
					if pyTruthy((!pyEq(pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_entry, "entry")}, nil), pySetLiteral("key", "value")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_entries の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目はkey と value だけを持つ辞書で書いてください")}, nil))
					}
					v_key = pySubscript(pyLoadLocal(v_entry, "entry"), "key")
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_entries の ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目のkey は文字列で書いてください")}, nil))
					}
					if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_entries のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
					}
					pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pySubscript(pyLoadLocal(v_entry, "entry"), "value"))
				})
				if t25_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_require_key_list": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t26_bound := pyBind("_require_key_list", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t26_bound
		v_value := t26_bound[0]
		v_line := t26_bound[1]
		v_name := t26_bound[2]
		var v_index any = pyUnbound
		var v_key any = pyUnbound
		var v_keys any = pyUnbound
		_ = v_index
		_ = v_key
		_ = v_keys
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキーは文字列のリストで書いてください")}, nil))
			}
			v_keys = &pyList{items: []any{}}
			t27_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_value}, pyKwargs("start", pyInt(1))))
			for {
				t29_item, t30_ok := t27_iter.next()
				if !t30_ok {
					break
				}
				t31_unpack := pyUnpack(t29_item, 2)
				v_index = t31_unpack[0]
				v_key = t31_unpack[1]
				t32_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキーの ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は文字列で書いてください")}, nil))
					}
					if pyTruthy((!pyContains(pyLoadLocal(v_keys, "keys"), pyLoadLocal(v_key, "key")))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_keys, "keys"), "append"), []any{pyLoadLocal(v_key, "key")}, nil)
					}
				})
				if t32_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_keys, "keys")})
		})
	}}, "_dict_expansion2_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t33_bound := pyBind("_dict_expansion2_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t33_bound
		v_name := t33_bound[0]
		v_values := t33_bound[1]
		v_line := t33_bound[2]
		var v_defaults any = pyUnbound
		var v_descending any = pyUnbound
		var v_inverted any = pyUnbound
		var v_key any = pyUnbound
		var v_kinds any = pyUnbound
		var v_matched any = pyUnbound
		var v_matched_set any = pyUnbound
		var v_ordered any = pyUnbound
		var v_result any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_defaults
		_ = v_descending
		_ = v_inverted
		_ = v_key
		_ = v_kinds
		_ = v_line
		_ = v_matched
		_ = v_matched_set
		_ = v_name
		_ = v_ordered
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "zip_dict")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_zip_dict_builtin"), []any{v_values, v_line}, nil)})
			}
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "map_values")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_map_values_builtin"), []any{pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "filter_type")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_filter_type_builtin"), []any{pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"keep_value", "drop_value", "has_value", "keys_with_value"}}, v_name)) {
				v_matched = func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t34_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t35_item, t36_ok := t34_iter.next()
						if !t36_ok {
							break
						}
						t37_unpack := pyUnpack(t35_item, 2)
						v_key = t37_unpack[0]
						v_value = t37_unpack[1]
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_value, "value"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							items = append(items, pyLoadLocal(v_key, "key"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "has_value")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "keys_with_value")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_matched, "matched")})
				}
				if pyTruthy(pyEq(v_name, "keep_value")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						result := pyNewDict()
						t38_iter := pyIterate(pyLoadLocal(v_matched, "matched"))
						for {
							t39_item, t40_ok := t38_iter.next()
							if !t40_ok {
								break
							}
							v_key = t39_item
							pyDictSet(result, pyLoadLocal(v_key, "key"), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")))
						}
						return result
					}()})
				}
				v_matched_set = pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_matched, "matched")}, nil)
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t41_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t42_item, t43_ok := t41_iter.next()
						if !t43_ok {
							break
						}
						t44_unpack := pyUnpack(t42_item, 2)
						v_key = t44_unpack[0]
						v_value = t44_unpack[1]
						if pyTruthy((!pyContains(pyLoadLocal(v_matched_set, "matched_set"), pyLoadLocal(v_key, "key")))) {
							pyDictSet(result, pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
						}
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "invert_dict")) {
				v_inverted = pyDictLiteral()
				t45_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t47_item, t48_ok := t45_iter.next()
					if !t48_ok {
						break
					}
					t49_unpack := pyUnpack(t47_item, 2)
					v_key = t49_unpack[0]
					v_value = t49_unpack[1]
					t50_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": invert_dict のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列で書いてください")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_inverted, "inverted"), pyLoadLocal(v_value, "value"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": invert_dict の値 '", pyFStrValue(pyLoadLocal(v_value, "value"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_inverted, "inverted"), pyLoadLocal(v_value, "value"), pyLoadLocal(v_key, "key"))
					})
					if t50_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_inverted, "inverted")})
			}
			if pyTruthy(pyEq(v_name, "rename_keys")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_rename_keys_builtin"), []any{pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "fill_defaults")) {
				v_defaults = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_result = pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_target, "target")}, nil)
				t51_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_defaults, "defaults"), "items"), nil, nil))
				for {
					t53_item, t54_ok := t51_iter.next()
					if !t54_ok {
						break
					}
					t55_unpack := pyUnpack(t53_item, 2)
					v_key = t55_unpack[0]
					v_value = t55_unpack[1]
					t56_code := pyRunLoopBody(func() {
						if pyTruthy((!pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key")))) {
							pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
						}
					})
					if t56_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"get_path", "get_path_or"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_get_path_builtin"), []any{v_name, pyLoadLocal(v_target, "target"), v_values, v_line}, nil)})
			}
			v_descending = pyCall(pyAttr(v_self, "_sort_descending"), []any{v_values, v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "sort_dict_by_key")) {
				v_ordered = pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t57_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t57_bound
					v_item := t57_bound[0]
					_ = v_item
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(v_item, pyInt(0))})
					})
				}}, "reverse", pyLoadLocal(v_descending, "descending")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_ordered, "ordered")}, nil)})
			}
			v_kinds = func() any {
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t58_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "values"), nil, nil))
				for {
					t59_item, t60_ok := t58_iter.next()
					if !t60_ok {
						break
					}
					v_value = t59_item
					if pyTruthy(pyOr(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
						return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)
					})) {
						items = append(items, pyCond(pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil)), func() any { return "数値" }, func() any { return "文字列" }))
					}
				}
				return pyToSet(items)
			}()
			if pyTruthy(pyAnd(pyLoadLocal(v_target, "target"), func() any {
				return pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kinds, "kinds")}, nil), pyInt(1))), func() any {
					return pyCall(pyBuiltin("any"), []any{func() any {
						var v_value any = pyUnbound
						_ = v_value
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "values"), nil, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t61_item, t62_ok := it0.next()
									if !t62_ok {
										it0 = nil
										return nil, false
									}
									v_value = t61_item
									return (!pyTruthy(pyOr(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
										return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)
									}))), true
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
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_dict_by_value できるのは値が数値だけ・文字列だけの辞書です")}, nil))
			}
			if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_kinds, "kinds"), pySetLiteral("数値")), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "values"), nil, nil))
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
								v_value = t63_item
								if !(pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))) {
									continue
								}
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil))), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_dict_by_value の値は有限の数値で書いてください")}, nil))
			}
			v_ordered = pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t65_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t65_bound
				v_item := t65_bound[0]
				_ = v_item
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: pySubscript(v_item, pyInt(1))})
				})
			}}, "reverse", pyLoadLocal(v_descending, "descending")))
			panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_ordered, "ordered")}, nil)})
		})
	}}, "_sort_descending": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t66_bound := pyBind("_sort_descending", []string{"values", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t66_bound
		v_values := t66_bound[0]
		v_line := t66_bound[1]
		v_name := t66_bound[2]
		var v_direction any = pyUnbound
		_ = v_direction
		_ = v_line
		_ = v_name
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(1))) {
				panic(pyReturnSignal{value: false})
			}
			v_direction = pySubscript(v_values, pyInt(1))
			if pyTruthy(pyEq(pyLoadLocal(v_direction, "direction"), "asc")) {
				panic(pyReturnSignal{value: false})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_direction, "direction"), "desc")) {
				panic(pyReturnSignal{value: true})
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の向きは \"asc\" か \"desc\" で書いてください")}, nil))
		})
	}}, "_map_values_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t67_bound := pyBind("_map_values_builtin", []string{"target", "operation", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t67_bound
		v_target := t67_bound[0]
		v_operation := t67_bound[1]
		v_line := t67_bound[2]
		var v_key any = pyUnbound
		var v_result any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_operation
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyContains(&pyTuple{items: []any{"text", "number", "upper", "lower", "trim"}}, v_operation))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_values の変換は \"text\" / \"number\" / \"upper\" / \"lower\" / \"trim\" のどれかで書いてください")}, nil))
			}
			v_result = pyDictLiteral()
			t68_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t70_item, t71_ok := t68_iter.next()
				if !t71_ok {
					break
				}
				t72_unpack := pyUnpack(t70_item, 2)
				v_key = t72_unpack[0]
				v_value = t72_unpack[1]
				t73_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(v_operation, "text")) {
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_display"), []any{pyLoadLocal(v_value, "value")}, nil))
					} else {
						if pyTruthy(pyEq(v_operation, "number")) {
							func() {
								defer func() {
									t75_exc := recover()
									if t75_exc == nil {
										return
									}
									if pyExcMatches(t75_exc, pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError")) {
										pyCurrentExc = append(pyCurrentExc, t75_exc)
										defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
										pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値を数値に変換できません")}, nil))
										return
									}
									panic(t75_exc)
								}()
								pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_to_number"), []any{pyLoadLocal(v_value, "value"), v_line}, nil))
							}()
						} else {
							if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列で書いてください")}, nil))
							}
							if pyTruthy(pyEq(v_operation, "upper")) {
								pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "upper"), nil, nil))
							} else {
								if pyTruthy(pyEq(v_operation, "lower")) {
									pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "lower"), nil, nil))
								} else {
									pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil))
								}
							}
						}
					}
				})
				if t73_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_filter_type_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t76_bound := pyBind("_filter_type_builtin", []string{"target", "type_name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t76_bound
		v_target := t76_bound[0]
		v_type_name := t76_bound[1]
		v_line := t76_bound[2]
		_ = v_line
		_ = v_self
		_ = v_target
		_ = v_type_name
		return pyRunFunc(func() {
			if pyTruthy((!pyContains(&pyTuple{items: []any{"数値", "文字列", "真偽値", "リスト", "辞書"}}, v_type_name))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": filter_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください")}, nil))
			}
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				var v_value any = pyUnbound
				_ = v_value
				result := pyNewDict()
				t77_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
				for {
					t78_item, t79_ok := t77_iter.next()
					if !t79_ok {
						break
					}
					t80_unpack := pyUnpack(t78_item, 2)
					v_key = t80_unpack[0]
					v_value = t80_unpack[1]
					if pyTruthy(pyEq(pyCall(pyAttr(v_self, "_type_builtin"), []any{"type_of", pyLoadLocal(v_value, "value")}, nil), v_type_name)) {
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					}
				}
				return result
			}()})
		})
	}}, "_rename_keys_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t81_bound := pyBind("_rename_keys_builtin", []string{"target", "mapping_value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t81_bound
		v_target := t81_bound[0]
		v_mapping_value := t81_bound[1]
		v_line := t81_bound[2]
		var v_key any = pyUnbound
		var v_mapping any = pyUnbound
		var v_new_key any = pyUnbound
		var v_old_key any = pyUnbound
		var v_result any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_mapping
		_ = v_mapping_value
		_ = v_new_key
		_ = v_old_key
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_mapping = pyCall(pyAttr(v_self, "_require_dict"), []any{v_mapping_value, v_line, "rename_keys"}, nil)
			t82_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_mapping, "mapping"), "items"), nil, nil))
			for {
				t84_item, t85_ok := t82_iter.next()
				if !t85_ok {
					break
				}
				t86_unpack := pyUnpack(t84_item, 2)
				v_old_key = t86_unpack[0]
				v_new_key = t86_unpack[1]
				t87_code := pyRunLoopBody(func() {
					if pyTruthy((!pyContains(v_target, pyLoadLocal(v_old_key, "old_key")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_old_key, "old_key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_dict__suggestion, "_suggestion"), []any{pyLoadLocal(v_old_key, "old_key"), v_target}, nil), 0, ""))}, nil))
					}
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_new_key, "new_key"), pyBuiltin("str")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": rename_keys のキー '", pyFStrValue(pyLoadLocal(v_old_key, "old_key"), 0, ""), "' の新しい名前は文字列で書いてください")}, nil))
					}
				})
				if t87_code == 1 {
					break
				}
			}
			v_result = pyDictLiteral()
			t88_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t90_item, t91_ok := t88_iter.next()
				if !t91_ok {
					break
				}
				t92_unpack := pyUnpack(t90_item, 2)
				v_key = t92_unpack[0]
				v_value = t92_unpack[1]
				t93_code := pyRunLoopBody(func() {
					v_new_key = pyCall(pyAttr(pyLoadLocal(v_mapping, "mapping"), "get"), []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_key, "key")}, nil)
					if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": rename_keys の新しいキー '", pyFStrValue(pyLoadLocal(v_new_key, "new_key"), 0, ""), "' が重なっています")}, nil))
					}
					pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"), pyLoadLocal(v_value, "value"))
				})
				if t93_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_get_path_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t94_bound := pyBind("_get_path_builtin", []string{"name", "target", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t94_bound
		v_name := t94_bound[0]
		v_target := t94_bound[1]
		v_values := t94_bound[2]
		v_line := t94_bound[3]
		var v_current any = pyUnbound
		var v_index any = pyUnbound
		var v_key any = pyUnbound
		var v_path any = pyUnbound
		_ = v_current
		_ = v_index
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_self
		_ = v_target
		_ = v_values
		return pyRunFunc(func() {
			v_path = pySubscript(v_values, pyInt(1))
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_path, "path"), pyBuiltin("list")}, nil))), func() any { return (!pyTruthy(pyLoadLocal(v_path, "path"))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスは空でない文字列のリストで書いてください")}, nil))
			}
			t95_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_path, "path")}, pyKwargs("start", pyInt(1))))
			for {
				t97_item, t98_ok := t95_iter.next()
				if !t98_ok {
					break
				}
				t99_unpack := pyUnpack(t97_item, 2)
				v_index = t99_unpack[0]
				v_key = t99_unpack[1]
				t100_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスの ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は文字列で書いてください")}, nil))
					}
				})
				if t100_code == 1 {
					break
				}
			}
			v_current = v_target
			t101_iter := pyIterate(pyLoadLocal(v_path, "path"))
			for {
				t103_item, t104_ok := t101_iter.next()
				if !t104_ok {
					break
				}
				v_key = t103_item
				t105_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_current, "current"), pyBuiltin("dict")}, nil))), func() any { return (!pyContains(pyLoadLocal(v_current, "current"), pyLoadLocal(v_key, "key"))) })) {
						if pyTruthy(pyEq(v_name, "get_path_or")) {
							panic(pyReturnSignal{value: pySubscript(v_values, pyInt(2))})
						}
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_current, "current"), pyBuiltin("dict")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の手前は辞書ではありません")}, nil))
						}
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_dict__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), v_target}, nil), 0, ""))}, nil))
					}
					v_current = pySubscript(pyLoadLocal(v_current, "current"), pyLoadLocal(v_key, "key"))
				})
				if t105_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_current, "current")})
		})
	}}, "_zip_dict_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t106_bound := pyBind("_zip_dict_builtin", []string{"values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t106_bound
		v_values := t106_bound[0]
		v_line := t106_bound[1]
		var v_index any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_keys any = pyUnbound
		var v_result any = pyUnbound
		var v_value any = pyUnbound
		_ = v_index
		_ = v_items
		_ = v_key
		_ = v_keys
		_ = v_line
		_ = v_result
		_ = v_self
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_keys = pySubscript(v_values, pyInt(0))
			v_items = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, "zip_dict"}, nil)
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_keys, "keys"), pyBuiltin("list")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": zip_dict のキーは文字列のリストで書いてください")}, nil))
			}
			t107_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_keys, "keys")}, pyKwargs("start", pyInt(1))))
			for {
				t109_item, t110_ok := t107_iter.next()
				if !t110_ok {
					break
				}
				t111_unpack := pyUnpack(t109_item, 2)
				v_index = t111_unpack[0]
				v_key = t111_unpack[1]
				t112_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": zip_dict のキーの ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は文字列で書いてください")}, nil))
					}
				})
				if t112_code == 1 {
					break
				}
			}
			if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_keys, "keys")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": zip_dict のキーと値は同じ長さで書いてください（", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_keys, "keys")}, nil), 0, ""), " 個と ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " 個です）")}, nil))
			}
			v_result = pyDictLiteral()
			t113_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_keys, "keys"), pyLoadLocal(v_items, "items")}, pyKwargs("strict", true)))
			for {
				t115_item, t116_ok := t113_iter.next()
				if !t116_ok {
					break
				}
				t117_unpack := pyUnpack(t115_item, 2)
				v_key = t117_unpack[0]
				v_value = t117_unpack[1]
				t118_code := pyRunLoopBody(func() {
					if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": zip_dict のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
					}
					pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
				})
				if t118_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_dict_expansion3_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t119_bound := pyBind("_dict_expansion3_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t119_bound
		v_name := t119_bound[0]
		v_values := t119_bound[1]
		v_line := t119_bound[2]
		var v_counts any = pyUnbound
		var v_factor any = pyUnbound
		var v_numbers any = pyUnbound
		var v_other any = pyUnbound
		var v_prefix any = pyUnbound
		var v_result any = pyUnbound
		var v_separator any = pyUnbound
		var v_target any = pyUnbound
		var v_type_name any = pyUnbound
		var v_value any = pyUnbound
		_ = v_counts
		_ = v_factor
		_ = v_line
		_ = v_name
		_ = v_numbers
		_ = v_other
		_ = v_prefix
		_ = v_result
		_ = v_self
		_ = v_separator
		_ = v_target
		_ = v_type_name
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"sum_values", "average_values", "scale_values"}}, v_name)) {
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "sum_values")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil)})
				}
				if pyTruthy(pyEq(v_name, "average_values")) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_numbers, "numbers")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の平均は求められません")}, nil))
					}
					panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_numbers, "numbers")}, nil))})
				}
				v_factor = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_factor, "factor")}, nil))), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_factor, "factor")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": scale_values の倍率は有限の数値で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t120_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
					for {
						t121_item, t122_ok := t120_iter.next()
						if !t122_ok {
							break
						}
						t123_unpack := pyUnpack(t121_item, 2)
						v_key = t123_unpack[0]
						v_value = t123_unpack[1]
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyBinOp("*", pyLoadLocal(v_value, "value"), pyLoadLocal(v_factor, "factor")))
					}
					return result
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"min_entry", "max_entry"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_extreme_entry_builtin"), []any{v_name, pyLoadLocal(v_target, "target"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "type_counts")) {
				v_counts = pyDictLiteral()
				t124_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "values"), nil, nil))
				for {
					t126_item, t127_ok := t124_iter.next()
					if !t127_ok {
						break
					}
					v_value = t126_item
					t128_code := pyRunLoopBody(func() {
						v_type_name = pyCall(pyAttr(v_self, "_type_builtin"), []any{"type_of", pyLoadLocal(v_value, "value")}, nil)
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_type_name, "type_name"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_type_name, "type_name"), pyInt(0)}, nil), pyInt(1)))
					})
					if t128_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_counts, "counts")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"common_keys", "diff_keys", "changed_keys", "deep_merge"}}, v_name)) {
				v_other = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "common_keys")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						var items []any
						t129_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t130_item, t131_ok := t129_iter.next()
							if !t131_ok {
								break
							}
							v_key = t130_item
							if pyTruthy(pyContains(pyLoadLocal(v_other, "other"), pyLoadLocal(v_key, "key"))) {
								items = append(items, pyLoadLocal(v_key, "key"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "diff_keys")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						var items []any
						t132_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t133_item, t134_ok := t132_iter.next()
							if !t134_ok {
								break
							}
							v_key = t133_item
							if pyTruthy((!pyContains(pyLoadLocal(v_other, "other"), pyLoadLocal(v_key, "key")))) {
								items = append(items, pyLoadLocal(v_key, "key"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "changed_keys")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						var v_value any = pyUnbound
						_ = v_value
						var items []any
						t135_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
						for {
							t136_item, t137_ok := t135_iter.next()
							if !t137_ok {
								break
							}
							t138_unpack := pyUnpack(t136_item, 2)
							v_key = t138_unpack[0]
							v_value = t138_unpack[1]
							if pyTruthy(pyAnd(pyContains(pyLoadLocal(v_other, "other"), pyLoadLocal(v_key, "key")), func() any {
								return (!pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_value, "value"), pySubscript(pyLoadLocal(v_other, "other"), pyLoadLocal(v_key, "key")), pyCall(pyBuiltin("set"), nil, nil)}, nil)))
							})) {
								items = append(items, pyLoadLocal(v_key, "key"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_deep_merge_dicts"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_other, "other")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "flatten_dict")) {
				v_separator = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))), func() any { return pySubscript(v_values, pyInt(1)) }, func() any { return "." })
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_separator, "separator"), pyBuiltin("str")}, nil))), func() any { return (!pyTruthy(pyLoadLocal(v_separator, "separator"))) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": flatten_dict の区切りは空でない文字列で書いてください")}, nil))
				}
				v_result = pyDictLiteral()
				_ = pyCall(pyAttr(v_self, "_flatten_dict_into"), []any{pyLoadLocal(v_target, "target"), "", pyLoadLocal(v_separator, "separator"), pyLoadLocal(v_result, "result"), v_line}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_prefix = pySubscript(v_values, pyInt(1))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_prefix, "prefix"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": prefix_keys の接頭辞は文字列で書いてください")}, nil))
			}
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				var v_value any = pyUnbound
				_ = v_value
				result := pyNewDict()
				t139_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t140_item, t141_ok := t139_iter.next()
					if !t141_ok {
						break
					}
					t142_unpack := pyUnpack(t140_item, 2)
					v_key = t142_unpack[0]
					v_value = t142_unpack[1]
					pyDictSet(result, pyBinOp("+", pyLoadLocal(v_prefix, "prefix"), pyLoadLocal(v_key, "key")), pyLoadLocal(v_value, "value"))
				}
				return result
			}()})
		})
	}}, "_dict_expansion4_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t143_bound := pyBind("_dict_expansion4_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t143_bound
		v_name := t143_bound[0]
		v_values := t143_bound[1]
		v_line := t143_bound[2]
		var v_affix any = pyUnbound
		var v_counts any = pyUnbound
		var v_current any = pyUnbound
		var v_key any = pyUnbound
		var v_label any = pyUnbound
		var v_middle any = pyUnbound
		var v_new_key any = pyUnbound
		var v_numbers any = pyUnbound
		var v_ordered any = pyUnbound
		var v_other any = pyUnbound
		var v_path any = pyUnbound
		var v_product any = pyUnbound
		var v_result any = pyUnbound
		var v_separator any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_affix
		_ = v_counts
		_ = v_current
		_ = v_key
		_ = v_label
		_ = v_line
		_ = v_middle
		_ = v_name
		_ = v_new_key
		_ = v_numbers
		_ = v_ordered
		_ = v_other
		_ = v_path
		_ = v_product
		_ = v_result
		_ = v_self
		_ = v_separator
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "map_keys")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_map_keys_builtin"), []any{pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"suffix_keys", "strip_key_prefix"}}, v_name)) {
				v_affix = pySubscript(v_values, pyInt(1))
				v_label = pyCond(pyTruthy(pyEq(v_name, "suffix_keys")), func() any { return "接尾辞" }, func() any { return "接頭辞" })
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_affix, "affix"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は文字列で書いてください")}, nil))
				}
				v_result = pyDictLiteral()
				t144_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t146_item, t147_ok := t144_iter.next()
					if !t147_ok {
						break
					}
					t148_unpack := pyUnpack(t146_item, 2)
					v_key = t148_unpack[0]
					v_value = t148_unpack[1]
					t149_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "suffix_keys")) {
							v_new_key = pyBinOp("+", pyLoadLocal(v_key, "key"), pyLoadLocal(v_affix, "affix"))
						} else {
							if pyTruthy(pyAnd(pyLoadLocal(v_affix, "affix"), func() any {
								return pyCall(pyAttr(pyLoadLocal(v_key, "key"), "startswith"), []any{pyLoadLocal(v_affix, "affix")}, nil)
							})) {
								v_new_key = pySubscript(pyLoadLocal(v_key, "key"), &pySlice{start: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_affix, "affix")}, nil), stop: nil, step: nil})
								if pyTruthy((!pyTruthy(pyLoadLocal(v_new_key, "new_key")))) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": strip_key_prefix のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は接頭辞だけのキーです")}, nil))
								}
							} else {
								v_new_key = pyLoadLocal(v_key, "key")
							}
						}
						if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の新しいキー '", pyFStrValue(pyLoadLocal(v_new_key, "new_key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"), pyLoadLocal(v_value, "value"))
					})
					if t149_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "unflatten_dict")) {
				v_separator = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))), func() any { return pySubscript(v_values, pyInt(1)) }, func() any { return "." })
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_separator, "separator"), pyBuiltin("str")}, nil))), func() any { return (!pyTruthy(pyLoadLocal(v_separator, "separator"))) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": unflatten_dict の区切りは空でない文字列で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_unflatten_dict"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_separator, "separator"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "value_counts")) {
				v_counts = pyDictLiteral()
				t150_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t152_item, t153_ok := t150_iter.next()
					if !t153_ok {
						break
					}
					t154_unpack := pyUnpack(t152_item, 2)
					v_key = t154_unpack[0]
					v_value = t154_unpack[1]
					t155_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": value_counts のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列で書いてください")}, nil))
						}
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_value, "value"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_value, "value"), pyInt(0)}, nil), pyInt(1)))
					})
					if t155_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_counts, "counts")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"median_values", "product_values"}}, v_name)) {
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "product_values")) {
					v_product = pyInt(1)
					t156_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil))
					for {
						t158_item, t159_ok := t156_iter.next()
						if !t159_ok {
							break
						}
						v_value = t158_item
						t160_code := pyRunLoopBody(func() {
							v_product = pyAugAssign("*", pyLoadLocal(v_product, "product"), pyLoadLocal(v_value, "value"))
						})
						if t160_code == 1 {
							break
						}
					}
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_product, "product"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_product, "product")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": product_values の結果が大きすぎます")}, nil))
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_product, "product")})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_numbers, "numbers")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の中央値は求められません")}, nil))
				}
				v_ordered = pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil)
				v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyInt(2))
				if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyInt(2))) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_middle, "middle"))})
				}
				panic(pyReturnSignal{value: pyBinOp("/", pyBinOp("+", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_middle, "middle"))), pyInt(2))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"top_entries", "bottom_entries"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_ranked_entries_builtin"), []any{v_name, pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"has_path", "set_path", "remove_path"}}, v_name)) {
				v_path = pyCall(pyAttr(v_self, "_require_path_keys"), []any{v_name, pySubscript(v_values, pyInt(1)), v_line}, nil)
				if pyTruthy(pyEq(v_name, "has_path")) {
					v_current = pyLoadLocal(v_target, "target")
					t161_iter := pyIterate(pyLoadLocal(v_path, "path"))
					for {
						t163_item, t164_ok := t161_iter.next()
						if !t164_ok {
							break
						}
						v_key = t163_item
						t165_code := pyRunLoopBody(func() {
							if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_current, "current"), pyBuiltin("dict")}, nil))), func() any { return (!pyContains(pyLoadLocal(v_current, "current"), pyLoadLocal(v_key, "key"))) })) {
								panic(pyReturnSignal{value: false})
							}
							v_current = pySubscript(pyLoadLocal(v_current, "current"), pyLoadLocal(v_key, "key"))
						})
						if t165_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: true})
				}
				if pyTruthy(pyEq(v_name, "set_path")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_set_path_dict"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_path, "path"), pySubscript(v_values, pyInt(2)), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_remove_path_dict"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_path, "path"), v_line}, nil)})
			}
			v_other = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			panic(pyReturnSignal{value: pyDictLiteral("added", func() any {
				var v_key any = pyUnbound
				_ = v_key
				var items []any
				t166_iter := pyIterate(pyLoadLocal(v_other, "other"))
				for {
					t167_item, t168_ok := t166_iter.next()
					if !t168_ok {
						break
					}
					v_key = t167_item
					if pyTruthy((!pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")))) {
						items = append(items, pyLoadLocal(v_key, "key"))
					}
				}
				return &pyList{items: items}
			}(), "removed", func() any {
				var v_key any = pyUnbound
				_ = v_key
				var items []any
				t169_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t170_item, t171_ok := t169_iter.next()
					if !t171_ok {
						break
					}
					v_key = t170_item
					if pyTruthy((!pyContains(pyLoadLocal(v_other, "other"), pyLoadLocal(v_key, "key")))) {
						items = append(items, pyLoadLocal(v_key, "key"))
					}
				}
				return &pyList{items: items}
			}(), "changed", func() any {
				var v_key any = pyUnbound
				_ = v_key
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t172_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t173_item, t174_ok := t172_iter.next()
					if !t174_ok {
						break
					}
					t175_unpack := pyUnpack(t173_item, 2)
					v_key = t175_unpack[0]
					v_value = t175_unpack[1]
					if pyTruthy(pyAnd(pyContains(pyLoadLocal(v_other, "other"), pyLoadLocal(v_key, "key")), func() any {
						return (!pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_value, "value"), pySubscript(pyLoadLocal(v_other, "other"), pyLoadLocal(v_key, "key")), pyCall(pyBuiltin("set"), nil, nil)}, nil)))
					})) {
						items = append(items, pyLoadLocal(v_key, "key"))
					}
				}
				return &pyList{items: items}
			}())})
		})
	}}, "_dict_expansion5_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t176_bound := pyBind("_dict_expansion5_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t176_bound
		v_name := t176_bound[0]
		v_values := t176_bound[1]
		v_line := t176_bound[2]
		var v_affix any = pyUnbound
		var v_count any = pyUnbound
		var v_grouped any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_label any = pyUnbound
		var v_labels any = pyUnbound
		var v_left any = pyUnbound
		var v_mean any = pyUnbound
		var v_new_key any = pyUnbound
		var v_numbers any = pyUnbound
		var v_other any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		var v_variance any = pyUnbound
		var v_width any = pyUnbound
		_ = v_affix
		_ = v_count
		_ = v_grouped
		_ = v_items
		_ = v_key
		_ = v_label
		_ = v_labels
		_ = v_left
		_ = v_line
		_ = v_mean
		_ = v_name
		_ = v_new_key
		_ = v_numbers
		_ = v_other
		_ = v_result
		_ = v_right
		_ = v_self
		_ = v_target
		_ = v_total
		_ = v_value
		_ = v_values
		_ = v_variance
		_ = v_width
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "reverse_dict")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyCall(pyBuiltin("reversed"), []any{pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_entries", "drop_entries"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 以上で書いてください")}, nil))
				}
				v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
				if pyTruthy(pyEq(v_name, "take_entries")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_count, "count"), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"filter_key_prefix", "filter_key_suffix", "strip_key_suffix"}}, v_name)) {
				v_affix = pySubscript(v_values, pyInt(1))
				v_label = pyCond(pyTruthy(pyEq(v_name, "filter_key_prefix")), func() any { return "接頭辞" }, func() any { return "接尾辞" })
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_affix, "affix"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は文字列で書いてください")}, nil))
				}
				v_result = pyDictLiteral()
				t177_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t179_item, t180_ok := t177_iter.next()
					if !t180_ok {
						break
					}
					t181_unpack := pyUnpack(t179_item, 2)
					v_key = t181_unpack[0]
					v_value = t181_unpack[1]
					t182_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "filter_key_prefix")) {
							if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_key, "key"), "startswith"), []any{pyLoadLocal(v_affix, "affix")}, nil)) {
								pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
							}
						} else {
							if pyTruthy(pyEq(v_name, "filter_key_suffix")) {
								if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_key, "key"), "endswith"), []any{pyLoadLocal(v_affix, "affix")}, nil)) {
									pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
								}
							} else {
								if pyTruthy(pyAnd(pyLoadLocal(v_affix, "affix"), func() any {
									return pyCall(pyAttr(pyLoadLocal(v_key, "key"), "endswith"), []any{pyLoadLocal(v_affix, "affix")}, nil)
								})) {
									v_new_key = pySubscript(pyLoadLocal(v_key, "key"), &pySlice{start: nil, stop: pyUnary("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_affix, "affix")}, nil)), step: nil})
									if pyTruthy((!pyTruthy(pyLoadLocal(v_new_key, "new_key")))) {
										pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": strip_key_suffix のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は接尾辞だけのキーです")}, nil))
									}
								} else {
									v_new_key = pyLoadLocal(v_key, "key")
								}
								if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"))) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": strip_key_suffix の新しいキー '", pyFStrValue(pyLoadLocal(v_new_key, "new_key"), 0, ""), "' が重なっています")}, nil))
								}
								pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"), pyLoadLocal(v_value, "value"))
							}
						}
					})
					if t182_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "keys_by_value")) {
				v_grouped = pyDictLiteral()
				t183_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t185_item, t186_ok := t183_iter.next()
					if !t186_ok {
						break
					}
					t187_unpack := pyUnpack(t185_item, 2)
					v_key = t187_unpack[0]
					v_value = t187_unpack[1]
					t188_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": keys_by_value のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列で書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_grouped, "grouped"), "setdefault"), []any{pyLoadLocal(v_value, "value"), &pyList{items: []any{}}}, nil), "append"), []any{pyLoadLocal(v_key, "key")}, nil)
					})
					if t188_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_grouped, "grouped")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"add_dicts", "subtract_dicts"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_other = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_other, "other"), v_line, v_name}, nil)
				v_result = pyDictLiteral()
				t189_iter := pyIterate(&pyList{items: pyArgList(pyStarArg(pyLoadLocal(v_left, "left")), pyStarArg(func() any {
					var v_k any = pyUnbound
					_ = v_k
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_right, "right"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t191_item, t192_ok := it0.next()
								if !t192_ok {
									it0 = nil
									return nil, false
								}
								v_k = t191_item
								if !(pyTruthy((!pyContains(pyLoadLocal(v_left, "left"), pyLoadLocal(v_k, "k"))))) {
									continue
								}
								return pyLoadLocal(v_k, "k"), true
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
				}()))})
				for {
					t193_item, t194_ok := t189_iter.next()
					if !t194_ok {
						break
					}
					v_key = t193_item
					t195_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "add_dicts")) {
							v_total = pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_left, "left"), "get"), []any{pyLoadLocal(v_key, "key"), pyInt(0)}, nil), pyCall(pyAttr(pyLoadLocal(v_right, "right"), "get"), []any{pyLoadLocal(v_key, "key"), pyInt(0)}, nil))
						} else {
							v_total = pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_left, "left"), "get"), []any{pyLoadLocal(v_key, "key"), pyInt(0)}, nil), pyCall(pyAttr(pyLoadLocal(v_right, "right"), "get"), []any{pyLoadLocal(v_key, "key"), pyInt(0)}, nil))
						}
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_total, "total"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_total, "total"))
					})
					if t195_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "normalize_values")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_numbers, "numbers")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書は割合に直せません")}, nil))
				}
				t196_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
				for {
					t198_item, t199_ok := t196_iter.next()
					if !t199_ok {
						break
					}
					t200_unpack := pyUnpack(t198_item, 2)
					v_key = t200_unpack[0]
					v_value = t200_unpack[1]
					t201_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": normalize_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は 0 以上で書いてください")}, nil))
						}
					})
					if t201_code == 1 {
						break
					}
				}
				v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": normalize_values の合計が大きすぎます")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 合計が 0 の辞書は割合に直せません")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t202_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
					for {
						t203_item, t204_ok := t202_iter.next()
						if !t204_ok {
							break
						}
						t205_unpack := pyUnpack(t203_item, 2)
						v_key = t205_unpack[0]
						v_value = t205_unpack[1]
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyBinOp("/", pyLoadLocal(v_value, "value"), pyLoadLocal(v_total, "total")))
					}
					return result
				}()})
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_numbers, "numbers")))) {
				v_labels = pyDictLiteral("range_values", "値の幅", "variance_values", "分散", "stddev_values", "標準偏差")
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の", pyFStrValue(pySubscript(pyLoadLocal(v_labels, "labels"), v_name), 0, ""), "は求められません")}, nil))
			}
			if pyTruthy(pyEq(v_name, "range_values")) {
				v_width = pyBinOp("-", pyCall(pyBuiltin("max"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil), pyCall(pyBuiltin("min"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil))
				if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_width, "width"), pyBuiltin("float")}, nil), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": range_values の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_width, "width")})
			}
			v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_numbers, "numbers")}, nil))
			v_variance = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
				var v_value any = pyUnbound
				_ = v_value
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t206_item, t207_ok := it0.next()
							if !t207_ok {
								it0 = nil
								return nil, false
							}
							v_value = t206_item
							return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_value, "value"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
			}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_numbers, "numbers")}, nil))
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_variance, "variance")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
			}
			if pyTruthy(pyEq(v_name, "variance_values")) {
				panic(pyReturnSignal{value: pyLoadLocal(v_variance, "variance")})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "sqrt"), []any{pyLoadLocal(v_variance, "variance")}, nil)})
		})
	}}, "_dict_expansion6_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t208_bound := pyBind("_dict_expansion6_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t208_bound
		v_name := t208_bound[0]
		v_values := t208_bound[1]
		v_line := t208_bound[2]
		var v_bound any = pyUnbound
		var v_count any = pyUnbound
		var v_digits any = pyUnbound
		var v_index any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_keys any = pyUnbound
		var v_label any = pyUnbound
		var v_left any = pyUnbound
		var v_lower any = pyUnbound
		var v_numbers any = pyUnbound
		var v_other any = pyUnbound
		var v_part any = pyUnbound
		var v_result any = pyUnbound
		var v_result_values any = pyUnbound
		var v_right any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		var v_upper any = pyUnbound
		var v_value any = pyUnbound
		_ = v_bound
		_ = v_count
		_ = v_digits
		_ = v_index
		_ = v_items
		_ = v_key
		_ = v_keys
		_ = v_label
		_ = v_left
		_ = v_line
		_ = v_lower
		_ = v_name
		_ = v_numbers
		_ = v_other
		_ = v_part
		_ = v_result
		_ = v_result_values
		_ = v_right
		_ = v_self
		_ = v_target
		_ = v_total
		_ = v_upper
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "dict_from_keys")) {
				v_keys = pySubscript(v_values, pyInt(0))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_keys, "keys"), pyBuiltin("list")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": dict_from_keys のキーは文字列のリストで書いてください")}, nil))
				}
				v_result = pyDictLiteral()
				t209_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_keys, "keys")}, pyKwargs("start", pyInt(1))))
				for {
					t211_item, t212_ok := t209_iter.next()
					if !t212_ok {
						break
					}
					t213_unpack := pyUnpack(t211_item, 2)
					v_index = t213_unpack[0]
					v_key = t213_unpack[1]
					t214_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": dict_from_keys のキーの ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は文字列で書いてください")}, nil))
						}
						if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": dict_from_keys のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が重なっています")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pySubscript(v_values, pyInt(1)))
					})
					if t214_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_last_entries", "drop_last_entries"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 以上で書いてください")}, nil))
				}
				v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
				if pyTruthy(pyEq(v_name, "take_last_entries")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyCond(pyTruthy(pyLoadLocal(v_count, "count")), func() any {
						return pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyUnary("-", pyLoadLocal(v_count, "count")), stop: nil, step: nil})
					}, func() any { return &pyList{items: []any{}} })}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyCond(pyTruthy(pyLoadLocal(v_count, "count")), func() any {
					return pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyUnary("-", pyLoadLocal(v_count, "count")), step: nil})
				}, func() any { return pyLoadLocal(v_items, "items") })}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_entry", "last_entry", "entry_at"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の", pyFStrValue(v_name, 0, ""), "は取り出せません")}, nil))
				}
				v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
				if pyTruthy(pyEq(v_name, "entry_at")) {
					v_index = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil)
					if pyTruthy((!pyTruthy(func() bool {
						t215_cmp := pyInt(0)
						t216_cmp := pyLoadLocal(v_index, "index")
						if !pyCompareOp("<=", t215_cmp, t216_cmp) {
							return false
						}
						t217_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)
						if !pyCompareOp("<", t216_cmp, t217_cmp) {
							return false
						}
						return true
					}()))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": entry_at の位置は 0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1)), 0, ""), " までで書いてください")}, nil))
					}
					t218_unpack := pyUnpack(pySubscript(pyLoadLocal(v_items, "items"), pyLoadLocal(v_index, "index")), 2)
					v_key = t218_unpack[0]
					v_value = t218_unpack[1]
				} else {
					if pyTruthy(pyEq(v_name, "first_entry")) {
						t219_unpack := pyUnpack(pySubscript(pyLoadLocal(v_items, "items"), pyInt(0)), 2)
						v_key = t219_unpack[0]
						v_value = t219_unpack[1]
					} else {
						t220_unpack := pyUnpack(pySubscript(pyLoadLocal(v_items, "items"), pyUnary("-", pyInt(1))), 2)
						v_key = t220_unpack[0]
						v_value = t220_unpack[1]
					}
				}
				panic(pyReturnSignal{value: pyDictLiteral("key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value"))})
			}
			if pyTruthy(pyEq(v_name, "filter_key_contains")) {
				v_part = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_part, "part"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": filter_key_contains の部分は文字列で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t221_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t222_item, t223_ok := t221_iter.next()
						if !t223_ok {
							break
						}
						t224_unpack := pyUnpack(t222_item, 2)
						v_key = t224_unpack[0]
						v_value = t224_unpack[1]
						if pyTruthy(pyContains(pyLoadLocal(v_key, "key"), pyLoadLocal(v_part, "part"))) {
							pyDictSet(result, pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
						}
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "distinct_values")) {
				v_result_values = &pyList{items: []any{}}
				t225_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "values"), nil, nil))
				for {
					t227_item, t228_ok := t225_iter.next()
					if !t228_ok {
						break
					}
					v_value = t227_item
					t229_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
							var v_kept any = pyUnbound
							_ = v_kept
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_result_values, "result_values"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t230_item, t231_ok := it0.next()
										if !t231_ok {
											it0 = nil
											return nil, false
										}
										v_kept = t230_item
										return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_value, "value"), pyLoadLocal(v_kept, "kept"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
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
							_ = pyCall(pyAttr(pyLoadLocal(v_result_values, "result_values"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
						}
					})
					if t229_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result_values, "result_values")})
			}
			if pyTruthy(pyEq(v_name, "multiply_dicts")) {
				v_left = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_other = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_other, "other"), v_line, v_name}, nil)
				v_result = pyDictLiteral()
				t232_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_left, "left"), "items"), nil, nil))
				for {
					t234_item, t235_ok := t232_iter.next()
					if !t235_ok {
						break
					}
					t236_unpack := pyUnpack(t234_item, 2)
					v_key = t236_unpack[0]
					v_value = t236_unpack[1]
					t237_code := pyRunLoopBody(func() {
						if pyTruthy((!pyContains(pyLoadLocal(v_right, "right"), pyLoadLocal(v_key, "key")))) {
							panic(pyContinueSignal{})
						}
						v_total = pyBinOp("*", pyLoadLocal(v_value, "value"), pySubscript(pyLoadLocal(v_right, "right"), pyLoadLocal(v_key, "key")))
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_total, "total"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": multiply_dicts のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_total, "total"))
					})
					if t237_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "clamp_values")) {
				v_lower = pySubscript(v_values, pyInt(1))
				v_upper = pySubscript(v_values, pyInt(2))
				t238_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{"下限", pyLoadLocal(v_lower, "lower")}}, &pyTuple{items: []any{"上限", pyLoadLocal(v_upper, "upper")}}}})
				for {
					t240_item, t241_ok := t238_iter.next()
					if !t241_ok {
						break
					}
					t242_unpack := pyUnpack(t240_item, 2)
					v_label = t242_unpack[0]
					v_bound = t242_unpack[1]
					t243_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil))), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": clamp_values の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は有限の数値で書いてください")}, nil))
						}
					})
					if t243_code == 1 {
						break
					}
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": clamp_values の下限は上限以下で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t244_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
					for {
						t245_item, t246_ok := t244_iter.next()
						if !t246_ok {
							break
						}
						t247_unpack := pyUnpack(t245_item, 2)
						v_key = t247_unpack[0]
						v_value = t247_unpack[1]
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_value, "value"), pyLoadLocal(v_lower, "lower")}, nil), pyLoadLocal(v_upper, "upper")}, nil))
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "round_values")) {
				v_digits = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))), func() any {
					return pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "桁数"}, nil)
				}, func() any { return pyInt(0) })
				if pyTruthy((!pyTruthy(func() bool {
					t248_cmp := pyUnary("-", pyInt(100))
					t249_cmp := pyLoadLocal(v_digits, "digits")
					if !pyCompareOp("<=", t248_cmp, t249_cmp) {
						return false
					}
					t250_cmp := pyInt(100)
					if !pyCompareOp("<=", t249_cmp, t250_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": round_values の桁数は -100 から 100 までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t251_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
					for {
						t252_item, t253_ok := t251_iter.next()
						if !t253_ok {
							break
						}
						t254_unpack := pyUnpack(t252_item, 2)
						v_key = t254_unpack[0]
						v_value = t254_unpack[1]
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_round_dict_value"), []any{pyLoadLocal(v_value, "value"), pyLoadLocal(v_digits, "digits"), v_line}, nil))
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "cumulative_values")) {
				v_result = pyDictLiteral()
				v_total = pyInt(0)
				t255_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
				for {
					t257_item, t258_ok := t255_iter.next()
					if !t258_ok {
						break
					}
					t259_unpack := pyUnpack(t257_item, 2)
					v_key = t259_unpack[0]
					v_value = t259_unpack[1]
					t260_code := pyRunLoopBody(func() {
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_value, "value"))
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_total, "total"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": cumulative_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_total, "total"))
					})
					if t260_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				var v_value any = pyUnbound
				_ = v_value
				result := pyNewDict()
				t261_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
				for {
					t262_item, t263_ok := t261_iter.next()
					if !t263_ok {
						break
					}
					t264_unpack := pyUnpack(t262_item, 2)
					v_key = t264_unpack[0]
					v_value = t264_unpack[1]
					pyDictSet(result, pyLoadLocal(v_key, "key"), pyBinOp("+", pyInt(1), pyCall(pyBuiltin("sum"), []any{func() any {
						var v_other any = pyUnbound
						_ = v_other
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil))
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
									v_other = t265_item
									if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_other, "other"), pyLoadLocal(v_value, "value")))) {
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
					}()}, nil)))
				}
				return result
			}()})
		})
	}}, "_dict_expansion7_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t267_bound := pyBind("_dict_expansion7_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t267_bound
		v_name := t267_bound[0]
		v_values := t267_bound[1]
		v_line := t267_bound[2]
		var v_count any = pyUnbound
		var v_descending any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_keys any = pyUnbound
		var v_left any = pyUnbound
		var v_lower any = pyUnbound
		var v_matched any = pyUnbound
		var v_numbers any = pyUnbound
		var v_numeric_bounds any = pyUnbound
		var v_ordered any = pyUnbound
		var v_ordered_values any = pyUnbound
		var v_other any = pyUnbound
		var v_position any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_seen any = pyUnbound
		var v_shift any = pyUnbound
		var v_smallest any = pyUnbound
		var v_target any = pyUnbound
		var v_text_bounds any = pyUnbound
		var v_total any = pyUnbound
		var v_type_name any = pyUnbound
		var v_upper any = pyUnbound
		var v_value any = pyUnbound
		_ = v_count
		_ = v_descending
		_ = v_items
		_ = v_key
		_ = v_keys
		_ = v_left
		_ = v_line
		_ = v_lower
		_ = v_matched
		_ = v_name
		_ = v_numbers
		_ = v_numeric_bounds
		_ = v_ordered
		_ = v_ordered_values
		_ = v_other
		_ = v_position
		_ = v_result
		_ = v_right
		_ = v_seen
		_ = v_self
		_ = v_shift
		_ = v_smallest
		_ = v_target
		_ = v_text_bounds
		_ = v_total
		_ = v_type_name
		_ = v_upper
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "keys_with_type")) {
				v_type_name = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyContains(&pyTuple{items: []any{"数値", "文字列", "真偽値", "リスト", "辞書"}}, pyLoadLocal(v_type_name, "type_name")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": keys_with_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t268_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t269_item, t270_ok := t268_iter.next()
						if !t270_ok {
							break
						}
						t271_unpack := pyUnpack(t269_item, 2)
						v_key = t271_unpack[0]
						v_value = t271_unpack[1]
						if pyTruthy(pyEq(pyCall(pyAttr(v_self, "_type_builtin"), []any{"type_of", pyLoadLocal(v_value, "value")}, nil), pyLoadLocal(v_type_name, "type_name"))) {
							items = append(items, pyLoadLocal(v_key, "key"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"entry_with_value", "last_entry_with_value", "count_entries_with_value"}}, v_name)) {
				v_matched = func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t272_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t273_item, t274_ok := t272_iter.next()
						if !t274_ok {
							break
						}
						t275_unpack := pyUnpack(t273_item, 2)
						v_key = t275_unpack[0]
						v_value = t275_unpack[1]
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_value, "value"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value")}})
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "count_entries_with_value")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_matched, "matched")))) {
					panic(pyReturnSignal{value: pyDictLiteral()})
				}
				t276_unpack := pyUnpack(pyCond(pyTruthy(pyEq(v_name, "entry_with_value")), func() any { return pySubscript(pyLoadLocal(v_matched, "matched"), pyInt(0)) }, func() any { return pySubscript(pyLoadLocal(v_matched, "matched"), pyUnary("-", pyInt(1))) }), 2)
				v_key = t276_unpack[0]
				v_value = t276_unpack[1]
				panic(pyReturnSignal{value: pyDictLiteral("key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value"))})
			}
			if pyTruthy(pyEq(v_name, "has_duplicate_values")) {
				v_seen = &pyList{items: []any{}}
				t277_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "values"), nil, nil))
				for {
					t279_item, t280_ok := t277_iter.next()
					if !t280_ok {
						break
					}
					v_value = t279_item
					t281_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
							var v_kept any = pyUnbound
							_ = v_kept
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_seen, "seen"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t282_item, t283_ok := it0.next()
										if !t283_ok {
											it0 = nil
											return nil, false
										}
										v_kept = t282_item
										return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_value, "value"), pyLoadLocal(v_kept, "kept"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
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
							panic(pyReturnSignal{value: true})
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_seen, "seen"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t281_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: false})
			}
			if pyTruthy(pyEq(v_name, "swap_keys")) {
				v_keys = &pyList{items: []any{}}
				t284_iter := pyIterate(pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t286_item, t287_ok := t284_iter.next()
					if !t287_ok {
						break
					}
					v_key = t286_item
					t288_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": swap_keys のキーは文字列で書いてください")}, nil))
						}
						if pyTruthy((!pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_keys, "keys"), "append"), []any{pyLoadLocal(v_key, "key")}, nil)
					})
					if t288_code == 1 {
						break
					}
				}
				v_result = pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_target, "target")}, nil)
				t289_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_keys, "keys"), pyInt(1))), pySubscript(pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_keys, "keys"), pyInt(0)))}}, 2)
				pySetItem(pyLoadLocal(v_result, "result"), pySubscript(pyLoadLocal(v_keys, "keys"), pyInt(0)), t289_unpack[0])
				pySetItem(pyLoadLocal(v_result, "result"), pySubscript(pyLoadLocal(v_keys, "keys"), pyInt(1)), t289_unpack[1])
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "move_key")) {
				v_key = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": move_key のキーは文字列で書いてください")}, nil))
				}
				if pyTruthy((!pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_dict__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_target, "target")}, nil), 0, ""))}, nil))
				}
				v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "位置"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t290_cmp := pyInt(0)
					t291_cmp := pyLoadLocal(v_position, "position")
					if !pyCompareOp("<=", t290_cmp, t291_cmp) {
						return false
					}
					t292_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)
					if !pyCompareOp("<", t291_cmp, t292_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": move_key の位置は 0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1)), 0, ""), " までで書いてください")}, nil))
				}
				v_items = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t293_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t294_item, t295_ok := t293_iter.next()
						if !t295_ok {
							break
						}
						v_item = t294_item
						if pyTruthy((!pyEq(pySubscript(pyLoadLocal(v_item, "item"), pyInt(0)), pyLoadLocal(v_key, "key")))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()
				_ = pyCall(pyAttr(pyLoadLocal(v_items, "items"), "insert"), []any{pyLoadLocal(v_position, "position"), &pyTuple{items: []any{pyLoadLocal(v_key, "key"), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_key, "key"))}}}, nil)
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_items, "items")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "rotate_entries")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					panic(pyReturnSignal{value: pyDictLiteral()})
				}
				v_shift = pyBinOp("%", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))
				if pyTruthy(pyEq(pyLoadLocal(v_shift, "shift"), pyInt(0))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_items, "items")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyUnary("-", pyLoadLocal(v_shift, "shift")), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyUnary("-", pyLoadLocal(v_shift, "shift")), step: nil}))}, nil)})
			}
			if pyTruthy(pyEq(v_name, "sort_dict_by_key_length")) {
				v_descending = pyCall(pyAttr(v_self, "_sort_descending"), []any{v_values, v_line, v_name}, nil)
				v_ordered = pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t296_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t296_bound
					v_item := t296_bound[0]
					_ = v_item
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pySubscript(v_item, pyInt(0))}, nil)})
					})
				}}, "reverse", pyLoadLocal(v_descending, "descending")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_ordered, "ordered")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "divide_dicts")) {
				v_left = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_other = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_other, "other"), v_line, v_name}, nil)
				v_result = pyDictLiteral()
				t297_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_left, "left"), "items"), nil, nil))
				for {
					t299_item, t300_ok := t297_iter.next()
					if !t300_ok {
						break
					}
					t301_unpack := pyUnpack(t299_item, 2)
					v_key = t301_unpack[0]
					v_value = t301_unpack[1]
					t302_code := pyRunLoopBody(func() {
						if pyTruthy((!pyContains(pyLoadLocal(v_right, "right"), pyLoadLocal(v_key, "key")))) {
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyEq(pySubscript(pyLoadLocal(v_right, "right"), pyLoadLocal(v_key, "key")), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": divide_dicts のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は 0 で割れません")}, nil))
						}
						v_total = pyBinOp("/", pyLoadLocal(v_value, "value"), pySubscript(pyLoadLocal(v_right, "right"), pyLoadLocal(v_key, "key")))
						if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": divide_dicts のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_total, "total"))
					})
					if t302_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "filter_value_range")) {
				t303_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(v_values, pyInt(1)), pySubscript(v_values, pyInt(2))}}, 2)
				v_lower = t303_unpack[0]
				v_upper = t303_unpack[1]
				v_numeric_bounds = pyAnd(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_lower, "lower")}, nil), func() any {
					return pyAnd(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_lower, "lower")}, nil), func() any {
						return pyAnd(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_upper, "upper")}, nil), func() any {
							return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_upper, "upper")}, nil)
						})
					})
				})
				v_text_bounds = pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_lower, "lower"), pyBuiltin("str")}, nil), func() any {
					return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_upper, "upper"), pyBuiltin("str")}, nil)
				})
				if pyTruthy((!pyTruthy(pyOr(pyLoadLocal(v_numeric_bounds, "numeric_bounds"), func() any { return pyLoadLocal(v_text_bounds, "text_bounds") })))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": filter_value_range の下限と上限は両方とも有限の数値か、両方とも文字列で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": filter_value_range の下限は上限以下で書いてください")}, nil))
				}
				t304_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t306_item, t307_ok := t304_iter.next()
					if !t307_ok {
						break
					}
					t308_unpack := pyUnpack(t306_item, 2)
					v_key = t308_unpack[0]
					v_value = t308_unpack[1]
					t309_code := pyRunLoopBody(func() {
						if pyTruthy(pyLoadLocal(v_numeric_bounds, "numeric_bounds")) {
							if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))), func() any {
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
							})) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": filter_value_range のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は有限の数値で書いてください")}, nil))
							}
						} else {
							if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": filter_value_range のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列で書いてください")}, nil))
							}
						}
					})
					if t309_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t310_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t311_item, t312_ok := t310_iter.next()
						if !t312_ok {
							break
						}
						t313_unpack := pyUnpack(t311_item, 2)
						v_key = t313_unpack[0]
						v_value = t313_unpack[1]
						if pyTruthy(func() bool {
							t314_cmp := pyLoadLocal(v_lower, "lower")
							t315_cmp := pyLoadLocal(v_value, "value")
							if !pyCompareOp("<=", t314_cmp, t315_cmp) {
								return false
							}
							t316_cmp := pyLoadLocal(v_upper, "upper")
							if !pyCompareOp("<=", t315_cmp, t316_cmp) {
								return false
							}
							return true
						}()) {
							pyDictSet(result, pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
						}
					}
					return result
				}()})
			}
			v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			if pyTruthy((!pyTruthy(pyLoadLocal(v_numbers, "numbers")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
			}
			t317_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
			for {
				t319_item, t320_ok := t317_iter.next()
				if !t320_ok {
					break
				}
				t321_unpack := pyUnpack(t319_item, 2)
				v_key = t321_unpack[0]
				v_value = t321_unpack[1]
				t322_code := pyRunLoopBody(func() {
					if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は正の数値で書いてください")}, nil))
					}
				})
				if t322_code == 1 {
					break
				}
			}
			v_ordered_values = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil)
			if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
				var v_value any = pyUnbound
				_ = v_value
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_ordered_values, "ordered_values"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t323_item, t324_ok := it0.next()
							if !t324_ok {
								it0 = nil
								return nil, false
							}
							v_value = t323_item
							return pyEq(pyLoadLocal(v_value, "value"), pySubscript(pyLoadLocal(v_ordered_values, "ordered_values"), pyInt(0))), true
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
				panic(pyReturnSignal{value: pyCall(pyBuiltin("float"), []any{pySubscript(pyLoadLocal(v_ordered_values, "ordered_values"), pyInt(0))}, nil)})
			}
			if pyTruthy(pyEq(v_name, "geometric_mean_values")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "exp"), []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "fsum"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil))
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
								v_value = t325_item
								return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "log"), []any{pyLoadLocal(v_value, "value")}, nil), true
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
				}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_numbers, "numbers")}, nil))}, nil)})
			}
			v_smallest = pyCall(pyBuiltin("min"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil)
			panic(pyReturnSignal{value: pyBinOp("/", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_numbers, "numbers")}, nil), pyLoadLocal(v_smallest, "smallest")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_math, "math"), "fsum"), []any{func() any {
				var v_value any = pyUnbound
				_ = v_value
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t327_item, t328_ok := it0.next()
							if !t328_ok {
								it0 = nil
								return nil, false
							}
							v_value = t327_item
							return pyBinOp("/", pyLoadLocal(v_smallest, "smallest"), pyLoadLocal(v_value, "value")), true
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
		})
	}}}, t1_classVars)
	asl__evaluator_dict__DictMixin = t329_class
}
