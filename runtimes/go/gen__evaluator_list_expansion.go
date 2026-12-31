// 📌 生成コード: src/asl/_evaluator_list_expansion.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_list_expansion_AslRuntimeError any = pyUnbound
var asl__evaluator_list_expansion__LIST_RESULT_LIMIT any = pyUnbound
var asl__evaluator_list_expansion__ListExpansionMixin any = pyUnbound
var asl__evaluator_list_expansion__is_number any = pyUnbound
var asl__evaluator_list_expansion_math any = pyUnbound

func aslInit__evaluator_list_expansion() {
	__name__ := "asl._evaluator_list_expansion"
	_ = __name__
	asl__evaluator_list_expansion_math = pyModuleOf("math")
	asl__evaluator_list_expansion__LIST_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT")
	asl__evaluator_list_expansion_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_list_expansion__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t329_class := pyMakeClass("_ListExpansionMixin", []any{}, map[string]*pyMethod{"_list_expansion8_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_list_expansion8_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_base any = pyUnbound
		var v_common any = pyUnbound
		var v_count any = pyUnbound
		var v_end any = pyUnbound
		var v_extra any = pyUnbound
		var v_groups any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_kinds any = pyUnbound
		var v_other any = pyUnbound
		var v_other_kinds any = pyUnbound
		var v_positions any = pyUnbound
		var v_result any = pyUnbound
		var v_size any = pyUnbound
		var v_start any = pyUnbound
		var v_step any = pyUnbound
		var v_target any = pyUnbound
		var v_target_kinds any = pyUnbound
		_ = v_base
		_ = v_common
		_ = v_count
		_ = v_end
		_ = v_extra
		_ = v_groups
		_ = v_index
		_ = v_item
		_ = v_kinds
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_other_kinds
		_ = v_positions
		_ = v_result
		_ = v_self
		_ = v_size
		_ = v_start
		_ = v_step
		_ = v_target
		_ = v_target_kinds
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_last_value", "replace_first_value", "replace_last_value"}}, v_name)) {
				v_positions = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t3_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t4_item, t5_ok := t3_iter.next()
						if !t5_ok {
							break
						}
						t6_unpack := pyUnpack(t4_item, 2)
						v_position = t6_unpack[0]
						v_item = t6_unpack[1]
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							items = append(items, pyLoadLocal(v_position, "position"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy((!pyTruthy(pyLoadLocal(v_positions, "positions")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値はリストにありません")}, nil))
				}
				v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
				if pyTruthy(pyEq(v_name, "remove_last_value")) {
					pyDelItem(pyLoadLocal(v_result, "result"), pySubscript(pyLoadLocal(v_positions, "positions"), pyUnary("-", pyInt(1))))
				} else {
					if pyTruthy(pyEq(v_name, "replace_first_value")) {
						pySetItem(pyLoadLocal(v_result, "result"), pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(0)), pySubscript(v_values, pyInt(2)))
					} else {
						pySetItem(pyLoadLocal(v_result, "result"), pySubscript(pyLoadLocal(v_positions, "positions"), pyUnary("-", pyInt(1))), pySubscript(v_values, pyInt(2)))
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"trim_start_value", "trim_end_value"}}, v_name)) {
				v_start = pyInt(0)
				v_end = pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)
				if pyTruthy(pyEq(v_name, "trim_start_value")) {
					for pyTruthy(pyAnd(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end")), func() any {
						return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_start, "start")), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)
					})) {
						t8_code := pyRunLoopBody(func() {
							v_start = pyAugAssign("+", pyLoadLocal(v_start, "start"), pyInt(1))
						})
						if t8_code == 1 {
							break
						}
					}
				} else {
					for pyTruthy(pyAnd(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start")), func() any {
						return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyLoadLocal(v_end, "end"), pyInt(1))), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)
					})) {
						t10_code := pyRunLoopBody(func() {
							v_end = pyAugAssign("-", pyLoadLocal(v_end, "end"), pyInt(1))
						})
						if t10_code == 1 {
							break
						}
					}
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"group_consecutive", "run_lengths", "run_values"}}, v_name)) {
				v_groups = &pyList{items: []any{}}
				t11_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t13_item, t14_ok := t11_iter.next()
					if !t14_ok {
						break
					}
					v_item = t13_item
					t15_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyLoadLocal(v_groups, "groups"), func() any {
							return pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pySubscript(pyLoadLocal(v_groups, "groups"), pyUnary("-", pyInt(1))), pyInt(0)), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil)
						})) {
							_ = pyCall(pyAttr(pySubscript(pyLoadLocal(v_groups, "groups"), pyUnary("-", pyInt(1))), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_groups, "groups"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_item, "item")}}}, nil)
						}
					})
					if t15_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "group_consecutive")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_groups, "groups")})
				}
				if pyTruthy(pyEq(v_name, "run_lengths")) {
					panic(pyReturnSignal{value: func() any {
						var v_group any = pyUnbound
						_ = v_group
						var items []any
						t16_iter := pyIterate(pyLoadLocal(v_groups, "groups"))
						for {
							t17_item, t18_ok := t16_iter.next()
							if !t18_ok {
								break
							}
							v_group = t17_item
							items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_group, "group")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_group any = pyUnbound
					_ = v_group
					var items []any
					t19_iter := pyIterate(pyLoadLocal(v_groups, "groups"))
					for {
						t20_item, t21_ok := t19_iter.next()
						if !t21_ok {
							break
						}
						v_group = t20_item
						items = append(items, pySubscript(pyLoadLocal(v_group, "group"), pyInt(0)))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "split_into")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(1)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": split_into の個数は 1 から 10000 までで書いてください")}, nil))
				}
				t22_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_count, "count")}, nil), 2)
				v_base = t22_unpack[0]
				v_extra = t22_unpack[1]
				v_result = &pyList{items: []any{}}
				v_start = pyInt(0)
				t23_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
				for {
					t25_item, t26_ok := t23_iter.next()
					if !t26_ok {
						break
					}
					v_index = t25_item
					t27_code := pyRunLoopBody(func() {
						v_size = pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) }))
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil})}, nil)}, nil)
						v_start = pyAugAssign("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size"))
					})
					if t27_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "windows_with_step")) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": windows_with_step の大きさは 1 以上で書いてください")}, nil))
				}
				v_step = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "間隔"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_step, "step"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": windows_with_step の間隔は 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_start any = pyUnbound
					_ = v_start
					var items []any
					t28_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_size, "size")), pyInt(1)), pyLoadLocal(v_step, "step")}, nil))
					for {
						t29_item, t30_ok := t28_iter.next()
						if !t30_ok {
							break
						}
						v_start = t29_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			v_kinds = &pyFunc{name: "kinds", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t31_bound := pyBind("kinds", []string{"items"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t31_bound
				v_items := t31_bound[0]
				var v_found any = pyUnbound
				var v_item any = pyUnbound
				_ = v_found
				_ = v_item
				_ = v_items
				return pyRunFunc(func() {
					v_found = &pyList{items: []any{}}
					t32_iter := pyIterate(v_items)
					for {
						t34_item, t35_ok := t32_iter.next()
						if !t35_ok {
							break
						}
						v_item = t34_item
						t36_code := pyRunLoopBody(func() {
							if pyTruthy((!pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
								var v_kind any = pyUnbound
								_ = v_kind
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyLoadLocal(v_found, "found"))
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
											v_kind = t37_item
											return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_kind, "kind"), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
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
								_ = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
							}
						})
						if t36_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_found, "found")})
				})
			}}
			v_target_kinds = pyCall(pyLoadLocal(v_kinds, "kinds"), []any{pyLoadLocal(v_target, "target")}, nil)
			v_other_kinds = pyCall(pyLoadLocal(v_kinds, "kinds"), []any{pyLoadLocal(v_other, "other")}, nil)
			v_common = func() any {
				var v_kind any = pyUnbound
				_ = v_kind
				var items []any
				t39_iter := pyIterate(pyLoadLocal(v_target_kinds, "target_kinds"))
				for {
					t40_item, t41_ok := t39_iter.next()
					if !t41_ok {
						break
					}
					v_kind = t40_item
					if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
						var v_other_kind any = pyUnbound
						_ = v_other_kind
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_other_kinds, "other_kinds"))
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
									v_other_kind = t42_item
									return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_kind, "kind"), pyLoadLocal(v_other_kind, "other_kind"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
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
						items = append(items, pyLoadLocal(v_kind, "kind"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(v_name, "count_common")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_common, "common")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_subset")) {
				panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_common, "common")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target_kinds, "target_kinds")}, nil))})
			}
			panic(pyReturnSignal{value: (!pyTruthy(pyLoadLocal(v_common, "common")))})
		})
	}}, "_list_expansion9_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t44_bound := pyBind("_list_expansion9_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t44_bound
		v_name := t44_bound[0]
		v_values := t44_bound[1]
		v_line := t44_bound[2]
		var v_chosen any = pyUnbound
		var v_counts any = pyUnbound
		var v_destination any = pyUnbound
		var v_item any = pyUnbound
		var v_kind any = pyUnbound
		var v_kinds any = pyUnbound
		var v_lengths any = pyUnbound
		var v_other any = pyUnbound
		var v_position any = pyUnbound
		var v_positions any = pyUnbound
		var v_previous any = pyUnbound
		var v_raw any = pyUnbound
		var v_raw_positions any = pyUnbound
		var v_result any = pyUnbound
		var v_rows any = pyUnbound
		var v_size any = pyUnbound
		var v_source any = pyUnbound
		var v_target any = pyUnbound
		var v_wanted any = pyUnbound
		var v_wanted_count any = pyUnbound
		var v_width any = pyUnbound
		_ = v_chosen
		_ = v_counts
		_ = v_destination
		_ = v_item
		_ = v_kind
		_ = v_kinds
		_ = v_lengths
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_position
		_ = v_positions
		_ = v_previous
		_ = v_raw
		_ = v_raw_positions
		_ = v_result
		_ = v_rows
		_ = v_self
		_ = v_size
		_ = v_source
		_ = v_target
		_ = v_values
		_ = v_wanted
		_ = v_wanted_count
		_ = v_width
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_at_indices", "drop_at_indices", "replace_at_indices"}}, v_name)) {
				v_raw_positions = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_positions = &pyList{items: []any{}}
				t45_iter := pyIterate(pyLoadLocal(v_raw_positions, "raw_positions"))
				for {
					t47_item, t48_ok := t45_iter.next()
					if !t48_ok {
						break
					}
					v_raw = t47_item
					t49_code := pyRunLoopBody(func() {
						v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pyLoadLocal(v_raw, "raw"), v_line, v_name, "位置"}, nil)
						if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
							return pyCompareOp(">=", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置 ", pyFStrValue(pyLoadLocal(v_position, "position"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_positions, "positions"), "append"), []any{pyLoadLocal(v_position, "position")}, nil)
					})
					if t49_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "take_at_indices")) {
					panic(pyReturnSignal{value: func() any {
						var v_position any = pyUnbound
						_ = v_position
						var items []any
						t50_iter := pyIterate(pyLoadLocal(v_positions, "positions"))
						for {
							t51_item, t52_ok := t50_iter.next()
							if !t52_ok {
								break
							}
							v_position = t51_item
							items = append(items, pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position")))
						}
						return &pyList{items: items}
					}()})
				}
				v_chosen = pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_positions, "positions")}, nil)
				if pyTruthy(pyEq(v_name, "drop_at_indices")) {
					panic(pyReturnSignal{value: func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_position any = pyUnbound
						_ = v_position
						var items []any
						t53_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
						for {
							t54_item, t55_ok := t53_iter.next()
							if !t55_ok {
								break
							}
							t56_unpack := pyUnpack(t54_item, 2)
							v_position = t56_unpack[0]
							v_item = t56_unpack[1]
							if pyTruthy((!pyContains(pyLoadLocal(v_chosen, "chosen"), pyLoadLocal(v_position, "position")))) {
								items = append(items, pyLoadLocal(v_item, "item"))
							}
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t57_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t58_item, t59_ok := t57_iter.next()
						if !t59_ok {
							break
						}
						t60_unpack := pyUnpack(t58_item, 2)
						v_position = t60_unpack[0]
						v_item = t60_unpack[1]
						items = append(items, pyCond(pyTruthy(pyContains(pyLoadLocal(v_chosen, "chosen"), pyLoadLocal(v_position, "position"))), func() any { return pySubscript(v_values, pyInt(2)) }, func() any { return pyLoadLocal(v_item, "item") }))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "move_element")) {
				v_source = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, nil)
				v_destination = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(2)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, nil)
				v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "insert"), []any{pyLoadLocal(v_destination, "destination"), pyCall(pyAttr(pyLoadLocal(v_result, "result"), "pop"), []any{pyLoadLocal(v_source, "source")}, nil)}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_values", "keep_values"}}, v_name)) {
				v_wanted = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t61_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t62_item, t63_ok := t61_iter.next()
						if !t63_ok {
							break
						}
						v_item = t62_item
						if pyTruthy(pyEq(pyCall(pyBuiltin("any"), []any{func() any {
							var v_value any = pyUnbound
							_ = v_value
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_wanted, "wanted"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t64_item, t65_ok := it0.next()
										if !t65_ok {
											it0 = nil
											return nil, false
										}
										v_value = t64_item
										return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pyLoadLocal(v_value, "value"), pyCall(pyBuiltin("set"), nil, nil)}, nil), true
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
						}()}, nil), pyEq(v_name, "keep_values"))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_runs", "longest_run_length", "shortest_run_length"}}, v_name)) {
				v_lengths = &pyList{items: []any{}}
				v_previous = nil
				t66_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t68_item, t69_ok := t66_iter.next()
					if !t69_ok {
						break
					}
					v_item = t68_item
					t70_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyLoadLocal(v_lengths, "lengths"), func() any {
							return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_previous, "previous"), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil)
						})) {
							t71_obj := pyLoadLocal(v_lengths, "lengths")
							t72_idx := pyUnary("-", pyInt(1))
							pySetItem(t71_obj, t72_idx, pyAugAssign("+", pySubscript(t71_obj, t72_idx), pyInt(1)))
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_lengths, "lengths"), "append"), []any{pyInt(1)}, nil)
						}
						v_previous = pyLoadLocal(v_item, "item")
					})
					if t70_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "count_runs")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lengths, "lengths")}, nil)})
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_lengths, "lengths")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストの", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "longest_run_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lengths, "lengths")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lengths, "lengths")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"most_common_values", "least_common_values"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストの", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
				}
				v_kinds = &pyList{items: []any{}}
				t73_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t75_item, t76_ok := t73_iter.next()
					if !t76_ok {
						break
					}
					v_item = t75_item
					t77_code := pyRunLoopBody(func() {
						t78_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
						t79_broke := false
						for {
							t80_item, t81_ok := t78_iter.next()
							if !t81_ok {
								break
							}
							v_kind = t80_item
							t82_code := pyRunLoopBody(func() {
								if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(0)), pyLoadLocal(v_item, "item"), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
									pySetItem(pyLoadLocal(v_kind, "kind"), pyInt(1), pyBinOp("+", pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyInt(1)))
									panic(pyBreakSignal{})
								}
							})
							if t82_code == 1 {
								t79_broke = true
								break
							}
						}
						if !t79_broke {
							_ = pyCall(pyAttr(pyLoadLocal(v_kinds, "kinds"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_item, "item"), pyInt(1)}}}, nil)
						}
					})
					if t77_code == 1 {
						break
					}
				}
				v_counts = func() any {
					var v_kind any = pyUnbound
					_ = v_kind
					var items []any
					t83_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
					for {
						t84_item, t85_ok := t83_iter.next()
						if !t85_ok {
							break
						}
						v_kind = t84_item
						items = append(items, pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil))
					}
					return &pyList{items: items}
				}()
				v_wanted_count = pyCond(pyTruthy(pyEq(v_name, "most_common_values")), func() any { return pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_counts, "counts")}, nil) }, func() any { return pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_counts, "counts")}, nil) })
				panic(pyReturnSignal{value: func() any {
					var v_kind any = pyUnbound
					_ = v_kind
					var items []any
					t86_iter := pyIterate(pyLoadLocal(v_kinds, "kinds"))
					for {
						t87_item, t88_ok := t86_iter.next()
						if !t88_ok {
							break
						}
						v_kind = t87_item
						if pyTruthy(pyEq(pyCall(pyBuiltin("int"), []any{pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(1))}, nil), pyLoadLocal(v_wanted_count, "wanted_count"))) {
							items = append(items, pySubscript(pyLoadLocal(v_kind, "kind"), pyInt(0)))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "zip_longest_lists")) {
				v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_size = pyCall(pyBuiltin("max"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)}, nil)
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t89_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_size, "size")}, nil))
					for {
						t90_item, t91_ok := t89_iter.next()
						if !t91_ok {
							break
						}
						v_index = t90_item
						items = append(items, &pyList{items: []any{pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))), func() any { return pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index")) }, func() any { return pySubscript(v_values, pyInt(2)) }), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil))), func() any { return pySubscript(pyLoadLocal(v_other, "other"), pyLoadLocal(v_index, "index")) }, func() any { return pySubscript(v_values, pyInt(2)) })}})
					}
					return &pyList{items: items}
				}()})
			}
			v_rows = func() any {
				var v_row any = pyUnbound
				_ = v_row
				var items []any
				t92_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t93_item, t94_ok := t92_iter.next()
					if !t94_ok {
						break
					}
					v_row = t93_item
					items = append(items, pyCall(pyAttr(v_self, "_require_list"), []any{pyLoadLocal(v_row, "row"), v_line, v_name}, nil))
				}
				return &pyList{items: items}
			}()
			v_width = pyCall(pyBuiltin("max"), []any{func() any {
				var v_row any = pyUnbound
				_ = v_row
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_rows, "rows"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t95_item, t96_ok := it0.next()
							if !t96_ok {
								it0 = nil
								return nil, false
							}
							v_row = t95_item
							return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil), true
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
			}()}, pyKwargs("default", pyInt(0)))
			if pyTruthy(pyCompareOp(">", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_rows, "rows")}, nil), pyLoadLocal(v_width, "width")), pyLoadGlobal(asl__evaluator_list_expansion__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": transpose_padded の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_list_expansion__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
			}
			panic(pyReturnSignal{value: func() any {
				var v_column any = pyUnbound
				_ = v_column
				var items []any
				t97_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_width, "width")}, nil))
				for {
					t98_item, t99_ok := t97_iter.next()
					if !t99_ok {
						break
					}
					v_column = t98_item
					items = append(items, func() any {
						var v_row any = pyUnbound
						_ = v_row
						var items []any
						t100_iter := pyIterate(pyLoadLocal(v_rows, "rows"))
						for {
							t101_item, t102_ok := t100_iter.next()
							if !t102_ok {
								break
							}
							v_row = t101_item
							items = append(items, pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_column, "column"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_row, "row")}, nil))), func() any { return pySubscript(pyLoadLocal(v_row, "row"), pyLoadLocal(v_column, "column")) }, func() any { return pySubscript(v_values, pyInt(1)) }))
						}
						return &pyList{items: items}
					}())
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_list_expansion10_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t103_bound := pyBind("_list_expansion10_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t103_bound
		v_name := t103_bound[0]
		v_values := t103_bound[1]
		v_line := t103_bound[2]
		var v_ascending any = pyUnbound
		var v_end any = pyUnbound
		var v_first any = pyUnbound
		var v_item any = pyUnbound
		var v_left any = pyUnbound
		var v_middle any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_runs any = pyUnbound
		var v_second any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_ascending
		_ = v_end
		_ = v_first
		_ = v_item
		_ = v_left
		_ = v_line
		_ = v_middle
		_ = v_name
		_ = v_result
		_ = v_right
		_ = v_runs
		_ = v_second
		_ = v_self
		_ = v_start
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "swap_elements")) {
				v_first = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, nil)
				v_second = pyCall(pyAttr(v_self, "_list_position"), []any{pySubscript(v_values, pyInt(2)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_line, v_name}, nil)
				v_result = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
				t104_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_result, "result"), pyLoadLocal(v_second, "second")), pySubscript(pyLoadLocal(v_result, "result"), pyLoadLocal(v_first, "first"))}}, 2)
				pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_first, "first"), t104_unpack[0])
				pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_second, "second"), t104_unpack[1])
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "reverse_range")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reverse_range の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reverse_range の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": reverse_range の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil})}, nil), pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("reversed"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)}, nil)), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil})}, nil))})
			}
			if pyTruthy(pyEq(v_name, "center_elements")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストのcenter_elementsは求められません")}, nil))
				}
				v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))
				if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))) {
					panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_middle, "middle"))}}})
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1))), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_middle, "middle"))}}})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_sums", "adjacent_products"}}, v_name)) {
				t105_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t107_item, t108_ok := t105_iter.next()
					if !t108_ok {
						break
					}
					v_item = t107_item
					t109_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけのリストです")}, nil))
						}
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけのリストです")}, nil))
						}
					})
					if t109_code == 1 {
						break
					}
				}
				v_result = &pyList{items: []any{}}
				t110_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
				for {
					t112_item, t113_ok := t110_iter.next()
					if !t113_ok {
						break
					}
					t114_unpack := pyUnpack(t112_item, 2)
					v_left = t114_unpack[0]
					v_right = t114_unpack[1]
					t115_code := pyRunLoopBody(func() {
						func() {
							defer func() {
								t117_exc := recover()
								if t117_exc == nil {
									return
								}
								if pyExcMatches(t117_exc, pyBuiltin("OverflowError")) {
									pyCurrentExc = append(pyCurrentExc, t117_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
									return
								}
								panic(t117_exc)
							}()
							v_value = pyCond(pyTruthy(pyEq(v_name, "adjacent_sums")), func() any { return pyBinOp("+", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")) }, func() any { return pyBinOp("*", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")) })
						}()
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t115_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "count_equal_pairs")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t118_item, t119_ok := it0.next()
								if !t119_ok {
									it0 = nil
									return nil, false
								}
								t120_unpack := pyUnpack(t118_item, 2)
								v_left = t120_unpack[0]
								v_right = t120_unpack[1]
								if !(pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"), pyCall(pyBuiltin("set"), nil, nil)}, nil))) {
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
			_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			t121_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t123_item, t124_ok := t121_iter.next()
				if !t124_ok {
					break
				}
				v_item = t123_item
				t125_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけか文字列だけのリストです")}, nil))
					}
				})
				if t125_code == 1 {
					break
				}
			}
			if pyTruthy(pyEq(v_name, "count_inversions")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					var it1 *pyIter
					innerActive1 := false
					_ = innerActive1
					it0 = pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								if innerActive0 {
									t126_value, t127_found := pull(1)
									if t127_found {
										return t126_value, true
									}
									innerActive0 = false
								}
								t128_item, t129_ok := it0.next()
								if !t129_ok {
									it0 = nil
									return nil, false
								}
								t130_unpack := pyUnpack(t128_item, 2)
								v_index = t130_unpack[0]
								v_left = t130_unpack[1]
								innerActive0 = true
								t131_value, t132_found := pull(1)
								if t132_found {
									return t131_value, true
								}
								innerActive0 = false
							}
						case 1:
							for {
								if it1 == nil {
									it1 = pyIterate(pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), stop: nil, step: nil}))
								}
								t133_item, t134_ok := it1.next()
								if !t134_ok {
									it1 = nil
									return nil, false
								}
								v_right = t133_item
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")))) {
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"count_ascending_pairs", "count_descending_pairs"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "count_ascending_pairs")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
									t135_item, t136_ok := it0.next()
									if !t136_ok {
										it0 = nil
										return nil, false
									}
									t137_unpack := pyUnpack(t135_item, 2)
									v_left = t137_unpack[0]
									v_right = t137_unpack[1]
									if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")))) {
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
								t138_item, t139_ok := it0.next()
								if !t139_ok {
									it0 = nil
									return nil, false
								}
								t140_unpack := pyUnpack(t138_item, 2)
								v_left = t140_unpack[0]
								v_right = t140_unpack[1]
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")))) {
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
			v_ascending = pyContains(&pyTuple{items: []any{"longest_ascending_run", "split_ascending_runs"}}, v_name)
			v_runs = &pyList{items: []any{}}
			t141_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t143_item, t144_ok := t141_iter.next()
				if !t144_ok {
					break
				}
				v_item = t143_item
				t145_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd(pyLoadLocal(v_runs, "runs"), func() any {
						return pyCond(pyTruthy(pyLoadLocal(v_ascending, "ascending")), func() any {
							return pyCompareOp("<=", pySubscript(pySubscript(pyLoadLocal(v_runs, "runs"), pyUnary("-", pyInt(1))), pyUnary("-", pyInt(1))), pyLoadLocal(v_item, "item"))
						}, func() any {
							return pyCompareOp(">=", pySubscript(pySubscript(pyLoadLocal(v_runs, "runs"), pyUnary("-", pyInt(1))), pyUnary("-", pyInt(1))), pyLoadLocal(v_item, "item"))
						})
					})) {
						_ = pyCall(pyAttr(pySubscript(pyLoadLocal(v_runs, "runs"), pyUnary("-", pyInt(1))), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					} else {
						_ = pyCall(pyAttr(pyLoadLocal(v_runs, "runs"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_item, "item")}}}, nil)
					}
				})
				if t145_code == 1 {
					break
				}
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"split_ascending_runs", "split_descending_runs"}}, v_name)) {
				panic(pyReturnSignal{value: pyLoadLocal(v_runs, "runs")})
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_runs, "runs")))) {
				panic(pyReturnSignal{value: &pyList{items: []any{}}})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_runs, "runs")}, pyKwargs("key", pyBuiltin("len")))}, nil)})
		})
	}}, "_list_expansion11_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t146_bound := pyBind("_list_expansion11_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t146_bound
		v_name := t146_bound[0]
		v_values := t146_bound[1]
		v_line := t146_bound[2]
		var v_bounds_ok any = pyUnbound
		var v_end any = pyUnbound
		var v_high any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_left any = pyUnbound
		var v_low any = pyUnbound
		var v_middle any = pyUnbound
		var v_numeric any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_segment any = pyUnbound
		var v_shift any = pyUnbound
		var v_signs any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_bounds_ok
		_ = v_end
		_ = v_high
		_ = v_index
		_ = v_item
		_ = v_left
		_ = v_line
		_ = v_low
		_ = v_middle
		_ = v_name
		_ = v_numeric
		_ = v_result
		_ = v_right
		_ = v_segment
		_ = v_self
		_ = v_shift
		_ = v_signs
		_ = v_start
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_half", "second_half"}}, v_name)) {
				v_middle = pyBinOp("//", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1)), pyInt(2))
				if pyTruthy(pyEq(v_name, "first_half")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_middle, "middle"), step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: nil, step: nil})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"even_index_elements", "odd_index_elements"}}, v_name)) {
				v_start = pyCond(pyTruthy(pyEq(v_name, "even_index_elements")), func() any { return pyInt(0) }, func() any { return pyInt(1) })
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: pyInt(2)})}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_ratios", "count_sign_changes"}}, v_name)) {
				t147_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t149_item, t150_ok := t147_iter.next()
					if !t150_ok {
						break
					}
					v_item = t149_item
					t151_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけのリストです")}, nil))
						}
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけのリストです")}, nil))
						}
					})
					if t151_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "count_sign_changes")) {
					v_signs = func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t152_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t153_item, t154_ok := t152_iter.next()
							if !t154_ok {
								break
							}
							v_item = t153_item
							if pyTruthy((!pyEq(pyLoadLocal(v_item, "item"), pyInt(0)))) {
								items = append(items, pyCond(pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyInt(0))), func() any { return pyInt(1) }, func() any { return pyUnary("-", pyInt(1)) }))
							}
						}
						return &pyList{items: items}
					}()
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_left any = pyUnbound
						_ = v_left
						var v_right any = pyUnbound
						_ = v_right
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_signs, "signs"), pySubscript(pyLoadLocal(v_signs, "signs"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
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
									t157_unpack := pyUnpack(t155_item, 2)
									v_left = t157_unpack[0]
									v_right = t157_unpack[1]
									if !(pyTruthy((!pyEq(pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"))))) {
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
				v_result = &pyList{items: []any{}}
				t158_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
				for {
					t160_item, t161_ok := t158_iter.next()
					if !t161_ok {
						break
					}
					t162_unpack := pyUnpack(t160_item, 2)
					v_left = t162_unpack[0]
					v_right = t162_unpack[1]
					t163_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyLoadLocal(v_left, "left"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": adjacent_ratios では0 では割れません")}, nil))
						}
						func() {
							defer func() {
								t165_exc := recover()
								if t165_exc == nil {
									return
								}
								if pyExcMatches(t165_exc, pyBuiltin("OverflowError")) {
									pyCurrentExc = append(pyCurrentExc, t165_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
									return
								}
								panic(t165_exc)
							}()
							v_value = pyBinOp("/", pyLoadLocal(v_right, "right"), pyLoadLocal(v_left, "left"))
						}()
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t163_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sort_range", "rotate_range"}}, v_name)) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				v_segment = pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)
				if pyTruthy(pyEq(v_name, "sort_range")) {
					_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_segment, "segment"), v_line, v_name}, nil)
					t166_iter := pyIterate(pyLoadLocal(v_segment, "segment"))
					for {
						t168_item, t169_ok := t166_iter.next()
						if !t169_ok {
							break
						}
						v_item = t168_item
						t170_code := pyRunLoopBody(func() {
							if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
							})) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけか文字列だけのリストです")}, nil))
							}
						})
						if t170_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_segment, "segment"), "sort"), nil, nil)
				} else {
					v_shift = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name, "ずらす数"}, nil)
					if pyTruthy(pyLoadLocal(v_segment, "segment")) {
						v_shift = pyAugAssign("%", pyLoadLocal(v_shift, "shift"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_segment, "segment")}, nil))
						v_segment = pyBinOp("+", pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: pyLoadLocal(v_shift, "shift"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: nil, stop: pyLoadLocal(v_shift, "shift"), step: nil}))
					}
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil})}, nil), pyLoadLocal(v_segment, "segment")), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil})}, nil))})
			}
			if pyTruthy(pyEq(v_name, "count_between")) {
				t171_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(v_values, pyInt(1)), pySubscript(v_values, pyInt(2))}}, 2)
				v_low = t171_unpack[0]
				v_high = t171_unpack[1]
				_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
				v_numeric = pyOr((!pyTruthy(pyLoadLocal(v_target, "target"))), func() any {
					return pyCall(pyBuiltin("all"), []any{func() any {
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
									t172_item, t173_ok := it0.next()
									if !t173_ok {
										it0 = nil
										return nil, false
									}
									v_item = t172_item
									return pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
				if pyTruthy(pyAnd(pyLoadLocal(v_numeric, "numeric"), func() any { return pyLoadLocal(v_target, "target") })) {
					v_bounds_ok = pyCall(pyBuiltin("all"), []any{func() any {
						var v_bound any = pyUnbound
						_ = v_bound
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(&pyTuple{items: []any{pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")}})
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t174_item, t175_ok := it0.next()
									if !t175_ok {
										it0 = nil
										return nil, false
									}
									v_bound = t174_item
									return pyAnd(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
										return (!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("float")}, nil), func() any {
											return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
										})))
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
				} else {
					if pyTruthy(pyLoadLocal(v_target, "target")) {
						v_bounds_ok = pyCall(pyBuiltin("all"), []any{func() any {
							var v_bound any = pyUnbound
							_ = v_bound
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(&pyTuple{items: []any{pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")}})
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t176_item, t177_ok := it0.next()
										if !t177_ok {
											it0 = nil
											return nil, false
										}
										v_bound = t176_item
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
					} else {
						v_bounds_ok = pyOr(pyCall(pyBuiltin("all"), []any{func() any {
							var v_bound any = pyUnbound
							_ = v_bound
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(&pyTuple{items: []any{pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")}})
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
										v_bound = t180_item
										return pyAnd(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
											return (!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("float")}, nil), func() any {
												return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
											})))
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
								var v_bound any = pyUnbound
								_ = v_bound
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(&pyTuple{items: []any{pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")}})
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t178_item, t179_ok := it0.next()
											if !t179_ok {
												it0 = nil
												return nil, false
											}
											v_bound = t178_item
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
						})
					}
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_bounds_ok, "bounds_ok")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": count_between の下限と上限は要素と同じ種類で書いてください")}, nil))
				}
				t182_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t184_item, t185_ok := t182_iter.next()
					if !t185_ok {
						break
					}
					v_item = t184_item
					t186_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": count_between できるのは有限の数値だけか文字列だけのリストです")}, nil))
						}
					})
					if t186_code == 1 {
						break
					}
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": count_between の下限は上限以下で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t187_item, t188_ok := it0.next()
								if !t188_ok {
									it0 = nil
									return nil, false
								}
								v_item = t187_item
								if !(pyTruthy(func() bool {
									t189_cmp := pyLoadLocal(v_low, "low")
									t190_cmp := pyLoadLocal(v_item, "item")
									if !pyCompareOp("<=", t189_cmp, t190_cmp) {
										return false
									}
									t191_cmp := pyLoadLocal(v_high, "high")
									if !pyCompareOp("<=", t190_cmp, t191_cmp) {
										return false
									}
									return true
								}())) {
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
			_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			t192_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t194_item, t195_ok := t192_iter.next()
				if !t195_ok {
					break
				}
				v_item = t194_item
				t196_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけか文字列だけのリストです")}, nil))
					}
				})
				if t196_code == 1 {
					break
				}
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"local_maxima", "local_minima"}}, v_name)) {
				v_result = &pyList{items: []any{}}
				t197_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
				for {
					t199_item, t200_ok := t197_iter.next()
					if !t200_ok {
						break
					}
					v_index = t199_item
					t201_code := pyRunLoopBody(func() {
						t202_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1))), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index")), pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)))}}, 3)
						v_left = t202_unpack[0]
						v_item = t202_unpack[1]
						v_right = t202_unpack[2]
						if pyTruthy(pyEq(v_name, "local_maxima")) {
							if pyTruthy(pyAnd(pyCompareOp("<", pyLoadLocal(v_left, "left"), pyLoadLocal(v_item, "item")), func() any { return pyCompareOp("<", pyLoadLocal(v_right, "right"), pyLoadLocal(v_item, "item")) })) {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
							}
						} else {
							if pyTruthy(pyAnd(pyCompareOp(">", pyLoadLocal(v_left, "left"), pyLoadLocal(v_item, "item")), func() any { return pyCompareOp(">", pyLoadLocal(v_right, "right"), pyLoadLocal(v_item, "item")) })) {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
							}
						}
					})
					if t201_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストには ", pyFStrValue(v_name, 0, ""), " できる要素がありません")}, nil))
			}
			if pyTruthy(pyEq(v_name, "remove_min_element")) {
				v_index = pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t203_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t203_bound
					v_i := t203_bound[0]
					_ = v_i
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_target, "target"), v_i)})
					})
				}}))
			} else {
				v_index = pyCall(pyBuiltin("max"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t204_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t204_bound
					v_i := t204_bound[0]
					_ = v_i
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_target, "target"), v_i)})
					})
				}}))
			}
			panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_index, "index"), step: nil})}, nil), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), stop: nil, step: nil})}, nil))})
		})
	}}, "_list_expansion12_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t205_bound := pyBind("_list_expansion12_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t205_bound
		v_name := t205_bound[0]
		v_values := t205_bound[1]
		v_line := t205_bound[2]
		var v_base any = pyUnbound
		var v_bounds any = pyUnbound
		var v_bounds_ok any = pyUnbound
		var v_count any = pyUnbound
		var v_end any = pyUnbound
		var v_extra any = pyUnbound
		var v_high any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_label any = pyUnbound
		var v_left any = pyUnbound
		var v_low any = pyUnbound
		var v_ordered any = pyUnbound
		var v_ranked any = pyUnbound
		var v_removed any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_segment any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_base
		_ = v_bounds
		_ = v_bounds_ok
		_ = v_count
		_ = v_end
		_ = v_extra
		_ = v_high
		_ = v_index
		_ = v_item
		_ = v_label
		_ = v_left
		_ = v_line
		_ = v_low
		_ = v_name
		_ = v_ordered
		_ = v_ranked
		_ = v_removed
		_ = v_result
		_ = v_right
		_ = v_segment
		_ = v_self
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third", "middle_third", "last_third"}}, v_name)) {
				t206_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(3)}, nil), 2)
				v_base = t206_unpack[0]
				v_extra = t206_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t207_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3)}, nil))
					for {
						t208_item, t209_ok := t207_iter.next()
						if !t209_ok {
							break
						}
						v_index = t208_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pyBinOp("+", pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(0)), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyInt(1)))}}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_third", "middle_third", "last_third"}}, "index"), []any{v_name}, nil)
				v_start = pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index"))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "adjacent_absolute_differences")) {
				t210_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t212_item, t213_ok := t210_iter.next()
					if !t213_ok {
						break
					}
					v_item = t212_item
					t214_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけのリストです")}, nil))
						}
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけのリストです")}, nil))
						}
					})
					if t214_code == 1 {
						break
					}
				}
				v_result = &pyList{items: []any{}}
				t215_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
				for {
					t217_item, t218_ok := t215_iter.next()
					if !t218_ok {
						break
					}
					t219_unpack := pyUnpack(t217_item, 2)
					v_left = t219_unpack[0]
					v_right = t219_unpack[1]
					t220_code := pyRunLoopBody(func() {
						func() {
							defer func() {
								t222_exc := recover()
								if t222_exc == nil {
									return
								}
								if pyExcMatches(t222_exc, pyBuiltin("OverflowError")) {
									pyCurrentExc = append(pyCurrentExc, t222_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
									return
								}
								panic(t222_exc)
							}()
							v_value = pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_right, "right"), pyLoadLocal(v_left, "left"))}, nil)
						}()
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t220_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "reverse_sort_range")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の開始位置は終了位置以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の終了位置 ", pyFStrValue(pyLoadLocal(v_end, "end"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				v_segment = pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)
				_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_segment, "segment"), v_line, v_name}, nil)
				t223_iter := pyIterate(pyLoadLocal(v_segment, "segment"))
				for {
					t225_item, t226_ok := t223_iter.next()
					if !t226_ok {
						break
					}
					v_item = t225_item
					t227_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけか文字列だけのリストです")}, nil))
						}
					})
					if t227_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_segment, "segment"), "sort"), nil, pyKwargs("reverse", true))
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil})}, nil), pyLoadLocal(v_segment, "segment")), pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_end, "end"), stop: nil, step: nil})}, nil))})
			}
			_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			t228_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t230_item, t231_ok := t228_iter.next()
				if !t231_ok {
					break
				}
				v_item = t230_item
				t232_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけか文字列だけのリストです")}, nil))
					}
				})
				if t232_code == 1 {
					break
				}
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"drop_smallest", "drop_largest", "keep_smallest", "keep_largest"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " までで書いてください")}, nil))
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"keep_smallest", "keep_largest"}}, v_name)) {
					v_ordered = pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("reverse", pyEq(v_name, "keep_largest")))
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
				}
				if pyTruthy(pyEq(v_name, "drop_smallest")) {
					v_ranked = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t233_bound := pyBind("<lambda>", []string{"index"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t233_bound
						v_index := t233_bound[0]
						_ = v_index
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: &pyTuple{items: []any{pySubscript(pyLoadLocal(v_target, "target"), v_index), v_index}}})
						})
					}}))
				} else {
					v_ranked = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t234_bound := pyBind("<lambda>", []string{"index"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t234_bound
						v_index := t234_bound[0]
						_ = v_index
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: &pyTuple{items: []any{pySubscript(pyLoadLocal(v_target, "target"), v_index), pyUnary("-", v_index)}}})
						})
					}}, "reverse", true))
				}
				v_removed = pyCall(pyBuiltin("set"), []any{pySubscript(pyLoadLocal(v_ranked, "ranked"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t235_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t236_item, t237_ok := t235_iter.next()
						if !t237_ok {
							break
						}
						t238_unpack := pyUnpack(t236_item, 2)
						v_index = t238_unpack[0]
						v_item = t238_unpack[1]
						if pyTruthy((!pyContains(pyLoadLocal(v_removed, "removed"), pyLoadLocal(v_index, "index")))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			v_bounds = pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil})
			if pyTruthy(pyAnd(pyLoadLocal(v_target, "target"), func() any {
				return pyCall(pyBuiltin("all"), []any{func() any {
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
								t239_item, t240_ok := it0.next()
								if !t240_ok {
									it0 = nil
									return nil, false
								}
								v_item = t239_item
								return pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
				v_bounds_ok = pyCall(pyBuiltin("all"), []any{func() any {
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
								t241_item, t242_ok := it0.next()
								if !t242_ok {
									it0 = nil
									return nil, false
								}
								v_bound = t241_item
								return pyAnd(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
									return (!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("float")}, nil), func() any {
										return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
									})))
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
			} else {
				if pyTruthy(pyLoadLocal(v_target, "target")) {
					v_bounds_ok = pyCall(pyBuiltin("all"), []any{func() any {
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
									t243_item, t244_ok := it0.next()
									if !t244_ok {
										it0 = nil
										return nil, false
									}
									v_bound = t243_item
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
				} else {
					v_bounds_ok = pyOr(pyCall(pyBuiltin("all"), []any{func() any {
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
									t247_item, t248_ok := it0.next()
									if !t248_ok {
										it0 = nil
										return nil, false
									}
									v_bound = t247_item
									return pyAnd(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
										return (!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("float")}, nil), func() any {
											return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
										})))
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
										t245_item, t246_ok := it0.next()
										if !t246_ok {
											it0 = nil
											return nil, false
										}
										v_bound = t245_item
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
					})
				}
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_bounds_ok, "bounds_ok")))) {
				v_label = pyCond(pyTruthy(pyContains(&pyTuple{items: []any{"count_above_value", "count_below_value"}}, v_name)), func() any { return "境界" }, func() any { return "下限と上限" })
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "は要素と同じ種類で書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "count_above_value")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t249_item, t250_ok := it0.next()
								if !t250_ok {
									it0 = nil
									return nil, false
								}
								v_item = t249_item
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pySubscript(pyLoadLocal(v_bounds, "bounds"), pyInt(0))))) {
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
			if pyTruthy(pyEq(v_name, "count_below_value")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t251_item, t252_ok := it0.next()
								if !t252_ok {
									it0 = nil
									return nil, false
								}
								v_item = t251_item
								if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_item, "item"), pySubscript(pyLoadLocal(v_bounds, "bounds"), pyInt(0))))) {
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
			t253_unpack := pyUnpack(pyLoadLocal(v_bounds, "bounds"), 2)
			v_low = t253_unpack[0]
			v_high = t253_unpack[1]
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "indices_between")) {
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t254_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t255_item, t256_ok := t254_iter.next()
						if !t256_ok {
							break
						}
						t257_unpack := pyUnpack(t255_item, 2)
						v_index = t257_unpack[0]
						v_item = t257_unpack[1]
						if pyTruthy(func() bool {
							t258_cmp := pyLoadLocal(v_low, "low")
							t259_cmp := pyLoadLocal(v_item, "item")
							if !pyCompareOp("<=", t258_cmp, t259_cmp) {
								return false
							}
							t260_cmp := pyLoadLocal(v_high, "high")
							if !pyCompareOp("<=", t259_cmp, t260_cmp) {
								return false
							}
							return true
						}()) {
							items = append(items, pyLoadLocal(v_index, "index"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			panic(pyReturnSignal{value: func() any {
				var v_item any = pyUnbound
				_ = v_item
				var items []any
				t261_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t262_item, t263_ok := t261_iter.next()
					if !t263_ok {
						break
					}
					v_item = t262_item
					if pyTruthy(func() bool {
						t264_cmp := pyLoadLocal(v_low, "low")
						t265_cmp := pyLoadLocal(v_item, "item")
						if !pyCompareOp("<=", t264_cmp, t265_cmp) {
							return false
						}
						t266_cmp := pyLoadLocal(v_high, "high")
						if !pyCompareOp("<=", t265_cmp, t266_cmp) {
							return false
						}
						return true
					}()) {
						items = append(items, pyLoadLocal(v_item, "item"))
					}
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_list_expansion13_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t267_bound := pyBind("_list_expansion13_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t267_bound
		v_name := t267_bound[0]
		v_values := t267_bound[1]
		v_line := t267_bound[2]
		var v_base any = pyUnbound
		var v_bound any = pyUnbound
		var v_bound_ok any = pyUnbound
		var v_extra any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_left any = pyUnbound
		var v_pick any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_size any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_base
		_ = v_bound
		_ = v_bound_ok
		_ = v_extra
		_ = v_index
		_ = v_item
		_ = v_left
		_ = v_line
		_ = v_name
		_ = v_pick
		_ = v_result
		_ = v_right
		_ = v_self
		_ = v_size
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_quarter", "second_quarter", "third_quarter", "fourth_quarter"}}, v_name)) {
				t268_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(4)}, nil), 2)
				v_base = t268_unpack[0]
				v_extra = t268_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t269_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(4)}, nil))
					for {
						t270_item, t271_ok := t269_iter.next()
						if !t271_ok {
							break
						}
						v_index = t270_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t272_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t274_item, t275_ok := t272_iter.next()
					if !t275_ok {
						break
					}
					v_size = t274_item
					t276_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t276_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_quarter", "second_quarter", "third_quarter", "fourth_quarter"}}, "index"), []any{v_name}, nil)
				v_start = pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index"))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "adjacent_averages")) {
				t277_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t279_item, t280_ok := t277_iter.next()
					if !t280_ok {
						break
					}
					v_item = t279_item
					t281_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけのリストです")}, nil))
						}
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけのリストです")}, nil))
						}
					})
					if t281_code == 1 {
						break
					}
				}
				v_result = &pyList{items: []any{}}
				t282_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
				for {
					t284_item, t285_ok := t282_iter.next()
					if !t285_ok {
						break
					}
					t286_unpack := pyUnpack(t284_item, 2)
					v_left = t286_unpack[0]
					v_right = t286_unpack[1]
					t287_code := pyRunLoopBody(func() {
						func() {
							defer func() {
								t289_exc := recover()
								if t289_exc == nil {
									return
								}
								if pyExcMatches(t289_exc, pyBuiltin("OverflowError")) {
									pyCurrentExc = append(pyCurrentExc, t289_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
									return
								}
								panic(t289_exc)
							}()
							v_value = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{&pyList{items: []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}}}, nil), pyInt(2))
						}()
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t287_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			_ = pyCall(pyAttr(v_self, "_require_orderable"), []any{pyLoadLocal(v_target, "target"), v_line, v_name}, nil)
			t290_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t292_item, t293_ok := t290_iter.next()
				if !t293_ok {
					break
				}
				v_item = t292_item
				t294_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけか文字列だけのリストです")}, nil))
					}
				})
				if t294_code == 1 {
					break
				}
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_maxima", "adjacent_minima"}}, v_name)) {
				v_pick = pyCond(pyTruthy(pyEq(v_name, "adjacent_maxima")), func() any { return pyBuiltin("max") }, func() any { return pyBuiltin("min") })
				panic(pyReturnSignal{value: func() any {
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var items []any
					t295_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
					for {
						t296_item, t297_ok := t295_iter.next()
						if !t297_ok {
							break
						}
						t298_unpack := pyUnpack(t296_item, 2)
						v_left = t298_unpack[0]
						v_right = t298_unpack[1]
						items = append(items, pyCall(pyLoadLocal(v_pick, "pick"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			v_bound = pySubscript(v_values, pyInt(1))
			if pyTruthy(pyAnd(pyLoadLocal(v_target, "target"), func() any {
				return pyCall(pyBuiltin("all"), []any{func() any {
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
								t299_item, t300_ok := it0.next()
								if !t300_ok {
									it0 = nil
									return nil, false
								}
								v_item = t299_item
								return pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
				v_bound_ok = pyAnd(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
					return (!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
					})))
				})
			} else {
				if pyTruthy(pyLoadLocal(v_target, "target")) {
					v_bound_ok = pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("str")}, nil)
				} else {
					v_bound_ok = pyOr(pyAnd(pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_bound, "bound")}, nil), func() any {
						return (!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_list_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_bound, "bound")}, nil)))
						})))
					}), func() any {
						return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_bound, "bound"), pyBuiltin("str")}, nil)
					})
				}
			}
			if pyTruthy((!pyTruthy(pyLoadLocal(v_bound_ok, "bound_ok")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界は要素と同じ種類で書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "count_at_least_value")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t301_item, t302_ok := it0.next()
								if !t302_ok {
									it0 = nil
									return nil, false
								}
								v_item = t301_item
								if !(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_item, "item"), pyLoadLocal(v_bound, "bound")))) {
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
			if pyTruthy(pyEq(v_name, "count_at_most_value")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t303_item, t304_ok := it0.next()
								if !t304_ok {
									it0 = nil
									return nil, false
								}
								v_item = t303_item
								if !(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_item, "item"), pyLoadLocal(v_bound, "bound")))) {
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
			if pyTruthy(pyEq(v_name, "indices_above")) {
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t305_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t306_item, t307_ok := t305_iter.next()
						if !t307_ok {
							break
						}
						t308_unpack := pyUnpack(t306_item, 2)
						v_index = t308_unpack[0]
						v_item = t308_unpack[1]
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_index, "index"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "indices_below")) {
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t309_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
					for {
						t310_item, t311_ok := t309_iter.next()
						if !t311_ok {
							break
						}
						t312_unpack := pyUnpack(t310_item, 2)
						v_index = t312_unpack[0]
						v_item = t312_unpack[1]
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_item, "item"), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_index, "index"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "elements_above")) {
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t313_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t314_item, t315_ok := t313_iter.next()
						if !t315_ok {
							break
						}
						v_item = t314_item
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			panic(pyReturnSignal{value: func() any {
				var v_item any = pyUnbound
				_ = v_item
				var items []any
				t316_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t317_item, t318_ok := t316_iter.next()
					if !t318_ok {
						break
					}
					v_item = t317_item
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_item, "item"), pyLoadLocal(v_bound, "bound"))) {
						items = append(items, pyLoadLocal(v_item, "item"))
					}
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_require_orderable": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t319_bound := pyBind("_require_orderable", []string{"items", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t319_bound
		v_items := t319_bound[0]
		v_line := t319_bound[1]
		v_name := t319_bound[2]
		_ = v_items
		_ = v_line
		_ = v_name
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyOr(pyCall(pyBuiltin("all"), []any{func() any {
				var v_item any = pyUnbound
				_ = v_item
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(v_items)
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t322_item, t323_ok := it0.next()
							if !t323_ok {
								it0 = nil
								return nil, false
							}
							v_item = t322_item
							return pyCall(pyLoadGlobal(asl__evaluator_list_expansion__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_items)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t320_item, t321_ok := it0.next()
								if !t321_ok {
									it0 = nil
									return nil, false
								}
								v_item = t320_item
								return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("str")}, nil), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけか文字列だけのリストです")}, nil))
			}
		})
	}}, "_range_list_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t324_bound := pyBind("_range_list_builtin", []string{"values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t324_bound
		v_values := t324_bound[0]
		v_line := t324_bound[1]
		var v_count any = pyUnbound
		var v_end any = pyUnbound
		var v_start any = pyUnbound
		var v_step any = pyUnbound
		_ = v_count
		_ = v_end
		_ = v_line
		_ = v_self
		_ = v_start
		_ = v_step
		_ = v_values
		return pyRunFunc(func() {
			v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, "range_list", "開始"}, nil)
			v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, "range_list", "終了"}, nil)
			if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(3))) {
				v_step = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, "range_list", "刻み"}, nil)
			} else {
				v_step = pyCond(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end"))), func() any { return pyInt(1) }, func() any { return pyUnary("-", pyInt(1)) })
			}
			if pyTruthy(pyEq(pyLoadLocal(v_step, "step"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": range_list の刻みは 0 以外で書いてください")}, nil))
			}
			if pyTruthy(pyOr(pyAnd(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end")), func() any { return pyCompareOp("<", pyLoadLocal(v_step, "step"), pyInt(0)) }), func() any {
				return pyAnd(pyCompareOp(">", pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end")), func() any { return pyCompareOp(">", pyLoadLocal(v_step, "step"), pyInt(0)) })
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": range_list の刻みの向きが開始と終了に合っていません")}, nil))
			}
			v_count = pyBinOp("+", pyBinOp("//", pyBinOp("-", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start")), pyLoadLocal(v_step, "step")), pyInt(1))
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_count, "count"), pyLoadGlobal(asl__evaluator_list_expansion__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": range_list の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_list_expansion__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
			}
			panic(pyReturnSignal{value: func() any {
				var v_index any = pyUnbound
				_ = v_index
				var items []any
				t325_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
				for {
					t326_item, t327_ok := t325_iter.next()
					if !t327_ok {
						break
					}
					v_index = t326_item
					items = append(items, pyBinOp("+", pyLoadLocal(v_start, "start"), pyBinOp("*", pyLoadLocal(v_step, "step"), pyLoadLocal(v_index, "index"))))
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_list_position": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t328_bound := pyBind("_list_position", []string{"value", "length", "line", "name"}, []any{}, []string{"allow_end"}, []any{false}, args, kwargs)
		_ = t328_bound
		v_value := t328_bound[0]
		v_length := t328_bound[1]
		v_line := t328_bound[2]
		v_name := t328_bound[3]
		v_allow_end := t328_bound[4]
		var v_limit any = pyUnbound
		var v_position any = pyUnbound
		_ = v_allow_end
		_ = v_length
		_ = v_limit
		_ = v_line
		_ = v_name
		_ = v_position
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{v_value, v_line, v_name, "位置"}, nil)
			v_limit = pyCond(pyTruthy(v_allow_end), func() any { return v_length }, func() any { return pyBinOp("-", v_length, pyInt(1)) })
			if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
				return pyCompareOp(">", pyLoadLocal(v_position, "position"), pyLoadLocal(v_limit, "limit"))
			})) {
				if pyTruthy(pyAnd(pyEq(v_length, pyInt(0)), func() any { return (!pyTruthy(v_allow_end)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストには ", pyFStrValue(v_name, 0, ""), " できる位置がありません")}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置 ", pyFStrValue(pyLoadLocal(v_position, "position"), 0, ""), " は範囲外です（要素は ", pyFStrValue(v_length, 0, ""), " 個です）")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_position, "position")})
		})
	}}}, t1_classVars)
	asl__evaluator_list_expansion__ListExpansionMixin = t329_class
}
