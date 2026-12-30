// 📌 生成コード: src/asl/suggestions.py から gen.py で変換（手編集しない）
package main

var asl_suggestions_Iterable any = pyUnbound
var asl_suggestions_KEYWORDS any = pyUnbound
var asl_suggestions__distance any = pyUnbound
var asl_suggestions__normalize any = pyUnbound
var asl_suggestions_close_names any = pyUnbound
var asl_suggestions_difflib any = pyUnbound
var asl_suggestions_suggestion any = pyUnbound

func aslInit_suggestions() {
	__name__ := "asl.suggestions"
	_ = __name__
	asl_suggestions_difflib = pyModuleOf("difflib")
	asl_suggestions_Iterable = nil
	asl_suggestions_KEYWORDS = &pyTuple{items: []any{"say", "add", "if", "else", "repeat", "recipe", "serve", "ask", "try", "rescue", "while", "break", "continue", "import", "true", "false"}}
	asl_suggestions__normalize = &pyFunc{name: "_normalize", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t1_bound := pyBind("_normalize", []string{"name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t1_bound
		v_name := t1_bound[0]
		_ = v_name
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(v_name, "lower"), nil, nil), "replace"), []any{"_", ""}, nil)})
		})
	}}
	asl_suggestions__distance = &pyFunc{name: "_distance", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t2_bound := pyBind("_distance", []string{"left", "right"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_left := t2_bound[0]
		v_right := t2_bound[1]
		var v_a any = pyUnbound
		var v_b any = pyUnbound
		var v_before_previous any = pyUnbound
		var v_best any = pyUnbound
		var v_current any = pyUnbound
		var v_i any = pyUnbound
		var v_j any = pyUnbound
		var v_previous any = pyUnbound
		_ = v_a
		_ = v_b
		_ = v_before_previous
		_ = v_best
		_ = v_current
		_ = v_i
		_ = v_j
		_ = v_left
		_ = v_previous
		_ = v_right
		return pyRunFunc(func() {
			v_previous = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{v_right}, nil), pyInt(1))}, nil)}, nil)
			v_before_previous = &pyList{items: []any{}}
			t3_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_left, pyInt(1)}, nil))
			for {
				t5_item, t6_ok := t3_iter.next()
				if !t6_ok {
					break
				}
				t7_unpack := pyUnpack(t5_item, 2)
				v_i = t7_unpack[0]
				v_a = t7_unpack[1]
				t8_code := pyRunLoopBody(func() {
					v_current = &pyList{items: []any{pyLoadLocal(v_i, "i")}}
					t9_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_right, pyInt(1)}, nil))
					for {
						t11_item, t12_ok := t9_iter.next()
						if !t12_ok {
							break
						}
						t13_unpack := pyUnpack(t11_item, 2)
						v_j = t13_unpack[0]
						v_b = t13_unpack[1]
						t14_code := pyRunLoopBody(func() {
							v_best = pyCall(pyBuiltin("min"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_previous, "previous"), pyLoadLocal(v_j, "j")), pyInt(1)), pyBinOp("+", pySubscript(pyLoadLocal(v_current, "current"), pyBinOp("-", pyLoadLocal(v_j, "j"), pyInt(1))), pyInt(1)), pyBinOp("+", pySubscript(pyLoadLocal(v_previous, "previous"), pyBinOp("-", pyLoadLocal(v_j, "j"), pyInt(1))), (!pyEq(pyLoadLocal(v_a, "a"), pyLoadLocal(v_b, "b"))))}, nil)
							if pyTruthy(pyAnd(pyCompareOp(">", pyLoadLocal(v_i, "i"), pyInt(1)), func() any {
								return pyAnd(pyCompareOp(">", pyLoadLocal(v_j, "j"), pyInt(1)), func() any {
									return pyAnd(pyEq(pyLoadLocal(v_a, "a"), pySubscript(v_right, pyBinOp("-", pyLoadLocal(v_j, "j"), pyInt(2)))), func() any {
										return pyEq(pySubscript(v_left, pyBinOp("-", pyLoadLocal(v_i, "i"), pyInt(2))), pyLoadLocal(v_b, "b"))
									})
								})
							})) {
								v_best = pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_best, "best"), pyBinOp("+", pySubscript(pyLoadLocal(v_before_previous, "before_previous"), pyBinOp("-", pyLoadLocal(v_j, "j"), pyInt(2))), pyInt(1))}, nil)
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_current, "current"), "append"), []any{pyLoadLocal(v_best, "best")}, nil)
						})
						if t14_code == 1 {
							break
						}
					}
					t15_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_previous, "previous"), pyLoadLocal(v_current, "current")}}, 2)
					v_before_previous = t15_unpack[0]
					v_previous = t15_unpack[1]
				})
				if t8_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_previous, "previous"), pyUnary("-", pyInt(1)))})
		})
	}}
	asl_suggestions_close_names = &pyFunc{name: "close_names", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t16_bound := pyBind("close_names", []string{"name", "candidates", "limit"}, []any{pyInt(3)}, []string{}, []any{}, args, kwargs)
		_ = t16_bound
		v_name := t16_bound[0]
		v_candidates := t16_bound[1]
		v_limit := t16_bound[2]
		var v_candidate any = pyUnbound
		var v_distance any = pyUnbound
		var v_normalized any = pyUnbound
		var v_pool any = pyUnbound
		var v_prefix any = pyUnbound
		var v_ratio any = pyUnbound
		var v_scored any = pyUnbound
		var v_target any = pyUnbound
		_ = v_candidate
		_ = v_candidates
		_ = v_distance
		_ = v_limit
		_ = v_name
		_ = v_normalized
		_ = v_pool
		_ = v_prefix
		_ = v_ratio
		_ = v_scored
		_ = v_target
		return pyRunFunc(func() {
			v_pool = pyCall(pyBuiltin("sorted"), []any{func() any {
				var v_c any = pyUnbound
				_ = v_c
				var items []any
				t17_iter := pyIterate(v_candidates)
				for {
					t18_item, t19_ok := t17_iter.next()
					if !t19_ok {
						break
					}
					v_c = t18_item
					if pyTruthy(pyAnd(pyLoadLocal(v_c, "c"), func() any { return (!pyEq(pyLoadLocal(v_c, "c"), v_name)) })) {
						items = append(items, pyLoadLocal(v_c, "c"))
					}
				}
				return pyToSet(items)
			}()}, nil)
			v_scored = &pyList{items: []any{}}
			v_target = pyCall(pyLoadGlobal(asl_suggestions__normalize, "_normalize"), []any{v_name}, nil)
			t20_iter := pyIterate(pyLoadLocal(v_pool, "pool"))
			for {
				t22_item, t23_ok := t20_iter.next()
				if !t23_ok {
					break
				}
				v_candidate = t22_item
				t24_code := pyRunLoopBody(func() {
					v_normalized = pyCall(pyLoadGlobal(asl_suggestions__normalize, "_normalize"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), pyLoadLocal(v_target, "target"))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_scored, "scored"), "append"), []any{&pyTuple{items: []any{pyInt(0), 1.0, pyLoadLocal(v_candidate, "candidate")}}}, nil)
						panic(pyContinueSignal{})
					}
					v_distance = pyCall(pyLoadGlobal(asl_suggestions__distance, "_distance"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_normalized, "normalized")}, nil)
					v_ratio = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl_suggestions_difflib, "difflib"), "SequenceMatcher"), []any{nil, pyLoadLocal(v_target, "target"), pyLoadLocal(v_normalized, "normalized")}, nil), "ratio"), nil, nil)
					v_prefix = pyOr(pyCall(pyAttr(pyLoadLocal(v_normalized, "normalized"), "startswith"), []any{pyLoadLocal(v_target, "target")}, nil), func() any {
						return pyCall(pyAttr(pyLoadLocal(v_target, "target"), "startswith"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
					})
					v_limit = pyCond(pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)}, nil), pyInt(3))), func() any { return pyInt(1) }, func() any { return pyInt(2) })
					if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_distance, "distance"), v_limit), func() any {
						return pyOr(pyAnd(pyLoadLocal(v_prefix, "prefix"), func() any {
							return pyCompareOp(">=", pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)}, nil), pyInt(3))
						}), func() any { return pyCompareOp(">=", pyLoadLocal(v_ratio, "ratio"), 0.72) })
					})) {
						_ = pyCall(pyAttr(pyLoadLocal(v_scored, "scored"), "append"), []any{&pyTuple{items: []any{pyLoadLocal(v_distance, "distance"), pyUnary("-", pyLoadLocal(v_ratio, "ratio")), pyLoadLocal(v_candidate, "candidate")}}}, nil)
					}
				})
				if t24_code == 1 {
					break
				}
			}
			_ = pyCall(pyAttr(pyLoadLocal(v_scored, "scored"), "sort"), nil, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t25_bound := pyBind("<lambda>", []string{"item"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t25_bound
				v_item := t25_bound[0]
				_ = v_item
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: &pyTuple{items: []any{pySubscript(v_item, pyInt(0)), pySubscript(v_item, pyInt(1)), pySubscript(v_item, pyInt(2))}}})
				})
			}}))
			panic(pyReturnSignal{value: func() any {
				var v__ any = pyUnbound
				_ = v__
				var v_candidate any = pyUnbound
				_ = v_candidate
				var items []any
				t26_iter := pyIterate(pySubscript(pyLoadLocal(v_scored, "scored"), &pySlice{start: nil, stop: v_limit, step: nil}))
				for {
					t27_item, t28_ok := t26_iter.next()
					if !t28_ok {
						break
					}
					t29_unpack := pyUnpack(t27_item, 3)
					v__ = t29_unpack[0]
					v__ = t29_unpack[1]
					v_candidate = t29_unpack[2]
					items = append(items, pyLoadLocal(v_candidate, "candidate"))
				}
				return &pyList{items: items}
			}()})
		})
	}}
	asl_suggestions_suggestion = &pyFunc{name: "suggestion", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t30_bound := pyBind("suggestion", []string{"name", "candidates"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t30_bound
		v_name := t30_bound[0]
		v_candidates := t30_bound[1]
		var v_close any = pyUnbound
		var v_joined any = pyUnbound
		_ = v_candidates
		_ = v_close
		_ = v_joined
		_ = v_name
		return pyRunFunc(func() {
			v_close = pyCall(pyLoadGlobal(asl_suggestions_close_names, "close_names"), []any{v_name, v_candidates}, nil)
			if pyTruthy((!pyTruthy(pyLoadLocal(v_close, "close")))) {
				panic(pyReturnSignal{value: ""})
			}
			v_joined = pyCall(pyAttr("、", "join"), []any{func() any {
				var v_candidate any = pyUnbound
				_ = v_candidate
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_close, "close"))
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
							v_candidate = t31_item
							return pyFStr("'", pyFStrValue(pyLoadLocal(v_candidate, "candidate"), 0, ""), "'"), true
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
			panic(pyReturnSignal{value: pyFStr("（もしかして ", pyFStrValue(pyLoadLocal(v_joined, "joined"), 0, ""), " ですか）")})
		})
	}}
}
