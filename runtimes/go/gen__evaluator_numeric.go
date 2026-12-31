// 📌 生成コード: src/asl/_evaluator_numeric.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_numeric_AslRuntimeError any = pyUnbound
var asl__evaluator_numeric_Decimal any = pyUnbound
var asl__evaluator_numeric_ROUND_HALF_UP any = pyUnbound
var asl__evaluator_numeric__NUMBER_TEXT any = pyUnbound
var asl__evaluator_numeric__NumericMixin any = pyUnbound
var asl__evaluator_numeric__is_number any = pyUnbound
var asl__evaluator_numeric_localcontext any = pyUnbound
var asl__evaluator_numeric_math any = pyUnbound

func aslInit__evaluator_numeric() {
	__name__ := "asl._evaluator_numeric"
	_ = __name__
	asl__evaluator_numeric_math = pyModuleOf("math")
	asl__evaluator_numeric_ROUND_HALF_UP = pyAttr(pyModuleOf("decimal"), "ROUND_HALF_UP")
	asl__evaluator_numeric_Decimal = pyAttr(pyModuleOf("decimal"), "Decimal")
	asl__evaluator_numeric_localcontext = pyAttr(pyModuleOf("decimal"), "localcontext")
	asl__evaluator_numeric__NUMBER_TEXT = pyLoadGlobal(asl__evaluator_common__NUMBER_TEXT, "_NUMBER_TEXT")
	asl__evaluator_numeric_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_numeric__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t91_class := pyMakeClass("_NumericMixin", []any{}, map[string]*pyMethod{"_to_number": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t2_bound := pyBind("_to_number", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_value := t2_bound[0]
		v_line := t2_bound[1]
		var v_result any = pyUnbound
		var v_text any = pyUnbound
		_ = v_line
		_ = v_result
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_numeric__is_number, "_is_number"), []any{v_value}, nil)) {
				panic(pyReturnSignal{value: v_value})
			}
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": number に渡せるのは文字列か数値だけです")}, nil))
			}
			v_text = pyCall(pyAttr(v_value, "strip"), nil, nil)
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric__NUMBER_TEXT, "_NUMBER_TEXT"), "fullmatch"), []any{pyLoadLocal(v_text, "text")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": '", pyFStrValue(v_value, 0, ""), "' を数値に変換できません")}, nil))
			}
			func() {
				defer func() {
					t4_exc := recover()
					if t4_exc == nil {
						return
					}
					if pyExcMatches(t4_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t4_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
						return
					}
					panic(t4_exc)
				}()
				v_result = pyCond(pyTruthy(pyContains(pyLoadLocal(v_text, "text"), ".")), func() any { return pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_text, "text")}, nil) }, func() any { return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_text, "text")}, nil) })
			}()
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_result, "result"), pyBuiltin("float")}, nil), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_numeric_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t5_bound := pyBind("_numeric_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t5_bound
		v_name := t5_bound[0]
		v_values := t5_bound[1]
		v_line := t5_bound[2]
		var v_base any = pyUnbound
		var v_exponent any = pyUnbound
		var v_left any = pyUnbound
		var v_right any = pyUnbound
		var v_value any = pyUnbound
		_ = v_base
		_ = v_exponent
		_ = v_left
		_ = v_line
		_ = v_name
		_ = v_right
		_ = v_self
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_henicosagonal_number", "is_docosagonal_number", "is_kaprekar_number", "henicosagonal_number", "docosagonal_number", "decagonal_pyramidal_number", "derangement_number", "euler_up_down_number", "ratio_to_parts_per_sextillion", "parts_per_sextillion_to_ratio", "percent_to_parts_per_sextillion", "parts_per_sextillion_to_percent", "fraction_to_parts_per_sextillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent14_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_nonadecagonal_number", "is_icosagonal_number", "is_powerful_number", "nonadecagonal_number", "icosagonal_number", "nonagonal_pyramidal_number", "hofstadter_q_number", "integer_partition_number", "ratio_to_parts_per_quintillion", "parts_per_quintillion_to_ratio", "percent_to_parts_per_quintillion", "parts_per_quintillion_to_percent", "fraction_to_parts_per_quintillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent13_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_heptadecagonal_number", "is_octadecagonal_number", "is_composite_number", "heptadecagonal_number", "octadecagonal_number", "octagonal_pyramidal_number", "narayana_number", "recaman_number", "ratio_to_parts_per_quadrillion", "parts_per_quadrillion_to_ratio", "percent_to_parts_per_quadrillion", "parts_per_quadrillion_to_percent", "fraction_to_parts_per_quadrillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent12_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"divide_trunc", "sign", "clamp", "between", "lerp", "inverse_lerp", "map_range", "gcd", "lcm", "is_even", "is_odd", "round_to"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_number_expansion_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_perfect_square", "is_perfect_cube", "integer_sqrt", "next_prime", "prev_prime", "prime_count", "to_base", "from_base", "digits_of", "from_digits", "simplify_fraction", "percent_to_fraction", "compound_percent", "is_triangular_number", "triangular_number", "combinations", "permutations", "totient", "divisor_count", "divisor_sum", "is_perfect_number", "digital_root", "reverse_digits", "is_palindrome_number", "fraction_to_percent", "percent_difference", "is_abundant_number", "is_deficient_number", "aliquot_sum", "mobius_function", "liouville_function", "integer_log2", "bit_count", "bit_length", "trailing_zeros", "one_bit_ratio", "percent_point_change", "percent_to_ratio", "remaining_percent", "is_fibonacci_number", "is_harshad_number", "is_armstrong_number", "is_squarefree", "fibonacci_number", "catalan_number", "double_factorial", "primorial", "partition_count", "ratio_to_percent", "percent_of_percent", "add_fractions", "multiply_fractions", "is_pentagonal_number", "is_hexagonal_number", "is_pronic_number", "pentagonal_number", "hexagonal_number", "lucas_number", "bell_number", "derangement_count", "subtract_fractions", "divide_fractions", "compare_fractions", "percent_to_per_mille", "per_mille_to_percent", "is_heptagonal_number", "is_octagonal_number", "is_sphenic_number", "heptagonal_number", "octagonal_number", "tetrahedral_number", "lazy_caterer_number", "cake_number", "percent_to_basis_points", "basis_points_to_percent", "ratio_to_per_mille", "per_mille_to_ratio", "per_mille_to_fraction", "is_nonagonal_number", "is_decagonal_number", "is_semiprime_number", "nonagonal_number", "decagonal_number", "square_pyramidal_number", "jacobsthal_number", "pell_number", "ratio_to_basis_points", "basis_points_to_ratio", "basis_points_to_fraction", "fraction_to_per_mille", "fraction_to_basis_points", "is_hendecagonal_number", "is_dodecagonal_number", "is_practical_number", "hendecagonal_number", "dodecagonal_number", "pentagonal_pyramidal_number", "jacobsthal_lucas_number", "pell_lucas_number", "ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent", "fraction_to_parts_per_million", "is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"factorial", "is_prime", "divisors", "prime_factors", "digit_sum", "digit_count", "is_multiple_of", "is_coprime", "percent_of", "percent_change", "increase_by_percent", "decrease_by_percent", "is_perfect_square", "is_perfect_cube", "integer_sqrt", "next_prime", "prev_prime", "prime_count", "to_base", "from_base", "digits_of", "from_digits", "simplify_fraction", "percent_to_fraction", "compound_percent", "is_triangular_number", "triangular_number", "combinations", "permutations", "totient", "divisor_count", "divisor_sum", "is_perfect_number", "digital_root", "reverse_digits", "is_palindrome_number", "fraction_to_percent", "percent_difference"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_number_expansion3_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"min", "max"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "min")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"))), func() any { return pyLoadLocal(v_left, "left") }, func() any { return pyLoadLocal(v_right, "right") })})
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"))), func() any { return pyLoadLocal(v_left, "left") }, func() any { return pyLoadLocal(v_right, "right") })})
			}
			if pyTruthy(pyEq(v_name, "power")) {
				v_base = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_exponent = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_power"), []any{pyLoadLocal(v_base, "base"), pyLoadLocal(v_exponent, "exponent"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pi", "e", "tau"}}, v_name)) {
				panic(pyReturnSignal{value: pySubscript(pyDictLiteral("pi", pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "pi"), "e", pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "e"), "tau", pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "tau")), v_name)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sin", "cos", "tan", "asin", "acos", "atan", "atan2", "hypot", "degrees", "radians", "exp", "log", "log10", "log2"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_math_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			v_value = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyEq(v_name, "abs")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "sqrt")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sqrt に負の数は渡せません")}, nil))
				}
				func() {
					defer func() {
						t7_exc := recover()
						if t7_exc == nil {
							return
						}
						if pyExcMatches(t7_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t7_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
							return
						}
						panic(t7_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "sqrt"), []any{pyLoadLocal(v_value, "value")}, nil)})
				}()
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("int")}, nil)) {
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
			}
			if pyTruthy(pyEq(v_name, "floor")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "floor"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "ceil")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "ceil"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "trunc")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "trunc"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_value, "value"), pyInt(0))), func() any {
				return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "floor"), []any{pyBinOp("+", pyLoadLocal(v_value, "value"), 0.5)}, nil)
			}, func() any {
				return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "ceil"), []any{pyBinOp("-", pyLoadLocal(v_value, "value"), 0.5)}, nil)
			})})
		})
	}}, "_number_expansion_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t8_bound := pyBind("_number_expansion_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t8_bound
		v_name := t8_bound[0]
		v_values := t8_bound[1]
		v_line := t8_bound[2]
		var v_context any = pyUnbound
		var v_decimal_value any = pyUnbound
		var v_digits any = pyUnbound
		var v_divisor any = pyUnbound
		var v_end any = pyUnbound
		var v_in_lower any = pyUnbound
		var v_in_upper any = pyUnbound
		var v_left any = pyUnbound
		var v_lower any = pyUnbound
		var v_out_lower any = pyUnbound
		var v_out_upper any = pyUnbound
		var v_precision any = pyUnbound
		var v_quotient any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_rounded any = pyUnbound
		var v_start any = pyUnbound
		var v_third any = pyUnbound
		var v_upper any = pyUnbound
		var v_value any = pyUnbound
		_ = v_context
		_ = v_decimal_value
		_ = v_digits
		_ = v_divisor
		_ = v_end
		_ = v_in_lower
		_ = v_in_upper
		_ = v_left
		_ = v_line
		_ = v_lower
		_ = v_name
		_ = v_out_lower
		_ = v_out_upper
		_ = v_precision
		_ = v_quotient
		_ = v_result
		_ = v_right
		_ = v_rounded
		_ = v_self
		_ = v_start
		_ = v_third
		_ = v_upper
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "divide_trunc")) {
				v_left = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_right, "right"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 0 で割ることはできません")}, nil))
				}
				if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_left, "left"), pyBuiltin("int")}, nil), func() any {
					return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_right, "right"), pyBuiltin("int")}, nil)
				})) {
					v_quotient = pyBinOp("//", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_left, "left")}, nil), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_right, "right")}, nil))
					panic(pyReturnSignal{value: pyCond(pyTruthy((!pyEq(pyCompareOp("<", pyLoadLocal(v_left, "left"), pyInt(0)), pyCompareOp("<", pyLoadLocal(v_right, "right"), pyInt(0))))), func() any { return pyUnary("-", pyLoadLocal(v_quotient, "quotient")) }, func() any { return pyLoadLocal(v_quotient, "quotient") })})
				}
				func() {
					defer func() {
						t10_exc := recover()
						if t10_exc == nil {
							return
						}
						if pyExcMatches(t10_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t10_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
							return
						}
						panic(t10_exc)
					}()
					v_quotient = pyBinOp("/", pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_left, "left")}, nil), pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_right, "right")}, nil))
				}()
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_quotient, "quotient")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "trunc"), []any{pyLoadLocal(v_quotient, "quotient")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "sign")) {
				v_value = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: pyInt(1)})
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: pyUnary("-", pyInt(1))})
				}
				panic(pyReturnSignal{value: pyInt(0)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"clamp", "between"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_lower = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_upper = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "between")) {
					panic(pyReturnSignal{value: func() bool {
						t11_cmp := pyLoadLocal(v_lower, "lower")
						t12_cmp := pyLoadLocal(v_value, "value")
						if !pyCompareOp("<=", t11_cmp, t12_cmp) {
							return false
						}
						t13_cmp := pyLoadLocal(v_upper, "upper")
						if !pyCompareOp("<=", t12_cmp, t13_cmp) {
							return false
						}
						return true
					}()})
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyLoadLocal(v_lower, "lower"))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_lower, "lower")})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyLoadLocal(v_upper, "upper"))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_upper, "upper")})
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"lerp", "inverse_lerp"}}, v_name)) {
				v_start = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_end = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_third = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
				if pyTruthy(pyAnd(pyEq(v_name, "inverse_lerp"), func() any { return pyEq(pyLoadLocal(v_start, "start"), pyLoadLocal(v_end, "end")) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": inverse_lerp の開始と終了は違う数値で書いてください")}, nil))
				}
				v_result = pyCond(pyTruthy(pyEq(v_name, "lerp")), func() any {
					return pyBinOp("+", pyLoadLocal(v_start, "start"), pyBinOp("*", pyBinOp("-", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start")), pyLoadLocal(v_third, "third")))
				}, func() any {
					return pyBinOp("/", pyBinOp("-", pyLoadLocal(v_third, "third"), pyLoadLocal(v_start, "start")), pyBinOp("-", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start")))
				})
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "map_range")) {
				t16_unpack := pyUnpack(func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_values)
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
								v_item = t14_item
								return pyCall(pyAttr(v_self, "_finite_number"), []any{pyLoadLocal(v_item, "item"), v_line, v_name}, nil), true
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
				}(), 5)
				v_value = t16_unpack[0]
				v_in_lower = t16_unpack[1]
				v_in_upper = t16_unpack[2]
				v_out_lower = t16_unpack[3]
				v_out_upper = t16_unpack[4]
				if pyTruthy(pyEq(pyLoadLocal(v_in_lower, "in_lower"), pyLoadLocal(v_in_upper, "in_upper"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": map_range の変換前の下限と上限は違う数値で書いてください")}, nil))
				}
				v_result = pyBinOp("+", pyLoadLocal(v_out_lower, "out_lower"), pyBinOp("/", pyBinOp("*", pyBinOp("-", pyLoadLocal(v_value, "value"), pyLoadLocal(v_in_lower, "in_lower")), pyBinOp("-", pyLoadLocal(v_out_upper, "out_upper"), pyLoadLocal(v_out_lower, "out_lower"))), pyBinOp("-", pyLoadLocal(v_in_upper, "in_upper"), pyLoadLocal(v_in_lower, "in_lower"))))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"gcd", "lcm"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "1 つ目"}, nil)
				v_right = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "2 つ目"}, nil)
				v_divisor = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "gcd"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}, nil)
				if pyTruthy(pyEq(v_name, "gcd")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_divisor, "divisor")})
				}
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_left, "left"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_right, "right"), pyInt(0)) })) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("abs"), []any{pyBinOp("*", pyBinOp("//", pyLoadLocal(v_left, "left"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_right, "right"))}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_even", "is_odd"}}, v_name)) {
				v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "is_even")), func() any { return pyEq(pyBinOp("%", pyLoadLocal(v_value, "value"), pyInt(2)), pyInt(0)) }, func() any { return (!pyEq(pyBinOp("%", pyLoadLocal(v_value, "value"), pyInt(2)), pyInt(0))) })})
			}
			v_value = pyCall(pyAttr(v_self, "_require_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_digits = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "桁数"}, nil)
			if pyTruthy((!pyTruthy(func() bool {
				t17_cmp := pyUnary("-", pyInt(100))
				t18_cmp := pyLoadLocal(v_digits, "digits")
				if !pyCompareOp("<=", t17_cmp, t18_cmp) {
					return false
				}
				t19_cmp := pyInt(100)
				if !pyCompareOp("<=", t18_cmp, t19_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": round_to の桁数は -100 から 100 までで書いてください")}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 数値が大きすぎます")}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("int")}, nil), func() any { return pyCompareOp(">=", pyLoadLocal(v_digits, "digits"), pyInt(0)) })) {
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			v_decimal_value = pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("int")}, nil)), func() any {
				return pyCall(pyLoadGlobal(asl__evaluator_numeric_Decimal, "Decimal"), []any{pyLoadLocal(v_value, "value")}, nil)
			}, func() any {
				return pyCall(pyLoadGlobal(asl__evaluator_numeric_Decimal, "Decimal"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil)
			})
			v_precision = pyCall(pyBuiltin("max"), []any{pyInt(50), pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyAttr(pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "as_tuple"), nil, nil), "digits")}, nil), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_digits, "digits")}, nil)), pyInt(10)), pyCond(pyTruthy(pyLoadLocal(v_decimal_value, "decimal_value")), func() any {
				return pyBinOp("+", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "adjusted"), nil, nil), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_digits, "digits")}, nil)), pyInt(10))
			}, func() any { return pyInt(50) })}, nil)
			t20_mgr := pyCall(pyLoadGlobal(asl__evaluator_numeric_localcontext, "localcontext"), nil, nil)
			t21_entered := pyWithEnter(t20_mgr)
			_ = t21_entered
			v_context = t21_entered
			func() {
				defer func() {
					t22_exc := recover()
					if t22_exc == nil {
						pyWithExit(t20_mgr, nil)
						return
					}
					if pyIsExc(t22_exc) && pyWithExit(t20_mgr, t22_exc) {
						return
					}
					if !pyIsExc(t22_exc) {
						pyWithExit(t20_mgr, nil)
					}
					panic(t22_exc)
				}()
				pySetAttr(pyLoadLocal(v_context, "context"), "prec", pyLoadLocal(v_precision, "precision"))
				v_rounded = pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "quantize"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_numeric_Decimal, "Decimal"), []any{pyInt(1)}, nil), "scaleb"), []any{pyUnary("-", pyLoadLocal(v_digits, "digits"))}, nil)}, pyKwargs("rounding", pyLoadGlobal(asl__evaluator_numeric_ROUND_HALF_UP, "ROUND_HALF_UP")))
			}()
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_digits, "digits"), pyInt(0))) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_rounded, "rounded")}, nil)})
			}
			v_result = pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_rounded, "rounded")}, nil)
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_number_expansion3_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t23_bound := pyBind("_number_expansion3_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t23_bound
		v_name := t23_bound[0]
		v_values := t23_bound[1]
		v_line := t23_bound[2]
		var v_digits any = pyUnbound
		var v_divisor any = pyUnbound
		var v_factors any = pyUnbound
		var v_label any = pyUnbound
		var v_large any = pyUnbound
		var v_left any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_small any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_digits
		_ = v_divisor
		_ = v_factors
		_ = v_label
		_ = v_large
		_ = v_left
		_ = v_line
		_ = v_name
		_ = v_rest
		_ = v_result
		_ = v_right
		_ = v_self
		_ = v_small
		_ = v_target
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"percent_of", "percent_change", "increase_by_percent", "decrease_by_percent"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyAnd(pyContains(&pyTuple{items: []any{"percent_of", "percent_change"}}, v_name), func() any { return pyEq(pyLoadLocal(v_left, "left"), pyInt(0)) })) {
					v_label = pyCond(pyTruthy(pyEq(v_name, "percent_of")), func() any { return "全体" }, func() any { return "もとの値" })
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "に 0 は渡せません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "percent_of")) {
					v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_right, "right"), pyLoadLocal(v_left, "left")), pyInt(100))
				} else {
					if pyTruthy(pyEq(v_name, "percent_change")) {
						v_result = pyBinOp("*", pyBinOp("/", pyBinOp("-", pyLoadLocal(v_right, "right"), pyLoadLocal(v_left, "left")), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_left, "left")}, nil)), pyInt(100))
					} else {
						if pyTruthy(pyEq(v_name, "increase_by_percent")) {
							v_result = pyBinOp("*", pyLoadLocal(v_left, "left"), pyBinOp("+", pyInt(1), pyBinOp("/", pyLoadLocal(v_right, "right"), pyInt(100))))
						} else {
							v_result = pyBinOp("*", pyLoadLocal(v_left, "left"), pyBinOp("-", pyInt(1), pyBinOp("/", pyLoadLocal(v_right, "right"), pyInt(100))))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_multiple_of", "is_coprime"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "1 つ目"}, nil)
				v_right = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "2 つ目"}, nil)
				if pyTruthy(pyEq(v_name, "is_coprime")) {
					panic(pyReturnSignal{value: pyEq(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "gcd"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}, nil), pyInt(1))})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_right, "right"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_multiple_of の 2 つ目に 0 は渡せません")}, nil))
				}
				panic(pyReturnSignal{value: pyEq(pyBinOp("%", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")), pyInt(0))})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "factorial")) {
				if pyTruthy((!pyTruthy(func() bool {
					t24_cmp := pyInt(0)
					t25_cmp := pyLoadLocal(v_value, "value")
					if !pyCompareOp("<=", t24_cmp, t25_cmp) {
						return false
					}
					t26_cmp := pyInt(1000)
					if !pyCompareOp("<=", t25_cmp, t26_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": factorial の値は 0 から 1000 までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "factorial"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_prime")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_is_prime"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"digit_sum", "digit_count"}}, v_name)) {
				v_digits = pyCall(pyBuiltin("str"), []any{pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil)
				if pyTruthy(pyEq(v_name, "digit_count")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_digits, "digits")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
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
								t27_item, t28_ok := it0.next()
								if !t28_ok {
									it0 = nil
									return nil, false
								}
								v_digit = t27_item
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
				}()}, nil)})
			}
			if pyTruthy(pyEq(v_name, "divisors")) {
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_value, "value"), pyInt(0)), func() any {
					return pyCompareOp(">", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil), pyBinOp("**", pyInt(10), pyInt(12)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": divisors の値は 0 でない1000000000000 以下の整数で書いてください")}, nil))
				}
				v_target = pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)
				v_small = &pyList{items: []any{}}
				v_large = &pyList{items: []any{}}
				v_divisor = pyInt(1)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_target, "target"))) {
					t30_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_target, "target"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_small, "small"), "append"), []any{pyLoadLocal(v_divisor, "divisor")}, nil)
							if pyTruthy((!pyEq(pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_target, "target")))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_large, "large"), "append"), []any{pyBinOp("//", pyLoadLocal(v_target, "target"), pyLoadLocal(v_divisor, "divisor"))}, nil)
							}
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyInt(1))
					})
					if t30_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_small, "small"), pySubscript(pyLoadLocal(v_large, "large"), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))}))})
			}
			if pyTruthy((!pyTruthy(func() bool {
				t31_cmp := pyInt(1)
				t32_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t31_cmp, t32_cmp) {
					return false
				}
				t33_cmp := pyBinOp("**", pyInt(10), pyInt(12))
				if !pyCompareOp("<=", t32_cmp, t33_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": prime_factors の値は 1 から1000000000000 までで書いてください")}, nil))
			}
			v_factors = &pyList{items: []any{}}
			v_rest = pyLoadLocal(v_value, "value")
			v_divisor = pyInt(2)
			for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
				t35_code := pyRunLoopBody(func() {
					for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
						t37_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_factors, "factors"), "append"), []any{pyLoadLocal(v_divisor, "divisor")}, nil)
							v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
						})
						if t37_code == 1 {
							break
						}
					}
					v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
				})
				if t35_code == 1 {
					break
				}
			}
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyInt(1))) {
				_ = pyCall(pyAttr(pyLoadLocal(v_factors, "factors"), "append"), []any{pyLoadLocal(v_rest, "rest")}, nil)
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_factors, "factors")})
		})
	}}, "_integer_percent_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t38_bound := pyBind("_integer_percent_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t38_bound
		v_name := t38_bound[0]
		v_values := t38_bound[1]
		v_line := t38_bound[2]
		var v_base any = pyUnbound
		var v_candidate any = pyUnbound
		var v_decimal_value any = pyUnbound
		var v_denominator any = pyUnbound
		var v_digit any = pyUnbound
		var v_digits any = pyUnbound
		var v_divisor any = pyUnbound
		var v_left any = pyUnbound
		var v_numerator any = pyUnbound
		var v_percent any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_root any = pyUnbound
		var v_symbols any = pyUnbound
		var v_text any = pyUnbound
		var v_times any = pyUnbound
		var v_value any = pyUnbound
		_ = v_base
		_ = v_candidate
		_ = v_decimal_value
		_ = v_denominator
		_ = v_digit
		_ = v_digits
		_ = v_divisor
		_ = v_left
		_ = v_line
		_ = v_name
		_ = v_numerator
		_ = v_percent
		_ = v_result
		_ = v_right
		_ = v_root
		_ = v_self
		_ = v_symbols
		_ = v_text
		_ = v_times
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_abundant_number", "is_deficient_number", "aliquot_sum", "mobius_function", "liouville_function", "integer_log2", "bit_count", "bit_length", "trailing_zeros", "one_bit_ratio", "percent_point_change", "percent_to_ratio", "remaining_percent", "is_fibonacci_number", "is_harshad_number", "is_armstrong_number", "is_squarefree", "fibonacci_number", "catalan_number", "double_factorial", "primorial", "partition_count", "ratio_to_percent", "percent_of_percent", "add_fractions", "multiply_fractions", "is_pentagonal_number", "is_hexagonal_number", "is_pronic_number", "pentagonal_number", "hexagonal_number", "lucas_number", "bell_number", "derangement_count", "subtract_fractions", "divide_fractions", "compare_fractions", "percent_to_per_mille", "per_mille_to_percent", "is_heptagonal_number", "is_octagonal_number", "is_sphenic_number", "heptagonal_number", "octagonal_number", "tetrahedral_number", "lazy_caterer_number", "cake_number", "percent_to_basis_points", "basis_points_to_percent", "ratio_to_per_mille", "per_mille_to_ratio", "per_mille_to_fraction", "is_nonagonal_number", "is_decagonal_number", "is_semiprime_number", "nonagonal_number", "decagonal_number", "square_pyramidal_number", "jacobsthal_number", "pell_number", "ratio_to_basis_points", "basis_points_to_ratio", "basis_points_to_fraction", "fraction_to_per_mille", "fraction_to_basis_points", "is_hendecagonal_number", "is_dodecagonal_number", "is_practical_number", "hendecagonal_number", "dodecagonal_number", "pentagonal_pyramidal_number", "jacobsthal_lucas_number", "pell_lucas_number", "ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent", "fraction_to_parts_per_million", "is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent4_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_triangular_number", "triangular_number", "combinations", "permutations", "totient", "divisor_count", "divisor_sum", "is_perfect_number", "digital_root", "reverse_digits", "is_palindrome_number", "fraction_to_percent", "percent_difference"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent3_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "compound_percent")) {
				v_value = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_percent = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_times = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "回数"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t39_cmp := pyInt(0)
					t40_cmp := pyLoadLocal(v_times, "times")
					if !pyCompareOp("<=", t39_cmp, t40_cmp) {
						return false
					}
					t41_cmp := pyInt(100000)
					if !pyCompareOp("<=", t40_cmp, t41_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": compound_percent の回数は 0 から 100000 までで書いてください")}, nil))
				}
				func() {
					defer func() {
						t43_exc := recover()
						if t43_exc == nil {
							return
						}
						if pyExcMatches(t43_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t43_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t43_exc)
					}()
					v_result = pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("**", pyBinOp("+", pyInt(1), pyBinOp("/", pyLoadLocal(v_percent, "percent"), pyInt(100))), pyLoadLocal(v_times, "times")))
				}()
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "percent_to_fraction")) {
				v_percent = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_decimal_value = pyBinOp("/", pyCall(pyLoadGlobal(asl__evaluator_numeric_Decimal, "Decimal"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_percent, "percent")}, nil)}, nil), pyInt(100))
				t44_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_decimal_value, "decimal_value"), "as_integer_ratio"), nil, nil), 2)
				v_numerator = t44_unpack[0]
				v_denominator = t44_unpack[1]
				v_divisor = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "gcd"), []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}, nil)
				panic(pyReturnSignal{value: &pyList{items: []any{pyBinOp("//", pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_divisor, "divisor")), pyBinOp("//", pyLoadLocal(v_denominator, "denominator"), pyLoadLocal(v_divisor, "divisor"))}}})
			}
			if pyTruthy(pyEq(v_name, "from_base")) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_base = pyCall(pyAttr(v_self, "_require_base"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_from_base_text"), []any{pyLoadLocal(v_text, "text"), pyLoadLocal(v_base, "base"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "from_digits")) {
				v_digits = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_base = pyCond(pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(1))), func() any {
					return pyCall(pyAttr(v_self, "_require_base"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				}, func() any { return pyInt(10) })
				if pyTruthy((!pyTruthy(pyLoadLocal(v_digits, "digits")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_digits のリストは空にできません")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_digits, "digits")}, nil), pyInt(10000))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_digits の桁は 10000 個までで書いてください")}, nil))
				}
				v_result = pyInt(0)
				t45_iter := pyIterate(pyLoadLocal(v_digits, "digits"))
				for {
					t47_item, t48_ok := t45_iter.next()
					if !t48_ok {
						break
					}
					v_digit = t47_item
					t49_code := pyRunLoopBody(func() {
						v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pyLoadLocal(v_digit, "digit"), v_line, v_name, "桁"}, nil)
						if pyTruthy((!pyTruthy(func() bool {
							t50_cmp := pyInt(0)
							t51_cmp := pyLoadLocal(v_value, "value")
							if !pyCompareOp("<=", t50_cmp, t51_cmp) {
								return false
							}
							t52_cmp := pyLoadLocal(v_base, "base")
							if !pyCompareOp("<", t51_cmp, t52_cmp) {
								return false
							}
							return true
						}()))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": from_digits の桁は 0 から ", pyFStrValue(pyBinOp("-", pyLoadLocal(v_base, "base"), pyInt(1)), 0, ""), " までで書いてください")}, nil))
						}
						v_result = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_result, "result"), pyLoadLocal(v_base, "base")), pyLoadLocal(v_value, "value"))
					})
					if t49_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"to_base", "digits_of", "simplify_fraction"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "1 つ目"}, nil)
				if pyTruthy(pyEq(v_name, "simplify_fraction")) {
					v_right = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "2 つ目"}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_right, "right"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": simplify_fraction の分母に 0 は渡せません")}, nil))
					}
					v_divisor = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "gcd"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}, nil)
					v_numerator = pyBinOp("//", pyLoadLocal(v_left, "left"), pyLoadLocal(v_divisor, "divisor"))
					v_denominator = pyBinOp("//", pyLoadLocal(v_right, "right"), pyLoadLocal(v_divisor, "divisor"))
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
						v_numerator = pyUnary("-", pyLoadLocal(v_numerator, "numerator"))
						v_denominator = pyUnary("-", pyLoadLocal(v_denominator, "denominator"))
					}
					panic(pyReturnSignal{value: &pyList{items: []any{pyLoadLocal(v_numerator, "numerator"), pyLoadLocal(v_denominator, "denominator")}}})
				}
				v_base = pyCond(pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(1))), func() any {
					return pyCall(pyAttr(v_self, "_require_base"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				}, func() any { return pyInt(10) })
				v_digits = pyCall(pyAttr(v_self, "_digits_in_base"), []any{pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_left, "left")}, nil), pyLoadLocal(v_base, "base")}, nil)
				if pyTruthy(pyEq(v_name, "digits_of")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_digits, "digits")})
				}
				v_symbols = "0123456789abcdefghijklmnopqrstuvwxyz"
				v_text = pyCall(pyAttr("", "join"), []any{func() any {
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
								t53_item, t54_ok := it0.next()
								if !t54_ok {
									it0 = nil
									return nil, false
								}
								v_digit = t53_item
								return pySubscript(pyLoadLocal(v_symbols, "symbols"), pyLoadLocal(v_digit, "digit")), true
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
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_left, "left"), pyInt(0))), func() any { return pyFStr("-", pyFStrValue(pyLoadLocal(v_text, "text"), 0, "")) }, func() any { return pyLoadLocal(v_text, "text") })})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_perfect_square")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isqrt"), []any{pyLoadLocal(v_value, "value")}, nil)
				panic(pyReturnSignal{value: pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyLoadLocal(v_value, "value"))})
			}
			if pyTruthy(pyEq(v_name, "is_perfect_cube")) {
				v_root = pyCall(pyAttr(v_self, "_integer_cbrt"), []any{pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil)
				panic(pyReturnSignal{value: pyEq(pyBinOp("**", pyLoadLocal(v_root, "root"), pyInt(3)), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil))})
			}
			if pyTruthy(pyEq(v_name, "integer_sqrt")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": integer_sqrt の値は 0 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isqrt"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "prime_count")) {
				if pyTruthy((!pyTruthy(func() bool {
					t55_cmp := pyInt(0)
					t56_cmp := pyLoadLocal(v_value, "value")
					if !pyCompareOp("<=", t55_cmp, t56_cmp) {
						return false
					}
					t57_cmp := pyInt(10000000)
					if !pyCompareOp("<=", t56_cmp, t57_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": prime_count の値は 0 から 10000000 までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_prime_count"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 1000000000000 以下で書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "next_prime")) {
				v_candidate = pyCall(pyBuiltin("max"), []any{pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1)), pyInt(2)}, nil)
				for pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_is_prime"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)))) {
					t59_code := pyRunLoopBody(func() {
						v_candidate = pyAugAssign("+", pyLoadLocal(v_candidate, "candidate"), pyInt(1))
					})
					if t59_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_candidate, "candidate")})
			}
			v_candidate = pyBinOp("-", pyLoadLocal(v_value, "value"), pyInt(1))
			for pyTruthy(pyAnd(pyCompareOp(">=", pyLoadLocal(v_candidate, "candidate"), pyInt(2)), func() any {
				return (!pyTruthy(pyCall(pyAttr(v_self, "_is_prime"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)))
			})) {
				t61_code := pyRunLoopBody(func() {
					v_candidate = pyAugAssign("-", pyLoadLocal(v_candidate, "candidate"), pyInt(1))
				})
				if t61_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_candidate, "candidate"), pyInt(2))), func() any { return pyLoadLocal(v_candidate, "candidate") }, func() any { return nil })})
		})
	}}, "_integer_percent3_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t62_bound := pyBind("_integer_percent3_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t62_bound
		v_name := t62_bound[0]
		v_values := t62_bound[1]
		v_line := t62_bound[2]
		var v_average any = pyUnbound
		var v_chosen any = pyUnbound
		var v_count any = pyUnbound
		var v_digits any = pyUnbound
		var v_divisor any = pyUnbound
		var v_left any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_reversed_text any = pyUnbound
		var v_right any = pyUnbound
		var v_root any = pyUnbound
		var v_target any = pyUnbound
		var v_text any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		_ = v_average
		_ = v_chosen
		_ = v_count
		_ = v_digits
		_ = v_divisor
		_ = v_left
		_ = v_line
		_ = v_name
		_ = v_rest
		_ = v_result
		_ = v_reversed_text
		_ = v_right
		_ = v_root
		_ = v_self
		_ = v_target
		_ = v_text
		_ = v_total
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"fraction_to_percent", "percent_difference"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "fraction_to_percent")) {
					if pyTruthy(pyEq(pyLoadLocal(v_right, "right"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": fraction_to_percent の分母に 0 は渡せません")}, nil))
					}
					v_result = pyBinOp("*", pyBinOp("/", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")), pyInt(100))
				} else {
					v_average = pyBinOp("/", pyBinOp("+", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_left, "left")}, nil), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_right, "right")}, nil)), pyInt(2))
					if pyTruthy(pyEq(pyLoadLocal(v_average, "average"), pyInt(0))) {
						panic(pyReturnSignal{value: 0.0})
					}
					v_result = pyBinOp("*", pyBinOp("/", pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right"))}, nil), pyLoadLocal(v_average, "average")), pyInt(100))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"combinations", "permutations"}}, v_name)) {
				v_total = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "全体"}, nil)
				v_chosen = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "選ぶ個数"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t63_cmp := pyInt(0)
					t64_cmp := pyLoadLocal(v_chosen, "chosen")
					if !pyCompareOp("<=", t63_cmp, t64_cmp) {
						return false
					}
					t65_cmp := pyLoadLocal(v_total, "total")
					if !pyCompareOp("<=", t64_cmp, t65_cmp) {
						return false
					}
					t66_cmp := pyInt(1000)
					if !pyCompareOp("<=", t65_cmp, t66_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " は全体を 0 から 1000 まで、選ぶ個数を 0 から全体までで書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "combinations")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "comb"), []any{pyLoadLocal(v_total, "total"), pyLoadLocal(v_chosen, "chosen")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "perm"), []any{pyLoadLocal(v_total, "total"), pyLoadLocal(v_chosen, "chosen")}, nil)})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "is_triangular_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				v_root = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isqrt"), []any{pyBinOp("+", pyBinOp("*", pyInt(8), pyLoadLocal(v_value, "value")), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pyEq(pyBinOp("*", pyLoadLocal(v_root, "root"), pyLoadLocal(v_root, "root")), pyBinOp("+", pyBinOp("*", pyInt(8), pyLoadLocal(v_value, "value")), pyInt(1)))})
			}
			if pyTruthy(pyEq(v_name, "triangular_number")) {
				if pyTruthy((!pyTruthy(func() bool {
					t67_cmp := pyInt(0)
					t68_cmp := pyLoadLocal(v_value, "value")
					if !pyCompareOp("<=", t67_cmp, t68_cmp) {
						return false
					}
					t69_cmp := pyInt(1000000)
					if !pyCompareOp("<=", t68_cmp, t69_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": triangular_number の値は 0 から 1000000 までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("//", pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(1))), pyInt(2))})
			}
			if pyTruthy(pyEq(v_name, "digital_root")) {
				v_digits = pyCall(pyBuiltin("str"), []any{pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil)
				for pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_digits, "digits")}, nil), pyInt(1))) {
					t71_code := pyRunLoopBody(func() {
						v_digits = pyCall(pyBuiltin("str"), []any{pyCall(pyBuiltin("sum"), []any{func() any {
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
										t72_item, t73_ok := it0.next()
										if !t73_ok {
											it0 = nil
											return nil, false
										}
										v_digit = t72_item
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
						}()}, nil)}, nil)
					})
					if t71_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digits, "digits")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "reverse_digits")) {
				v_reversed_text = pySubscript(pyCall(pyBuiltin("str"), []any{pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))})
				v_result = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_reversed_text, "reversed_text")}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))), func() any { return pyUnary("-", pyLoadLocal(v_result, "result")) }, func() any { return pyLoadLocal(v_result, "result") })})
			}
			if pyTruthy(pyEq(v_name, "is_palindrome_number")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				v_text = pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_value, "value")}, nil)
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_text, "text"), pySubscript(pyLoadLocal(v_text, "text"), &pySlice{start: nil, stop: nil, step: pyUnary("-", pyInt(1))}))})
			}
			if pyTruthy(pyEq(v_name, "is_perfect_number")) {
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_perfect_number の値は 1000000000000 以下で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyEq(pyCall(pyAttr(v_self, "_divisor_sum"), []any{pyLoadLocal(v_value, "value")}, nil), pyBinOp("*", pyInt(2), pyLoadLocal(v_value, "value")))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"divisor_count", "divisor_sum"}}, v_name)) {
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_value, "value"), pyInt(0)), func() any {
					return pyCompareOp(">", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil), pyBinOp("**", pyInt(10), pyInt(12)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 0 でない 1000000000000 以下の整数で書いてください")}, nil))
				}
				v_target = pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)
				if pyTruthy(pyEq(v_name, "divisor_sum")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_divisor_sum"), []any{pyLoadLocal(v_target, "target")}, nil)})
				}
				v_count = pyInt(0)
				v_divisor = pyInt(1)
				for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_target, "target"))) {
					t75_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_target, "target"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyCond(pyTruthy(pyEq(pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_target, "target"))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
						}
						v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyInt(1))
					})
					if t75_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_count, "count")})
			}
			if pyTruthy((!pyTruthy(func() bool {
				t76_cmp := pyInt(1)
				t77_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t76_cmp, t77_cmp) {
					return false
				}
				t78_cmp := pyBinOp("**", pyInt(10), pyInt(12))
				if !pyCompareOp("<=", t77_cmp, t78_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": totient の値は 1 から 1000000000000 までで書いてください")}, nil))
			}
			v_result = pyLoadLocal(v_value, "value")
			v_rest = pyLoadLocal(v_value, "value")
			v_divisor = pyInt(2)
			for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
				t80_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
						for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							t82_code := pyRunLoopBody(func() {
								v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
							})
							if t82_code == 1 {
								break
							}
						}
						v_result = pyAugAssign("-", pyLoadLocal(v_result, "result"), pyBinOp("//", pyLoadLocal(v_result, "result"), pyLoadLocal(v_divisor, "divisor")))
					}
					v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
				})
				if t80_code == 1 {
					break
				}
			}
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyInt(1))) {
				v_result = pyAugAssign("-", pyLoadLocal(v_result, "result"), pyBinOp("//", pyLoadLocal(v_result, "result"), pyLoadLocal(v_rest, "rest")))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_integer_percent4_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t83_bound := pyBind("_integer_percent4_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t83_bound
		v_name := t83_bound[0]
		v_values := t83_bound[1]
		v_line := t83_bound[2]
		var v_distinct any = pyUnbound
		var v_divisor any = pyUnbound
		var v_left any = pyUnbound
		var v_percent any = pyUnbound
		var v_proper any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		_ = v_distinct
		_ = v_divisor
		_ = v_left
		_ = v_line
		_ = v_name
		_ = v_percent
		_ = v_proper
		_ = v_rest
		_ = v_result
		_ = v_right
		_ = v_self
		_ = v_target
		_ = v_total
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_fibonacci_number", "is_harshad_number", "is_armstrong_number", "is_squarefree", "fibonacci_number", "catalan_number", "double_factorial", "primorial", "partition_count", "ratio_to_percent", "percent_of_percent", "add_fractions", "multiply_fractions"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent5_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_pentagonal_number", "is_hexagonal_number", "is_pronic_number", "pentagonal_number", "hexagonal_number", "lucas_number", "bell_number", "derangement_count", "subtract_fractions", "divide_fractions", "compare_fractions", "percent_to_per_mille", "per_mille_to_percent", "is_heptagonal_number", "is_octagonal_number", "is_sphenic_number", "heptagonal_number", "octagonal_number", "tetrahedral_number", "lazy_caterer_number", "cake_number", "percent_to_basis_points", "basis_points_to_percent", "ratio_to_per_mille", "per_mille_to_ratio", "per_mille_to_fraction", "is_nonagonal_number", "is_decagonal_number", "is_semiprime_number", "nonagonal_number", "decagonal_number", "square_pyramidal_number", "jacobsthal_number", "pell_number", "ratio_to_basis_points", "basis_points_to_ratio", "basis_points_to_fraction", "fraction_to_per_mille", "fraction_to_basis_points", "is_hendecagonal_number", "is_dodecagonal_number", "is_practical_number", "hendecagonal_number", "dodecagonal_number", "pentagonal_pyramidal_number", "jacobsthal_lucas_number", "pell_lucas_number", "ratio_to_parts_per_million", "parts_per_million_to_ratio", "percent_to_parts_per_million", "parts_per_million_to_percent", "fraction_to_parts_per_million", "is_tridecagonal_number", "is_tetradecagonal_number", "is_smith_number", "tridecagonal_number", "tetradecagonal_number", "hexagonal_pyramidal_number", "tribonacci_number", "padovan_number", "ratio_to_parts_per_billion", "parts_per_billion_to_ratio", "percent_to_parts_per_billion", "parts_per_billion_to_percent", "fraction_to_parts_per_billion", "is_pentadecagonal_number", "is_hexadecagonal_number", "is_happy_number", "pentadecagonal_number", "hexadecagonal_number", "heptagonal_pyramidal_number", "perrin_number", "motzkin_number", "ratio_to_parts_per_trillion", "parts_per_trillion_to_ratio", "percent_to_parts_per_trillion", "parts_per_trillion_to_percent", "fraction_to_parts_per_trillion"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_integer_percent6_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "percent_to_ratio")) {
				v_percent = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyBinOp("/", pyLoadLocal(v_percent, "percent"), pyInt(100))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"percent_point_change", "remaining_percent"}}, v_name)) {
				v_left = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_right = pyCall(pyAttr(v_self, "_finite_number"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "percent_point_change")) {
					v_result = pyBinOp("-", pyLoadLocal(v_right, "right"), pyLoadLocal(v_left, "left"))
				} else {
					if pyTruthy(pyEq(pyLoadLocal(v_right, "right"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": remaining_percent の全体に 0 は渡せません")}, nil))
					}
					v_result = pyBinOp("*", pyBinOp("/", pyBinOp("-", pyLoadLocal(v_right, "right"), pyLoadLocal(v_left, "left")), pyLoadLocal(v_right, "right")), pyInt(100))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_numeric_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			v_value = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "値"}, nil)
			if pyTruthy(pyEq(v_name, "integer_log2")) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": integer_log2 の値は 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_value, "value"), "bit_length"), nil, nil), pyInt(1))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"bit_count", "bit_length", "one_bit_ratio"}}, v_name)) {
				v_target = pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)
				if pyTruthy(pyEq(v_name, "bit_count")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_target, "target"), "bit_count"), nil, nil)})
				}
				if pyTruthy(pyEq(v_name, "bit_length")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_target, "target"), "bit_length"), nil, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_target, "target"), pyInt(0))) {
					panic(pyReturnSignal{value: 0.0})
				}
				panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyAttr(pyLoadLocal(v_target, "target"), "bit_count"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_target, "target"), "bit_length"), nil, nil))})
			}
			if pyTruthy(pyEq(v_name, "trailing_zeros")) {
				if pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": trailing_zeros に 0 は渡せません")}, nil))
				}
				v_target = pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)
				panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyAttr(pyBinOp("&", pyLoadLocal(v_target, "target"), pyUnary("-", pyLoadLocal(v_target, "target"))), "bit_length"), nil, nil), pyInt(1))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_abundant_number", "is_deficient_number", "aliquot_sum"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "aliquot_sum")) {
					if pyTruthy(pyOr(pyEq(pyLoadLocal(v_value, "value"), pyInt(0)), func() any {
						return pyCompareOp(">", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil), pyBinOp("**", pyInt(10), pyInt(12)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": aliquot_sum の値は 0 でない 1000000000000 以下の整数で書いてください")}, nil))
					}
					v_target = pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_value, "value")}, nil)
					panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyAttr(v_self, "_divisor_sum"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_target, "target"))})
				}
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyBinOp("**", pyInt(10), pyInt(12)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 1000000000000 以下で書いてください")}, nil))
				}
				v_proper = pyBinOp("-", pyCall(pyAttr(v_self, "_divisor_sum"), []any{pyLoadLocal(v_value, "value")}, nil), pyLoadLocal(v_value, "value"))
				if pyTruthy(pyEq(v_name, "is_abundant_number")) {
					panic(pyReturnSignal{value: pyCompareOp(">", pyLoadLocal(v_proper, "proper"), pyLoadLocal(v_value, "value"))})
				}
				panic(pyReturnSignal{value: pyCompareOp("<", pyLoadLocal(v_proper, "proper"), pyLoadLocal(v_value, "value"))})
			}
			if pyTruthy((!pyTruthy(func() bool {
				t84_cmp := pyInt(1)
				t85_cmp := pyLoadLocal(v_value, "value")
				if !pyCompareOp("<=", t84_cmp, t85_cmp) {
					return false
				}
				t86_cmp := pyBinOp("**", pyInt(10), pyInt(12))
				if !pyCompareOp("<=", t85_cmp, t86_cmp) {
					return false
				}
				return true
			}()))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_numeric_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は 1 から 1000000000000 までで書いてください")}, nil))
			}
			v_rest = pyLoadLocal(v_value, "value")
			v_divisor = pyInt(2)
			v_distinct = pyInt(0)
			v_total = pyInt(0)
			for pyTruthy(pyCompareOp("<=", pyBinOp("*", pyLoadLocal(v_divisor, "divisor"), pyLoadLocal(v_divisor, "divisor")), pyLoadLocal(v_rest, "rest"))) {
				t88_code := pyRunLoopBody(func() {
					if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
						v_distinct = pyAugAssign("+", pyLoadLocal(v_distinct, "distinct"), pyInt(1))
						for pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor")), pyInt(0))) {
							t90_code := pyRunLoopBody(func() {
								v_rest = pyAugAssign("//", pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_divisor, "divisor"))
								v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyInt(1))
								if pyTruthy(pyAnd(pyEq(v_name, "mobius_function"), func() any {
									return pyCompareOp(">", pyLoadLocal(v_total, "total"), pyLoadLocal(v_distinct, "distinct"))
								})) {
									panic(pyReturnSignal{value: pyInt(0)})
								}
							})
							if t90_code == 1 {
								break
							}
						}
					}
					v_divisor = pyAugAssign("+", pyLoadLocal(v_divisor, "divisor"), pyCond(pyTruthy(pyEq(pyLoadLocal(v_divisor, "divisor"), pyInt(2))), func() any { return pyInt(1) }, func() any { return pyInt(2) }))
				})
				if t88_code == 1 {
					break
				}
			}
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_rest, "rest"), pyInt(1))) {
				v_distinct = pyAugAssign("+", pyLoadLocal(v_distinct, "distinct"), pyInt(1))
				v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyInt(1))
			}
			if pyTruthy(pyEq(v_name, "mobius_function")) {
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyBinOp("%", pyLoadLocal(v_distinct, "distinct"), pyInt(2))), func() any { return pyUnary("-", pyInt(1)) }, func() any { return pyInt(1) })})
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyBinOp("%", pyLoadLocal(v_total, "total"), pyInt(2))), func() any { return pyUnary("-", pyInt(1)) }, func() any { return pyInt(1) })})
		})
	}}}, t1_classVars)
	asl__evaluator_numeric__NumericMixin = t91_class
}
