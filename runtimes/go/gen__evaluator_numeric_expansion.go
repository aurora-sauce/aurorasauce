// 📌 生成コード: src/asl/_evaluator_numeric_expansion.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_numeric_expansion_AslRuntimeError any = pyUnbound
var asl__evaluator_numeric_expansion_Decimal any = pyUnbound
var asl__evaluator_numeric_expansion__MASK64 any = pyUnbound
var asl__evaluator_numeric_expansion__NumericExpansionMixin any = pyUnbound
var asl__evaluator_numeric_expansion_math any = pyUnbound

func aslInit__evaluator_numeric_expansion() {
	__name__ := "asl._evaluator_numeric_expansion"
	_ = __name__
	asl__evaluator_numeric_expansion_math = pyModuleOf("math")
	asl__evaluator_numeric_expansion_Decimal = pyAttr(pyModuleOf("decimal"), "Decimal")
	asl__evaluator_numeric_expansion__MASK64 = pyLoadGlobal(asl__evaluator_common__MASK64, "_MASK64")
	asl__evaluator_numeric_expansion_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	t1_classVars := map[string]any{}
	t324_class := pyMakeClass("_NumericExpansionMixin", []any{}, map[string]*pyMethod{"_integer_percent5_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_integer_percent5_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v__ any = pyUnbound
		var v_candidate any = pyUnbound
		var v_counts any = pyUnbound
		var v_current any = pyUnbound
		var v_denominator any = pyUnbound
		var v_digits any = pyUnbound
		var v_divisor any = pyUnbound
		var v_factor any = pyUnbound
		var v_first_denominator any = pyUnbound
		var v_first_numerator any = pyUnbound
		var v_left any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numbers any = pyUnbound
		var v_numerator any = pyUnbound
		var v_part any = pyUnbound
		var v_power any = pyUnbound
		var v_previous any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_root any = pyUnbound
		var v_second_denominator any = pyUnbound
		var v_second_numerator any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_candidate
		_ = v_counts
		_ = v_current
		_ = v_denominator
		_ = v_digits
		_ = v_divisor
		_ = v_factor
		_ = v_first_denominator
		_ = v_first_numerator
		_ = v_left
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numbers
		_ = v_numerator
		_ = v_part
		_ = v_power
		_ = v_previous
		_ = v_rest
		_ = v_result
		_ = v_right
		_ = v_root
		_ = v_second_denominator
		_ = v_second_numerator
		_ = v_self
		_ = v_total
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_percent", "percent_of_percent"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "ratio_to_percent")) {
					v_result = pyBinOp("*", pyLoadLocal(v_left, "left"), pyInt(100))
				} else {
					v_right = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
					v_result = pyBinOp("/", pyBinOp("*", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")), pyInt(100))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"add_fractions", "multiply_fractions"}}, v_name)) {
				v_numbers = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t3_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_values}, pyKwargs("start", pyInt(1))))
					for {
						t4_item, t5_ok := t3_iter.next()
						if !t5_ok {
							break
						}
						t6_unpack := pyUnpack(t4_item, 2)
						v_index = t6_unpack[0]
						v_value = t6_unpack[1]
						items = append(items, pyCall(pyAttr(v_self, "_require_integer"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyFStr(pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " つ目")}, nil))
					}
					return &pyList{items: items}
				}()
				t7_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(0)), pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(1))}}, 2)
				v_first_numerator = t7_unpack[0]
				v_first_denominator = t7_unpack[1]
				t8_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(2)), pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(3))}}, 2)
				v_second_numerator = t8_unpack[0]
				v_second_denominator = t8_unpack[1]
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_first_denominator, "first_denominator"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_second_denominator, "second_denominator"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "add_fractions")) {
					v_numerator = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_first_numerator, "first_numerator"), pyLoadLocal(v_second_denominator, "second_denominator")), pyBinOp("*", pyLoadLocal(v_second_numerator, "second_numerator"), pyLoadLocal(v_first_denominator, "first_denominator")))
					v_denominator = pyBinOp("*", pyLoadLocal(v_first_denominator, "first_denominator"), pyLoadLocal(v_second_denominator, "second_denominator"))
				} else {
					v_numerator = pyBinOp("*", pyLoadLocal(v_first_numerator, "first_numerator"), pyLoadLocal(v_second_numerator, "second_numerator"))
					v_denominator = pyBinOp("*", pyLoadLocal(v_first_denominator, "first_denominator"), pyLoadLocal(v_second_denominator, "second_denominator"))
				}
				v_divisor = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "gcd"), []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}, nil)
				v_numerator = pyAugAssign("//", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_divisor, "divisor"))
				v_denominator = pyAugAssign("//", pyLoadLocal(v_denominator, "denominator"), pyLoadLocal(v_divisor, "divisor"))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					v_numerator = pyUnary("-", pyLoadLocal(v_numerator, "numerator"))
					v_denominator = pyUnary("-", pyLoadLocal(v_denominator, "denominator"))
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}}})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_fibonacci_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				t9_iter := pyIterate(&pyTuple{items: []any{pyBinOp("+", pyBinOp("*", pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value")), pyLoadLocal(v_value, "value")), pyInt(4)), pyBinOp("-", pyBinOp("*", pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value")), pyLoadLocal(v_value, "value")), pyInt(4))}})
				for {
					t11_item, t12_ok := t9_iter.next()
					if !t12_ok {
						break
					}
					v_candidate = t11_item
					t13_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_candidate, "candidate"), pyInt(0))) {
							v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)
							if pyTruthy(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyLoadLocal(v_candidate, "candidate"))) {
								panic(pyReturnSignal{value: true})
							}
						}
					})
					if t13_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: false})
			}
			if pyTruthy(pyEq(v_name, "is_harshad_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				panic(pyReturnSignal{value: pyEq(pyBinOp("%", pyLoadLocal(v_value, "value"), pyCall(pyBuiltin("sum"), []any{func() any {
					var v_digit any = pyUnbound
					_ = v_digit
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_value, "value")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t14_item, t15_ok := it0.next()
								if !t15_ok {
									it0 = nil
									return nil, false
								}
								v_digit = t14_item
								return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digit, "digit")}, nil), true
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
				}()}, nil)), pyInt(0))})
			}
			if pyTruthy(pyEq(v_name, "is_armstrong_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				v_digits = pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_value, "value")}, nil)
				v_power = pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_digits, "digits")}, nil)
				panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("sum"), []any{func() any {
					var v_digit any = pyUnbound
					_ = v_digit
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_digits, "digits"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t16_item, t17_ok := it0.next()
								if !t17_ok {
									it0 = nil
									return nil, false
								}
								v_digit = t16_item
								return pyBinOp("**", pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digit, "digit")}, nil), pyLoadLocal(v_power, "power")), true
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
				}()}, nil), pyLoadLocal(v_value, "value"))})
			}
			if pyTruthy(pyEq(v_name, "is_squarefree")) {
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_squarefree の値は絶対値が 1000000000000 以下で書いてください")}, nil))
				}
				v_rest = pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)
				v_divisor = pyInt(2)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
					t19_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
							if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
								panic(pyReturnSignal{value: false})
							}
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
					})
					if t19_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: true})
			}
			v_limits = pyDictLiteral("fibonacci_number", pyInt(10000), "catalan_number", pyInt(1000), "double_factorial", pyInt(1000), "primorial", pyInt(100), "partition_count", pyInt(500))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t20_cmp := pyInt(0)
				t21_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t20_cmp, t21_cmp) {
					return false
				}
				t22_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t21_cmp, t22_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "fibonacci_number")) {
				t23_unpack := pyUnpack(&pyTuple{items: []any{pyInt(0), pyInt(1)}}, 2)
				v_previous = t23_unpack[0]
				v_current = t23_unpack[1]
				t24_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t26_item, t27_ok := t24_iter.next()
					if !t27_ok {
						break
					}
					v__ = t26_item
					t28_code := pyRunLoopBody(func() {
						t29_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("+", pyLoadLocal(v_previous, "previous"), pyLoadLocal(v_current, "current"))}}, 2)
						v_previous = t29_unpack[0]
						v_current = t29_unpack[1]
					})
					if t28_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_previous, "previous")})
			}
			if pyTruthy(pyEq(v_name, "catalan_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "comb"), []any{pyBinOp("*", pyInt(2), pyLoadLocal(v_value, "value")), pyLoadLocal(v_value, "value")}, nil), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1)))})
			}
			if pyTruthy(pyEq(v_name, "double_factorial")) {
				v_result = pyInt(1)
				t30_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value"), pyInt(1), pyUnary("-", pyInt(2))}, nil))
				for {
					t32_item, t33_ok := t30_iter.next()
					if !t33_ok {
						break
					}
					v_factor = t32_item
					t34_code := pyRunLoopBody(func() {
						v_result = pyAugAssign("*", pyLoadLocal(v_result, "result"), pyLoadLocal(v_factor, "factor"))
					})
					if t34_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "primorial")) {
				v_result = pyInt(1)
				t35_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(2), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
				for {
					t37_item, t38_ok := t35_iter.next()
					if !t38_ok {
						break
					}
					v_candidate = t37_item
					t39_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_is_prime"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)) {
							v_result = pyAugAssign("*", pyLoadLocal(v_result, "result"), pyLoadLocal(v_candidate, "candidate"))
						}
					})
					if t39_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_counts = pyBinOp("*", &pyList{items: []any{pyInt(0)}}, pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1)))
			pySetItem(pyLoadLocal(v_counts, "counts"), pyInt(0), pyInt(1))
			t40_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
			for {
				t42_item, t43_ok := t40_iter.next()
				if !t43_ok {
					break
				}
				v_part = t42_item
				t44_code := pyRunLoopBody(func() {
					t45_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_part, "part"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
					for {
						t47_item, t48_ok := t45_iter.next()
						if !t48_ok {
							break
						}
						v_total = t47_item
						t49_code := pyRunLoopBody(func() {
							t50_obj := pyLoadLocal(v_counts, "counts")
							t51_idx := pyLoadLocal(v_total, "total")
							pySetItem(t50_obj, t51_idx, pyAugAssign("+", pySubscript(t50_obj, t51_idx), pySubscript(pyLoadLocal(v_counts, "counts"), pyBinOp("-", pyLoadLocal(v_total, "total"), pyLoadLocal(v_part, "part")))))
						})
						if t49_code == 1 {
							break
						}
					}
				})
				if t44_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_value, "value"))})
		})
	}}, "_integer_percent6_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t52_bound := pyBind("_integer_percent6_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t52_bound
		v_name := t52_bound[0]
		v_values := t52_bound[1]
		v_line := t52_bound[2]
		var v__ any = pyUnbound
		var v_count any = pyUnbound
		var v_current any = pyUnbound
		var v_denominator any = pyUnbound
		var v_divisor any = pyUnbound
		var v_first_denominator any = pyUnbound
		var v_first_numerator any = pyUnbound
		var v_item any = pyUnbound
		var v_left any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_next_row any = pyUnbound
		var v_numbers any = pyUnbound
		var v_numerator any = pyUnbound
		var v_previous any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_root any = pyUnbound
		var v_row any = pyUnbound
		var v_second_denominator any = pyUnbound
		var v_second_numerator any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_count
		_ = v_current
		_ = v_denominator
		_ = v_divisor
		_ = v_first_denominator
		_ = v_first_numerator
		_ = v_item
		_ = v_left
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_next_row
		_ = v_numbers
		_ = v_numerator
		_ = v_previous
		_ = v_result
		_ = v_right
		_ = v_root
		_ = v_row
		_ = v_second_denominator
		_ = v_second_numerator
		_ = v_self
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_heptagonal_number", "is_octagonal_number", "is_sphenic_number", "heptagonal_number", "octagonal_number", "tetrahedral_number", "lazy_caterer_number", "cake_number", "percent_to_basis_points", "basis_points_to_percent", "ratio_to_per_mille", "per_mille_to_ratio", "per_mille_to_fraction", "is_nonagonal_number", "is_decagonal_number", "is_semiprime_number", "nonagonal_number", "decagonal_number", "square_pyramidal_number", "jacobsthal_number", "pell_number", "ratio_to_basis_points", "basis_points_to_ratio", "basis_points_to_fraction", "fraction_to_per_mille", "fraction_to_basis_points", "is_hendecagonal_number", "is_dodecagonal_number", "is_practical_number", "hendecagonal_number", "dodecagonal_number", "pentagonal_pyramidal_number", "jacobsthal_lucas_number", "pell_lucas_number", "ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent", "fraction_to_parts_per_million", "is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent7_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"percent_to_per_mille", "per_mille_to_percent"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "percent_to_per_mille")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(10))
				} else {
					v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(10))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"subtract_fractions", "divide_fractions", "compare_fractions"}}, v_name)) {
				v_numbers = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t53_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_values}, pyKwargs("start", pyInt(1))))
					for {
						t54_item, t55_ok := t53_iter.next()
						if !t55_ok {
							break
						}
						t56_unpack := pyUnpack(t54_item, 2)
						v_index = t56_unpack[0]
						v_value = t56_unpack[1]
						items = append(items, pyCall(pyAttr(v_self, "_require_integer"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyFStr(pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " つ目")}, nil))
					}
					return &pyList{items: items}
				}()
				t57_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(0)), pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(1))}}, 2)
				v_first_numerator = t57_unpack[0]
				v_first_denominator = t57_unpack[1]
				t58_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(2)), pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(3))}}, 2)
				v_second_numerator = t58_unpack[0]
				v_second_denominator = t58_unpack[1]
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_first_denominator, "first_denominator"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_second_denominator, "second_denominator"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "compare_fractions")) {
					v_left = pyBinOp("*", pyLoadLocal(v_first_numerator, "first_numerator"), pyLoadLocal(v_second_denominator, "second_denominator"))
					v_right = pyBinOp("*", pyLoadLocal(v_second_numerator, "second_numerator"), pyLoadLocal(v_first_denominator, "first_denominator"))
					if pyTruthy(pyCompareOp("<", pyBinOp("*", pyLoadLocal(v_first_denominator, "first_denominator"), pyLoadLocal(v_second_denominator, "second_denominator")), pyInt(0))) {
						t59_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_right, "right"), pyLoadLocal(v_left, "left")}}, 2)
						v_left = t59_unpack[0]
						v_right = t59_unpack[1]
					}
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"))) {
						panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
					}
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })})
				}
				if pyTruthy(pyEq(v_name, "subtract_fractions")) {
					v_numerator = pyBinOp("-", pyBinOp("*", pyLoadLocal(v_first_numerator, "first_numerator"), pyLoadLocal(v_second_denominator, "second_denominator")), pyBinOp("*", pyLoadLocal(v_second_numerator, "second_numerator"), pyLoadLocal(v_first_denominator, "first_denominator")))
					v_denominator = pyBinOp("*", pyLoadLocal(v_first_denominator, "first_denominator"), pyLoadLocal(v_second_denominator, "second_denominator"))
				} else {
					if pyTruthy(pyEq(pyLoadLocal(v_second_numerator, "second_numerator"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": divide_fractions の割る分数の分子に 0 は渡せません")}, nil))
					}
					v_numerator = pyBinOp("*", pyLoadLocal(v_first_numerator, "first_numerator"), pyLoadLocal(v_second_denominator, "second_denominator"))
					v_denominator = pyBinOp("*", pyLoadLocal(v_first_denominator, "first_denominator"), pyLoadLocal(v_second_numerator, "second_numerator"))
				}
				v_divisor = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "gcd"), []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}, nil)
				v_numerator = pyAugAssign("//", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_divisor, "divisor"))
				v_denominator = pyAugAssign("//", pyLoadLocal(v_denominator, "denominator"), pyLoadLocal(v_divisor, "divisor"))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					v_numerator = pyUnary("-", pyLoadLocal(v_numerator, "numerator"))
					v_denominator = pyUnary("-", pyLoadLocal(v_denominator, "denominator"))
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}}})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_pentagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(24), pyLoadLocal(v_value, "value")), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(24), pyLoadLocal(v_value, "value")), pyInt(1))), func() any { return pyEq(pyBinOp("%", pyLoadLocal(v_root, "root"), pyInt(6)), pyInt(5)) })})
			}
			if pyTruthy(pyEq(v_name, "is_hexagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(8), pyLoadLocal(v_value, "value")), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(8), pyLoadLocal(v_value, "value")), pyInt(1))), func() any { return pyEq(pyBinOp("%", pyLoadLocal(v_root, "root"), pyInt(4)), pyInt(3)) })})
			}
			if pyTruthy(pyEq(v_name, "is_pronic_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(4), pyLoadLocal(v_value, "value")), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(4), pyLoadLocal(v_value, "value")), pyInt(1)))})
			}
			v_limits = pyDictLiteral("pentagonal_number", pyInt(1000000), "hexagonal_number", pyInt(1000000), "lucas_number", pyInt(10000), "bell_number", pyInt(200), "derangement_count", pyInt(1000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t60_cmp := pyInt(0)
				t61_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t60_cmp, t61_cmp) {
					return false
				}
				t62_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t61_cmp, t62_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "pentagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(3), pyLoadLocal(v_value, "value")), pyInt(1))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "hexagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(2), pyLoadLocal(v_value, "value")), pyInt(1)))})
			}
			if pyTruthy(pyEq(v_name, "lucas_number")) {
				t63_unpack := pyUnpack(&pyTuple{items: []any{pyInt(2), pyInt(1)}}, 2)
				v_previous = t63_unpack[0]
				v_current = t63_unpack[1]
				t64_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t66_item, t67_ok := t64_iter.next()
					if !t67_ok {
						break
					}
					v__ = t66_item
					t68_code := pyRunLoopBody(func() {
						t69_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("+", pyLoadLocal(v_previous, "previous"), pyLoadLocal(v_current, "current"))}}, 2)
						v_previous = t69_unpack[0]
						v_current = t69_unpack[1]
					})
					if t68_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_previous, "previous")})
			}
			if pyTruthy(pyEq(v_name, "bell_number")) {
				v_row = &pyList{items: []any{pyInt(1)}}
				t70_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t72_item, t73_ok := t70_iter.next()
					if !t73_ok {
						break
					}
					v__ = t72_item
					t74_code := pyRunLoopBody(func() {
						v_next_row = &pyList{items: []any{pySubscript(pyLoadLocal(v_row, "row"), pyUnary("-", pyInt(1)))}}
						t75_iter := pyIterate(pyLoadLocal(v_row, "row"))
						for {
							t77_item, t78_ok := t75_iter.next()
							if !t78_ok {
								break
							}
							v_item = t77_item
							t79_code := pyRunLoopBody(func() {
								_ = pyCall(pyAttr(pyLoadLocal(v_next_row, "next_row"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_next_row, "next_row"), pyUnary("-", pyInt(1))), pyLoadLocal(v_item, "item"))}, nil)
							})
							if t79_code == 1 {
								break
							}
						}
						v_row = pyLoadLocal(v_next_row, "next_row")
					})
					if t74_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_row, "row"), pyInt(0))})
			}
			t80_unpack := pyUnpack(&pyTuple{items: []any{pyInt(1), pyInt(0)}}, 2)
			v_previous = t80_unpack[0]
			v_current = t80_unpack[1]
			if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
				panic(pyReturnSignal{value: pyLoadLocal(v_previous, "previous")})
			}
			t81_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(2), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
			for {
				t83_item, t84_ok := t81_iter.next()
				if !t84_ok {
					break
				}
				v_count = t83_item
				t85_code := pyRunLoopBody(func() {
					t86_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("*", pyBinOp("-", pyLoadLocal(v_count, "count"), pyInt(1)), pyBinOp("+", pyLoadLocal(v_current, "current"), pyLoadLocal(v_previous, "previous")))}}, 2)
					v_previous = t86_unpack[0]
					v_current = t86_unpack[1]
				})
				if t85_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_current, "current")})
		})
	}}, "_integer_percent7_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t87_bound := pyBind("_integer_percent7_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t87_bound
		v_name := t87_bound[0]
		v_values := t87_bound[1]
		v_line := t87_bound[2]
		var v_decimal_value any = pyUnbound
		var v_denominator any = pyUnbound
		var v_distinct any = pyUnbound
		var v_divisor any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_root any = pyUnbound
		var v_value any = pyUnbound
		_ = v_decimal_value
		_ = v_denominator
		_ = v_distinct
		_ = v_divisor
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_rest
		_ = v_result
		_ = v_root
		_ = v_self
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_nonagonal_number", "is_decagonal_number", "is_semiprime_number", "nonagonal_number", "decagonal_number", "square_pyramidal_number", "jacobsthal_number", "pell_number", "ratio_to_basis_points", "basis_points_to_ratio", "basis_points_to_fraction", "fraction_to_per_mille", "fraction_to_basis_points", "is_hendecagonal_number", "is_dodecagonal_number", "is_practical_number", "hendecagonal_number", "dodecagonal_number", "pentagonal_pyramidal_number", "jacobsthal_lucas_number", "pell_lucas_number", "ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent", "fraction_to_parts_per_million", "is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent8_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"percent_to_basis_points", "basis_points_to_percent", "ratio_to_per_mille", "per_mille_to_ratio", "per_mille_to_fraction"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "per_mille_to_fraction")) {
					v_decimal_value = pyBinOp("/", pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_Decimal, "Decimal"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil), pyInt(1000))
					t88_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "as_integer_ratio"), nil, nil), 2)
					v_numerator = t88_unpack[0]
					v_denominator = t88_unpack[1]
					v_divisor = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "gcd"), []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}, nil)
					panic(pyReturnSignal{value: &pyList{items: []any{pyBinOp("//", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_divisor, "divisor")), pyBinOp("//", pyLoadLocal(v_denominator, "denominator"), pyLoadLocal(v_divisor, "divisor"))}}})
				}
				if pyTruthy(pyEq(v_name, "percent_to_basis_points")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(100))
				} else {
					if pyTruthy(pyEq(v_name, "basis_points_to_percent")) {
						v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(100))
					} else {
						if pyTruthy(pyEq(v_name, "ratio_to_per_mille")) {
							v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(1000))
						} else {
							v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(1000))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_heptagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(40), pyLoadLocal(v_value, "value")), pyInt(9))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(40), pyLoadLocal(v_value, "value")), pyInt(9))), func() any { return pyEq(pyBinOp("%", pyLoadLocal(v_root, "root"), pyInt(10)), pyInt(7)) })})
			}
			if pyTruthy(pyEq(v_name, "is_octagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(12), pyLoadLocal(v_value, "value")), pyInt(4))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(12), pyLoadLocal(v_value, "value")), pyInt(4))), func() any { return pyEq(pyBinOp("%", pyLoadLocal(v_root, "root"), pyInt(6)), pyInt(4)) })})
			}
			if pyTruthy(pyEq(v_name, "is_sphenic_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_sphenic_number の値は 1000000000000 以下で書いてください")}, nil))
				}
				v_rest = pyLoadLocal(v_value, "value")
				v_distinct = pyInt(0)
				v_divisor = pyInt(2)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
					t90_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							v_distinct = pyAugAssign("+", pyLoadLocal(v_distinct, "distinct"), pyInt(1))
							v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
							if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
								panic(pyReturnSignal{value: false})
							}
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
					})
					if t90_code == 1 {
						break
					}
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyInt(1))) {
					v_distinct = pyAugAssign("+", pyLoadLocal(v_distinct, "distinct"), pyInt(1))
				}
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_distinct, "distinct"), pyInt(3))})
			}
			v_limits = pyDictLiteral("heptagonal_number", pyInt(1000000), "octagonal_number", pyInt(1000000), "tetrahedral_number", pyInt(1000000), "lazy_caterer_number", pyInt(1000000), "cake_number", pyInt(1000000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t91_cmp := pyInt(0)
				t92_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t91_cmp, t92_cmp) {
					return false
				}
				t93_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t92_cmp, t93_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "heptagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value")), pyInt(3))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "octagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(3), pyLoadLocal(v_value, "value")), pyInt(2)))})
			}
			if pyTruthy(pyEq(v_name, "tetrahedral_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(2))), pyInt(6))})
			}
			if pyTruthy(pyEq(v_name, "lazy_caterer_number")) {
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyInt(2)), pyInt(1))})
			}
			panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("+", pyBinOp("+", pyBinOp("**", pyLoadLocal(v_value, "value"), pyInt(3)), pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value"))), pyInt(6)), pyInt(6))})
		})
	}}, "_integer_percent8_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t94_bound := pyBind("_integer_percent8_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t94_bound
		v_name := t94_bound[0]
		v_values := t94_bound[1]
		v_line := t94_bound[2]
		var v__ any = pyUnbound
		var v_current any = pyUnbound
		var v_decimal_value any = pyUnbound
		var v_denominator any = pyUnbound
		var v_divisor any = pyUnbound
		var v_factors any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_previous any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_root any = pyUnbound
		var v_scale any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_current
		_ = v_decimal_value
		_ = v_denominator
		_ = v_divisor
		_ = v_factors
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_previous
		_ = v_rest
		_ = v_result
		_ = v_root
		_ = v_scale
		_ = v_self
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_hendecagonal_number", "is_dodecagonal_number", "is_practical_number", "hendecagonal_number", "dodecagonal_number", "pentagonal_pyramidal_number", "jacobsthal_lucas_number", "pell_lucas_number", "ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent", "fraction_to_parts_per_million", "is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent9_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"fraction_to_per_mille", "fraction_to_basis_points"}}, v_name)) {
				v_numerator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_denominator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				v_scale = pyCond(pyTruthy(pyEq(v_name, "fraction_to_per_mille")), func() any { return pyInt(1000) }, func() any { return pyInt(10000) })
				v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")), pyLoadLocal(v_scale, "scale"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_basis_points", "basis_points_to_ratio", "basis_points_to_fraction"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "basis_points_to_fraction")) {
					v_decimal_value = pyBinOp("/", pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_Decimal, "Decimal"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil), pyInt(10000))
					t95_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "as_integer_ratio"), nil, nil), 2)
					v_numerator = t95_unpack[0]
					v_denominator = t95_unpack[1]
					v_divisor = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "gcd"), []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}, nil)
					panic(pyReturnSignal{value: &pyList{items: []any{pyBinOp("//", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_divisor, "divisor")), pyBinOp("//", pyLoadLocal(v_denominator, "denominator"), pyLoadLocal(v_divisor, "divisor"))}}})
				}
				if pyTruthy(pyEq(v_name, "ratio_to_basis_points")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(10000))
				} else {
					v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(10000))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_nonagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(56), pyLoadLocal(v_value, "value")), pyInt(25))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(56), pyLoadLocal(v_value, "value")), pyInt(25))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(5)), pyInt(14)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_decagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(16), pyLoadLocal(v_value, "value")), pyInt(9))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(16), pyLoadLocal(v_value, "value")), pyInt(9))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(3)), pyInt(8)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_semiprime_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(1))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_semiprime_number の値は 1000000000000 以下で書いてください")}, nil))
				}
				v_rest = pyLoadLocal(v_value, "value")
				v_factors = pyInt(0)
				v_divisor = pyInt(2)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
					t97_code := pyRunLoopBody(func() {
						for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							t99_code := pyRunLoopBody(func() {
								v_factors = pyAugAssign("+", pyLoadLocal(v_factors, "factors"), pyInt(1))
								v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
								if pyTruthy(pyCompareOp(">", pyLoadLocal(v_factors, "factors"), pyInt(2))) {
									panic(pyReturnSignal{value: false})
								}
							})
							if t99_code == 1 {
								break
							}
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
					})
					if t97_code == 1 {
						break
					}
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyInt(1))) {
					v_factors = pyAugAssign("+", pyLoadLocal(v_factors, "factors"), pyInt(1))
				}
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_factors, "factors"), pyInt(2))})
			}
			v_limits = pyDictLiteral("nonagonal_number", pyInt(1000000), "decagonal_number", pyInt(1000000), "square_pyramidal_number", pyInt(1000000), "jacobsthal_number", pyInt(10000), "pell_number", pyInt(10000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t100_cmp := pyInt(0)
				t101_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t100_cmp, t101_cmp) {
					return false
				}
				t102_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t101_cmp, t102_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "nonagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(7), pyLoadLocal(v_value, "value")), pyInt(5))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "decagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(4), pyLoadLocal(v_value, "value")), pyInt(3)))})
			}
			if pyTruthy(pyEq(v_name, "square_pyramidal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyBinOp("+", pyBinOp("*", pyInt(2), pyLoadLocal(v_value, "value")), pyInt(1))), pyInt(6))})
			}
			if pyTruthy(pyEq(v_name, "jacobsthal_number")) {
				t103_unpack := pyUnpack(&pyTuple{items: []any{pyInt(0), pyInt(1)}}, 2)
				v_previous = t103_unpack[0]
				v_current = t103_unpack[1]
				t104_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t106_item, t107_ok := t104_iter.next()
					if !t107_ok {
						break
					}
					v__ = t106_item
					t108_code := pyRunLoopBody(func() {
						t109_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("+", pyLoadLocal(v_current, "current"), pyBinOp("*", pyInt(2), pyLoadLocal(v_previous, "previous")))}}, 2)
						v_previous = t109_unpack[0]
						v_current = t109_unpack[1]
					})
					if t108_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_previous, "previous")})
			}
			t110_unpack := pyUnpack(&pyTuple{items: []any{pyInt(0), pyInt(1)}}, 2)
			v_previous = t110_unpack[0]
			v_current = t110_unpack[1]
			t111_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
			for {
				t113_item, t114_ok := t111_iter.next()
				if !t114_ok {
					break
				}
				v__ = t113_item
				t115_code := pyRunLoopBody(func() {
					t116_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("+", pyBinOp("*", pyInt(2), pyLoadLocal(v_current, "current")), pyLoadLocal(v_previous, "previous"))}}, 2)
					v_previous = t116_unpack[0]
					v_current = t116_unpack[1]
				})
				if t115_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_previous, "previous")})
		})
	}}, "_integer_percent9_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t117_bound := pyBind("_integer_percent9_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t117_bound
		v_name := t117_bound[0]
		v_values := t117_bound[1]
		v_line := t117_bound[2]
		var v__ any = pyUnbound
		var v_current any = pyUnbound
		var v_denominator any = pyUnbound
		var v_divisor any = pyUnbound
		var v_divisor_sum any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_power any = pyUnbound
		var v_power_sum any = pyUnbound
		var v_previous any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_root any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_current
		_ = v_denominator
		_ = v_divisor
		_ = v_divisor_sum
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_power
		_ = v_power_sum
		_ = v_previous
		_ = v_rest
		_ = v_result
		_ = v_root
		_ = v_self
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent10_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "fraction_to_parts_per_million")) {
				v_numerator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_denominator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")), pyInt(1000000))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "ratio_to_parts_per_million")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(1000000))
				} else {
					if pyTruthy(pyEq(v_name, "parts_per_million_to_ratio")) {
						v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(1000000))
					} else {
						if pyTruthy(pyEq(v_name, "percent_to_parts_per_million")) {
							v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(10000))
						} else {
							v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(10000))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_hendecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(72), pyLoadLocal(v_value, "value")), pyInt(49))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(72), pyLoadLocal(v_value, "value")), pyInt(49))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(7)), pyInt(18)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_dodecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value")), pyInt(4))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value")), pyInt(4))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(2)), pyInt(5)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_practical_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_practical_number の値は 1000000000000 以下で書いてください")}, nil))
				}
				v_rest = pyLoadLocal(v_value, "value")
				v_divisor_sum = pyInt(1)
				v_divisor = pyInt(2)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
					t119_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_divisor, "divisor"), pyBinOp("+", pyLoadLocal(v_divisor_sum, "divisor_sum"), pyInt(1)))) {
								panic(pyReturnSignal{value: false})
							}
							v_power_sum = pyInt(1)
							v_power = pyInt(1)
							for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
								t121_code := pyRunLoopBody(func() {
									v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
									v_power = pyAugAssign("*", pyLoadLocal(v_power, "power"), pyLoadLocal(v_divisor, "divisor"))
									v_power_sum = pyAugAssign("+", pyLoadLocal(v_power_sum, "power_sum"), pyLoadLocal(v_power, "power"))
								})
								if t121_code == 1 {
									break
								}
							}
							v_divisor_sum = pyAugAssign("*", pyLoadLocal(v_divisor_sum, "divisor_sum"), pyLoadLocal(v_power_sum, "power_sum"))
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
					})
					if t119_code == 1 {
						break
					}
				}
				if pyTruthy(pyAnd(pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyInt(1)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyBinOp("+", pyLoadLocal(v_divisor_sum, "divisor_sum"), pyInt(1)))
				})) {
					panic(pyReturnSignal{value: false})
				}
				panic(pyReturnSignal{value: true})
			}
			v_limits = pyDictLiteral("hendecagonal_number", pyInt(1000000), "dodecagonal_number", pyInt(1000000), "pentagonal_pyramidal_number", pyInt(1000000), "jacobsthal_lucas_number", pyInt(10000), "pell_lucas_number", pyInt(10000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t122_cmp := pyInt(0)
				t123_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t122_cmp, t123_cmp) {
					return false
				}
				t124_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t123_cmp, t124_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "hendecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(9), pyLoadLocal(v_value, "value")), pyInt(7))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "dodecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value")), pyInt(4)))})
			}
			if pyTruthy(pyEq(v_name, "pentagonal_pyramidal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyLoadLocal(v_value, "value")), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "jacobsthal_lucas_number")) {
				t125_unpack := pyUnpack(&pyTuple{items: []any{pyInt(2), pyInt(1)}}, 2)
				v_previous = t125_unpack[0]
				v_current = t125_unpack[1]
				t126_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t128_item, t129_ok := t126_iter.next()
					if !t129_ok {
						break
					}
					v__ = t128_item
					t130_code := pyRunLoopBody(func() {
						t131_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("+", pyLoadLocal(v_current, "current"), pyBinOp("*", pyInt(2), pyLoadLocal(v_previous, "previous")))}}, 2)
						v_previous = t131_unpack[0]
						v_current = t131_unpack[1]
					})
					if t130_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_previous, "previous")})
			}
			t132_unpack := pyUnpack(&pyTuple{items: []any{pyInt(2), pyInt(2)}}, 2)
			v_previous = t132_unpack[0]
			v_current = t132_unpack[1]
			t133_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
			for {
				t135_item, t136_ok := t133_iter.next()
				if !t136_ok {
					break
				}
				v__ = t135_item
				t137_code := pyRunLoopBody(func() {
					t138_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("+", pyBinOp("*", pyInt(2), pyLoadLocal(v_current, "current")), pyLoadLocal(v_previous, "previous"))}}, 2)
					v_previous = t138_unpack[0]
					v_current = t138_unpack[1]
				})
				if t137_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_previous, "previous")})
		})
	}}, "_integer_percent10_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t139_bound := pyBind("_integer_percent10_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t139_bound
		v_name := t139_bound[0]
		v_values := t139_bound[1]
		v_line := t139_bound[2]
		var v__ any = pyUnbound
		var v_denominator any = pyUnbound
		var v_divisor any = pyUnbound
		var v_factor_digit_sum any = pyUnbound
		var v_factors any = pyUnbound
		var v_first any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_root any = pyUnbound
		var v_second any = pyUnbound
		var v_third any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_denominator
		_ = v_divisor
		_ = v_factor_digit_sum
		_ = v_factors
		_ = v_first
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_rest
		_ = v_result
		_ = v_root
		_ = v_second
		_ = v_self
		_ = v_third
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent11_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "fraction_to_parts_per_billion")) {
				v_numerator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_denominator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")), pyInt(1000000000))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "ratio_to_parts_per_billion")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(1000000000))
				} else {
					if pyTruthy(pyEq(v_name, "parts_per_billion_to_ratio")) {
						v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(1000000000))
					} else {
						if pyTruthy(pyEq(v_name, "percent_to_parts_per_billion")) {
							v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(10000000))
						} else {
							v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(10000000))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_tridecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(88), pyLoadLocal(v_value, "value")), pyInt(81))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(88), pyLoadLocal(v_value, "value")), pyInt(81))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(9)), pyInt(22)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_tetradecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(24), pyLoadLocal(v_value, "value")), pyInt(25))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(24), pyLoadLocal(v_value, "value")), pyInt(25))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(5)), pyInt(12)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_smith_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(4))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_smith_number の値は 1000000000000 以下で書いてください")}, nil))
				}
				v_rest = pyLoadLocal(v_value, "value")
				v_factor_digit_sum = pyInt(0)
				v_factors = pyInt(0)
				v_divisor = pyInt(2)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
					t141_code := pyRunLoopBody(func() {
						for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							t143_code := pyRunLoopBody(func() {
								v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
								v_factors = pyAugAssign("+", pyLoadLocal(v_factors, "factors"), pyInt(1))
								v_factor_digit_sum = pyAugAssign("+", pyLoadLocal(v_factor_digit_sum, "factor_digit_sum"), pyCall(pyBuiltin("sum"), []any{func() any {
									var v_digit any = pyUnbound
									_ = v_digit
									var it0 *pyIter
									innerActive0 := false
									_ = innerActive0
									it0 = pyIterate(pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_divisor, "divisor")}, nil))
									done := false
									var pull func(level int) (any, bool)
									pull = func(level int) (any, bool) {
										switch level {
										case 0:
											for {
												t144_item, t145_ok := it0.next()
												if !t145_ok {
													it0 = nil
													return nil, false
												}
												v_digit = t144_item
												return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digit, "digit")}, nil), true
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
								}()}, nil))
							})
							if t143_code == 1 {
								break
							}
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
					})
					if t141_code == 1 {
						break
					}
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyInt(1))) {
					v_factors = pyAugAssign("+", pyLoadLocal(v_factors, "factors"), pyInt(1))
					v_factor_digit_sum = pyAugAssign("+", pyLoadLocal(v_factor_digit_sum, "factor_digit_sum"), pyCall(pyBuiltin("sum"), []any{func() any {
						var v_digit any = pyUnbound
						_ = v_digit
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_rest, "rest")}, nil))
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
									v_digit = t146_item
									return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digit, "digit")}, nil), true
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
					}()}, nil))
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_factors, "factors"), pyInt(2))) {
					panic(pyReturnSignal{value: false})
				}
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_factor_digit_sum, "factor_digit_sum"), pyCall(pyBuiltin("sum"), []any{func() any {
					var v_digit any = pyUnbound
					_ = v_digit
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_value, "value")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t148_item, t149_ok := it0.next()
								if !t149_ok {
									it0 = nil
									return nil, false
								}
								v_digit = t148_item
								return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digit, "digit")}, nil), true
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
			v_limits = pyDictLiteral("tridecagonal_number", pyInt(1000000), "tetradecagonal_number", pyInt(1000000), "hexagonal_pyramidal_number", pyInt(1000000), "tribonacci_number", pyInt(10000), "padovan_number", pyInt(10000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t150_cmp := pyInt(0)
				t151_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t150_cmp, t151_cmp) {
					return false
				}
				t152_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t151_cmp, t152_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "tridecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(11), pyLoadLocal(v_value, "value")), pyInt(9))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "tetradecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(6), pyLoadLocal(v_value, "value")), pyInt(5)))})
			}
			if pyTruthy(pyEq(v_name, "hexagonal_pyramidal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyBinOp("-", pyBinOp("*", pyInt(4), pyLoadLocal(v_value, "value")), pyInt(1))), pyInt(6))})
			}
			if pyTruthy(pyEq(v_name, "tribonacci_number")) {
				t153_unpack := pyUnpack(&pyTuple{items: []any{pyInt(0), pyInt(0), pyInt(1)}}, 3)
				v_first = t153_unpack[0]
				v_second = t153_unpack[1]
				v_third = t153_unpack[2]
				t154_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t156_item, t157_ok := t154_iter.next()
					if !t157_ok {
						break
					}
					v__ = t156_item
					t158_code := pyRunLoopBody(func() {
						t159_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_second, "second"), pyLoadLocal(v_third, "third"), pyBinOp("+", pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second")), pyLoadLocal(v_third, "third"))}}, 3)
						v_first = t159_unpack[0]
						v_second = t159_unpack[1]
						v_third = t159_unpack[2]
					})
					if t158_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_first, "first")})
			}
			t160_unpack := pyUnpack(&pyTuple{items: []any{pyInt(1), pyInt(1), pyInt(1)}}, 3)
			v_first = t160_unpack[0]
			v_second = t160_unpack[1]
			v_third = t160_unpack[2]
			t161_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
			for {
				t163_item, t164_ok := t161_iter.next()
				if !t164_ok {
					break
				}
				v__ = t163_item
				t165_code := pyRunLoopBody(func() {
					t166_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_second, "second"), pyLoadLocal(v_third, "third"), pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))}}, 3)
					v_first = t166_unpack[0]
					v_second = t166_unpack[1]
					v_third = t166_unpack[2]
				})
				if t165_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_first, "first")})
		})
	}}, "_integer_percent11_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t167_bound := pyBind("_integer_percent11_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t167_bound
		v_name := t167_bound[0]
		v_values := t167_bound[1]
		v_line := t167_bound[2]
		var v__ any = pyUnbound
		var v_current any = pyUnbound
		var v_denominator any = pyUnbound
		var v_first any = pyUnbound
		var v_index any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_previous any = pyUnbound
		var v_result any = pyUnbound
		var v_root any = pyUnbound
		var v_second any = pyUnbound
		var v_seen any = pyUnbound
		var v_third any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_current
		_ = v_denominator
		_ = v_first
		_ = v_index
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_previous
		_ = v_result
		_ = v_root
		_ = v_second
		_ = v_seen
		_ = v_self
		_ = v_third
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "fraction_to_parts_per_trillion")) {
				v_numerator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_denominator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")), pyInt(1000000000000))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "ratio_to_parts_per_trillion")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(1000000000000))
				} else {
					if pyTruthy(pyEq(v_name, "parts_per_trillion_to_ratio")) {
						v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(1000000000000))
					} else {
						if pyTruthy(pyEq(v_name, "percent_to_parts_per_trillion")) {
							v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(10000000000))
						} else {
							v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(10000000000))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_pentadecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(104), pyLoadLocal(v_value, "value")), pyInt(121))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(104), pyLoadLocal(v_value, "value")), pyInt(121))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(11)), pyInt(26)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_hexadecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(112), pyLoadLocal(v_value, "value")), pyInt(144))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(112), pyLoadLocal(v_value, "value")), pyInt(144))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(12)), pyInt(28)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_happy_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				v_seen = pyCall(pyBuiltin("set"), nil, nil)
				v_current = pyLoadLocal(v_value, "value")
				for pyTruthy(pyAnd((!pyEq(pyLoadLocal(v_current, "current"), pyInt(1))), func() any { return (!pyContains(pyLoadLocal(v_seen, "seen"), pyLoadLocal(v_current, "current"))) })) {
					t169_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_seen, "seen"), "add"), []any{pyLoadLocal(v_current, "current")}, nil)
						v_current = pyCall(pyBuiltin("sum"), []any{func() any {
							var v_digit any = pyUnbound
							_ = v_digit
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_current, "current")}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t170_item, t171_ok := it0.next()
										if !t171_ok {
											it0 = nil
											return nil, false
										}
										v_digit = t170_item
										return pyBinOp("*", pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digit, "digit")}, nil), pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digit, "digit")}, nil)), true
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
					if t169_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_current, "current"), pyInt(1))})
			}
			v_limits = pyDictLiteral("pentadecagonal_number", pyInt(1000000), "hexadecagonal_number", pyInt(1000000), "heptagonal_pyramidal_number", pyInt(1000000), "perrin_number", pyInt(10000), "motzkin_number", pyInt(10000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t172_cmp := pyInt(0)
				t173_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t172_cmp, t173_cmp) {
					return false
				}
				t174_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t173_cmp, t174_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "pentadecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(13), pyLoadLocal(v_value, "value")), pyInt(11))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "hexadecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(7), pyLoadLocal(v_value, "value")), pyInt(6)))})
			}
			if pyTruthy(pyEq(v_name, "heptagonal_pyramidal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyBinOp("-", pyBinOp("*", pyInt(5), pyLoadLocal(v_value, "value")), pyInt(2))), pyInt(6))})
			}
			if pyTruthy(pyEq(v_name, "perrin_number")) {
				t175_unpack := pyUnpack(&pyTuple{items: []any{pyInt(3), pyInt(0), pyInt(2)}}, 3)
				v_first = t175_unpack[0]
				v_second = t175_unpack[1]
				v_third = t175_unpack[2]
				t176_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t178_item, t179_ok := t176_iter.next()
					if !t179_ok {
						break
					}
					v__ = t178_item
					t180_code := pyRunLoopBody(func() {
						t181_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_second, "second"), pyLoadLocal(v_third, "third"), pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))}}, 3)
						v_first = t181_unpack[0]
						v_second = t181_unpack[1]
						v_third = t181_unpack[2]
					})
					if t180_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_first, "first")})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
				panic(pyReturnSignal{value: pyInt(1)})
			}
			t182_unpack := pyUnpack(&pyTuple{items: []any{pyInt(1), pyInt(1)}}, 2)
			v_previous = t182_unpack[0]
			v_current = t182_unpack[1]
			t183_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyLoadLocal(v_value, "value")}, nil))
			for {
				t185_item, t186_ok := t183_iter.next()
				if !t186_ok {
					break
				}
				v_index = t185_item
				t187_code := pyRunLoopBody(func() {
					t188_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("//", pyBinOp("+", pyBinOp("*", pyBinOp("+", pyBinOp("*", pyInt(2), pyLoadLocal(v_index, "index")), pyInt(3)), pyLoadLocal(v_current, "current")), pyBinOp("*", pyBinOp("*", pyInt(3), pyLoadLocal(v_index, "index")), pyLoadLocal(v_previous, "previous"))), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(3)))}}, 2)
					v_previous = t188_unpack[0]
					v_current = t188_unpack[1]
				})
				if t187_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_current, "current")})
		})
	}}, "_integer_percent14_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t189_bound := pyBind("_integer_percent14_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t189_bound
		v_name := t189_bound[0]
		v_values := t189_bound[1]
		v_line := t189_bound[2]
		var v_current any = pyUnbound
		var v_denominator any = pyUnbound
		var v_divisor any = pyUnbound
		var v_index any = pyUnbound
		var v_left any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_previous any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_root any = pyUnbound
		var v_sequence any = pyUnbound
		var v_square any = pyUnbound
		var v_value any = pyUnbound
		_ = v_current
		_ = v_denominator
		_ = v_divisor
		_ = v_index
		_ = v_left
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_previous
		_ = v_result
		_ = v_right
		_ = v_root
		_ = v_self
		_ = v_sequence
		_ = v_square
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "fraction_to_parts_per_sextillion")) {
				v_numerator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_denominator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")), pyIntStr("1000000000000000000000"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_parts_per_sextillion", "parts_per_sextillion_to_ratio", "percent_to_parts_per_sextillion", "parts_per_sextillion_to_percent"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "ratio_to_parts_per_sextillion")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyIntStr("1000000000000000000000"))
				} else {
					if pyTruthy(pyEq(v_name, "parts_per_sextillion_to_ratio")) {
						v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyIntStr("1000000000000000000000"))
					} else {
						if pyTruthy(pyEq(v_name, "percent_to_parts_per_sextillion")) {
							v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyIntStr("10000000000000000000"))
						} else {
							v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyIntStr("10000000000000000000"))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_henicosagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(152), pyLoadLocal(v_value, "value")), pyInt(289))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(152), pyLoadLocal(v_value, "value")), pyInt(289))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(17)), pyInt(38)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_docosagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(160), pyLoadLocal(v_value, "value")), pyInt(324))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(160), pyLoadLocal(v_value, "value")), pyInt(324))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(18)), pyInt(40)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_kaprekar_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(1))) {
					panic(pyReturnSignal{value: true})
				}
				v_square = pyBinOp("*", pyLoadLocal(v_value, "value"), pyLoadLocal(v_value, "value"))
				v_divisor = pyInt(10)
				for pyTruthy(pyCompareOp("<=", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_square, "square"))) {
					t191_code := pyRunLoopBody(func() {
						t192_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_square, "square"), pyLoadLocal(v_divisor, "divisor")}, nil), 2)
						v_left = t192_unpack[0]
						v_right = t192_unpack[1]
						if pyTruthy(pyAnd(pyCompareOp(">", pyLoadLocal(v_right, "right"), pyInt(0)), func() any {
							return pyEq(pyBinOp("+", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")), pyLoadLocal(v_value, "value"))
						})) {
							panic(pyReturnSignal{value: true})
						}
						v_divisor = pyAugAssign("*", pyLoadLocal(v_divisor, "divisor"), pyInt(10))
					})
					if t191_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: false})
			}
			v_limits = pyDictLiteral("henicosagonal_number", pyInt(1000000), "docosagonal_number", pyInt(1000000), "decagonal_pyramidal_number", pyInt(1000000), "derangement_number", pyInt(10000), "euler_up_down_number", pyInt(1000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t193_cmp := pyInt(0)
				t194_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t193_cmp, t194_cmp) {
					return false
				}
				t195_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t194_cmp, t195_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "henicosagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(19), pyLoadLocal(v_value, "value")), pyInt(17))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "docosagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(10), pyLoadLocal(v_value, "value")), pyInt(9)))})
			}
			if pyTruthy(pyEq(v_name, "decagonal_pyramidal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyBinOp("-", pyBinOp("*", pyInt(8), pyLoadLocal(v_value, "value")), pyInt(5))), pyInt(6))})
			}
			if pyTruthy(pyEq(v_name, "derangement_number")) {
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: pyInt(1)})
				}
				t196_unpack := pyUnpack(&pyTuple{items: []any{pyInt(1), pyInt(0)}}, 2)
				v_previous = t196_unpack[0]
				v_current = t196_unpack[1]
				t197_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(2), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
				for {
					t199_item, t200_ok := t197_iter.next()
					if !t200_ok {
						break
					}
					v_index = t199_item
					t201_code := pyRunLoopBody(func() {
						t202_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_current, "current"), pyBinOp("*", pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1)), pyBinOp("+", pyLoadLocal(v_current, "current"), pyLoadLocal(v_previous, "previous")))}}, 2)
						v_previous = t202_unpack[0]
						v_current = t202_unpack[1]
					})
					if t201_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_current, "current")})
			}
			v_sequence = &pyList{items: []any{pyInt(1)}}
			t203_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
			for {
				t205_item, t206_ok := t203_iter.next()
				if !t206_ok {
					break
				}
				v_index = t205_item
				t207_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(pyLoadLocal(v_sequence, "sequence"), "append"), []any{pyCall(pyBuiltin("sum"), []any{func() any {
						var v_step any = pyUnbound
						_ = v_step
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyLoadLocal(v_index, "index"), pyInt(2)}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t208_item, t209_ok := it0.next()
									if !t209_ok {
										it0 = nil
										return nil, false
									}
									v_step = t208_item
									return pyBinOp("*", pyBinOp("*", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "comb"), []any{pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1)), pyLoadLocal(v_step, "step")}, nil), pySubscript(pyLoadLocal(v_sequence, "sequence"), pyLoadLocal(v_step, "step"))), pySubscript(pyLoadLocal(v_sequence, "sequence"), pyBinOp("-", pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1)), pyLoadLocal(v_step, "step")))), true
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
					}()}, nil)}, nil)
				})
				if t207_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_sequence, "sequence"), pyLoadLocal(v_value, "value"))})
		})
	}}, "_integer_percent13_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t210_bound := pyBind("_integer_percent13_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t210_bound
		v_name := t210_bound[0]
		v_values := t210_bound[1]
		v_line := t210_bound[2]
		var v_denominator any = pyUnbound
		var v_divisor any = pyUnbound
		var v_first any = pyUnbound
		var v_index any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_partitions any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_root any = pyUnbound
		var v_second any = pyUnbound
		var v_sequence any = pyUnbound
		var v_sign any = pyUnbound
		var v_step any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		_ = v_denominator
		_ = v_divisor
		_ = v_first
		_ = v_index
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_partitions
		_ = v_rest
		_ = v_result
		_ = v_root
		_ = v_second
		_ = v_self
		_ = v_sequence
		_ = v_sign
		_ = v_step
		_ = v_total
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "fraction_to_parts_per_quintillion")) {
				v_numerator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_denominator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")), pyInt(1000000000000000000))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_parts_per_quintillion", "parts_per_quintillion_to_ratio", "percent_to_parts_per_quintillion", "parts_per_quintillion_to_percent"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "ratio_to_parts_per_quintillion")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(1000000000000000000))
				} else {
					if pyTruthy(pyEq(v_name, "parts_per_quintillion_to_ratio")) {
						v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(1000000000000000000))
					} else {
						if pyTruthy(pyEq(v_name, "percent_to_parts_per_quintillion")) {
							v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(10000000000000000))
						} else {
							v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(10000000000000000))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_nonadecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(136), pyLoadLocal(v_value, "value")), pyInt(225))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(136), pyLoadLocal(v_value, "value")), pyInt(225))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(15)), pyInt(34)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_icosagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(144), pyLoadLocal(v_value, "value")), pyInt(256))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(144), pyLoadLocal(v_value, "value")), pyInt(256))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(16)), pyInt(36)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_powerful_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_powerful_number の値は 1000000000000 以下で書いてください")}, nil))
				}
				v_rest = pyLoadLocal(v_value, "value")
				v_divisor = pyInt(2)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
					t212_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
							if pyTruthy((!pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0)))) {
								panic(pyReturnSignal{value: false})
							}
							for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
								t214_code := pyRunLoopBody(func() {
									v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
								})
								if t214_code == 1 {
									break
								}
							}
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
					})
					if t212_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_rest, "rest"), pyInt(1))})
			}
			v_limits = pyDictLiteral("nonadecagonal_number", pyInt(1000000), "icosagonal_number", pyInt(1000000), "nonagonal_pyramidal_number", pyInt(1000000), "hofstadter_q_number", pyInt(10000), "integer_partition_number", pyInt(10000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t215_cmp := pyInt(0)
				t216_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t215_cmp, t216_cmp) {
					return false
				}
				t217_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t216_cmp, t217_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "nonadecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(17), pyLoadLocal(v_value, "value")), pyInt(15))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "icosagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(9), pyLoadLocal(v_value, "value")), pyInt(8)))})
			}
			if pyTruthy(pyEq(v_name, "nonagonal_pyramidal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyBinOp("-", pyBinOp("*", pyInt(7), pyLoadLocal(v_value, "value")), pyInt(4))), pyInt(6))})
			}
			if pyTruthy(pyEq(v_name, "hofstadter_q_number")) {
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				v_sequence = &pyList{items: []any{pyInt(0), pyInt(1), pyInt(1)}}
				t218_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
				for {
					t220_item, t221_ok := t218_iter.next()
					if !t221_ok {
						break
					}
					v_index = t220_item
					t222_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_sequence, "sequence"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_sequence, "sequence"), pyBinOp("-", pyLoadLocal(v_index, "index"), pySubscript(pyLoadLocal(v_sequence, "sequence"), pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(1))))), pySubscript(pyLoadLocal(v_sequence, "sequence"), pyBinOp("-", pyLoadLocal(v_index, "index"), pySubscript(pyLoadLocal(v_sequence, "sequence"), pyBinOp("-", pyLoadLocal(v_index, "index"), pyInt(2))))))}, nil)
					})
					if t222_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_sequence, "sequence"), pyLoadLocal(v_value, "value"))})
			}
			v_partitions = pyBinOp("*", &pyList{items: []any{pyInt(0)}}, pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1)))
			pySetItem(pyLoadLocal(v_partitions, "partitions"), pyInt(0), pyInt(1))
			t223_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
			for {
				t225_item, t226_ok := t223_iter.next()
				if !t226_ok {
					break
				}
				v_total = t225_item
				t227_code := pyRunLoopBody(func() {
					v_result = pyInt(0)
					v_step = pyInt(1)
					for pyTruthy(true) {
						t229_code := pyRunLoopBody(func() {
							v_first = pyBinOp("//", pyBinOp("*", pyLoadLocal(v_step, "step"), pyBinOp("-", pyBinOp("*", pyInt(3), pyLoadLocal(v_step, "step")), pyInt(1))), pyInt(2))
							v_second = pyBinOp("//", pyBinOp("*", pyLoadLocal(v_step, "step"), pyBinOp("+", pyBinOp("*", pyInt(3), pyLoadLocal(v_step, "step")), pyInt(1))), pyInt(2))
							if pyTruthy(pyAnd(pyCompareOp(">", pyLoadLocal(v_first, "first"), pyLoadLocal(v_total, "total")), func() any { return pyCompareOp(">", pyLoadLocal(v_second, "second"), pyLoadLocal(v_total, "total")) })) {
								panic(pyBreakSignal{})
							}
							v_sign = pyCond(pyTruthy(pyBinOp("%", pyLoadLocal(v_step, "step"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyUnary("-", pyInt(1)) })
							if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_first, "first"), pyLoadLocal(v_total, "total"))) {
								v_result = pyAugAssign("+", pyLoadLocal(v_result, "result"), pyBinOp("*", pyLoadLocal(v_sign, "sign"), pySubscript(pyLoadLocal(v_partitions, "partitions"), pyBinOp("-", pyLoadLocal(v_total, "total"), pyLoadLocal(v_first, "first")))))
							}
							if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_second, "second"), pyLoadLocal(v_total, "total"))) {
								v_result = pyAugAssign("+", pyLoadLocal(v_result, "result"), pyBinOp("*", pyLoadLocal(v_sign, "sign"), pySubscript(pyLoadLocal(v_partitions, "partitions"), pyBinOp("-", pyLoadLocal(v_total, "total"), pyLoadLocal(v_second, "second")))))
							}
							v_step = pyAugAssign("+", pyLoadLocal(v_step, "step"), pyInt(1))
						})
						if t229_code == 1 {
							break
						}
					}
					pySetItem(pyLoadLocal(v_partitions, "partitions"), pyLoadLocal(v_total, "total"), pyLoadLocal(v_result, "result"))
				})
				if t227_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_partitions, "partitions"), pyLoadLocal(v_value, "value"))})
		})
	}}, "_integer_percent12_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t230_bound := pyBind("_integer_percent12_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t230_bound
		v_name := t230_bound[0]
		v_values := t230_bound[1]
		v_line := t230_bound[2]
		var v__ any = pyUnbound
		var v_candidate any = pyUnbound
		var v_current any = pyUnbound
		var v_denominator any = pyUnbound
		var v_first any = pyUnbound
		var v_limit any = pyUnbound
		var v_limits any = pyUnbound
		var v_numerator any = pyUnbound
		var v_result any = pyUnbound
		var v_root any = pyUnbound
		var v_second any = pyUnbound
		var v_seen any = pyUnbound
		var v_step any = pyUnbound
		var v_third any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_candidate
		_ = v_current
		_ = v_denominator
		_ = v_first
		_ = v_limit
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_result
		_ = v_root
		_ = v_second
		_ = v_seen
		_ = v_self
		_ = v_step
		_ = v_third
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "fraction_to_parts_per_quadrillion")) {
				v_numerator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_denominator = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の分母に 0 は渡せません")}, nil))
				}
				v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")), pyInt(1000000000000000))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ratio_to_parts_per_quadrillion", "parts_per_quadrillion_to_ratio", "percent_to_parts_per_quadrillion", "parts_per_quadrillion_to_percent"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "ratio_to_parts_per_quadrillion")) {
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(1000000000000000))
				} else {
					if pyTruthy(pyEq(v_name, "parts_per_quadrillion_to_ratio")) {
						v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(1000000000000000))
					} else {
						if pyTruthy(pyEq(v_name, "percent_to_parts_per_quadrillion")) {
							v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(10000000000000))
						} else {
							v_result = pyBinOp("/", pyLoadLocal(v_value, "value"), pyInt(10000000000000))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_heptadecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(120), pyLoadLocal(v_value, "value")), pyInt(169))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(120), pyLoadLocal(v_value, "value")), pyInt(169))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(13)), pyInt(30)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_octadecagonal_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: true})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(128), pyLoadLocal(v_value, "value")), pyInt(196))}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(128), pyLoadLocal(v_value, "value")), pyInt(196))), func() any {
					return pyEq(pyBinOp("%", pyBinOp("+", pyLoadLocal(v_root, "root"), pyInt(14)), pyInt(32)), pyInt(0))
				})})
			}
			if pyTruthy(pyEq(v_name, "is_composite_number")) {
				panic(pyReturnSignal{value: pyAnd(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(1)), func() any {
					return (!pyTruthy(pyCall(pyAttr(v_self, "_is_prime"), []any{pyLoadLocal(v_value, "value")}, nil)))
				})})
			}
			v_limits = pyDictLiteral("heptadecagonal_number", pyInt(1000000), "octadecagonal_number", pyInt(1000000), "octagonal_pyramidal_number", pyInt(1000000), "narayana_number", pyInt(10000), "recaman_number", pyInt(10000))
			v_limit = pySubscript(pyLoadLocal(v_limits, "limits"), v_name)
			if pyTruthy((!pyTruthy(func() bool {
				t231_cmp := pyInt(0)
				t232_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t231_cmp, t232_cmp) {
					return false
				}
				t233_cmp := pyLoadLocal(v_limit, "limit")
				if !pyCompareOp("<=", t232_cmp, t233_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までで書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "heptadecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(15), pyLoadLocal(v_value, "value")), pyInt(13))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "octadecagonal_number")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyInt(8), pyLoadLocal(v_value, "value")), pyInt(7)))})
			}
			if pyTruthy(pyEq(v_name, "octagonal_pyramidal_number")) {
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyBinOp("-", pyBinOp("*", pyInt(2), pyLoadLocal(v_value, "value")), pyInt(1))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "narayana_number")) {
				t234_unpack := pyUnpack(&pyTuple{items: []any{pyInt(1), pyInt(1), pyInt(1)}}, 3)
				v_first = t234_unpack[0]
				v_second = t234_unpack[1]
				v_third = t234_unpack[2]
				t235_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_value, "value")}, nil))
				for {
					t237_item, t238_ok := t235_iter.next()
					if !t238_ok {
						break
					}
					v__ = t237_item
					t239_code := pyRunLoopBody(func() {
						t240_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_second, "second"), pyLoadLocal(v_third, "third"), pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_third, "third"))}}, 3)
						v_first = t240_unpack[0]
						v_second = t240_unpack[1]
						v_third = t240_unpack[2]
					})
					if t239_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_first, "first")})
			}
			v_current = pyInt(0)
			v_seen = pySetLiteral(pyInt(0))
			t241_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))}, nil))
			for {
				t243_item, t244_ok := t241_iter.next()
				if !t244_ok {
					break
				}
				v_step = t243_item
				t245_code := pyRunLoopBody(func() {
					v_candidate = pyBinOp("-", pyLoadLocal(v_current, "current"), pyLoadLocal(v_step, "step"))
					if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_candidate, "candidate"), pyInt(0)), func() any { return pyContains(pyLoadLocal(v_seen, "seen"), pyLoadLocal(v_candidate, "candidate")) })) {
						v_candidate = pyBinOp("+", pyLoadLocal(v_current, "current"), pyLoadLocal(v_step, "step"))
					}
					v_current = pyLoadLocal(v_candidate, "candidate")
					_ = pyCall(pyAttr(pyLoadLocal(v_seen, "seen"), "add"), []any{pyLoadLocal(v_current, "current")}, nil)
				})
				if t245_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_current, "current")})
		})
	}}, "_divisor_sum": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t246_bound := pyBind("_divisor_sum", []string{"target"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t246_bound
		v_target := t246_bound[0]
		var v_divisor any = pyUnbound
		var v_total any = pyUnbound
		_ = v_divisor
		_ = v_target
		_ = v_total
		return pyRunFunc(func() {
			v_total = pyInt(0)
			v_divisor = pyInt(1)
			for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), v_target)) {
				t248_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(pyBinOp("%", v_target, pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_divisor, "divisor"))
						if pyTruthy((!pyEq(pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), v_target))) {
							v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyBinOp("//", v_target, pyLoadLocal(v_divisor, "divisor")))
						}
					}
					v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyInt(1))
				})
				if t248_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_total, "total")})
		})
	}}, "_require_base": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t249_bound := pyBind("_require_base", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t249_bound
		v_value := t249_bound[0]
		v_line := t249_bound[1]
		v_name := t249_bound[2]
		var v_base any = pyUnbound
		_ = v_base
		_ = v_line
		_ = v_name
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_base = pyCall(pyAttr(v_self, "_require_integer"), []any{v_value, v_line, v_name, "進数"}, nil)
			if pyTruthy((!pyTruthy(func() bool {
				t250_cmp := pyInt(2)
				t251_cmp := pyLoadLocal(v_base, "base")
				if !pyCompareOp("<=", t250_cmp, t251_cmp) {
					return false
				}
				t252_cmp := pyInt(36)
				if !pyCompareOp("<=", t251_cmp, t252_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の進数は 2 から 36 までで書いてください")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_base, "base")})
		})
	}}, "_digits_in_base": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t253_bound := pyBind("_digits_in_base", []string{"value", "base"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t253_bound
		v_value := t253_bound[0]
		v_base := t253_bound[1]
		var v_digits any = pyUnbound
		_ = v_base
		_ = v_digits
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_value, pyInt(0))) {
				panic(pyReturnSignal{value: &pyList{items: []any{pyInt(0)}}})
			}
			v_digits = &pyList{items: []any{}}
			for pyTruthy(pyCompareOp(">", v_value, pyInt(0))) {
				t255_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(pyLoadLocal(v_digits, "digits"), "append"), []any{pyBinOp("%", v_value, v_base)}, nil)
					v_value = pyAugAssign("//", v_value, v_base)
				})
				if t255_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_digits, "digits"), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))})})
		})
	}}, "_from_base_text": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t256_bound := pyBind("_from_base_text", []string{"text", "base", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t256_bound
		v_text := t256_bound[0]
		v_base := t256_bound[1]
		v_line := t256_bound[2]
		var v_body any = pyUnbound
		var v_character any = pyUnbound
		var v_digit any = pyUnbound
		var v_result any = pyUnbound
		_ = v_base
		_ = v_body
		_ = v_character
		_ = v_digit
		_ = v_line
		_ = v_result
		_ = v_text
		return pyRunFunc(func() {
			v_body = pyCond(pyTruthy(pyContains(&pyTuple{items: []any{"+", "-"}}, pySubscript(v_text, &pySlice{start: nil, stop: pyInt(1), step: nil}))), func() any { return pySubscript(v_text, &pySlice{start: pyInt(1), stop: nil, step: nil}) }, func() any { return v_text })
			if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_body, "body"))), func() any {
				return pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_body, "body")}, nil), pyInt(10000))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_base の文字列は 1 文字から 10000 文字までの数字・英字で書いてください")}, nil))
			}
			v_result = pyInt(0)
			t257_iter := pyIterate(pyLoadLocal(v_body, "body"))
			for {
				t259_item, t260_ok := t257_iter.next()
				if !t260_ok {
					break
				}
				v_character = t259_item
				t261_code := pyRunLoopBody(func() {
					if pyTruthy(func() bool {
						t262_cmp := "0"
						t263_cmp := pyLoadLocal(v_character, "character")
						if !pyCompareOp("<=", t262_cmp, t263_cmp) {
							return false
						}
						t264_cmp := "9"
						if !pyCompareOp("<=", t263_cmp, t264_cmp) {
							return false
						}
						return true
					}()) {
						v_digit = pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_character, "character")}, nil), pyCall(pyBuiltin("ord"), []any{"0"}, nil))
					} else {
						if pyTruthy(func() bool {
							t265_cmp := "a"
							t266_cmp := pyLoadLocal(v_character, "character")
							if !pyCompareOp("<=", t265_cmp, t266_cmp) {
								return false
							}
							t267_cmp := "z"
							if !pyCompareOp("<=", t266_cmp, t267_cmp) {
								return false
							}
							return true
						}()) {
							v_digit = pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_character, "character")}, nil), pyCall(pyBuiltin("ord"), []any{"a"}, nil)), pyInt(10))
						} else {
							if pyTruthy(func() bool {
								t268_cmp := "A"
								t269_cmp := pyLoadLocal(v_character, "character")
								if !pyCompareOp("<=", t268_cmp, t269_cmp) {
									return false
								}
								t270_cmp := "Z"
								if !pyCompareOp("<=", t269_cmp, t270_cmp) {
									return false
								}
								return true
							}()) {
								v_digit = pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_character, "character")}, nil), pyCall(pyBuiltin("ord"), []any{"A"}, nil)), pyInt(10))
							} else {
								v_digit = v_base
							}
						}
					}
					if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_digit, "digit"), v_base)) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_base の文字列に ", pyFStrValue(v_base, 0, ""), " 進数で使えない文字があります")}, nil))
					}
					v_result = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_result, "result"), v_base), pyLoadLocal(v_digit, "digit"))
				})
				if t261_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pySubscript(v_text, &pySlice{start: nil, stop: pyInt(1), step: nil}), "-")), func() any { return pyUnary("-", pyLoadLocal(v_result, "result")) }, func() any { return pyLoadLocal(v_result, "result") })})
		})
	}}, "_prime_count": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t271_bound := pyBind("_prime_count", []string{"limit"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t271_bound
		v_limit := t271_bound[0]
		var v_candidate any = pyUnbound
		var v_sieve any = pyUnbound
		var v_start any = pyUnbound
		var v_step any = pyUnbound
		_ = v_candidate
		_ = v_limit
		_ = v_sieve
		_ = v_start
		_ = v_step
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", v_limit, pyInt(2))) {
				panic(pyReturnSignal{value: pyInt(0)})
			}
			v_sieve = pyBinOp("*", pyCall(pyBuiltin("bytearray"), []any{[]byte("\x01")}, nil), pyBinOp("+", v_limit, pyInt(1)))
			pySetItem(pyLoadLocal(v_sieve, "sieve"), &pySlice{start: pyInt(0), stop: pyInt(2), step: nil}, []byte("\x00\x00"))
			t272_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(2), pyBinOp("+", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isqrt"), []any{v_limit}, nil), pyInt(1))}, nil))
			for {
				t274_item, t275_ok := t272_iter.next()
				if !t275_ok {
					break
				}
				v_candidate = t274_item
				t276_code := pyRunLoopBody(func() {
					if pyTruthy(pySubscript(pyLoadLocal(v_sieve, "sieve"), pyLoadLocal(v_candidate, "candidate"))) {
						v_step = pyLoadLocal(v_candidate, "candidate")
						v_start = pyBinOp("*", pyLoadLocal(v_candidate, "candidate"), pyLoadLocal(v_candidate, "candidate"))
						pySetItem(pyLoadLocal(v_sieve, "sieve"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", v_limit, pyInt(1)), step: pyLoadLocal(v_step, "step")}, pyBinOp("*", []byte("\x00"), pyBinOp("+", pyBinOp("//", pyBinOp("-", v_limit, pyLoadLocal(v_start, "start")), pyLoadLocal(v_step, "step")), pyInt(1))))
					}
				})
				if t276_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{pyLoadLocal(v_sieve, "sieve")}, nil)})
		})
	}}, "_integer_cbrt": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t277_bound := pyBind("_integer_cbrt", []string{"value"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t277_bound
		v_value := t277_bound[0]
		var v_next_root any = pyUnbound
		var v_root any = pyUnbound
		_ = v_next_root
		_ = v_root
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_value, pyInt(0))) {
				panic(pyReturnSignal{value: pyInt(0)})
			}
			v_root = pyBinOp("<<", pyInt(1), pyBinOp("//", pyBinOp("+", pyCall(pyAttr(v_value, "bit_length"), nil, nil), pyInt(2)), pyInt(3)))
			for pyTruthy(true) {
				t279_code := pyRunLoopBody(func() {
					v_next_root = pyBinOp("//", pyBinOp("+", pyBinOp("*", pyInt(2), pyLoadLocal(v_root, "root")), pyBinOp("//", v_value, pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")))), pyInt(3))
					if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_next_root, "next_root"), pyLoadLocal(v_root, "root"))) {
						panic(pyReturnSignal{value: pyLoadLocal(v_root, "root")})
					}
					v_root = pyLoadLocal(v_next_root, "next_root")
				})
				if t279_code == 1 {
					break
				}
			}
		})
	}}, "_is_prime": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t280_bound := pyBind("_is_prime", []string{"value"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t280_bound
		v_value := t280_bound[0]
		var v__ any = pyUnbound
		var v_base any = pyUnbound
		var v_odd_part any = pyUnbound
		var v_prime any = pyUnbound
		var v_result any = pyUnbound
		var v_shifts any = pyUnbound
		var v_small_primes any = pyUnbound
		_ = v__
		_ = v_base
		_ = v_odd_part
		_ = v_prime
		_ = v_result
		_ = v_shifts
		_ = v_small_primes
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", v_value, pyInt(2))) {
				panic(pyReturnSignal{value: false})
			}
			v_small_primes = &pyTuple{items: []any{pyInt(2), pyInt(3), pyInt(5), pyInt(7), pyInt(11), pyInt(13), pyInt(17), pyInt(19), pyInt(23), pyInt(29), pyInt(31), pyInt(37)}}
			t281_iter := pyIterate(pyLoadLocal(v_small_primes, "small_primes"))
			for {
				t283_item, t284_ok := t281_iter.next()
				if !t284_ok {
					break
				}
				v_prime = t283_item
				t285_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(pyBinOp("%", v_value, pyLoadLocal(v_prime, "prime")), pyInt(0))) {
						panic(pyReturnSignal{value: pyEq(v_value, pyLoadLocal(v_prime, "prime"))})
					}
				})
				if t285_code == 1 {
					break
				}
			}
			v_odd_part = pyBinOp("-", v_value, pyInt(1))
			v_shifts = pyInt(0)
			for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_odd_part, "odd_part"), pyInt(2)), pyInt(0))) {
				t287_code := pyRunLoopBody(func() {
					v_odd_part = pyAugAssign("//", pyLoadLocal(v_odd_part, "odd_part"), pyInt(2))
					v_shifts = pyAugAssign("+", pyLoadLocal(v_shifts, "shifts"), pyInt(1))
				})
				if t287_code == 1 {
					break
				}
			}
			t288_iter := pyIterate(&pyTuple{items: []any{pyInt(2), pyInt(325), pyInt(9375), pyInt(28178), pyInt(450775), pyInt(9780504), pyInt(1795265022)}})
			for {
				t290_item, t291_ok := t288_iter.next()
				if !t291_ok {
					break
				}
				v_base = t290_item
				t292_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_base, "base"), v_value), pyInt(0))) {
						panic(pyContinueSignal{})
					}
					v_result = pyCall(pyBuiltin("pow"), []any{pyLoadLocal(v_base, "base"), pyLoadLocal(v_odd_part, "odd_part"), v_value}, nil)
					if pyTruthy(pyContains(&pyTuple{items: []any{pyInt(1), pyBinOp("-", v_value, pyInt(1))}}, pyLoadLocal(v_result, "result"))) {
						panic(pyContinueSignal{})
					}
					t293_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyLoadLocal(v_shifts, "shifts"), pyInt(1))}, nil))
					t294_broke := false
					for {
						t295_item, t296_ok := t293_iter.next()
						if !t296_ok {
							break
						}
						v__ = t295_item
						t297_code := pyRunLoopBody(func() {
							v_result = pyBinOp("%", pyBinOp("*", pyLoadLocal(v_result, "result"), pyLoadLocal(v_result, "result")), v_value)
							if pyTruthy(pyEq(pyLoadLocal(v_result, "result"), pyBinOp("-", v_value, pyInt(1)))) {
								panic(pyBreakSignal{})
							}
						})
						if t297_code == 1 {
							t294_broke = true
							break
						}
					}
					if !t294_broke {
						panic(pyReturnSignal{value: false})
					}
				})
				if t292_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: true})
		})
	}}, "_math_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t298_bound := pyBind("_math_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t298_bound
		v_name := t298_bound[0]
		v_values := t298_bound[1]
		v_line := t298_bound[2]
		var v_functions any = pyUnbound
		var v_numbers any = pyUnbound
		var v_result any = pyUnbound
		_ = v_functions
		_ = v_line
		_ = v_name
		_ = v_numbers
		_ = v_result
		_ = v_self
		_ = v_values
		return pyRunFunc(func() {
			v_numbers = func() any {
				var v_value any = pyUnbound
				_ = v_value
				var items []any
				t299_iter := pyIterate(v_values)
				for {
					t300_item, t301_ok := t299_iter.next()
					if !t301_ok {
						break
					}
					v_value = t300_item
					items = append(items, pyCall(pyAttr(v_self, "_finite_number"), []any{pyLoadLocal(v_value, "value"), v_line, v_name}, nil))
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyAnd(pyContains(&pyTuple{items: []any{"asin", "acos"}}, v_name), func() any {
				return (!pyTruthy(func() bool {
					t302_cmp := pyUnary("-", pyInt(1))
					t303_cmp := pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(0))
					if !pyCompareOp("<=", t302_cmp, t303_cmp) {
						return false
					}
					t304_cmp := pyInt(1)
					if !pyCompareOp("<=", t303_cmp, t304_cmp) {
						return false
					}
					return true
				}()))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは -1 から 1 までです")}, nil))
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"log", "log10", "log2"}}, v_name)) {
				if pyTruthy(pyCompareOp("<=", pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(0)), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは正の数だけです")}, nil))
				}
				if pyTruthy(pyAnd(pyEq(v_name, "log"), func() any {
					return pyAnd(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_numbers, "numbers")}, nil), pyInt(2)), func() any {
						return pyOr(pyCompareOp("<=", pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(1)), pyInt(0)), func() any { return pyEq(pySubscript(pyLoadLocal(v_numbers, "numbers"), pyInt(1)), pyInt(1)) })
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": log の底は 1 でない正の数で書いてください")}, nil))
				}
			}
			v_functions = pyDictLiteral("sin", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "sin"), "cos", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "cos"), "tan", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "tan"), "asin", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "asin"), "acos", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "acos"), "atan", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "atan"), "atan2", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "atan2"), "hypot", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "hypot"), "degrees", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "degrees"), "radians", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "radians"), "exp", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "exp"), "log", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "log"), "log10", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "log10"), "log2", pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "log2"))
			func() {
				defer func() {
					t306_exc := recover()
					if t306_exc == nil {
						return
					}
					if pyExcMatches(t306_exc, &pyTuple{items: []any{pyBuiltin("OverflowError"), pyBuiltin("ValueError")}}) {
						pyCurrentExc = append(pyCurrentExc, t306_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t306_exc)
				}()
				v_result = pyCall(pySubscript(pyLoadLocal(v_functions, "functions"), v_name), pyArgList(pyStarArg(pyLoadLocal(v_numbers, "numbers"))), nil)
			}()
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_finite_number": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t307_bound := pyBind("_finite_number", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t307_bound
		v_value := t307_bound[0]
		v_line := t307_bound[1]
		v_name := t307_bound[2]
		var v_number any = pyUnbound
		var v_result any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_result
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_number = pyCall(pyAttr(v_self, "_require_number"), []any{v_value, v_line, v_name}, nil)
			func() {
				defer func() {
					t309_exc := recover()
					if t309_exc == nil {
						return
					}
					if pyExcMatches(t309_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t309_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
						return
					}
					panic(t309_exc)
				}()
				v_result = pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_number, "number")}, nil)
			}()
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_power": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t310_bound := pyBind("_power", []string{"base", "exponent", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t310_bound
		v_base := t310_bound[0]
		v_exponent := t310_bound[1]
		v_line := t310_bound[2]
		var v_result any = pyUnbound
		_ = v_base
		_ = v_exponent
		_ = v_line
		_ = v_result
		return pyRunFunc(func() {
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_base, pyBuiltin("int")}, nil), func() any {
				return pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_exponent, pyBuiltin("int")}, nil), func() any { return pyCompareOp(">=", v_exponent, pyInt(0)) })
			})) {
				if pyTruthy(pyAnd(pyCompareOp(">", pyCall(pyBuiltin("abs"), []any{v_base}, nil), pyInt(1)), func() any {
					return pyCompareOp(">", pyBinOp("*", v_exponent, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "log10"), []any{pyCall(pyBuiltin("abs"), []any{v_base}, nil)}, nil)), pyInt(10000))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("**", v_base, v_exponent)})
			}
			if pyTruthy(pyAnd(pyEq(v_base, pyInt(0)), func() any { return pyCompareOp("<", v_exponent, pyInt(0)) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 0 を負の数で累乗することはできません")}, nil))
			}
			if pyTruthy(pyAnd(pyCompareOp("<", v_base, pyInt(0)), func() any {
				return (!pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_exponent, pyBuiltin("int")}, nil), func() any { return pyCall(pyAttr(v_exponent, "is_integer"), nil, nil) })))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 負の数を小数で累乗することはできません")}, nil))
			}
			func() {
				defer func() {
					t312_exc := recover()
					if t312_exc == nil {
						return
					}
					if pyExcMatches(t312_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t312_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t312_exc)
				}()
				v_result = pyBinOp("**", pyCall(pyBuiltin("float"), []any{v_base}, nil), pyCall(pyBuiltin("float"), []any{v_exponent}, nil))
			}()
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_expansion_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_random_below": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t313_bound := pyBind("_random_below", []string{"count"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t313_bound
		v_count := t313_bound[0]
		var v__ any = pyUnbound
		var v_bits any = pyUnbound
		var v_limit any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_bits
		_ = v_count
		_ = v_limit
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_count, pyInt(1))) {
				_ = pyCall(pyAttr(v_self, "_next_random"), nil, nil)
				panic(pyReturnSignal{value: pyInt(0)})
			}
			if pyTruthy(pyCompareOp(">", v_count, pyBinOp("<<", pyInt(1), pyInt(64)))) {
				v_bits = pyCall(pyAttr(v_count, "bit_length"), nil, nil)
				for pyTruthy(true) {
					t315_code := pyRunLoopBody(func() {
						v_value = pyInt(0)
						t316_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("//", pyBinOp("+", pyLoadLocal(v_bits, "bits"), pyInt(63)), pyInt(64))}, nil))
						for {
							t318_item, t319_ok := t316_iter.next()
							if !t319_ok {
								break
							}
							v__ = t318_item
							t320_code := pyRunLoopBody(func() {
								v_value = pyBinOp("|", pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(64)), pyCall(pyAttr(v_self, "_next_random"), nil, nil))
							})
							if t320_code == 1 {
								break
							}
						}
						v_value = pyAugAssign(">>", pyLoadLocal(v_value, "value"), pyBinOp("-", pyBinOp("*", pyBinOp("//", pyBinOp("+", pyLoadLocal(v_bits, "bits"), pyInt(63)), pyInt(64)), pyInt(64)), pyLoadLocal(v_bits, "bits")))
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), v_count)) {
							panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
						}
					})
					if t315_code == 1 {
						break
					}
				}
			}
			v_limit = pyBinOp("-", pyBinOp("<<", pyInt(1), pyInt(64)), pyBinOp("%", pyBinOp("<<", pyInt(1), pyInt(64)), v_count))
			for pyTruthy(true) {
				t322_code := pyRunLoopBody(func() {
					v_value = pyCall(pyAttr(v_self, "_next_random"), nil, nil)
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyLoadLocal(v_limit, "limit"))) {
						panic(pyReturnSignal{value: pyBinOp("%", pyLoadLocal(v_value, "value"), v_count)})
					}
				})
				if t322_code == 1 {
					break
				}
			}
		})
	}}, "_next_random": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t323_bound := pyBind("_next_random", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t323_bound
		var v_value any = pyUnbound
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			pySetAttr(v_self, "_random_state", pyBinOp("&", pyBinOp("+", pyAttr(v_self, "_random_state"), pyIntStr("11400714819323198485")), pyLoadGlobal(asl__evaluator_numeric_expansion__MASK64, "_MASK64")))
			v_value = pyAttr(v_self, "_random_state")
			v_value = pyBinOp("&", pyBinOp("*", pyBinOp("^", pyLoadLocal(v_value, "value"), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(30))), pyIntStr("13787848793156543929")), pyLoadGlobal(asl__evaluator_numeric_expansion__MASK64, "_MASK64"))
			v_value = pyBinOp("&", pyBinOp("*", pyBinOp("^", pyLoadLocal(v_value, "value"), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(27))), pyIntStr("10723151780598845931")), pyLoadGlobal(asl__evaluator_numeric_expansion__MASK64, "_MASK64"))
			panic(pyReturnSignal{value: pyBinOp("^", pyLoadLocal(v_value, "value"), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(31)))})
		})
	}}}, t1_classVars)
	asl__evaluator_numeric_expansion__NumericExpansionMixin = t324_class
}
