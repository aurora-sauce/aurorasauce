// 📌 生成コード: src/asl/_evaluator_dict_expansion.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_dict_expansion_AslRuntimeError any = pyUnbound
var asl__evaluator_dict_expansion_Decimal any = pyUnbound
var asl__evaluator_dict_expansion_ROUND_HALF_UP any = pyUnbound
var asl__evaluator_dict_expansion__DictExpansionMixin any = pyUnbound
var asl__evaluator_dict_expansion__is_number any = pyUnbound
var asl__evaluator_dict_expansion__suggestion any = pyUnbound
var asl__evaluator_dict_expansion_localcontext any = pyUnbound
var asl__evaluator_dict_expansion_math any = pyUnbound

func aslInit__evaluator_dict_expansion() {
	__name__ := "asl._evaluator_dict_expansion"
	_ = __name__
	asl__evaluator_dict_expansion_math = pyModuleOf("math")
	asl__evaluator_dict_expansion_ROUND_HALF_UP = pyAttr(pyModuleOf("decimal"), "ROUND_HALF_UP")
	asl__evaluator_dict_expansion_Decimal = pyAttr(pyModuleOf("decimal"), "Decimal")
	asl__evaluator_dict_expansion_localcontext = pyAttr(pyModuleOf("decimal"), "localcontext")
	asl__evaluator_dict_expansion_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_dict_expansion__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	asl__evaluator_dict_expansion__suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	t1_classVars := map[string]any{}
	t335_class := pyMakeClass("_DictExpansionMixin", []any{}, map[string]*pyMethod{"_dict_expansion8_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_dict_expansion8_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_counts any = pyUnbound
		var v_descending any = pyUnbound
		var v_key any = pyUnbound
		var v_labels any = pyUnbound
		var v_largest any = pyUnbound
		var v_new_key any = pyUnbound
		var v_numbers any = pyUnbound
		var v_old_key any = pyUnbound
		var v_ordered any = pyUnbound
		var v_pattern any = pyUnbound
		var v_result any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		var v_type_name any = pyUnbound
		var v_value any = pyUnbound
		_ = v_counts
		_ = v_descending
		_ = v_key
		_ = v_labels
		_ = v_largest
		_ = v_line
		_ = v_name
		_ = v_new_key
		_ = v_numbers
		_ = v_old_key
		_ = v_ordered
		_ = v_pattern
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_total
		_ = v_type_name
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys_starting_with", "keys_ending_with", "keys_containing"}}, v_name)) {
				v_pattern = pySubscript(v_values, pyInt(1))
				v_labels = pyDictLiteral("keys_starting_with", "接頭辞", "keys_ending_with", "接尾辞", "keys_containing", "部分")
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_pattern, "pattern"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pySubscript(pyLoadLocal(v_labels, "labels"), v_name), 0, ""), "は文字列で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "keys_starting_with")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						var items []any
						t3_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t4_item, t5_ok := t3_iter.next()
							if !t5_ok {
								break
							}
							v_key = t4_item
							if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_key, "key"), "startswith"), []any{pyLoadLocal(v_pattern, "pattern")}, nil)) {
								items = append(items, pyLoadLocal(v_key, "key"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "keys_ending_with")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						var items []any
						t6_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t7_item, t8_ok := t6_iter.next()
							if !t8_ok {
								break
							}
							v_key = t7_item
							if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_key, "key"), "endswith"), []any{pyLoadLocal(v_pattern, "pattern")}, nil)) {
								items = append(items, pyLoadLocal(v_key, "key"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var items []any
					t9_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t10_item, t11_ok := t9_iter.next()
						if !t11_ok {
							break
						}
						v_key = t10_item
						if pyTruthy(pyContains(pyLoadLocal(v_key, "key"), pyLoadLocal(v_pattern, "pattern"))) {
							items = append(items, pyLoadLocal(v_key, "key"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "rename_key")) {
				v_old_key = pyCall(pyAttr(v_self, "_require_key"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_new_key = pySubscript(v_values, pyInt(2))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_new_key, "new_key"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": rename_key の新しい名前は文字列で書いてください")}, nil))
				}
				if pyTruthy((!pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_old_key, "old_key")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_old_key, "old_key"), 0, ""), "' は辞書にありません")}, nil))
				}
				if pyTruthy(pyAnd((!pyEq(pyLoadLocal(v_new_key, "new_key"), pyLoadLocal(v_old_key, "old_key"))), func() any { return pyContains(pyLoadLocal(v_target, "target"), pyLoadLocal(v_new_key, "new_key")) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": rename_key の新しいキー '", pyFStrValue(pyLoadLocal(v_new_key, "new_key"), 0, ""), "' が重なっています")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t12_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t13_item, t14_ok := t12_iter.next()
						if !t14_ok {
							break
						}
						t15_unpack := pyUnpack(t13_item, 2)
						v_key = t15_unpack[0]
						v_value = t15_unpack[1]
						pyDictSet(result, pyCond(pyTruthy(pyEq(pyLoadLocal(v_key, "key"), pyLoadLocal(v_old_key, "old_key"))), func() any { return pyLoadLocal(v_new_key, "new_key") }, func() any { return pyLoadLocal(v_key, "key") }), pyLoadLocal(v_value, "value"))
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "put_if_absent")) {
				v_key = pyCall(pyAttr(v_self, "_require_key"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_result = pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_target, "target")}, nil)
				if pyTruthy((!pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key")))) {
					pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pySubscript(v_values, pyInt(2)))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "replace_dict_value")) {
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t16_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t17_item, t18_ok := t16_iter.next()
						if !t18_ok {
							break
						}
						t19_unpack := pyUnpack(t17_item, 2)
						v_key = t19_unpack[0]
						v_value = t19_unpack[1]
						pyDictSet(result, pyLoadLocal(v_key, "key"), pyCond(pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_value, "value"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)), func() any { return pySubscript(v_values, pyInt(2)) }, func() any { return pyLoadLocal(v_value, "value") }))
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "drop_type")) {
				v_type_name = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyContains(&pyTuple{items: []any{"数値", "文字列", "真偽値", "リスト", "辞書"}}, pyLoadLocal(v_type_name, "type_name")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": drop_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t20_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
					for {
						t21_item, t22_ok := t20_iter.next()
						if !t22_ok {
							break
						}
						t23_unpack := pyUnpack(t21_item, 2)
						v_key = t23_unpack[0]
						v_value = t23_unpack[1]
						if pyTruthy((!pyEq(pyCall(pyAttr(v_self, "_type_builtin"), []any{"type_of", pyLoadLocal(v_value, "value")}, nil), pyLoadLocal(v_type_name, "type_name")))) {
							pyDictSet(result, pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
						}
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "sort_dict_by_value_length")) {
				v_descending = pyCall(pyAttr(v_self, "_sort_descending"), []any{v_values, v_line, v_name}, nil)
				t24_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil))
				for {
					t26_item, t27_ok := t24_iter.next()
					if !t27_ok {
						break
					}
					t28_unpack := pyUnpack(t26_item, 2)
					v_key = t28_unpack[0]
					v_value = t28_unpack[1]
					t29_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("str"), pyBuiltin("list"), pyBuiltin("dict")}}}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_dict_by_value_length のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください")}, nil))
						}
					})
					if t29_code == 1 {
						break
					}
				}
				v_ordered = pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t30_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t30_bound
					v_item := t30_bound[0]
					_ = v_item
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pySubscript(v_item, pyInt(1))}, nil)})
					})
				}}, "reverse", pyLoadLocal(v_descending, "descending")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_ordered, "ordered")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "key_length_counts")) {
				v_counts = pyDictLiteral()
				t31_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t33_item, t34_ok := t31_iter.next()
					if !t34_ok {
						break
					}
					v_key = t33_item
					t35_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_key, "key")}, nil), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_key, "key")}, nil), pyInt(0)}, nil), pyInt(1)))
					})
					if t35_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_length any = pyUnbound
					_ = v_length
					result := pyNewDict()
					t36_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_counts, "counts")}, nil))
					for {
						t37_item, t38_ok := t36_iter.next()
						if !t38_ok {
							break
						}
						v_length = t37_item
						pyDictSet(result, pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_length, "length")}, nil), pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_length, "length")))
					}
					return result
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"longest_key", "shortest_key"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の", pyFStrValue(v_name, 0, ""), "は取り出せません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "longest_key")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("key", pyBuiltin("len")))})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("key", pyBuiltin("len")))})
			}
			v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "sum_squares_values")) {
				if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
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
								t39_item, t40_ok := it0.next()
								if !t40_ok {
									it0 = nil
									return nil, false
								}
								v_value = t39_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("int")}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
									t41_item, t42_ok := it0.next()
									if !t42_ok {
										it0 = nil
										return nil, false
									}
									v_value = t41_item
									return pyBinOp("*", pyLoadLocal(v_value, "value"), pyLoadLocal(v_value, "value")), true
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
				func() {
					defer func() {
						t44_exc := recover()
						if t44_exc == nil {
							return
						}
						if pyExcMatches(t44_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t44_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_total = pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "inf")
							return
						}
						panic(t44_exc)
					}()
					v_total = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "fsum"), []any{func() any {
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
									t45_item, t46_ok := it0.next()
									if !t46_ok {
										it0 = nil
										return nil, false
									}
									v_value = t45_item
									return pyBinOp("*", pyLoadLocal(v_value, "value"), pyLoadLocal(v_value, "value")), true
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
				}()
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sum_squares_values の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_total, "total")})
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_numbers, "numbers")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
			}
			v_largest = pyCall(pyBuiltin("max"), []any{func() any {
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
							t47_item, t48_ok := it0.next()
							if !t48_ok {
								it0 = nil
								return nil, false
							}
							v_value = t47_item
							return pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil), true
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
			if pyTruthy(pyEq(pyLoadLocal(v_largest, "largest"), pyInt(0))) {
				panic(pyReturnSignal{value: 0.0})
			}
			func() {
				defer func() {
					t50_exc := recover()
					if t50_exc == nil {
						return
					}
					if pyExcMatches(t50_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t50_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_result = pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "inf")
						return
					}
					panic(t50_exc)
				}()
				v_result = pyBinOp("*", pyLoadLocal(v_largest, "largest"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "sqrt"), []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "fsum"), []any{func() any {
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
								t51_item, t52_ok := it0.next()
								if !t52_ok {
									it0 = nil
									return nil, false
								}
								v_value = t51_item
								return pyBinOp("**", pyBinOp("/", pyLoadLocal(v_value, "value"), pyLoadLocal(v_largest, "largest")), pyInt(2)), true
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
				}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_numbers, "numbers")}, nil))}, nil))
			}()
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_dict_expansion9_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t53_bound := pyBind("_dict_expansion9_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t53_bound
		v_name := t53_bound[0]
		v_values := t53_bound[1]
		v_line := t53_bound[2]
		var v_amount any = pyUnbound
		var v_counts any = pyUnbound
		var v_end any = pyUnbound
		var v_grouped any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_length any = pyUnbound
		var v_lengths any = pyUnbound
		var v_numbers any = pyUnbound
		var v_position any = pyUnbound
		var v_result any = pyUnbound
		var v_size any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_threshold any = pyUnbound
		var v_total any = pyUnbound
		var v_type_name any = pyUnbound
		var v_value any = pyUnbound
		var v_wanted any = pyUnbound
		_ = v_amount
		_ = v_counts
		_ = v_end
		_ = v_grouped
		_ = v_items
		_ = v_key
		_ = v_length
		_ = v_lengths
		_ = v_line
		_ = v_name
		_ = v_numbers
		_ = v_position
		_ = v_result
		_ = v_self
		_ = v_size
		_ = v_start
		_ = v_target
		_ = v_threshold
		_ = v_total
		_ = v_type_name
		_ = v_value
		_ = v_values
		_ = v_wanted
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
			if pyTruthy(pyEq(v_name, "slice_entries")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice_entries の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice_entries の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice_entries の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（組は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "split_entries")) {
				v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": split_entries の位置 ", pyFStrValue(pyLoadLocal(v_position, "position"), 0, ""), " は範囲外です（組は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_position, "position"), step: nil})}, nil), pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_position, "position"), stop: nil, step: nil})}, nil)}}})
			}
			if pyTruthy(pyEq(v_name, "chunk_entries")) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": chunk_entries の大きさは 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_start any = pyUnbound
					_ = v_start
					var items []any
					t54_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_size, "size")}, nil))
					for {
						t55_item, t56_ok := t54_iter.next()
						if !t56_ok {
							break
						}
						v_start = t55_item
						items = append(items, pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys_above_value", "keys_below_value"}}, v_name)) {
				v_threshold = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_threshold, "threshold")}, nil))), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_threshold, "threshold")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のしきい値は有限の数値で書いてください")}, nil))
				}
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "keys_above_value")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						var v_value any = pyUnbound
						_ = v_value
						var items []any
						t57_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
						for {
							t58_item, t59_ok := t57_iter.next()
							if !t59_ok {
								break
							}
							t60_unpack := pyUnpack(t58_item, 2)
							v_key = t60_unpack[0]
							v_value = t60_unpack[1]
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyLoadLocal(v_threshold, "threshold"))) {
								items = append(items, pyLoadLocal(v_key, "key"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t61_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
					for {
						t62_item, t63_ok := t61_iter.next()
						if !t63_ok {
							break
						}
						t64_unpack := pyUnpack(t62_item, 2)
						v_key = t64_unpack[0]
						v_value = t64_unpack[1]
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyLoadLocal(v_threshold, "threshold"))) {
							items = append(items, pyLoadLocal(v_key, "key"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "remove_empty_values")) {
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t65_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t66_item, t67_ok := t65_iter.next()
						if !t67_ok {
							break
						}
						t68_unpack := pyUnpack(t66_item, 2)
						v_key = t68_unpack[0]
						v_value = t68_unpack[1]
						if pyTruthy((!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("str"), pyBuiltin("list"), pyBuiltin("dict")}}}, nil), func() any { return pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_value, "value")}, nil), pyInt(0)) })))) {
							pyDictSet(result, pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
						}
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "fill_missing_keys")) {
				v_wanted = pyCall(pyAttr(v_self, "_require_key_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_result = pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_target, "target")}, nil)
				t69_iter := pyIterate(pyLoadLocal(v_wanted, "wanted"))
				for {
					t71_item, t72_ok := t69_iter.next()
					if !t72_ok {
						break
					}
					v_key = t71_item
					t73_code := pyRunLoopBody(func() {
						if pyTruthy((!pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key")))) {
							pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pySubscript(v_values, pyInt(2)))
						}
					})
					if t73_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "group_keys_by_type")) {
				v_grouped = pyDictLiteral()
				t74_iter := pyIterate(pyLoadLocal(v_items, "items"))
				for {
					t76_item, t77_ok := t74_iter.next()
					if !t77_ok {
						break
					}
					t78_unpack := pyUnpack(t76_item, 2)
					v_key = t78_unpack[0]
					v_value = t78_unpack[1]
					t79_code := pyRunLoopBody(func() {
						v_type_name = pyCall(pyAttr(v_self, "_type_builtin"), []any{"type_of", pyLoadLocal(v_value, "value")}, nil)
						pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_type_name, "type_name"), pyBuiltin("str")}, nil)), nil)
						_ = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_grouped, "grouped"), "setdefault"), []any{pyLoadLocal(v_type_name, "type_name"), &pyList{items: []any{}}}, nil), "append"), []any{pyLoadLocal(v_key, "key")}, nil)
					})
					if t79_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_grouped, "grouped")})
			}
			if pyTruthy(pyEq(v_name, "increment_values")) {
				v_amount = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_amount, "amount")}, nil))), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_amount, "amount")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": increment_values の足す数は有限の数値で書いてください")}, nil))
				}
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_result = pyDictLiteral()
				t80_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
				for {
					t82_item, t83_ok := t80_iter.next()
					if !t83_ok {
						break
					}
					t84_unpack := pyUnpack(t82_item, 2)
					v_key = t84_unpack[0]
					v_value = t84_unpack[1]
					t85_code := pyRunLoopBody(func() {
						v_total = pyBinOp("+", pyLoadLocal(v_value, "value"), pyLoadLocal(v_amount, "amount"))
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_total, "total"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": increment_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_total, "total"))
					})
					if t85_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_lengths = pyDictLiteral()
			t86_iter := pyIterate(pyLoadLocal(v_items, "items"))
			for {
				t88_item, t89_ok := t86_iter.next()
				if !t89_ok {
					break
				}
				t90_unpack := pyUnpack(t88_item, 2)
				v_key = t90_unpack[0]
				v_value = t90_unpack[1]
				t91_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("str"), pyBuiltin("list"), pyBuiltin("dict")}}}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください")}, nil))
					}
					pySetItem(pyLoadLocal(v_lengths, "lengths"), pyLoadLocal(v_key, "key"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_value, "value")}, nil))
				})
				if t91_code == 1 {
					break
				}
			}
			if pyTruthy(pyEq(v_name, "value_length_counts")) {
				v_counts = pyDictLiteral()
				t92_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_lengths, "lengths"), "values"), nil, nil))
				for {
					t94_item, t95_ok := t92_iter.next()
					if !t95_ok {
						break
					}
					v_length = t94_item
					t96_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_length, "length"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_length, "length"), pyInt(0)}, nil), pyInt(1)))
					})
					if t96_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_length any = pyUnbound
					_ = v_length
					result := pyNewDict()
					t97_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_counts, "counts")}, nil))
					for {
						t98_item, t99_ok := t97_iter.next()
						if !t99_ok {
							break
						}
						v_length = t98_item
						pyDictSet(result, pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_length, "length")}, nil), pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_length, "length")))
					}
					return result
				}()})
			}
			if pyTruthy(pyEq(v_name, "total_value_length")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{pyCall(pyAttr(pyLoadLocal(v_lengths, "lengths"), "values"), nil, nil)}, nil)})
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_lengths, "lengths")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の", pyFStrValue(v_name, 0, ""), "は取り出せません")}, nil))
			}
			if pyTruthy(pyEq(v_name, "longest_value_key")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lengths, "lengths")}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t100_bound := pyBind("<lambda>", []string{"key"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t100_bound
					v_key := t100_bound[0]
					_ = v_key
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_lengths, "lengths"), v_key)})
					})
				}}))})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lengths, "lengths")}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t101_bound := pyBind("<lambda>", []string{"key"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t101_bound
				v_key := t101_bound[0]
				_ = v_key
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_lengths, "lengths"), v_key)})
				})
			}}))})
		})
	}}, "_dict_expansion10_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t102_bound := pyBind("_dict_expansion10_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t102_bound
		v_name := t102_bound[0]
		v_values := t102_bound[1]
		v_line := t102_bound[2]
		var v_converted any = pyUnbound
		var v_end any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_middle any = pyUnbound
		var v_numbers any = pyUnbound
		var v_prefix any = pyUnbound
		var v_reciprocal any = pyUnbound
		var v_result any = pyUnbound
		var v_start any = pyUnbound
		var v_step any = pyUnbound
		var v_suffix any = pyUnbound
		var v_target any = pyUnbound
		var v_threshold any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		_ = v_converted
		_ = v_end
		_ = v_items
		_ = v_key
		_ = v_line
		_ = v_middle
		_ = v_name
		_ = v_numbers
		_ = v_prefix
		_ = v_reciprocal
		_ = v_result
		_ = v_self
		_ = v_start
		_ = v_step
		_ = v_suffix
		_ = v_target
		_ = v_threshold
		_ = v_total
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys_at_least_value", "keys_at_most_value"}}, v_name)) {
				v_threshold = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_threshold, "threshold")}, nil))), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_threshold, "threshold")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のしきい値は有限の数値で書いてください")}, nil))
				}
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "keys_at_least_value")) {
					panic(pyReturnSignal{value: func() any {
						var v_key any = pyUnbound
						_ = v_key
						var v_value any = pyUnbound
						_ = v_value
						var items []any
						t103_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
						for {
							t104_item, t105_ok := t103_iter.next()
							if !t105_ok {
								break
							}
							t106_unpack := pyUnpack(t104_item, 2)
							v_key = t106_unpack[0]
							v_value = t106_unpack[1]
							if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_value, "value"), pyLoadLocal(v_threshold, "threshold"))) {
								items = append(items, pyLoadLocal(v_key, "key"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t107_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
					for {
						t108_item, t109_ok := t107_iter.next()
						if !t109_ok {
							break
						}
						t110_unpack := pyUnpack(t108_item, 2)
						v_key = t110_unpack[0]
						v_value = t110_unpack[1]
						if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyLoadLocal(v_threshold, "threshold"))) {
							items = append(items, pyLoadLocal(v_key, "key"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "center_entries")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書のcenter_entriesは取り出せません")}, nil))
				}
				v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(2))
				if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(2))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: pyBinOp("+", pyLoadLocal(v_middle, "middle"), pyInt(1)), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_middle, "middle"), pyInt(1)), step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "every_nth_entry")) {
				v_step = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "間隔"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_step, "step"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": every_nth_entry の間隔は 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: nil, step: pyLoadLocal(v_step, "step")})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "reverse_range_entries")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reverse_range_entries の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reverse_range_entries の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reverse_range_entries の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（組は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("reversed"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)}, nil)), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil}))}, nil)})
			}
			if pyTruthy(pyEq(v_name, "wrap_values")) {
				t111_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(v_values, pyInt(1)), pySubscript(v_values, pyInt(2))}}, 2)
				v_prefix = t111_unpack[0]
				v_suffix = t111_unpack[1]
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_prefix, "prefix"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": wrap_values の前に付ける文字列は文字列で書いてください")}, nil))
				}
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_suffix, "suffix"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": wrap_values の後ろに付ける文字列は文字列で書いてください")}, nil))
				}
				v_result = pyDictLiteral()
				t112_iter := pyIterate(pyLoadLocal(v_items, "items"))
				for {
					t114_item, t115_ok := t112_iter.next()
					if !t115_ok {
						break
					}
					t116_unpack := pyUnpack(t114_item, 2)
					v_key = t116_unpack[0]
					v_value = t116_unpack[1]
					t117_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": wrap_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列で書いてください")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyBinOp("+", pyBinOp("+", pyLoadLocal(v_prefix, "prefix"), pyLoadLocal(v_value, "value")), pyLoadLocal(v_suffix, "suffix")))
					})
					if t117_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "average_value_length")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の平均は求められません")}, nil))
				}
				v_total = pyInt(0)
				t118_iter := pyIterate(pyLoadLocal(v_items, "items"))
				for {
					t120_item, t121_ok := t118_iter.next()
					if !t121_ok {
						break
					}
					t122_unpack := pyUnpack(t120_item, 2)
					v_key = t122_unpack[0]
					v_value = t122_unpack[1]
					t123_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), &pyTuple{items: []any{pyBuiltin("str"), pyBuiltin("list"), pyBuiltin("dict")}}}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": average_value_length のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください")}, nil))
						}
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_value, "value")}, nil))
					})
					if t123_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyBinOp("/", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))})
			}
			v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "count_positive_values")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t124_item, t125_ok := it0.next()
								if !t125_ok {
									it0 = nil
									return nil, false
								}
								v_value = t124_item
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(0)))) {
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
			if pyTruthy(pyEq(v_name, "count_negative_values")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t126_item, t127_ok := it0.next()
								if !t127_ok {
									it0 = nil
									return nil, false
								}
								v_value = t126_item
								if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0)))) {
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
			if pyTruthy(pyEq(v_name, "count_zero_values")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t128_item, t129_ok := it0.next()
								if !t129_ok {
									it0 = nil
									return nil, false
								}
								v_value = t128_item
								if !(pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0)))) {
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
			v_converted = pyDictLiteral()
			t130_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
			for {
				t132_item, t133_ok := t130_iter.next()
				if !t133_ok {
					break
				}
				t134_unpack := pyUnpack(t132_item, 2)
				v_key = t134_unpack[0]
				v_value = t134_unpack[1]
				t135_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(v_name, "negate_values")) {
						pySetItem(pyLoadLocal(v_converted, "converted"), pyLoadLocal(v_key, "key"), pyUnary("-", pyLoadLocal(v_value, "value")))
					} else {
						if pyTruthy(pyEq(v_name, "absolute_values")) {
							pySetItem(pyLoadLocal(v_converted, "converted"), pyLoadLocal(v_key, "key"), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil))
						} else {
							if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reciprocal_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は 0 ではない数値で書いてください")}, nil))
							}
							v_reciprocal = pyBinOp("/", pyInt(1), pyLoadLocal(v_value, "value"))
							if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_reciprocal, "reciprocal")}, nil)))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reciprocal_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
							}
							pySetItem(pyLoadLocal(v_converted, "converted"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_reciprocal, "reciprocal"))
						}
					}
				})
				if t135_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_converted, "converted")})
		})
	}}, "_dict_expansion11_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t136_bound := pyBind("_dict_expansion11_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t136_bound
		v_name := t136_bound[0]
		v_values := t136_bound[1]
		v_line := t136_bound[2]
		var v_bound any = pyUnbound
		var v_converted any = pyUnbound
		var v_end any = pyUnbound
		var v_high any = pyUnbound
		var v_index any = pyUnbound
		var v_items any = pyUnbound
		var v_key any = pyUnbound
		var v_keys any = pyUnbound
		var v_low any = pyUnbound
		var v_middle any = pyUnbound
		var v_numbers any = pyUnbound
		var v_segment any = pyUnbound
		var v_shift any = pyUnbound
		var v_squared any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_bound
		_ = v_converted
		_ = v_end
		_ = v_high
		_ = v_index
		_ = v_items
		_ = v_key
		_ = v_keys
		_ = v_line
		_ = v_low
		_ = v_middle
		_ = v_name
		_ = v_numbers
		_ = v_segment
		_ = v_self
		_ = v_shift
		_ = v_squared
		_ = v_start
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_half_entries", "second_half_entries"}}, v_name)) {
				v_middle = pyBinOp("//", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1)), pyInt(2))
				if pyTruthy(pyEq(v_name, "first_half_entries")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_middle, "middle"), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"even_index_entries", "odd_index_entries"}}, v_name)) {
				v_start = pyCond(pyTruthy(pyEq(v_name, "even_index_entries")), func() any { return pyInt(0) }, func() any { return pyInt(1) })
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: pyInt(2)})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sort_range_entries", "rotate_range_entries"}}, v_name)) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（組は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " 個です）")}, nil))
				}
				v_segment = pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)
				if pyTruthy(pyEq(v_name, "sort_range_entries")) {
					_ = pyCall(pyAttr(v_self, "_require_orderable_dict_values"), []any{pyLoadLocal(v_segment, "segment"), v_line, v_name}, nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_segment, "segment"), "sort"), nil, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t137_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t137_bound
						v_item := t137_bound[0]
						_ = v_item
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: pySubscript(v_item, pyInt(1))})
						})
					}}))
				} else {
					v_shift = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name, "ずらす数"}, nil)
					if pyTruthy(pyLoadLocal(v_segment, "segment")) {
						v_shift = pyAugAssign("%", pyLoadLocal(v_shift, "shift"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_segment, "segment")}, nil))
						v_segment = pyBinOp("+", pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: pyLoadLocal(v_shift, "shift"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: nil, stop: pyLoadLocal(v_shift, "shift"), step: nil}))
					}
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyLoadLocal(v_segment, "segment")), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil}))}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"keys_between_values", "count_values_between"}}, v_name)) {
				t138_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(v_values, pyInt(1)), pySubscript(v_values, pyInt(2))}}, 2)
				v_low = t138_unpack[0]
				v_high = t138_unpack[1]
				t139_iter := pyIterate(&pyTuple{items: []any{pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")}})
				for {
					t141_item, t142_ok := t139_iter.next()
					if !t142_ok {
						break
					}
					v_bound = t141_item
					t143_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil))), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限と上限は有限の数値で書いてください")}, nil))
						}
					})
					if t143_code == 1 {
						break
					}
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_keys = func() any {
					var v_key any = pyUnbound
					_ = v_key
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t144_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
					for {
						t145_item, t146_ok := t144_iter.next()
						if !t146_ok {
							break
						}
						t147_unpack := pyUnpack(t145_item, 2)
						v_key = t147_unpack[0]
						v_value = t147_unpack[1]
						if pyTruthy(func() bool {
							t148_cmp := pyLoadLocal(v_low, "low")
							t149_cmp := pyLoadLocal(v_value, "value")
							if !pyCompareOp("<=", t148_cmp, t149_cmp) {
								return false
							}
							t150_cmp := pyLoadLocal(v_high, "high")
							if !pyCompareOp("<=", t149_cmp, t150_cmp) {
								return false
							}
							return true
						}()) {
							items = append(items, pyLoadLocal(v_key, "key"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "keys_between_values")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_keys, "keys")})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_keys, "keys")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"square_values", "sqrt_values", "sign_values"}}, v_name)) {
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_converted = pyDictLiteral()
				t151_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "items"), nil, nil))
				for {
					t153_item, t154_ok := t151_iter.next()
					if !t154_ok {
						break
					}
					t155_unpack := pyUnpack(t153_item, 2)
					v_key = t155_unpack[0]
					v_value = t155_unpack[1]
					t156_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "sign_values")) {
							pySetItem(pyLoadLocal(v_converted, "converted"), pyLoadLocal(v_key, "key"), pyCond(pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(0))), func() any { return pyInt(1) }, func() any {
								return pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))), func() any { return pyUnary("-", pyInt(1)) }, func() any { return pyInt(0) })
							}))
						} else {
							if pyTruthy(pyEq(v_name, "sqrt_values")) {
								if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sqrt_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は 0 以上の数値で書いてください")}, nil))
								}
								pySetItem(pyLoadLocal(v_converted, "converted"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "sqrt"), []any{pyLoadLocal(v_value, "value")}, nil))
							} else {
								func() {
									defer func() {
										t158_exc := recover()
										if t158_exc == nil {
											return
										}
										if pyExcMatches(t158_exc, pyBuiltin("OverflowError")) {
											pyCurrentExc = append(pyCurrentExc, t158_exc)
											defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
											pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": square_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
											return
										}
										panic(t158_exc)
									}()
									v_squared = pyBinOp("*", pyLoadLocal(v_value, "value"), pyLoadLocal(v_value, "value"))
								}()
								if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_squared, "squared"), pyBuiltin("float")}, nil), func() any {
									return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_squared, "squared")}, nil)))
								})) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": square_values のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の結果が大きすぎます")}, nil))
								}
								pySetItem(pyLoadLocal(v_converted, "converted"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_squared, "squared"))
							}
						}
					})
					if t156_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_converted, "converted")})
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書には ", pyFStrValue(v_name, 0, ""), " できる組がありません")}, nil))
			}
			_ = pyCall(pyAttr(v_self, "_require_orderable_dict_values"), []any{pyLoadLocal(v_items, "items"), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "remove_min_entry")) {
				v_index = pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t159_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t159_bound
					v_i := t159_bound[0]
					_ = v_i
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pySubscript(pyLoadLocal(v_items, "items"), v_i), pyInt(1))})
					})
				}}))
			} else {
				v_index = pyCall(pyBuiltin("max"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t160_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t160_bound
					v_i := t160_bound[0]
					_ = v_i
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pySubscript(pyLoadLocal(v_items, "items"), v_i), pyInt(1))})
					})
				}}))
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_index, "index"), step: nil}), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), stop: nil, step: nil}))}, nil)})
		})
	}}, "_dict_expansion12_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t161_bound := pyBind("_dict_expansion12_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t161_bound
		v_name := t161_bound[0]
		v_values := t161_bound[1]
		v_line := t161_bound[2]
		var v_after any = pyUnbound
		var v_base any = pyUnbound
		var v_before any = pyUnbound
		var v_bound any = pyUnbound
		var v_bounds any = pyUnbound
		var v_chosen any = pyUnbound
		var v_count any = pyUnbound
		var v_difference any = pyUnbound
		var v_differences any = pyUnbound
		var v_end any = pyUnbound
		var v_extra any = pyUnbound
		var v_high any = pyUnbound
		var v_index any = pyUnbound
		var v_items any = pyUnbound
		var v_low any = pyUnbound
		var v_numbers any = pyUnbound
		var v_numeric_bounds any = pyUnbound
		var v_order any = pyUnbound
		var v_ordered any = pyUnbound
		var v_segment any = pyUnbound
		var v_selected any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_string_bounds any = pyUnbound
		var v_target any = pyUnbound
		var v_values_are_numeric any = pyUnbound
		_ = v_after
		_ = v_base
		_ = v_before
		_ = v_bound
		_ = v_bounds
		_ = v_chosen
		_ = v_count
		_ = v_difference
		_ = v_differences
		_ = v_end
		_ = v_extra
		_ = v_high
		_ = v_index
		_ = v_items
		_ = v_line
		_ = v_low
		_ = v_name
		_ = v_numbers
		_ = v_numeric_bounds
		_ = v_order
		_ = v_ordered
		_ = v_segment
		_ = v_selected
		_ = v_self
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_string_bounds
		_ = v_target
		_ = v_values
		_ = v_values_are_numeric
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third_entries", "middle_third_entries", "last_third_entries"}}, v_name)) {
				t162_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(3)}, nil), 2)
				v_base = t162_unpack[0]
				v_extra = t162_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t163_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3)}, nil))
					for {
						t164_item, t165_ok := t163_iter.next()
						if !t165_ok {
							break
						}
						v_index = t164_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pyBinOp("+", pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(1)))}}
				v_index = pyCond(pyTruthy(pyEq(v_name, "first_third_entries")), func() any { return pyInt(0) }, func() any {
					return pyCond(pyTruthy(pyEq(v_name, "middle_third_entries")), func() any { return pyInt(1) }, func() any { return pyInt(2) })
				})
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), stop: pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"drop_smallest_entries", "drop_largest_entries", "keep_smallest_entries", "keep_largest_entries"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " までで書いてください")}, nil))
				}
				_ = pyCall(pyAttr(v_self, "_require_orderable_dict_values"), []any{pyLoadLocal(v_items, "items"), v_line, v_name}, nil)
				v_order = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t166_bound := pyBind("<lambda>", []string{"index"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t166_bound
					v_index := t166_bound[0]
					_ = v_index
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pySubscript(pyLoadLocal(v_items, "items"), v_index), pyInt(1))})
					})
				}}, "reverse", pyContains(&pyTuple{items: []any{"drop_largest_entries", "keep_largest_entries"}}, v_name)))
				v_chosen = pyCall(pyBuiltin("set"), []any{pySubscript(pyLoadLocal(v_order, "order"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"keep_"}, nil)) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{func() any {
						var v_index any = pyUnbound
						_ = v_index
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
									t167_item, t168_ok := it0.next()
									if !t168_ok {
										it0 = nil
										return nil, false
									}
									v_index = t167_item
									return pySubscript(pyLoadLocal(v_items, "items"), pyLoadLocal(v_index, "index")), true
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
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_items, "items")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t169_item, t170_ok := it0.next()
								if !t170_ok {
									it0 = nil
									return nil, false
								}
								t171_unpack := pyUnpack(t169_item, 2)
								v_index = t171_unpack[0]
								v_item = t171_unpack[1]
								if !(pyTruthy((!pyContains(pyLoadLocal(v_chosen, "chosen"), pyLoadLocal(v_index, "index"))))) {
									continue
								}
								return pyLoadLocal(v_item, "item"), true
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
			if pyTruthy(pyEq(v_name, "adjacent_value_differences")) {
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_ordered = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil)
				v_differences = &pyList{items: []any{}}
				t172_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_ordered, "ordered"), pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
				for {
					t174_item, t175_ok := t172_iter.next()
					if !t175_ok {
						break
					}
					t176_unpack := pyUnpack(t174_item, 2)
					v_before = t176_unpack[0]
					v_after = t176_unpack[1]
					t177_code := pyRunLoopBody(func() {
						v_difference = pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_after, "after"), pyLoadLocal(v_before, "before"))}, nil)
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_difference, "difference"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_difference, "difference")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_differences, "differences"), "append"), []any{pyLoadLocal(v_difference, "difference")}, nil)
					})
					if t177_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_differences, "differences")})
			}
			if pyTruthy(pyEq(v_name, "reverse_sort_range_entries")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（組は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " 個です）")}, nil))
				}
				v_segment = pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)
				_ = pyCall(pyAttr(v_self, "_require_orderable_dict_values"), []any{pyLoadLocal(v_segment, "segment"), v_line, v_name}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_segment, "segment"), "sort"), nil, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t178_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t178_bound
					v_item := t178_bound[0]
					_ = v_item
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(v_item, pyInt(1))})
					})
				}}, "reverse", true))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyBinOp("+", pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyLoadLocal(v_segment, "segment")), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil}))}, nil)})
			}
			v_bounds = pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil})
			v_numeric_bounds = pyCall(pyBuiltin("all"), []any{func() any {
				var v_bound any = pyUnbound
				_ = v_bound
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_bounds, "bounds"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t179_item, t180_ok := it0.next()
							if !t180_ok {
								it0 = nil
								return nil, false
							}
							v_bound = t179_item
							return pyAnd(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
								return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)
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
			v_string_bounds = pyCall(pyBuiltin("all"), []any{func() any {
				var v_bound any = pyUnbound
				_ = v_bound
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_bounds, "bounds"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t181_item, t182_ok := it0.next()
							if !t182_ok {
								it0 = nil
								return nil, false
							}
							v_bound = t181_item
							return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("str")}, nil), true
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
			if pyTruthy((!pyTruthy(pyOr(pyLoadLocal(v_numeric_bounds, "numeric_bounds"), func() any { return pyLoadLocal(v_string_bounds, "string_bounds") })))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界は有限の数値か文字列で書いてください")}, nil))
			}
			_ = pyCall(pyAttr(v_self, "_require_orderable_dict_values"), []any{pyLoadLocal(v_items, "items"), v_line, v_name}, nil)
			if pyTruthy(pyLoadLocal(v_items, "items")) {
				v_values_are_numeric = pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pySubscript(pySubscript(pyLoadLocal(v_items, "items"), pyInt(0)), pyInt(1))}, nil)
				if pyTruthy((!pyEq(pyLoadLocal(v_values_are_numeric, "values_are_numeric"), pyLoadLocal(v_numeric_bounds, "numeric_bounds")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界は値と同じ種類で書いてください")}, nil))
				}
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_values_above", "count_values_below"}}, v_name)) {
				v_bound = pySubscript(pyLoadLocal(v_bounds, "bounds"), pyInt(0))
				if pyTruthy(pyEq(v_name, "count_values_above")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v__ any = pyUnbound
						_ = v__
						var v_value any = pyUnbound
						_ = v_value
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
									t183_item, t184_ok := it0.next()
									if !t184_ok {
										it0 = nil
										return nil, false
									}
									t185_unpack := pyUnpack(t183_item, 2)
									v__ = t185_unpack[0]
									v_value = t185_unpack[1]
									if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyLoadLocal(v_bound, "bound")))) {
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
					var v__ any = pyUnbound
					_ = v__
					var v_value any = pyUnbound
					_ = v_value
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
								t186_item, t187_ok := it0.next()
								if !t187_ok {
									it0 = nil
									return nil, false
								}
								t188_unpack := pyUnpack(t186_item, 2)
								v__ = t188_unpack[0]
								v_value = t188_unpack[1]
								if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyLoadLocal(v_bound, "bound")))) {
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
			t189_unpack := pyUnpack(pyLoadLocal(v_bounds, "bounds"), 2)
			v_low = t189_unpack[0]
			v_high = t189_unpack[1]
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
			}
			v_selected = func() any {
				var v_item any = pyUnbound
				_ = v_item
				var items []any
				t190_iter := pyIterate(pyLoadLocal(v_items, "items"))
				for {
					t191_item, t192_ok := t190_iter.next()
					if !t192_ok {
						break
					}
					v_item = t191_item
					if pyTruthy(func() bool {
						t193_cmp := pyLoadLocal(v_low, "low")
						t194_cmp := pySubscript(pyLoadLocal(v_item, "item"), pyInt(1))
						if !pyCompareOp("<=", t193_cmp, t194_cmp) {
							return false
						}
						t195_cmp := pyLoadLocal(v_high, "high")
						if !pyCompareOp("<=", t194_cmp, t195_cmp) {
							return false
						}
						return true
					}()) {
						items = append(items, pyLoadLocal(v_item, "item"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(v_name, "entries_between_values")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_selected, "selected")}, nil)})
			}
			panic(pyReturnSignal{value: func() any {
				var v__ any = pyUnbound
				_ = v__
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t196_iter := pyIterate(pyLoadLocal(v_selected, "selected"))
				for {
					t197_item, t198_ok := t196_iter.next()
					if !t198_ok {
						break
					}
					t199_unpack := pyUnpack(t197_item, 2)
					v__ = t199_unpack[0]
					v_value = t199_unpack[1]
					items = append(items, pyLoadLocal(v_value, "value"))
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_dict_expansion13_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t200_bound := pyBind("_dict_expansion13_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t200_bound
		v_name := t200_bound[0]
		v_values := t200_bound[1]
		v_line := t200_bound[2]
		var v_after any = pyUnbound
		var v_averages any = pyUnbound
		var v_base any = pyUnbound
		var v_before any = pyUnbound
		var v_bound any = pyUnbound
		var v_extra any = pyUnbound
		var v_index any = pyUnbound
		var v_items any = pyUnbound
		var v_numbers any = pyUnbound
		var v_numeric_bound any = pyUnbound
		var v_ordered any = pyUnbound
		var v_pick any = pyUnbound
		var v_selected any = pyUnbound
		var v_size any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_string_bound any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		var v_values_are_numeric any = pyUnbound
		_ = v_after
		_ = v_averages
		_ = v_base
		_ = v_before
		_ = v_bound
		_ = v_extra
		_ = v_index
		_ = v_items
		_ = v_line
		_ = v_name
		_ = v_numbers
		_ = v_numeric_bound
		_ = v_ordered
		_ = v_pick
		_ = v_selected
		_ = v_self
		_ = v_size
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_string_bound
		_ = v_target
		_ = v_value
		_ = v_values
		_ = v_values_are_numeric
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_dict"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_items = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_target, "target"), "items"), nil, nil)}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_quarter_entries", "second_quarter_entries", "third_quarter_entries", "fourth_quarter_entries"}}, v_name)) {
				t201_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(4)}, nil), 2)
				v_base = t201_unpack[0]
				v_extra = t201_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t202_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(4)}, nil))
					for {
						t203_item, t204_ok := t202_iter.next()
						if !t204_ok {
							break
						}
						v_index = t203_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t205_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t207_item, t208_ok := t205_iter.next()
					if !t208_ok {
						break
					}
					v_size = t207_item
					t209_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t209_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_quarter_entries", "second_quarter_entries", "third_quarter_entries", "fourth_quarter_entries"}}, "index"), []any{v_name}, nil)
				v_start = pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index"))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "adjacent_value_averages")) {
				v_numbers = pyCall(pyAttr(v_self, "_numeric_dict_values"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_ordered = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(pyLoadLocal(v_numbers, "numbers"), "values"), nil, nil)}, nil)
				v_averages = &pyList{items: []any{}}
				t210_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_ordered, "ordered"), pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
				for {
					t212_item, t213_ok := t210_iter.next()
					if !t213_ok {
						break
					}
					t214_unpack := pyUnpack(t212_item, 2)
					v_before = t214_unpack[0]
					v_after = t214_unpack[1]
					t215_code := pyRunLoopBody(func() {
						func() {
							defer func() {
								t217_exc := recover()
								if t217_exc == nil {
									return
								}
								if pyExcMatches(t217_exc, pyBuiltin("OverflowError")) {
									pyCurrentExc = append(pyCurrentExc, t217_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
									return
								}
								panic(t217_exc)
							}()
							v_value = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{&pyList{items: []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}}}, nil), pyInt(2))
						}()
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_averages, "averages"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t215_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_averages, "averages")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_value_maxima", "adjacent_value_minima"}}, v_name)) {
				_ = pyCall(pyAttr(v_self, "_require_orderable_dict_values"), []any{pyLoadLocal(v_items, "items"), v_line, v_name}, nil)
				v_ordered = func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t218_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t219_item, t220_ok := t218_iter.next()
						if !t220_ok {
							break
						}
						t221_unpack := pyUnpack(t219_item, 2)
						v__ = t221_unpack[0]
						v_value = t221_unpack[1]
						items = append(items, pyLoadLocal(v_value, "value"))
					}
					return &pyList{items: items}
				}()
				v_pick = pyCond(pyTruthy(pyEq(v_name, "adjacent_value_maxima")), func() any { return pyBuiltin("max") }, func() any { return pyBuiltin("min") })
				panic(pyReturnSignal{value: func() any {
					var v_after any = pyUnbound
					_ = v_after
					var v_before any = pyUnbound
					_ = v_before
					var items []any
					t222_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_ordered, "ordered"), pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
					for {
						t223_item, t224_ok := t222_iter.next()
						if !t224_ok {
							break
						}
						t225_unpack := pyUnpack(t223_item, 2)
						v_before = t225_unpack[0]
						v_after = t225_unpack[1]
						items = append(items, pyCall(pyLoadLocal(v_pick, "pick"), []any{pyLoadLocal(v_before, "before"), pyLoadLocal(v_after, "after")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			v_bound = pySubscript(v_values, pyInt(1))
			v_numeric_bound = pyAnd(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
				return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)
			})
			v_string_bound = pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("str")}, nil)
			if pyTruthy((!pyTruthy(pyOr(pyLoadLocal(v_numeric_bound, "numeric_bound"), func() any { return pyLoadLocal(v_string_bound, "string_bound") })))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界は有限の数値か文字列で書いてください")}, nil))
			}
			_ = pyCall(pyAttr(v_self, "_require_orderable_dict_values"), []any{pyLoadLocal(v_items, "items"), v_line, v_name}, nil)
			if pyTruthy(pyLoadLocal(v_items, "items")) {
				v_values_are_numeric = pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pySubscript(pySubscript(pyLoadLocal(v_items, "items"), pyInt(0)), pyInt(1))}, nil)
				if pyTruthy((!pyEq(pyLoadLocal(v_values_are_numeric, "values_are_numeric"), pyLoadLocal(v_numeric_bound, "numeric_bound")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界は値と同じ種類で書いてください")}, nil))
				}
			}
			if pyTruthy(pyEq(v_name, "count_values_at_least")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_value any = pyUnbound
					_ = v_value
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
								t226_item, t227_ok := it0.next()
								if !t227_ok {
									it0 = nil
									return nil, false
								}
								t228_unpack := pyUnpack(t226_item, 2)
								v__ = t228_unpack[0]
								v_value = t228_unpack[1]
								if !(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_value, "value"), pyLoadLocal(v_bound, "bound")))) {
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
			if pyTruthy(pyEq(v_name, "count_values_at_most")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_value any = pyUnbound
					_ = v_value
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
								t229_item, t230_ok := it0.next()
								if !t230_ok {
									it0 = nil
									return nil, false
								}
								t231_unpack := pyUnpack(t229_item, 2)
								v__ = t231_unpack[0]
								v_value = t231_unpack[1]
								if !(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyLoadLocal(v_bound, "bound")))) {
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"entries_above_values", "values_above_values"}}, v_name)) {
				v_selected = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t232_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t233_item, t234_ok := t232_iter.next()
						if !t234_ok {
							break
						}
						v_item = t233_item
						if pyTruthy(pyCompareOp(">", pySubscript(pyLoadLocal(v_item, "item"), pyInt(1)), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()
			} else {
				v_selected = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t235_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t236_item, t237_ok := t235_iter.next()
						if !t237_ok {
							break
						}
						v_item = t236_item
						if pyTruthy(pyCompareOp("<", pySubscript(pyLoadLocal(v_item, "item"), pyInt(1)), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()
			}
			if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"entries_"}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("dict"), []any{pyLoadLocal(v_selected, "selected")}, nil)})
			}
			panic(pyReturnSignal{value: func() any {
				var v__ any = pyUnbound
				_ = v__
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t238_iter := pyIterate(pyLoadLocal(v_selected, "selected"))
				for {
					t239_item, t240_ok := t238_iter.next()
					if !t240_ok {
						break
					}
					t241_unpack := pyUnpack(t239_item, 2)
					v__ = t241_unpack[0]
					v_value = t241_unpack[1]
					items = append(items, pyLoadLocal(v_value, "value"))
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_require_orderable_dict_values": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t242_bound := pyBind("_require_orderable_dict_values", []string{"items", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t242_bound
		v_items := t242_bound[0]
		v_line := t242_bound[1]
		v_name := t242_bound[2]
		var v_values any = pyUnbound
		_ = v_items
		_ = v_line
		_ = v_name
		_ = v_values
		return pyRunFunc(func() {
			v_values = func() any {
				var v__ any = pyUnbound
				_ = v__
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t243_iter := pyIterate(v_items)
				for {
					t244_item, t245_ok := t243_iter.next()
					if !t245_ok {
						break
					}
					t246_unpack := pyUnpack(t244_item, 2)
					v__ = t246_unpack[0]
					v_value = t246_unpack[1]
					items = append(items, pyLoadLocal(v_value, "value"))
				}
				return &pyList{items: items}
			}()
			if pyTruthy((!pyTruthy(pyOr(pyCall(pyBuiltin("all"), []any{func() any {
				var v_value any = pyUnbound
				_ = v_value
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_values, "values"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t249_item, t250_ok := it0.next()
							if !t250_ok {
								it0 = nil
								return nil, false
							}
							v_value = t249_item
							return pyAnd(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
								return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)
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
			}()}, nil), func() any {
				return pyCall(pyBuiltin("all"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_values, "values"))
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
								v_value = t247_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil), true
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
			})))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは値が有限の数値だけか文字列だけの辞書です")}, nil))
			}
		})
	}}, "_round_dict_value": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t251_bound := pyBind("_round_dict_value", []string{"value", "digits", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t251_bound
		v_value := t251_bound[0]
		v_digits := t251_bound[1]
		v_line := t251_bound[2]
		var v_context any = pyUnbound
		var v_decimal_value any = pyUnbound
		var v_precision any = pyUnbound
		var v_result any = pyUnbound
		var v_rounded any = pyUnbound
		_ = v_context
		_ = v_decimal_value
		_ = v_digits
		_ = v_line
		_ = v_precision
		_ = v_result
		_ = v_rounded
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("int")}, nil), func() any { return pyCompareOp(">=", v_digits, pyInt(0)) })) {
				panic(pyReturnSignal{value: v_value})
			}
			v_decimal_value = pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("int")}, nil)), func() any {
				return pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_Decimal, "Decimal"), []any{v_value}, nil)
			}, func() any {
				return pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_Decimal, "Decimal"), []any{pyCall(pyBuiltin("str"), []any{v_value}, nil)}, nil)
			})
			v_precision = pyCall(pyBuiltin("max"), []any{pyInt(50), pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyAttr(pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "as_tuple"), nil, nil), "digits")}, nil), pyCall(pyBuiltin("abs"), []any{v_digits}, nil)), pyInt(10)), pyCond(pyTruthy(pyLoadLocal(v_decimal_value, "decimal_value")), func() any {
				return pyBinOp("+", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "adjusted"), nil, nil), pyCall(pyBuiltin("abs"), []any{v_digits}, nil)), pyInt(10))
			}, func() any { return pyInt(50) })}, nil)
			t252_mgr := pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_localcontext, "localcontext"), nil, nil)
			t253_entered := pyWithEnter(t252_mgr)
			_ = t253_entered
			v_context = t253_entered
			func() {
				defer func() {
					t254_exc := recover()
					if t254_exc == nil {
						pyWithExit(t252_mgr, nil)
						return
					}
					if pyIsExc(t254_exc) && pyWithExit(t252_mgr, t254_exc) {
						return
					}
					if !pyIsExc(t254_exc) {
						pyWithExit(t252_mgr, nil)
					}
					panic(t254_exc)
				}()
				pySetAttr(pyLoadLocal(v_context, "context"), "prec", pyLoadLocal(v_precision, "precision"))
				v_rounded = pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "quantize"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_Decimal, "Decimal"), []any{pyInt(1)}, nil), "scaleb"), []any{pyUnary("-", v_digits)}, nil)}, pyKwargs("rounding", pyLoadGlobal(asl__evaluator_dict_expansion_ROUND_HALF_UP, "ROUND_HALF_UP")))
			}()
			if pyTruthy(pyCompareOp("<", v_digits, pyInt(0))) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_rounded, "rounded")}, nil)})
			}
			v_result = pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_rounded, "rounded")}, nil)
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": round_values の結果が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_map_keys_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t255_bound := pyBind("_map_keys_builtin", []string{"target", "operation", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t255_bound
		v_target := t255_bound[0]
		v_operation := t255_bound[1]
		v_line := t255_bound[2]
		var v_key any = pyUnbound
		var v_new_key any = pyUnbound
		var v_result any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_new_key
		_ = v_operation
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyContains(&pyTuple{items: []any{"upper", "lower", "trim"}}, v_operation))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_keys の変換は \"upper\" / \"lower\" / \"trim\" のどれかで書いてください")}, nil))
			}
			v_result = pyDictLiteral()
			t256_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t258_item, t259_ok := t256_iter.next()
				if !t259_ok {
					break
				}
				t260_unpack := pyUnpack(t258_item, 2)
				v_key = t260_unpack[0]
				v_value = t260_unpack[1]
				t261_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(v_operation, "upper")) {
						v_new_key = pyCall(pyAttr(pyLoadLocal(v_key, "key"), "upper"), nil, nil)
					} else {
						if pyTruthy(pyEq(v_operation, "lower")) {
							v_new_key = pyCall(pyAttr(pyLoadLocal(v_key, "key"), "lower"), nil, nil)
						} else {
							v_new_key = pyCall(pyAttr(pyLoadLocal(v_key, "key"), "strip"), nil, nil)
						}
					}
					if pyTruthy((!pyTruthy(pyLoadLocal(v_new_key, "new_key")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_keys のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は変換すると空になります")}, nil))
					}
					if pyTruthy(pyContains(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_keys の新しいキー '", pyFStrValue(pyLoadLocal(v_new_key, "new_key"), 0, ""), "' が重なっています")}, nil))
					}
					pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_new_key, "new_key"), pyLoadLocal(v_value, "value"))
				})
				if t261_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_unflatten_dict": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t262_bound := pyBind("_unflatten_dict", []string{"target", "separator", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t262_bound
		v_target := t262_bound[0]
		v_separator := t262_bound[1]
		v_line := t262_bound[2]
		var v_created any = pyUnbound
		var v_current any = pyUnbound
		var v_existing any = pyUnbound
		var v_key any = pyUnbound
		var v_last any = pyUnbound
		var v_nested any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		var v_result any = pyUnbound
		var v_value any = pyUnbound
		_ = v_created
		_ = v_current
		_ = v_existing
		_ = v_key
		_ = v_last
		_ = v_line
		_ = v_nested
		_ = v_part
		_ = v_parts
		_ = v_result
		_ = v_separator
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_result = pyDictLiteral()
			v_created = pyCall(pyBuiltin("set"), nil, nil)
			t263_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t265_item, t266_ok := t263_iter.next()
				if !t266_ok {
					break
				}
				t267_unpack := pyUnpack(t265_item, 2)
				v_key = t267_unpack[0]
				v_value = t267_unpack[1]
				t268_code := pyRunLoopBody(func() {
					v_parts = pyCall(pyAttr(pyLoadLocal(v_key, "key"), "split"), []any{v_separator}, nil)
					if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
						var v_part any = pyUnbound
						_ = v_part
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_parts, "parts"))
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
									v_part = t269_item
									return (!pyTruthy(pyLoadLocal(v_part, "part"))), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": unflatten_dict のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' に空の部分があります")}, nil))
					}
					v_current = pyLoadLocal(v_result, "result")
					t271_iter := pyIterate(pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
					for {
						t273_item, t274_ok := t271_iter.next()
						if !t274_ok {
							break
						}
						v_part = t273_item
						t275_code := pyRunLoopBody(func() {
							v_existing = pyCall(pyAttr(pyLoadLocal(v_current, "current"), "get"), []any{pyLoadLocal(v_part, "part")}, nil)
							if pyTruthy((!pyContains(pyLoadLocal(v_current, "current"), pyLoadLocal(v_part, "part")))) {
								v_nested = pyDictLiteral()
								pySetItem(pyLoadLocal(v_current, "current"), pyLoadLocal(v_part, "part"), pyLoadLocal(v_nested, "nested"))
								_ = pyCall(pyAttr(pyLoadLocal(v_created, "created"), "add"), []any{pyCall(pyBuiltin("id"), []any{pyLoadLocal(v_nested, "nested")}, nil)}, nil)
								v_current = pyLoadLocal(v_nested, "nested")
							} else {
								if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_existing, "existing"), pyBuiltin("dict")}, nil), func() any {
									return pyContains(pyLoadLocal(v_created, "created"), pyCall(pyBuiltin("id"), []any{pyLoadLocal(v_existing, "existing")}, nil))
								})) {
									v_current = pyLoadLocal(v_existing, "existing")
								} else {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": unflatten_dict のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が他のキーと衝突しています")}, nil))
								}
							}
						})
						if t275_code == 1 {
							break
						}
					}
					v_last = pySubscript(pyLoadLocal(v_parts, "parts"), pyUnary("-", pyInt(1)))
					if pyTruthy(pyContains(pyLoadLocal(v_current, "current"), pyLoadLocal(v_last, "last"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": unflatten_dict のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' が他のキーと衝突しています")}, nil))
					}
					pySetItem(pyLoadLocal(v_current, "current"), pyLoadLocal(v_last, "last"), pyLoadLocal(v_value, "value"))
				})
				if t268_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_ranked_entries_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t276_bound := pyBind("_ranked_entries_builtin", []string{"name", "target", "count_value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t276_bound
		v_name := t276_bound[0]
		v_target := t276_bound[1]
		v_count_value := t276_bound[2]
		v_line := t276_bound[3]
		var v_count any = pyUnbound
		var v_kinds any = pyUnbound
		var v_ordered any = pyUnbound
		_ = v_count
		_ = v_count_value
		_ = v_kinds
		_ = v_line
		_ = v_name
		_ = v_ordered
		_ = v_self
		_ = v_target
		return pyRunFunc(func() {
			v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{v_count_value, v_line, v_name, "個数"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 以上で書いてください")}, nil))
			}
			if pyTruthy(pyOr(pyEq(pyLoadLocal(v_count, "count"), pyInt(0)), func() any { return (!pyTruthy(v_target)) })) {
				panic(pyReturnSignal{value: &pyList{items: []any{}}})
			}
			v_kinds = func() any {
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t277_iter := pyIterate(pyCall(pyAttr(v_target, "values"), nil, nil))
				for {
					t278_item, t279_ok := t277_iter.next()
					if !t279_ok {
						break
					}
					v_value = t278_item
					if pyTruthy(pyOr(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
						return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)
					})) {
						items = append(items, pyCond(pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil)), func() any { return "数値" }, func() any { return "文字列" }))
					}
				}
				return pyToSet(items)
			}()
			if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kinds, "kinds")}, nil), pyInt(1))), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(v_target, "values"), nil, nil))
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
								v_value = t280_item
								return (!pyTruthy(pyOr(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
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
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは値が数値だけ・文字列だけの辞書です")}, nil))
			}
			if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_kinds, "kinds"), pySetLiteral("数値")), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(v_target, "values"), nil, nil))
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
								v_value = t282_item
								if !(pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))) {
									continue
								}
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil))), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は有限の数値で書いてください")}, nil))
			}
			v_ordered = pyCall(pyBuiltin("sorted"), []any{pyCall(pyAttr(v_target, "items"), nil, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t284_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t284_bound
				v_item := t284_bound[0]
				_ = v_item
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: pySubscript(v_item, pyInt(1))})
				})
			}}, "reverse", pyEq(v_name, "top_entries")))
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t285_iter := pyIterate(pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil}))
				for {
					t286_item, t287_ok := t285_iter.next()
					if !t287_ok {
						break
					}
					t288_unpack := pyUnpack(t286_item, 2)
					v_key = t288_unpack[0]
					v_value = t288_unpack[1]
					items = append(items, pyDictLiteral("key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value")))
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_require_path_keys": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t289_bound := pyBind("_require_path_keys", []string{"name", "path", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t289_bound
		v_name := t289_bound[0]
		v_path := t289_bound[1]
		v_line := t289_bound[2]
		var v_index any = pyUnbound
		var v_key any = pyUnbound
		_ = v_index
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_path
		return pyRunFunc(func() {
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_path, pyBuiltin("list")}, nil))), func() any { return (!pyTruthy(v_path)) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスは空でない文字列のリストで書いてください")}, nil))
			}
			t290_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_path}, pyKwargs("start", pyInt(1))))
			for {
				t292_item, t293_ok := t290_iter.next()
				if !t293_ok {
					break
				}
				t294_unpack := pyUnpack(t292_item, 2)
				v_index = t294_unpack[0]
				v_key = t294_unpack[1]
				t295_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスの ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " 番目は文字列で書いてください")}, nil))
					}
				})
				if t295_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{v_path}, nil)})
		})
	}}, "_set_path_dict": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t296_bound := pyBind("_set_path_dict", []string{"target", "path", "value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t296_bound
		v_target := t296_bound[0]
		v_path := t296_bound[1]
		v_value := t296_bound[2]
		v_line := t296_bound[3]
		var v_existing any = pyUnbound
		var v_key any = pyUnbound
		var v_result any = pyUnbound
		_ = v_existing
		_ = v_key
		_ = v_line
		_ = v_path
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_result = pyCall(pyBuiltin("dict"), []any{v_target}, nil)
			v_key = pySubscript(v_path, pyInt(0))
			if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_path}, nil), pyInt(1))) {
				pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), v_value)
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_existing = pyCall(pyAttr(v_target, "get"), []any{pyLoadLocal(v_key, "key")}, nil)
			if pyTruthy((!pyContains(v_target, pyLoadLocal(v_key, "key")))) {
				v_existing = pyDictLiteral()
			} else {
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_existing, "existing"), pyBuiltin("dict")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": set_path のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の手前は辞書ではありません")}, nil))
				}
			}
			pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_set_path_dict"), []any{pyLoadLocal(v_existing, "existing"), pySubscript(v_path, &pySlice{start: pyInt(1), stop: nil, step: nil}), v_value, v_line}, nil))
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_remove_path_dict": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t297_bound := pyBind("_remove_path_dict", []string{"target", "path", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t297_bound
		v_target := t297_bound[0]
		v_path := t297_bound[1]
		v_line := t297_bound[2]
		var v_existing any = pyUnbound
		var v_key any = pyUnbound
		var v_result any = pyUnbound
		_ = v_existing
		_ = v_key
		_ = v_line
		_ = v_path
		_ = v_result
		_ = v_self
		_ = v_target
		return pyRunFunc(func() {
			v_key = pySubscript(v_path, pyInt(0))
			if pyTruthy((!pyContains(v_target, pyLoadLocal(v_key, "key")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), v_target}, nil), 0, ""))}, nil))
			}
			v_result = pyCall(pyBuiltin("dict"), []any{v_target}, nil)
			if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_path}, nil), pyInt(1))) {
				pyDelItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"))
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_existing = pySubscript(v_target, pyLoadLocal(v_key, "key"))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_existing, "existing"), pyBuiltin("dict")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": remove_path のキー '", pyFStrValue(pySubscript(v_path, pyInt(1)), 0, ""), "' の手前は辞書ではありません")}, nil))
			}
			pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_remove_path_dict"), []any{pyLoadLocal(v_existing, "existing"), pySubscript(v_path, &pySlice{start: pyInt(1), stop: nil, step: nil}), v_line}, nil))
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_numeric_dict_values": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t298_bound := pyBind("_numeric_dict_values", []string{"target", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t298_bound
		v_target := t298_bound[0]
		v_line := t298_bound[1]
		v_name := t298_bound[2]
		var v_key any = pyUnbound
		var v_numbers any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_numbers
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_numbers = pyDictLiteral()
			t299_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t301_item, t302_ok := t299_iter.next()
				if !t302_ok {
					break
				}
				t303_unpack := pyUnpack(t301_item, 2)
				v_key = t303_unpack[0]
				v_value = t303_unpack[1]
				t304_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' の値は有限の数値で書いてください")}, nil))
					}
					pySetItem(pyLoadLocal(v_numbers, "numbers"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
				})
				if t304_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_numbers, "numbers")})
		})
	}}, "_extreme_entry_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t305_bound := pyBind("_extreme_entry_builtin", []string{"name", "target", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t305_bound
		v_name := t305_bound[0]
		v_target := t305_bound[1]
		v_line := t305_bound[2]
		var v_key any = pyUnbound
		var v_kinds any = pyUnbound
		var v_pick any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_kinds
		_ = v_line
		_ = v_name
		_ = v_pick
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(v_target))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空の辞書の", pyFStrValue(v_name, 0, ""), "は取り出せません")}, nil))
			}
			v_kinds = func() any {
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t306_iter := pyIterate(pyCall(pyAttr(v_target, "values"), nil, nil))
				for {
					t307_item, t308_ok := t306_iter.next()
					if !t308_ok {
						break
					}
					v_value = t307_item
					if pyTruthy(pyOr(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
						return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)
					})) {
						items = append(items, pyCond(pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil)), func() any { return "数値" }, func() any { return "文字列" }))
					}
				}
				return pyToSet(items)
			}()
			if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kinds, "kinds")}, nil), pyInt(1))), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(v_target, "values"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t309_item, t310_ok := it0.next()
								if !t310_ok {
									it0 = nil
									return nil, false
								}
								v_value = t309_item
								return (!pyTruthy(pyOr(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil), func() any {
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
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは値が数値だけ・文字列だけの辞書です")}, nil))
			}
			if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_kinds, "kinds"), pySetLiteral("数値")), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(v_target, "values"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t311_item, t312_ok := it0.next()
								if !t312_ok {
									it0 = nil
									return nil, false
								}
								v_value = t311_item
								if !(pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))) {
									continue
								}
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_dict_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil))), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は有限の数値で書いてください")}, nil))
			}
			v_pick = pyCond(pyTruthy(pyEq(v_name, "min_entry")), func() any { return pyBuiltin("min") }, func() any { return pyBuiltin("max") })
			t314_unpack := pyUnpack(pyCall(pyLoadLocal(v_pick, "pick"), []any{pyCall(pyAttr(v_target, "items"), nil, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t313_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t313_bound
				v_item := t313_bound[0]
				_ = v_item
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: pySubscript(v_item, pyInt(1))})
				})
			}})), 2)
			v_key = t314_unpack[0]
			v_value = t314_unpack[1]
			panic(pyReturnSignal{value: pyDictLiteral("key", pyLoadLocal(v_key, "key"), "value", pyLoadLocal(v_value, "value"))})
		})
	}}, "_deep_merge_dicts": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t315_bound := pyBind("_deep_merge_dicts", []string{"target", "other"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t315_bound
		v_target := t315_bound[0]
		v_other := t315_bound[1]
		var v_key any = pyUnbound
		var v_result any = pyUnbound
		var v_value any = pyUnbound
		_ = v_key
		_ = v_other
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_result = pyDictLiteral()
			t316_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t318_item, t319_ok := t316_iter.next()
				if !t319_ok {
					break
				}
				t320_unpack := pyUnpack(t318_item, 2)
				v_key = t320_unpack[0]
				v_value = t320_unpack[1]
				t321_code := pyRunLoopBody(func() {
					if pyTruthy((!pyContains(v_other, pyLoadLocal(v_key, "key")))) {
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					} else {
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil), func() any {
							return pyCall(pyBuiltin("isinstance"), []any{pySubscript(v_other, pyLoadLocal(v_key, "key")), pyBuiltin("dict")}, nil)
						})) {
							pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_deep_merge_dicts"), []any{pyLoadLocal(v_value, "value"), pySubscript(v_other, pyLoadLocal(v_key, "key"))}, nil))
						} else {
							pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pySubscript(v_other, pyLoadLocal(v_key, "key")))
						}
					}
				})
				if t321_code == 1 {
					break
				}
			}
			t322_iter := pyIterate(pyCall(pyAttr(v_other, "items"), nil, nil))
			for {
				t324_item, t325_ok := t322_iter.next()
				if !t325_ok {
					break
				}
				t326_unpack := pyUnpack(t324_item, 2)
				v_key = t326_unpack[0]
				v_value = t326_unpack[1]
				t327_code := pyRunLoopBody(func() {
					if pyTruthy((!pyContains(v_target, pyLoadLocal(v_key, "key")))) {
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyLoadLocal(v_value, "value"))
					}
				})
				if t327_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_flatten_dict_into": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t328_bound := pyBind("_flatten_dict_into", []string{"target", "prefix", "separator", "result", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t328_bound
		v_target := t328_bound[0]
		v_prefix := t328_bound[1]
		v_separator := t328_bound[2]
		v_result := t328_bound[3]
		v_line := t328_bound[4]
		var v_flat_key any = pyUnbound
		var v_key any = pyUnbound
		var v_value any = pyUnbound
		_ = v_flat_key
		_ = v_key
		_ = v_line
		_ = v_prefix
		_ = v_result
		_ = v_self
		_ = v_separator
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			t329_iter := pyIterate(pyCall(pyAttr(v_target, "items"), nil, nil))
			for {
				t331_item, t332_ok := t329_iter.next()
				if !t332_ok {
					break
				}
				t333_unpack := pyUnpack(t331_item, 2)
				v_key = t333_unpack[0]
				v_value = t333_unpack[1]
				t334_code := pyRunLoopBody(func() {
					v_flat_key = pyCond(pyTruthy((!pyTruthy(v_prefix))), func() any { return pyBinOp("+", v_prefix, pyLoadLocal(v_key, "key")) }, func() any { return pyBinOp("+", pyBinOp("+", v_prefix, v_separator), pyLoadLocal(v_key, "key")) })
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("dict")}, nil), func() any { return pyLoadLocal(v_value, "value") })) {
						_ = pyCall(pyAttr(v_self, "_flatten_dict_into"), []any{pyLoadLocal(v_value, "value"), pyLoadLocal(v_flat_key, "flat_key"), v_separator, v_result, v_line}, nil)
					} else {
						if pyTruthy(pyContains(v_result, pyLoadLocal(v_flat_key, "flat_key"))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_dict_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": flatten_dict のキー '", pyFStrValue(pyLoadLocal(v_flat_key, "flat_key"), 0, ""), "' が重なっています")}, nil))
						} else {
							pySetItem(v_result, pyLoadLocal(v_flat_key, "flat_key"), pyLoadLocal(v_value, "value"))
						}
					}
				})
				if t334_code == 1 {
					break
				}
			}
		})
	}}}, t1_classVars)
	asl__evaluator_dict_expansion__DictExpansionMixin = t335_class
}
