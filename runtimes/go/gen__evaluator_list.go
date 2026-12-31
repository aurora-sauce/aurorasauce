// 📌 生成コード: src/asl/_evaluator_list.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_list_AslRuntimeError any = pyUnbound
var asl__evaluator_list__ListMixin any = pyUnbound
var asl__evaluator_list__is_number any = pyUnbound
var asl__evaluator_list__suggestion any = pyUnbound

func aslInit__evaluator_list() {
	__name__ := "asl._evaluator_list"
	_ = __name__
	asl__evaluator_list_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_list__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	asl__evaluator_list__suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	t1_classVars := map[string]any{}
	t75_class := pyMakeClass("_ListMixin", []any{}, map[string]*pyMethod{"_sort_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_sort_builtin", []string{"name", "target", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_target := t2_bound[1]
		v_values := t2_bound[2]
		v_line := t2_bound[3]
		var v_direction any = pyUnbound
		var v_item any = pyUnbound
		var v_key any = pyUnbound
		var v_keys any = pyUnbound
		var v_order any = pyUnbound
		var v_subject any = pyUnbound
		_ = v_direction
		_ = v_item
		_ = v_key
		_ = v_keys
		_ = v_line
		_ = v_name
		_ = v_order
		_ = v_self
		_ = v_subject
		_ = v_target
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "sort")) {
				v_direction = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))), func() any { return pySubscript(v_values, pyInt(1)) }, func() any { return "asc" })
				v_keys = pyCall(pyBuiltin("list"), []any{v_target}, nil)
				v_subject = "sort できるのは数値だけか文字列だけのリストです"
			} else {
				v_key = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_by のキーは文字列で書いてください")}, nil))
				}
				v_direction = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(3))), func() any { return pySubscript(v_values, pyInt(2)) }, func() any { return "asc" })
				v_keys = &pyList{items: []any{}}
				t3_iter := pyIterate(v_target)
				for {
					t5_item, t6_ok := t3_iter.next()
					if !t6_ok {
						break
					}
					v_item = t5_item
					t7_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sort_by できるのは辞書だけのリストです")}, nil))
						}
						if pyTruthy((!pyContains(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key")))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_list__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_item, "item")}, nil), 0, ""))}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_keys, "keys"), "append"), []any{pySubscript(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key"))}, nil)
					})
					if t7_code == 1 {
						break
					}
				}
				v_subject = "sort_by できるのは、キーの値が数値だけか文字列だけの辞書のリストです"
			}
			if pyTruthy((!pyContains(&pyTuple{items: []any{"asc", "desc"}}, pyLoadLocal(v_direction, "direction")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の向きは \"asc\" か \"desc\" で書いてください")}, nil))
			}
			if pyTruthy((!pyTruthy(pyOr(pyCall(pyBuiltin("all"), []any{func() any {
				var v_item any = pyUnbound
				_ = v_item
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_keys, "keys"))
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
							return pyCall(pyLoadGlobal(asl__evaluator_list__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
					it0 = pyIterate(pyLoadLocal(v_keys, "keys"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t8_item, t9_ok := it0.next()
								if !t9_ok {
									it0 = nil
									return nil, false
								}
								v_item = t8_item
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyLoadLocal(v_subject, "subject"), 0, ""))}, nil))
			}
			v_order = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{v_target}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t12_bound := pyBind("<lambda>", []string{"index"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t12_bound
				v_index := t12_bound[0]
				_ = v_index
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_keys, "keys"), v_index)})
				})
			}}, "reverse", pyEq(pyLoadLocal(v_direction, "direction"), "desc")))
			panic(pyReturnSignal{value: func() any {
				var v_index any = pyUnbound
				_ = v_index
				var items []any
				t13_iter := pyIterate(pyLoadLocal(v_order, "order"))
				for {
					t14_item, t15_ok := t13_iter.next()
					if !t15_ok {
						break
					}
					v_index = t14_item
					items = append(items, pySubscript(v_target, pyLoadLocal(v_index, "index")))
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_set_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t16_bound := pyBind("_set_builtin", []string{"name", "target", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t16_bound
		v_name := t16_bound[0]
		v_target := t16_bound[1]
		v_values := t16_bound[2]
		v_line := t16_bound[3]
		var v_other any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_self
		_ = v_target
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "unique")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_unique_items"), []any{v_target}, nil)})
			}
			v_other = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "union")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_unique_items"), []any{&pyList{items: pyArgList(pyStarArg(v_target), pyStarArg(pyLoadLocal(v_other, "other")))}}, nil)})
			}
			if pyTruthy(pyEq(v_name, "intersection")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_unique_items"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t17_iter := pyIterate(v_target)
					for {
						t18_item, t19_ok := t17_iter.next()
						if !t19_ok {
							break
						}
						v_item = t18_item
						if pyTruthy(pyCall(pyAttr(v_self, "_contains_equal"), []any{pyLoadLocal(v_other, "other"), pyLoadLocal(v_item, "item")}, nil)) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()}, nil)})
			}
			if pyTruthy(pyEq(v_name, "difference")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_unique_items"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t20_iter := pyIterate(v_target)
					for {
						t21_item, t22_ok := t20_iter.next()
						if !t22_ok {
							break
						}
						v_item = t21_item
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_contains_equal"), []any{pyLoadLocal(v_other, "other"), pyLoadLocal(v_item, "item")}, nil)))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()}, nil)})
			}
			panic(pyReturnSignal{value: &pyList{items: pyArgList(pyStarArg(pyCall(pyAttr(v_self, "_unique_items"), []any{func() any {
				var v_item any = pyUnbound
				_ = v_item
				var items []any
				t23_iter := pyIterate(v_target)
				for {
					t24_item, t25_ok := t23_iter.next()
					if !t25_ok {
						break
					}
					v_item = t24_item
					if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_contains_equal"), []any{pyLoadLocal(v_other, "other"), pyLoadLocal(v_item, "item")}, nil)))) {
						items = append(items, pyLoadLocal(v_item, "item"))
					}
				}
				return &pyList{items: items}
			}()}, nil)), pyStarArg(pyCall(pyAttr(v_self, "_unique_items"), []any{func() any {
				var v_item any = pyUnbound
				_ = v_item
				var items []any
				t26_iter := pyIterate(pyLoadLocal(v_other, "other"))
				for {
					t27_item, t28_ok := t26_iter.next()
					if !t28_ok {
						break
					}
					v_item = t27_item
					if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_contains_equal"), []any{v_target, pyLoadLocal(v_item, "item")}, nil)))) {
						items = append(items, pyLoadLocal(v_item, "item"))
					}
				}
				return &pyList{items: items}
			}()}, nil)))}})
		})
	}}, "_aggregate_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t29_bound := pyBind("_aggregate_builtin", []string{"name", "target", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t29_bound
		v_name := t29_bound[0]
		v_target := t29_bound[1]
		v_values := t29_bound[2]
		v_line := t29_bound[3]
		var v_entries any = pyUnbound
		var v_entry any = pyUnbound
		var v_item any = pyUnbound
		var v_key any = pyUnbound
		_ = v_entries
		_ = v_entry
		_ = v_item
		_ = v_key
		_ = v_line
		_ = v_name
		_ = v_self
		_ = v_target
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "tally")) {
				v_entries = &pyList{items: []any{}}
				t30_iter := pyIterate(v_target)
				for {
					t32_item, t33_ok := t30_iter.next()
					if !t33_ok {
						break
					}
					v_item = t32_item
					t34_code := pyRunLoopBody(func() {
						v_entry = pyCall(pyAttr(v_self, "_find_entry"), []any{pyLoadLocal(v_entries, "entries"), "value", pyLoadLocal(v_item, "item")}, nil)
						if pyTruthy(pyIs(pyLoadLocal(v_entry, "entry"), nil)) {
							_ = pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "append"), []any{pyDictLiteral("value", pyLoadLocal(v_item, "item"), "count", pyInt(1))}, nil)
						} else {
							t35_obj := pyLoadLocal(v_entry, "entry")
							t36_idx := "count"
							pySetItem(t35_obj, t36_idx, pyAugAssign("+", pySubscript(t35_obj, t36_idx), pyInt(1)))
						}
					})
					if t34_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_entries, "entries")})
			}
			v_key = pyCall(pyAttr(v_self, "_require_key"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			v_entries = &pyList{items: []any{}}
			t37_iter := pyIterate(v_target)
			for {
				t39_item, t40_ok := t37_iter.next()
				if !t40_ok {
					break
				}
				v_item = t39_item
				t41_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("dict")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは辞書だけのリストです")}, nil))
					}
					if pyTruthy((!pyContains(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_list__suggestion, "_suggestion"), []any{pyLoadLocal(v_key, "key"), pyLoadLocal(v_item, "item")}, nil), 0, ""))}, nil))
					}
					v_entry = pyCall(pyAttr(v_self, "_find_entry"), []any{pyLoadLocal(v_entries, "entries"), "key", pySubscript(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key"))}, nil)
					if pyTruthy(pyIs(pyLoadLocal(v_entry, "entry"), nil)) {
						if pyTruthy(pyEq(v_name, "group_by")) {
							v_entry = pyDictLiteral("key", pySubscript(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key")), "items", &pyList{items: []any{}})
						} else {
							v_entry = pyDictLiteral("key", pySubscript(pyLoadLocal(v_item, "item"), pyLoadLocal(v_key, "key")), "count", pyInt(0))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "append"), []any{pyLoadLocal(v_entry, "entry")}, nil)
					}
					if pyTruthy(pyEq(v_name, "group_by")) {
						_ = pyCall(pyAttr(pySubscript(pyLoadLocal(v_entry, "entry"), "items"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					} else {
						t42_obj := pyLoadLocal(v_entry, "entry")
						t43_idx := "count"
						pySetItem(t42_obj, t43_idx, pyAugAssign("+", pySubscript(t42_obj, t43_idx), pyInt(1)))
					}
				})
				if t41_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_entries, "entries")})
		})
	}}, "_find_entry": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t44_bound := pyBind("_find_entry", []string{"entries", "field", "wanted"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t44_bound
		v_entries := t44_bound[0]
		v_field := t44_bound[1]
		v_wanted := t44_bound[2]
		var v_entry any = pyUnbound
		_ = v_entries
		_ = v_entry
		_ = v_field
		_ = v_self
		_ = v_wanted
		return pyRunFunc(func() {
			t45_iter := pyIterate(v_entries)
			for {
				t47_item, t48_ok := t45_iter.next()
				if !t48_ok {
					break
				}
				v_entry = t47_item
				t49_code := pyRunLoopBody(func() {
					if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pySubscript(pyLoadLocal(v_entry, "entry"), v_field), v_wanted, pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
						panic(pyReturnSignal{value: pyLoadLocal(v_entry, "entry")})
					}
				})
				if t49_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: nil})
		})
	}}, "_unique_items": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t50_bound := pyBind("_unique_items", []string{"items"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t50_bound
		v_items := t50_bound[0]
		var v_item any = pyUnbound
		var v_result any = pyUnbound
		_ = v_item
		_ = v_items
		_ = v_result
		_ = v_self
		return pyRunFunc(func() {
			v_result = &pyList{items: []any{}}
			t51_iter := pyIterate(v_items)
			for {
				t53_item, t54_ok := t51_iter.next()
				if !t54_ok {
					break
				}
				v_item = t53_item
				t55_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_contains_equal"), []any{pyLoadLocal(v_result, "result"), pyLoadLocal(v_item, "item")}, nil)))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					}
				})
				if t55_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_contains_equal": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t56_bound := pyBind("_contains_equal", []string{"items", "wanted"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t56_bound
		v_items := t56_bound[0]
		v_wanted := t56_bound[1]
		_ = v_items
		_ = v_self
		_ = v_wanted
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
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
							t57_item, t58_ok := it0.next()
							if !t58_ok {
								it0 = nil
								return nil, false
							}
							v_item = t57_item
							return pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), v_wanted, pyCall(pyBuiltin("set"), nil, nil)}, nil), true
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
	}}, "_list_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t59_bound := pyBind("_list_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t59_bound
		v_name := t59_bound[0]
		v_values := t59_bound[1]
		v_line := t59_bound[2]
		var v_item any = pyUnbound
		var v_position any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		_ = v_item
		_ = v_line
		_ = v_name
		_ = v_position
		_ = v_self
		_ = v_target
		_ = v_total
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "reverse")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sort", "sort_by"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_sort_builtin"), []any{v_name, pyLoadLocal(v_target, "target"), v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"unique", "union", "intersection", "difference", "symmetric_difference"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_set_builtin"), []any{v_name, pyLoadLocal(v_target, "target"), v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"tally", "group_by", "count_by"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_aggregate_builtin"), []any{v_name, pyLoadLocal(v_target, "target"), v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "index_of")) {
				t60_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, nil))
				for {
					t62_item, t63_ok := t60_iter.next()
					if !t63_ok {
						break
					}
					t64_unpack := pyUnpack(t62_item, 2)
					v_position = t64_unpack[0]
					v_item = t64_unpack[1]
					t65_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_equal"), []any{pyLoadLocal(v_item, "item"), pySubscript(v_values, pyInt(1)), pyCall(pyBuiltin("set"), nil, nil)}, nil)) {
							panic(pyReturnSignal{value: pyLoadLocal(v_position, "position")})
						}
					})
					if t65_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
			}
			t66_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t68_item, t69_ok := t66_iter.next()
				if !t69_ok {
					break
				}
				v_item = t68_item
				t70_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_list__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけのリストです")}, nil))
					}
				})
				if t70_code == 1 {
					break
				}
			}
			if pyTruthy(pyAnd(pyEq(v_name, "average"), func() any { return (!pyTruthy(pyLoadLocal(v_target, "target"))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストの平均は求められません")}, nil))
			}
			func() {
				defer func() {
					t72_exc := recover()
					if t72_exc == nil {
						return
					}
					if pyExcMatches(t72_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t72_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t72_exc)
				}()
				v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
			}()
			if pyTruthy(pyEq(v_name, "sum")) {
				panic(pyReturnSignal{value: pyLoadLocal(v_total, "total")})
			}
			func() {
				defer func() {
					t74_exc := recover()
					if t74_exc == nil {
						return
					}
					if pyExcMatches(t74_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t74_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_list_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t74_exc)
				}()
				panic(pyReturnSignal{value: pyBinOp("/", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))})
			}()
		})
	}}}, t1_classVars)
	asl__evaluator_list__ListMixin = t75_class
}
