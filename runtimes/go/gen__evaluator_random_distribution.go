// 📌 生成コード: src/asl/_evaluator_random_distribution.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_random_distribution_AslRuntimeError any = pyUnbound
var asl__evaluator_random_distribution__RandomDistributionMixin any = pyUnbound
var asl__evaluator_random_distribution__is_number any = pyUnbound
var asl__evaluator_random_distribution_math any = pyUnbound

func aslInit__evaluator_random_distribution() {
	__name__ := "asl._evaluator_random_distribution"
	_ = __name__
	asl__evaluator_random_distribution_math = pyModuleOf("math")
	asl__evaluator_random_distribution_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_random_distribution__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t163_class := pyMakeClass("_RandomDistributionMixin", []any{}, map[string]*pyMethod{"_random_distribution_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_random_distribution_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v__ any = pyUnbound
		var v_accept any = pyUnbound
		var v_adjusted any = pyUnbound
		var v_alpha any = pyUnbound
		var v_alphas any = pyUnbound
		var v_amount_mean any = pyUnbound
		var v_angle any = pyUnbound
		var v_average any = pyUnbound
		var v_base any = pyUnbound
		var v_beta any = pyUnbound
		var v_candidate any = pyUnbound
		var v_cdf any = pyUnbound
		var v_check any = pyUnbound
		var v_checked any = pyUnbound
		var v_checked_alphas any = pyUnbound
		var v_checked_probabilities any = pyUnbound
		var v_chi_squared any = pyUnbound
		var v_chosen any = pyUnbound
		var v_concentration any = pyUnbound
		var v_cosine any = pyUnbound
		var v_count any = pyUnbound
		var v_counts any = pyUnbound
		var v_degrees any = pyUnbound
		var v_denominator any = pyUnbound
		var v_deviation any = pyUnbound
		var v_digit any = pyUnbound
		var v_drawn any = pyUnbound
		var v_draws any = pyUnbound
		var v_exponent any = pyUnbound
		var v_factor any = pyUnbound
		var v_failures any = pyUnbound
		var v_first any = pyUnbound
		var v_first_chi any = pyUnbound
		var v_first_degrees any = pyUnbound
		var v_first_mean any = pyUnbound
		var v_first_shape any = pyUnbound
		var v_flat any = pyUnbound
		var v_flat_area any = pyUnbound
		var v_found any = pyUnbound
		var v_fraction any = pyUnbound
		var v_generations any = pyUnbound
		var v_half any = pyUnbound
		var v_height any = pyUnbound
		var v_high any = pyUnbound
		var v_high_cdf any = pyUnbound
		var v_high_z any = pyUnbound
		var v_index any = pyUnbound
		var v_inner any = pyUnbound
		var v_left_area any = pyUnbound
		var v_left_mode any = pyUnbound
		var v_limit any = pyUnbound
		var v_location any = pyUnbound
		var v_low any = pyUnbound
		var v_low_cdf any = pyUnbound
		var v_low_z any = pyUnbound
		var v_lower any = pyUnbound
		var v_magnitude any = pyUnbound
		var v_maximum any = pyUnbound
		var v_mean any = pyUnbound
		var v_mean_angle any = pyUnbound
		var v_middle any = pyUnbound
		var v_mode any = pyUnbound
		var v_offset any = pyUnbound
		var v_point any = pyUnbound
		var v_poisson_mean any = pyUnbound
		var v_population any = pyUnbound
		var v_position any = pyUnbound
		var v_positions any = pyUnbound
		var v_probabilities any = pyUnbound
		var v_probability any = pyUnbound
		var v_product any = pyUnbound
		var v_radius any = pyUnbound
		var v_rate any = pyUnbound
		var v_ratio any = pyUnbound
		var v_remaining any = pyUnbound
		var v_remaining_successes any = pyUnbound
		var v_result any = pyUnbound
		var v_right_mode any = pyUnbound
		var v_running any = pyUnbound
		var v_scale any = pyUnbound
		var v_second any = pyUnbound
		var v_second_chi any = pyUnbound
		var v_second_degrees any = pyUnbound
		var v_second_mean any = pyUnbound
		var v_second_shape any = pyUnbound
		var v_shape any = pyUnbound
		var v_sides any = pyUnbound
		var v_sign any = pyUnbound
		var v_size any = pyUnbound
		var v_skew any = pyUnbound
		var v_span any = pyUnbound
		var v_split any = pyUnbound
		var v_squared any = pyUnbound
		var v_standard any = pyUnbound
		var v_steps any = pyUnbound
		var v_successes any = pyUnbound
		var v_survival any = pyUnbound
		var v_target any = pyUnbound
		var v_term any = pyUnbound
		var v_theta any = pyUnbound
		var v_total any = pyUnbound
		var v_total_drawn any = pyUnbound
		var v_total_probability any = pyUnbound
		var v_trials any = pyUnbound
		var v_unit any = pyUnbound
		var v_upper any = pyUnbound
		var v_value any = pyUnbound
		var v_walk any = pyUnbound
		var v_width any = pyUnbound
		var v_zero_probability any = pyUnbound
		_ = v__
		_ = v_accept
		_ = v_adjusted
		_ = v_alpha
		_ = v_alphas
		_ = v_amount_mean
		_ = v_angle
		_ = v_average
		_ = v_base
		_ = v_beta
		_ = v_candidate
		_ = v_cdf
		_ = v_check
		_ = v_checked
		_ = v_checked_alphas
		_ = v_checked_probabilities
		_ = v_chi_squared
		_ = v_chosen
		_ = v_concentration
		_ = v_cosine
		_ = v_count
		_ = v_counts
		_ = v_degrees
		_ = v_denominator
		_ = v_deviation
		_ = v_digit
		_ = v_drawn
		_ = v_draws
		_ = v_exponent
		_ = v_factor
		_ = v_failures
		_ = v_first
		_ = v_first_chi
		_ = v_first_degrees
		_ = v_first_mean
		_ = v_first_shape
		_ = v_flat
		_ = v_flat_area
		_ = v_found
		_ = v_fraction
		_ = v_generations
		_ = v_half
		_ = v_height
		_ = v_high
		_ = v_high_cdf
		_ = v_high_z
		_ = v_index
		_ = v_inner
		_ = v_left_area
		_ = v_left_mode
		_ = v_limit
		_ = v_line
		_ = v_location
		_ = v_low
		_ = v_low_cdf
		_ = v_low_z
		_ = v_lower
		_ = v_magnitude
		_ = v_maximum
		_ = v_mean
		_ = v_mean_angle
		_ = v_middle
		_ = v_mode
		_ = v_name
		_ = v_offset
		_ = v_point
		_ = v_poisson_mean
		_ = v_population
		_ = v_position
		_ = v_positions
		_ = v_probabilities
		_ = v_probability
		_ = v_product
		_ = v_radius
		_ = v_rate
		_ = v_ratio
		_ = v_remaining
		_ = v_remaining_successes
		_ = v_result
		_ = v_right_mode
		_ = v_running
		_ = v_scale
		_ = v_second
		_ = v_second_chi
		_ = v_second_degrees
		_ = v_second_mean
		_ = v_second_shape
		_ = v_self
		_ = v_shape
		_ = v_sides
		_ = v_sign
		_ = v_size
		_ = v_skew
		_ = v_span
		_ = v_split
		_ = v_squared
		_ = v_standard
		_ = v_steps
		_ = v_successes
		_ = v_survival
		_ = v_target
		_ = v_term
		_ = v_theta
		_ = v_total
		_ = v_total_drawn
		_ = v_total_probability
		_ = v_trials
		_ = v_unit
		_ = v_upper
		_ = v_value
		_ = v_values
		_ = v_walk
		_ = v_width
		_ = v_zero_probability
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "random_chance")) {
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability"))})
			}
			if pyTruthy(pyEq(v_name, "random_normal")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_deviation = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "標準偏差"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_deviation, "deviation"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_normal の標準偏差は0 以上で書いてください")}, nil))
				}
				v_first = pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))
				v_second = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				v_standard = pyBinOp("*", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", pyUnary("-", 2.0), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyLoadLocal(v_first, "first")}, nil))}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "cos"), []any{pyBinOp("*", pyBinOp("*", 2.0, pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi")), pyLoadLocal(v_second, "second"))}, nil))
				v_result = pyBinOp("+", pyLoadLocal(v_mean, "mean"), pyBinOp("*", pyLoadLocal(v_deviation, "deviation"), pyLoadLocal(v_standard, "standard")))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_normal の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_triangular")) {
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "上限"}, nil)
				v_mode = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(3))), func() any {
					return pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "最頻値"}, nil)
				}, func() any {
					return pyBinOp("/", pyBinOp("+", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")), 2.0)
				})
				if pyTruthy(pyOr(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")), func() any {
					return pyOr(pyCompareOp("<", pyLoadLocal(v_mode, "mode"), pyLoadLocal(v_low, "low")), func() any { return pyCompareOp(">", pyLoadLocal(v_mode, "mode"), pyLoadLocal(v_high, "high")) })
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_triangular は下限 <= 最頻値 <= 上限で書いてください")}, nil))
				}
				v_width = pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_triangular の範囲が大きすぎます")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				v_split = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_mode, "mode"), pyLoadLocal(v_low, "low")), pyLoadLocal(v_width, "width"))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_split, "split"))) {
					panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_low, "low"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", pyBinOp("*", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_width, "width")), pyBinOp("-", pyLoadLocal(v_mode, "mode"), pyLoadLocal(v_low, "low")))}, nil))})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_high, "high"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", pyBinOp("*", pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit")), pyLoadLocal(v_width, "width")), pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_mode, "mode")))}, nil))})
			}
			if pyTruthy(pyEq(v_name, "random_exponential")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_mean, "mean"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_exponential の平均は正の数値で書いてください")}, nil))
				}
				v_result = pyBinOp("*", pyUnary("-", pyLoadLocal(v_mean, "mean")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_exponential の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_poisson")) {
				v_average = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_average, "average"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_average, "average"), pyInt(100)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_poisson の平均は 0 から 100 までで書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_average, "average"), pyInt(0))) {
					_ = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					panic(pyReturnSignal{value: pyInt(0)})
				}
				v_limit = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyUnary("-", pyLoadLocal(v_average, "average"))}, nil)
				v_count = pyInt(0)
				v_product = 1.0
				for pyTruthy(true) {
					t4_code := pyRunLoopBody(func() {
						v_product = pyAugAssign("*", pyLoadLocal(v_product, "product"), pyCall(pyAttr(v_self, "_random_unit"), nil, nil))
						if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_product, "product"), pyLoadLocal(v_limit, "limit"))) {
							panic(pyReturnSignal{value: pyLoadLocal(v_count, "count")})
						}
						v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyInt(1))
					})
					if t4_code == 1 {
						break
					}
				}
			}
			if pyTruthy(pyEq(v_name, "random_binomial")) {
				v_trials = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "回数"}, nil)
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_trials, "trials"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_trials, "trials"), pyInt(1000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_binomial の回数は 0 から 1000000 までで書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_trials, "trials"), pyInt(0))) {
					_ = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					panic(pyReturnSignal{value: pyInt(0)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_trials, "trials")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t5_item, t6_ok := it0.next()
								if !t6_ok {
									it0 = nil
									return nil, false
								}
								v__ = t5_item
								if !(pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability")))) {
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
			if pyTruthy(pyEq(v_name, "random_geometric")) {
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_geometric の確率は0 より大きく書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(1))) {
					panic(pyReturnSignal{value: pyInt(1)})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyBuiltin("int"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "floor"), []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit"))}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_probability, "probability"))}, nil))}, nil)}, nil), pyInt(1))})
			}
			if pyTruthy(pyEq(v_name, "roll_dice")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "個数"}, nil)
				v_sides = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "面数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": roll_dice の個数は 0 から 10000 までで書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_sides, "sides"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": roll_dice の面数は 1 以上で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v__ any = pyUnbound
					_ = v__
					var items []any
					t7_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
					for {
						t8_item, t9_ok := t7_iter.next()
						if !t9_ok {
							break
						}
						v__ = t8_item
						items = append(items, pyBinOp("+", pyInt(1), pyCall(pyAttr(v_self, "_random_below"), []any{pyLoadLocal(v_sides, "sides")}, nil)))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_lottery")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "個数"}, nil)
				v_maximum = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "最大値"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_maximum, "maximum"), pyInt(1)), func() any {
					return pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyLoadLocal(v_maximum, "maximum")) })
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_lottery は最大値を 1 以上、個数を 0 から最大値までで書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_maximum, "maximum"), pyInt(1000000))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_lottery の最大値は 1000000 までで書いてください")}, nil))
				}
				v_positions = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_maximum, "maximum"), pyInt(1))}, nil)}, nil)
				t10_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
				for {
					t12_item, t13_ok := t10_iter.next()
					if !t13_ok {
						break
					}
					v_index = t12_item
					t14_code := pyRunLoopBody(func() {
						v_chosen = pyBinOp("+", pyLoadLocal(v_index, "index"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyLoadLocal(v_maximum, "maximum"), pyLoadLocal(v_index, "index"))}, nil))
						t15_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"), t15_unpack[0])
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen"), t15_unpack[1])
					})
					if t14_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_positions, "positions"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_lognormal")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_deviation = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "標準偏差"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_deviation, "deviation"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_lognormal の標準偏差は0 以上で書いてください")}, nil))
				}
				v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyBinOp("+", pyLoadLocal(v_mean, "mean"), pyBinOp("*", pyLoadLocal(v_deviation, "deviation"), pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)))}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_lognormal の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_beta")) {
				v_alpha = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "α"}, nil)
				v_beta = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "β"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_alpha, "alpha"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_beta, "beta"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_beta の α と β は正の数値で書いてください")}, nil))
				}
				v_first = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_alpha, "alpha")}, nil)
				v_second = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_beta, "beta")}, nil)
				v_total = pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_total, "total"), pyInt(0)), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_beta の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("/", pyLoadLocal(v_first, "first"), pyLoadLocal(v_total, "total"))})
			}
			if pyTruthy(pyEq(v_name, "random_gamma")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_gamma の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("*", pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_shape, "shape")}, nil), pyLoadLocal(v_scale, "scale"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_gamma の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_weibull")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_weibull の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("**", pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil)), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape"))))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_weibull の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_cauchy")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_cauchy の尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "tan"), []any{pyBinOp("*", pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"), pyBinOp("-", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5))}, nil)))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_cauchy の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_laplace")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_laplace の尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyBinOp("-", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)
				v_offset = pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_unit, "unit"), pyInt(0))), func() any {
					return pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyBinOp("*", 2.0, pyLoadLocal(v_unit, "unit"))}, nil))
				}, func() any {
					return pyBinOp("*", pyUnary("-", pyLoadLocal(v_scale, "scale")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyBinOp("*", pyUnary("-", 2.0), pyLoadLocal(v_unit, "unit"))}, nil))
				})
				v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyLoadLocal(v_offset, "offset"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_laplace の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_negative_binomial")) {
				v_successes = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "成功回数"}, nil)
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_successes, "successes"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_successes, "successes"), pyInt(1000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_negative_binomial の成功回数は 0 から 1000000 までで書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_negative_binomial の確率は 0 より大きく書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_successes, "successes"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_probability, "probability"), pyInt(1)) })) {
					_ = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					panic(pyReturnSignal{value: pyInt(0)})
				}
				v_denominator = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_probability, "probability"))}, nil)
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_successes, "successes")}, nil))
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
								v__ = t16_item
								return pyCall(pyBuiltin("int"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "floor"), []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil), pyLoadLocal(v_denominator, "denominator"))}, nil)}, nil), true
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
			if pyTruthy(pyEq(v_name, "random_hypergeometric")) {
				v_population = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "全体の個数"}, nil)
				v_successes = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "当たりの個数"}, nil)
				v_draws = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "引く個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_population, "population"), pyInt(0)), func() any {
					return pyOr(pyCompareOp("<", pyLoadLocal(v_successes, "successes"), pyInt(0)), func() any {
						return pyOr(pyCompareOp(">", pyLoadLocal(v_successes, "successes"), pyLoadLocal(v_population, "population")), func() any {
							return pyOr(pyCompareOp("<", pyLoadLocal(v_draws, "draws"), pyInt(0)), func() any {
								return pyOr(pyCompareOp(">", pyLoadLocal(v_draws, "draws"), pyLoadLocal(v_population, "population")), func() any { return pyCompareOp(">", pyLoadLocal(v_draws, "draws"), pyInt(1000000)) })
							})
						})
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_hypergeometric は全体の個数を 0 以上、当たりと引く個数を 0 から全体の個数まで（引く個数は 1000000 まで）で書いてください")}, nil))
				}
				v_remaining = pyLoadLocal(v_population, "population")
				v_remaining_successes = pyLoadLocal(v_successes, "successes")
				v_found = pyInt(0)
				t18_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_draws, "draws")}, nil))
				for {
					t20_item, t21_ok := t18_iter.next()
					if !t21_ok {
						break
					}
					v__ = t20_item
					t22_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp("<", pyBinOp("*", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_remaining, "remaining")), pyLoadLocal(v_remaining_successes, "remaining_successes"))) {
							v_found = pyAugAssign("+", pyLoadLocal(v_found, "found"), pyInt(1))
							v_remaining_successes = pyAugAssign("-", pyLoadLocal(v_remaining_successes, "remaining_successes"), pyInt(1))
						}
						v_remaining = pyAugAssign("-", pyLoadLocal(v_remaining, "remaining"), pyInt(1))
					})
					if t22_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_found, "found")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_student_t", "random_chi_squared"}}, v_name)) {
				v_degrees = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "自由度"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_degrees, "degrees"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の自由度は正の数値で書いてください")}, nil))
				}
				v_chi_squared = pyBinOp("*", 2.0, pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyBinOp("/", pyLoadLocal(v_degrees, "degrees"), 2.0)}, nil))
				if pyTruthy(pyEq(v_name, "random_chi_squared")) {
					v_result = pyLoadLocal(v_chi_squared, "chi_squared")
				} else {
					v_denominator = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("/", pyLoadLocal(v_chi_squared, "chi_squared"), pyLoadLocal(v_degrees, "degrees"))}, nil)
					if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
					}
					v_result = pyBinOp("/", pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil), pyLoadLocal(v_denominator, "denominator"))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_f_distribution")) {
				v_first_degrees = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "1 つ目の自由度"}, nil)
				v_second_degrees = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "2 つ目の自由度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_first_degrees, "first_degrees"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_second_degrees, "second_degrees"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の自由度はどちらも正の数値で書いてください")}, nil))
				}
				v_first_chi = pyBinOp("*", 2.0, pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyBinOp("/", pyLoadLocal(v_first_degrees, "first_degrees"), 2.0)}, nil))
				v_second_chi = pyBinOp("*", 2.0, pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyBinOp("/", pyLoadLocal(v_second_degrees, "second_degrees"), 2.0)}, nil))
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_second_chi, "second_chi"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				v_result = pyBinOp("/", pyBinOp("/", pyLoadLocal(v_first_chi, "first_chi"), pyLoadLocal(v_first_degrees, "first_degrees")), pyBinOp("/", pyLoadLocal(v_second_chi, "second_chi"), pyLoadLocal(v_second_degrees, "second_degrees")))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_pareto")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("/", pyLoadLocal(v_scale, "scale"), pyBinOp("**", pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape"))))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_rayleigh")) {
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", pyUnary("-", 2.0), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil))}, nil))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_gumbel", "random_logistic"}}, v_name)) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				for pyTruthy(pyEq(pyLoadLocal(v_unit, "unit"), pyInt(0))) {
					t24_code := pyRunLoopBody(func() {
						v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					})
					if t24_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "random_gumbel")) {
					v_result = pyBinOp("-", pyLoadLocal(v_location, "location"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyLoadLocal(v_unit, "unit")}, nil))}, nil)))
				} else {
					v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("/", pyLoadLocal(v_unit, "unit"), pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit")))}, nil)))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_beta_prime")) {
				v_alpha = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "α"}, nil)
				v_beta = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "β"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_alpha, "alpha"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_beta, "beta"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の α と β は正の数値で書いてください")}, nil))
				}
				v_first = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_alpha, "alpha")}, nil)
				v_second = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_beta, "beta")}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_second, "second"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				v_result = pyBinOp("/", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_burr")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_exponent = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "指数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_exponent, "exponent"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形と指数は正の数値で書いてください")}, nil))
				}
				v_result = pyBinOp("**", pyBinOp("-", pyBinOp("**", pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), pyBinOp("/", pyUnary("-", 1.0), pyLoadLocal(v_exponent, "exponent"))), 1.0), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape")))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_frechet")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				for pyTruthy(pyEq(pyLoadLocal(v_unit, "unit"), pyInt(0))) {
					t26_code := pyRunLoopBody(func() {
						v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					})
					if t26_code == 1 {
						break
					}
				}
				v_result = pyBinOp("/", pyLoadLocal(v_scale, "scale"), pyBinOp("**", pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyLoadLocal(v_unit, "unit")}, nil)), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape"))))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_gompertz")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形と尺度は正の数値で書いてください")}, nil))
				}
				v_result = pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyBinOp("*", pyBinOp("/", pyUnary("-", pyLoadLocal(v_shape, "shape")), pyLoadLocal(v_scale, "scale")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil))}, nil), pyLoadLocal(v_shape, "shape"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_power")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正の数値で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("**", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape")))})
			}
			if pyTruthy(pyEq(v_name, "random_von_mises")) {
				v_mean_angle = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均の角度"}, nil)
				v_concentration = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "集中度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_concentration, "concentration"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_concentration, "concentration"), pyInt(1000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の集中度は 0 から 1000000 までで書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_concentration, "concentration"), pyInt(0))) {
					v_angle = pyBinOp("+", pyLoadLocal(v_mean_angle, "mean_angle"), pyBinOp("*", pyBinOp("-", pyBinOp("*", 2.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), 1.0), pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi")))
				} else {
					v_adjusted = pyBinOp("+", 1.0, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("+", 1.0, pyBinOp("*", 4.0, pyBinOp("**", pyLoadLocal(v_concentration, "concentration"), pyInt(2))))}, nil))
					v_ratio = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_adjusted, "adjusted"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", 2.0, pyLoadLocal(v_adjusted, "adjusted"))}, nil)), pyBinOp("*", 2.0, pyLoadLocal(v_concentration, "concentration")))
					v_radius = pyBinOp("/", pyBinOp("+", 1.0, pyBinOp("**", pyLoadLocal(v_ratio, "ratio"), pyInt(2))), pyBinOp("*", 2.0, pyLoadLocal(v_ratio, "ratio")))
					for pyTruthy(true) {
						t28_code := pyRunLoopBody(func() {
							v_cosine = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "cos"), []any{pyBinOp("*", pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"), pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil)
							v_fraction = pyBinOp("/", pyBinOp("+", 1.0, pyBinOp("*", pyLoadLocal(v_radius, "radius"), pyLoadLocal(v_cosine, "cosine"))), pyBinOp("+", pyLoadLocal(v_radius, "radius"), pyLoadLocal(v_cosine, "cosine")))
							v_check = pyBinOp("*", pyLoadLocal(v_concentration, "concentration"), pyBinOp("-", pyLoadLocal(v_radius, "radius"), pyLoadLocal(v_fraction, "fraction")))
							v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
							if pyTruthy(pyOr(pyCompareOp(">", pyBinOp("*", pyLoadLocal(v_check, "check"), pyBinOp("-", 2.0, pyLoadLocal(v_check, "check"))), pyLoadLocal(v_unit, "unit")), func() any {
								return pyAnd(pyCompareOp(">", pyLoadLocal(v_unit, "unit"), pyInt(0)), func() any {
									return pyCompareOp(">=", pyBinOp("-", pyBinOp("+", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("/", pyLoadLocal(v_check, "check"), pyLoadLocal(v_unit, "unit"))}, nil), 1.0), pyLoadLocal(v_check, "check")), pyInt(0))
								})
							})) {
								panic(pyBreakSignal{})
							}
						})
						if t28_code == 1 {
							break
						}
					}
					v_sign = pyCond(pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)), func() any { return pyUnary("-", 1.0) }, func() any { return 1.0 })
					v_angle = pyBinOp("+", pyLoadLocal(v_mean_angle, "mean_angle"), pyBinOp("*", pyLoadLocal(v_sign, "sign"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "acos"), []any{pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyLoadLocal(v_fraction, "fraction")}, nil)}, nil)}, nil)))
				}
				v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "atan2"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sin"), []any{pyLoadLocal(v_angle, "angle")}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "cos"), []any{pyLoadLocal(v_angle, "angle")}, nil)}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_result, "result"), pyUnary("-", pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi")))) {
					v_result = pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi")
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_inverse_gaussian")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "形"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_mean, "mean"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均と形は正の数値で書いてください")}, nil))
				}
				v_standard = pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)
				v_squared = pyBinOp("**", pyLoadLocal(v_standard, "standard"), pyInt(2))
				v_candidate = pyBinOp("-", pyBinOp("+", pyLoadLocal(v_mean, "mean"), pyBinOp("/", pyBinOp("*", pyBinOp("**", pyLoadLocal(v_mean, "mean"), pyInt(2)), pyLoadLocal(v_squared, "squared")), pyBinOp("*", 2.0, pyLoadLocal(v_shape, "shape")))), pyBinOp("*", pyBinOp("/", pyLoadLocal(v_mean, "mean"), pyBinOp("*", 2.0, pyLoadLocal(v_shape, "shape"))), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("+", pyBinOp("*", pyBinOp("*", pyBinOp("*", 4.0, pyLoadLocal(v_mean, "mean")), pyLoadLocal(v_shape, "shape")), pyLoadLocal(v_squared, "squared")), pyBinOp("*", pyBinOp("**", pyLoadLocal(v_mean, "mean"), pyInt(2)), pyBinOp("**", pyLoadLocal(v_squared, "squared"), pyInt(2))))}, nil)))
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_candidate, "candidate"), pyInt(0)), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				if pyTruthy(pyCompareOp("<=", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyBinOp("/", pyLoadLocal(v_mean, "mean"), pyBinOp("+", pyLoadLocal(v_mean, "mean"), pyLoadLocal(v_candidate, "candidate"))))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_candidate, "candidate")})
				}
				v_result = pyBinOp("/", pyBinOp("**", pyLoadLocal(v_mean, "mean"), pyInt(2)), pyLoadLocal(v_candidate, "candidate"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_bernoulli")) {
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })})
			}
			if pyTruthy(pyEq(v_name, "random_rademacher")) {
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)), func() any { return pyUnary("-", pyInt(1)) }, func() any { return pyInt(1) })})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_half_normal", "random_half_cauchy", "random_maxwell"}}, v_name)) {
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "random_half_normal")) {
					v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyBuiltin("abs"), []any{pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)}, nil))
				} else {
					if pyTruthy(pyEq(v_name, "random_half_cauchy")) {
						v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "tan"), []any{pyBinOp("*", pyBinOp("/", pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"), 2.0), pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil))
					} else {
						v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "fsum"), []any{func() any {
							var v__ any = pyUnbound
							_ = v__
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3)}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t29_item, t30_ok := it0.next()
										if !t30_ok {
											it0 = nil
											return nil, false
										}
										v__ = t29_item
										return pyBinOp("**", pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil), pyInt(2)), true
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
						}()}, nil)}, nil))
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_nakagami")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_shape, "shape")}, nil), pyLoadLocal(v_shape, "shape"))}, nil))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_rice")) {
				v_offset = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "ずれ"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_offset, "offset"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のずれと尺度は 0 以上で書いてください")}, nil))
				}
				v_first = pyBinOp("+", pyLoadLocal(v_offset, "offset"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)))
				v_second = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil))
				v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "hypot"), []any{pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second")}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_levy")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_standard = pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)
				for pyTruthy(pyEq(pyLoadLocal(v_standard, "standard"), pyInt(0))) {
					t32_code := pyRunLoopBody(func() {
						v_standard = pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)
					})
					if t32_code == 1 {
						break
					}
				}
				v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyBinOp("/", pyLoadLocal(v_scale, "scale"), pyBinOp("**", pyLoadLocal(v_standard, "standard"), pyInt(2))))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_log_series")) {
				v_probability = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "確率"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_probability, "probability"), pyInt(0)), func() any { return pyCompareOp(">=", pyLoadLocal(v_probability, "probability"), pyInt(1)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は 0 以上 1 未満で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					panic(pyReturnSignal{value: pyInt(1)})
				}
				v_factor = pyBinOp("/", pyUnary("-", 1.0), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyUnary("-", pyLoadLocal(v_probability, "probability"))}, nil))
				v_term = pyBinOp("*", pyLoadLocal(v_factor, "factor"), pyLoadLocal(v_probability, "probability"))
				v_total = pyLoadLocal(v_term, "term")
				v_value = pyInt(1)
				for pyTruthy(pyCompareOp(">=", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_total, "total"))) {
					t34_code := pyRunLoopBody(func() {
						v_value = pyAugAssign("+", pyLoadLocal(v_value, "value"), pyInt(1))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(10000000))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
						v_term = pyAugAssign("*", pyLoadLocal(v_term, "term"), pyBinOp("/", pyBinOp("*", pyLoadLocal(v_probability, "probability"), pyBinOp("-", pyLoadLocal(v_value, "value"), pyInt(1))), pyLoadLocal(v_value, "value")))
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_term, "term"))
					})
					if t34_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_name, "random_zipf")) {
				v_exponent = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "指数"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_exponent, "exponent"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の指数は 1 より大きい数値で書いてください")}, nil))
				}
				for pyTruthy(true) {
					t36_code := pyRunLoopBody(func() {
						v_candidate = pyBinOp("**", pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), pyBinOp("/", pyUnary("-", 1.0), pyBinOp("-", pyLoadLocal(v_exponent, "exponent"), 1.0)))
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_candidate, "candidate")}, nil))), func() any { return pyCompareOp(">", pyLoadLocal(v_candidate, "candidate"), pyInt(1000000000000000)) })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
						v_value = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)
						v_accept = pyBinOp("/", pyBinOp("-", 1.0, pyBinOp("**", 2.0, pyBinOp("-", 1.0, pyLoadLocal(v_exponent, "exponent")))), pyBinOp("*", pyLoadLocal(v_value, "value"), pyBinOp("-", 1.0, pyBinOp("**", pyBinOp("/", pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_value, "value"), 1.0)), pyBinOp("-", pyLoadLocal(v_exponent, "exponent"), 1.0)))))
						if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_accept, "accept"))) {
							panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
						}
					})
					if t36_code == 1 {
						break
					}
				}
			}
			if pyTruthy(pyEq(v_name, "random_kumaraswamy")) {
				v_alpha = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "α"}, nil)
				v_beta = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "β"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_alpha, "alpha"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_beta, "beta"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の α と β は正の数値で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("**", pyBinOp("-", 1.0, pyBinOp("**", pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), pyBinOp("/", 1.0, pyLoadLocal(v_beta, "beta")))), pyBinOp("/", 1.0, pyLoadLocal(v_alpha, "alpha")))})
			}
			if pyTruthy(pyEq(v_name, "random_arcsine")) {
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				v_width = pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_low, "low"), pyBinOp("*", pyLoadLocal(v_width, "width"), pyBinOp("**", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sin"), []any{pyBinOp("*", pyBinOp("/", pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"), 2.0), pyLoadLocal(v_unit, "unit"))}, nil), pyInt(2))))})
			}
			if pyTruthy(pyEq(v_name, "random_wigner_semicircle")) {
				v_radius = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "半径"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_radius, "radius"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の半径は 0 以上で書いてください")}, nil))
				}
				for pyTruthy(true) {
					t38_code := pyRunLoopBody(func() {
						v_position = pyBinOp("-", pyBinOp("*", 2.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), 1.0)
						v_height = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
						if pyTruthy(pyCompareOp("<=", pyBinOp("**", pyLoadLocal(v_height, "height"), pyInt(2)), pyBinOp("-", 1.0, pyBinOp("**", pyLoadLocal(v_position, "position"), pyInt(2))))) {
							panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_radius, "radius"), pyLoadLocal(v_position, "position"))})
						}
					})
					if t38_code == 1 {
						break
					}
				}
			}
			if pyTruthy(pyEq(v_name, "random_yule_simon")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正の数値で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				v_term = pyBinOp("/", pyLoadLocal(v_shape, "shape"), pyBinOp("+", pyLoadLocal(v_shape, "shape"), 1.0))
				v_total = pyLoadLocal(v_term, "term")
				v_value = pyInt(1)
				for pyTruthy(pyCompareOp(">=", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_total, "total"))) {
					t40_code := pyRunLoopBody(func() {
						v_value = pyAugAssign("+", pyLoadLocal(v_value, "value"), pyInt(1))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(10000000))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
						v_term = pyAugAssign("*", pyLoadLocal(v_term, "term"), pyBinOp("/", pyBinOp("-", pyLoadLocal(v_value, "value"), pyInt(1)), pyBinOp("+", pyLoadLocal(v_value, "value"), pyLoadLocal(v_shape, "shape"))))
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_term, "term"))
					})
					if t40_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_name, "random_borel")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_mean, "mean"), pyInt(0)), func() any { return pyCompareOp(">=", pyLoadLocal(v_mean, "mean"), pyInt(1)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均は 0 以上 1 未満で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_mean, "mean"), pyInt(0))) {
					panic(pyReturnSignal{value: pyInt(1)})
				}
				v_term = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyUnary("-", pyLoadLocal(v_mean, "mean"))}, nil)
				v_total = pyLoadLocal(v_term, "term")
				v_value = pyInt(1)
				for pyTruthy(pyCompareOp(">=", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_total, "total"))) {
					t42_code := pyRunLoopBody(func() {
						v_value = pyAugAssign("+", pyLoadLocal(v_value, "value"), pyInt(1))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(10000000))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
						v_term = pyAugAssign("*", pyLoadLocal(v_term, "term"), pyCond(pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(2))), func() any {
							return pyBinOp("*", pyBinOp("*", pyLoadLocal(v_mean, "mean"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyUnary("-", pyLoadLocal(v_mean, "mean"))}, nil)), pyBinOp("**", pyBinOp("+", 1.0, pyBinOp("/", 1.0, pyBinOp("-", pyLoadLocal(v_value, "value"), pyInt(1)))), pyBinOp("-", pyLoadLocal(v_value, "value"), pyInt(2))))
						}, func() any {
							return pyBinOp("*", pyLoadLocal(v_mean, "mean"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyUnary("-", pyLoadLocal(v_mean, "mean"))}, nil))
						}))
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_term, "term"))
					})
					if t42_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_name, "random_beta_binomial")) {
				v_trials = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "回数"}, nil)
				v_alpha = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "α"}, nil)
				v_beta = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "β"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_trials, "trials"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_trials, "trials"), pyInt(1000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の回数は 0 から 1000000 までで書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_alpha, "alpha"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_beta, "beta"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の α と β は正の数値で書いてください")}, nil))
				}
				v_first = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_alpha, "alpha")}, nil)
				v_second = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_beta, "beta")}, nil)
				if pyTruthy(pyCompareOp("<=", pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second")), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				v_probability = pyBinOp("/", pyLoadLocal(v_first, "first"), pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_trials, "trials")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t43_item, t44_ok := it0.next()
								if !t44_ok {
									it0 = nil
									return nil, false
								}
								v__ = t43_item
								if !(pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability")))) {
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
			if pyTruthy(pyEq(v_name, "random_zero_inflated_poisson")) {
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_average = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "平均"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_average, "average"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_average, "average"), pyInt(100)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均は 0 から 100 までで書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability"))) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_average, "average"), pyInt(0))) {
					_ = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					panic(pyReturnSignal{value: pyInt(0)})
				}
				v_limit = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyUnary("-", pyLoadLocal(v_average, "average"))}, nil)
				v_count = pyInt(0)
				v_product = 1.0
				for pyTruthy(true) {
					t46_code := pyRunLoopBody(func() {
						v_product = pyAugAssign("*", pyLoadLocal(v_product, "product"), pyCall(pyAttr(v_self, "_random_unit"), nil, nil))
						if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_product, "product"), pyLoadLocal(v_limit, "limit"))) {
							panic(pyReturnSignal{value: pyLoadLocal(v_count, "count")})
						}
						v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyInt(1))
					})
					if t46_code == 1 {
						break
					}
				}
			}
			if pyTruthy(pyEq(v_name, "random_truncated_normal")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_deviation = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "標準偏差"}, nil)
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_deviation, "deviation"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の標準偏差は正の数値で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限より小さい数値で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				v_low_z = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_low, "low"), pyLoadLocal(v_mean, "mean")), pyLoadLocal(v_deviation, "deviation"))
				v_high_z = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_mean, "mean")), pyLoadLocal(v_deviation, "deviation"))
				if pyTruthy((!pyTruthy(pyAnd(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_low_z, "low_z")}, nil), func() any {
					return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_high_z, "high_z")}, nil)
				})))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				v_low_cdf = pyBinOp("*", 0.5, pyBinOp("+", 1.0, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "erf"), []any{pyBinOp("/", pyLoadLocal(v_low_z, "low_z"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{2.0}, nil))}, nil)))
				v_high_cdf = pyBinOp("*", 0.5, pyBinOp("+", 1.0, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "erf"), []any{pyBinOp("/", pyLoadLocal(v_high_z, "high_z"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{2.0}, nil))}, nil)))
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_high_cdf, "high_cdf"), pyLoadLocal(v_low_cdf, "low_cdf"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が平均から遠すぎます")}, nil))
				}
				v_target = pyBinOp("+", pyLoadLocal(v_low_cdf, "low_cdf"), pyBinOp("*", pyLoadLocal(v_unit, "unit"), pyBinOp("-", pyLoadLocal(v_high_cdf, "high_cdf"), pyLoadLocal(v_low_cdf, "low_cdf"))))
				v_lower = pyLoadLocal(v_low_z, "low_z")
				v_upper = pyLoadLocal(v_high_z, "high_z")
				t47_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(100)}, nil))
				for {
					t49_item, t50_ok := t47_iter.next()
					if !t50_ok {
						break
					}
					v__ = t49_item
					t51_code := pyRunLoopBody(func() {
						v_middle = pyBinOp("/", pyBinOp("+", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper")), 2.0)
						v_cdf = pyBinOp("*", 0.5, pyBinOp("+", 1.0, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "erf"), []any{pyBinOp("/", pyLoadLocal(v_middle, "middle"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{2.0}, nil))}, nil)))
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_cdf, "cdf"), pyLoadLocal(v_target, "target"))) {
							v_lower = pyLoadLocal(v_middle, "middle")
						} else {
							v_upper = pyLoadLocal(v_middle, "middle")
						}
					})
					if t51_code == 1 {
						break
					}
				}
				v_result = pyBinOp("+", pyLoadLocal(v_mean, "mean"), pyBinOp("/", pyBinOp("*", pyLoadLocal(v_deviation, "deviation"), pyBinOp("+", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper"))), 2.0))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_low, "low"), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_high, "high"), pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_erlang")) {
				v_shape = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_shape, "shape"), pyInt(1)), func() any { return pyCompareOp(">", pyLoadLocal(v_shape, "shape"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は 1 から 10000 までの整数で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("*", pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_shape, "shape")}, nil)}, nil), pyLoadLocal(v_scale, "scale"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_inverse_gamma")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_drawn = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_shape, "shape")}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_drawn, "drawn"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				v_result = pyBinOp("/", pyLoadLocal(v_scale, "scale"), pyLoadLocal(v_drawn, "drawn"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_lomax")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("-", pyBinOp("**", pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), pyBinOp("/", pyUnary("-", 1.0), pyLoadLocal(v_shape, "shape"))), 1.0))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_hypsecant")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				for pyTruthy(pyEq(pyLoadLocal(v_unit, "unit"), pyInt(0))) {
					t53_code := pyRunLoopBody(func() {
						v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					})
					if t53_code == 1 {
						break
					}
				}
				v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyBinOp("*", pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("/", 2.0, pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"))), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "tan"), []any{pyBinOp("*", pyBinOp("/", pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"), 2.0), pyLoadLocal(v_unit, "unit"))}, nil)}, nil)))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_half_logistic")) {
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("/", pyBinOp("+", 1.0, pyLoadLocal(v_unit, "unit")), pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit")))}, nil))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_reciprocal")) {
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_low, "low"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " は 0 より大きい下限から 上限までで書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				v_result = pyBinOp("*", pyLoadLocal(v_low, "low"), pyBinOp("**", pyBinOp("/", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")), pyLoadLocal(v_unit, "unit")))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_high, "high"), pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_low, "low"), pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_skellam")) {
				v_first_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "1 つ目の平均"}, nil)
				v_second_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "2 つ目の平均"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_first_mean, "first_mean"), pyInt(0)), func() any {
					return pyOr(pyCompareOp(">", pyLoadLocal(v_first_mean, "first_mean"), pyInt(100)), func() any {
						return pyOr(pyCompareOp("<", pyLoadLocal(v_second_mean, "second_mean"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_second_mean, "second_mean"), pyInt(100)) })
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均はどちらも 0 から 100 までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_first_mean, "first_mean")}, nil), pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_second_mean, "second_mean")}, nil))})
			}
			if pyTruthy(pyEq(v_name, "random_sibuya")) {
				v_theta = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "θ"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_theta, "theta"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_theta, "theta"), pyInt(1)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の θ は 0 より大きく 1 以下で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				v_term = pyLoadLocal(v_theta, "theta")
				v_total = pyLoadLocal(v_term, "term")
				v_value = pyInt(1)
				for pyTruthy(pyCompareOp(">=", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_total, "total"))) {
					t55_code := pyRunLoopBody(func() {
						v_value = pyAugAssign("+", pyLoadLocal(v_value, "value"), pyInt(1))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(10000000))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
						v_term = pyAugAssign("*", pyLoadLocal(v_term, "term"), pyBinOp("/", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_value, "value"), pyInt(1)), pyLoadLocal(v_theta, "theta")), pyLoadLocal(v_value, "value")))
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_term, "term"))
					})
					if t55_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_name, "random_chi")) {
				v_degrees = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "自由度"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_degrees, "degrees"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の自由度は正の数値で書いてください")}, nil))
				}
				v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", 2.0, pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyBinOp("/", pyLoadLocal(v_degrees, "degrees"), 2.0)}, nil))}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_log_logistic")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				for pyTruthy(pyEq(pyLoadLocal(v_unit, "unit"), pyInt(0))) {
					t57_code := pyRunLoopBody(func() {
						v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					})
					if t57_code == 1 {
						break
					}
				}
				v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("**", pyBinOp("/", pyLoadLocal(v_unit, "unit"), pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit"))), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape"))))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_birnbaum_saunders")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_half = pyBinOp("/", pyBinOp("*", pyLoadLocal(v_shape, "shape"), pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)), 2.0)
				v_result = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("**", pyBinOp("+", pyLoadLocal(v_half, "half"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("+", pyBinOp("**", pyLoadLocal(v_half, "half"), pyInt(2)), 1.0)}, nil)), pyInt(2)))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_raised_cosine")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_location, "location")})
				}
				v_lower = pyUnary("-", 1.0)
				v_upper = 1.0
				t58_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(100)}, nil))
				for {
					t60_item, t61_ok := t58_iter.next()
					if !t61_ok {
						break
					}
					v__ = t60_item
					t62_code := pyRunLoopBody(func() {
						v_middle = pyBinOp("/", pyBinOp("+", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper")), 2.0)
						v_cdf = pyBinOp("*", 0.5, pyBinOp("+", pyBinOp("+", 1.0, pyLoadLocal(v_middle, "middle")), pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sin"), []any{pyBinOp("*", pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"), pyLoadLocal(v_middle, "middle"))}, nil), pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi"))))
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_cdf, "cdf"), pyLoadLocal(v_unit, "unit"))) {
							v_lower = pyLoadLocal(v_middle, "middle")
						} else {
							v_upper = pyLoadLocal(v_middle, "middle")
						}
					})
					if t62_code == 1 {
						break
					}
				}
				v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyBinOp("/", pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("+", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper"))), 2.0))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyBinOp("-", pyLoadLocal(v_location, "location"), pyLoadLocal(v_scale, "scale")), pyCall(pyBuiltin("min"), []any{pyBinOp("+", pyLoadLocal(v_location, "location"), pyLoadLocal(v_scale, "scale")), pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_continuous_bernoulli")) {
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					panic(pyReturnSignal{value: 0.0})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(1))) {
					panic(pyReturnSignal{value: 1.0})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), 0.5)) {
					panic(pyReturnSignal{value: pyLoadLocal(v_unit, "unit")})
				}
				v_result = pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("+", 1.0, pyBinOp("/", pyBinOp("*", pyLoadLocal(v_unit, "unit"), pyBinOp("-", pyBinOp("*", 2.0, pyLoadLocal(v_probability, "probability")), 1.0)), pyBinOp("-", 1.0, pyLoadLocal(v_probability, "probability"))))}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("/", pyLoadLocal(v_probability, "probability"), pyBinOp("-", 1.0, pyLoadLocal(v_probability, "probability")))}, nil))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyBuiltin("min"), []any{1.0, pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_irwin_hall", "random_bates"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(1)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 1 から 10000 までの整数で書いてください")}, nil))
				}
				v_total = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "fsum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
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
								v__ = t63_item
								return pyCall(pyAttr(v_self, "_random_unit"), nil, nil), true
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
				if pyTruthy(pyEq(v_name, "random_bates")) {
					panic(pyReturnSignal{value: pyBinOp("/", pyLoadLocal(v_total, "total"), pyLoadLocal(v_count, "count"))})
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_total, "total")})
			}
			if pyTruthy(pyEq(v_name, "random_poisson_binomial")) {
				v_probabilities = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_probabilities, "probabilities")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は空でないリストで書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_probabilities, "probabilities")}, nil), pyInt(1000000))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は 1000000 個までで書いてください")}, nil))
				}
				v_checked = func() any {
					var v_probability any = pyUnbound
					_ = v_probability
					var items []any
					t65_iter := pyIterate(pyLoadLocal(v_probabilities, "probabilities"))
					for {
						t66_item, t67_ok := t65_iter.next()
						if !t67_ok {
							break
						}
						v_probability = t66_item
						items = append(items, pyCall(pyAttr(v_self, "_probability"), []any{pyLoadLocal(v_probability, "probability"), v_line, v_name}, nil))
					}
					return &pyList{items: items}
				}()
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_probability any = pyUnbound
					_ = v_probability
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_checked, "checked"))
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
								v_probability = t68_item
								if !(pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability")))) {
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
			if pyTruthy(pyEq(v_name, "random_exponential_power")) {
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "形"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の形は正、尺度は 0 以上で書いてください")}, nil))
				}
				v_magnitude = pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("**", pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape"))}, nil), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape"))))
				if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)) {
					v_magnitude = pyUnary("-", pyLoadLocal(v_magnitude, "magnitude"))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_magnitude, "magnitude")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_magnitude, "magnitude")})
			}
			if pyTruthy(pyEq(v_name, "random_moyal")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				for pyTruthy(pyEq(pyLoadLocal(v_unit, "unit"), pyInt(0))) {
					t71_code := pyRunLoopBody(func() {
						v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					})
					if t71_code == 1 {
						break
					}
				}
				v_result = pyBinOp("-", pyLoadLocal(v_location, "location"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("*", pyUnary("-", 2.0), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyLoadLocal(v_unit, "unit")}, nil))}, nil)))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_asymmetric_laplace")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				v_skew = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "偏り"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_skew, "skew"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上、偏りは正の数値で書いてください")}, nil))
				}
				v_first = pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil))
				v_second = pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil))
				v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyBinOp("-", pyBinOp("/", pyLoadLocal(v_first, "first"), pyLoadLocal(v_skew, "skew")), pyBinOp("*", pyLoadLocal(v_skew, "skew"), pyLoadLocal(v_second, "second")))))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_hermite")) {
				v_first_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "1 つ目の平均"}, nil)
				v_second_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "2 つ目の平均"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_first_mean, "first_mean"), pyInt(0)), func() any {
					return pyOr(pyCompareOp(">", pyLoadLocal(v_first_mean, "first_mean"), pyInt(100)), func() any {
						return pyOr(pyCompareOp("<", pyLoadLocal(v_second_mean, "second_mean"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_second_mean, "second_mean"), pyInt(100)) })
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均はどちらも 0 から 100 までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_first_mean, "first_mean")}, nil), pyBinOp("*", pyInt(2), pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_second_mean, "second_mean")}, nil)))})
			}
			if pyTruthy(pyEq(v_name, "random_polya_aeppli")) {
				v_average = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_average, "average"), pyInt(0)), func() any {
					return pyOr(pyCompareOp(">", pyLoadLocal(v_average, "average"), pyInt(100)), func() any { return pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0)) })
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均は 0 から 100 まで、確率は 0 より大きく 1 以下で書いてください")}, nil))
				}
				v_total = pyInt(0)
				t72_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_average, "average")}, nil)}, nil))
				for {
					t74_item, t75_ok := t72_iter.next()
					if !t75_ok {
						break
					}
					v__ = t74_item
					t76_code := pyRunLoopBody(func() {
						v_size = pyInt(1)
						for pyTruthy(pyCompareOp(">=", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability"))) {
							t78_code := pyRunLoopBody(func() {
								v_size = pyAugAssign("+", pyLoadLocal(v_size, "size"), pyInt(1))
								if pyTruthy(pyCompareOp(">", pyLoadLocal(v_size, "size"), pyInt(10000000))) {
									pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
								}
							})
							if t78_code == 1 {
								break
							}
						}
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_size, "size"))
					})
					if t76_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_total, "total")})
			}
			if pyTruthy(pyEq(v_name, "random_neyman_type_a")) {
				v_average = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_inner = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "内側の平均"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_average, "average"), pyInt(0)), func() any {
					return pyOr(pyCompareOp(">", pyLoadLocal(v_average, "average"), pyInt(100)), func() any {
						return pyOr(pyCompareOp("<", pyLoadLocal(v_inner, "inner"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_inner, "inner"), pyInt(100)) })
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均と内側の平均はどちらも 0 から 100 までで書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_average, "average")}, nil)}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t79_item, t80_ok := it0.next()
								if !t80_ok {
									it0 = nil
									return nil, false
								}
								v__ = t79_item
								return pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_inner, "inner")}, nil), true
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
			if pyTruthy(pyEq(v_name, "random_discrete_uniform")) {
				v_low = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">=", pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")), pyBinOp("<<", pyInt(1), pyInt(64)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_low, "low"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")), pyInt(1))}, nil))})
			}
			if pyTruthy(pyEq(v_name, "random_truncated_exponential")) {
				v_rate = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "率"}, nil)
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_rate, "rate"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の率は 0 以上、下限は上限以下で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				v_width = pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_rate, "rate"), pyInt(0))) {
					v_result = pyBinOp("+", pyLoadLocal(v_low, "low"), pyBinOp("*", pyLoadLocal(v_width, "width"), pyLoadLocal(v_unit, "unit")))
				} else {
					v_span = pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "expm1"), []any{pyBinOp("*", pyUnary("-", pyLoadLocal(v_rate, "rate")), pyLoadLocal(v_width, "width"))}, nil))
					v_result = pyBinOp("-", pyLoadLocal(v_low, "low"), pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyBinOp("*", pyUnary("-", pyLoadLocal(v_unit, "unit")), pyLoadLocal(v_span, "span"))}, nil), pyLoadLocal(v_rate, "rate")))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_low, "low"), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_high, "high"), pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_lindley")) {
				v_rate = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "率"}, nil)
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_rate, "rate"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の率は正の数値で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyBinOp("/", pyLoadLocal(v_rate, "rate"), pyBinOp("+", 1.0, pyLoadLocal(v_rate, "rate"))))) {
					v_result = pyBinOp("/", pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil)), pyLoadLocal(v_rate, "rate"))
				} else {
					v_result = pyBinOp("/", pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{2.0}, nil), pyLoadLocal(v_rate, "rate"))
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_pert")) {
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_mode = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "最頻値"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyOr(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_mode, "mode")), func() any { return pyCompareOp(">", pyLoadLocal(v_mode, "mode"), pyLoadLocal(v_high, "high")) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " は下限 <= 最頻値 <= 上限で書いてください")}, nil))
				}
				v_width = pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
					_ = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				v_first_shape = pyBinOp("+", 1.0, pyBinOp("/", pyBinOp("*", 4.0, pyBinOp("-", pyLoadLocal(v_mode, "mode"), pyLoadLocal(v_low, "low"))), pyLoadLocal(v_width, "width")))
				v_second_shape = pyBinOp("+", 1.0, pyBinOp("/", pyBinOp("*", 4.0, pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_mode, "mode"))), pyLoadLocal(v_width, "width")))
				v_first = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_first_shape, "first_shape")}, nil)
				v_second = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_second_shape, "second_shape")}, nil)
				v_total = pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_total, "total"), pyInt(0)), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				v_result = pyBinOp("+", pyLoadLocal(v_low, "low"), pyBinOp("/", pyBinOp("*", pyLoadLocal(v_width, "width"), pyLoadLocal(v_first, "first")), pyLoadLocal(v_total, "total")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_low, "low"), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_high, "high"), pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_trapezoidal")) {
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_left_mode = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "左の最頻値"}, nil)
				v_right_mode = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "右の最頻値"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyOr(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_left_mode, "left_mode")), func() any {
					return pyOr(pyCompareOp(">", pyLoadLocal(v_left_mode, "left_mode"), pyLoadLocal(v_right_mode, "right_mode")), func() any {
						return pyCompareOp(">", pyLoadLocal(v_right_mode, "right_mode"), pyLoadLocal(v_high, "high"))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " は下限 <= 左の最頻値 <= 右の最頻値 <= 上限で書いてください")}, nil))
				}
				v_width = pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low"))
				v_flat = pyBinOp("-", pyLoadLocal(v_right_mode, "right_mode"), pyLoadLocal(v_left_mode, "left_mode"))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil))), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_flat, "flat")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				v_height = pyBinOp("/", 2.0, pyBinOp("+", pyLoadLocal(v_width, "width"), pyLoadLocal(v_flat, "flat")))
				v_left_area = pyBinOp("/", pyBinOp("*", pyBinOp("-", pyLoadLocal(v_left_mode, "left_mode"), pyLoadLocal(v_low, "low")), pyLoadLocal(v_height, "height")), 2.0)
				v_flat_area = pyBinOp("*", pyLoadLocal(v_flat, "flat"), pyLoadLocal(v_height, "height"))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_left_area, "left_area"))) {
					v_result = pyBinOp("+", pyLoadLocal(v_low, "low"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("/", pyBinOp("*", pyBinOp("*", 2.0, pyLoadLocal(v_unit, "unit")), pyBinOp("-", pyLoadLocal(v_left_mode, "left_mode"), pyLoadLocal(v_low, "low"))), pyLoadLocal(v_height, "height"))}, nil))
				} else {
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_unit, "unit"), pyBinOp("+", pyLoadLocal(v_left_area, "left_area"), pyLoadLocal(v_flat_area, "flat_area")))) {
						v_result = pyBinOp("+", pyLoadLocal(v_left_mode, "left_mode"), pyBinOp("/", pyBinOp("-", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_left_area, "left_area")), pyLoadLocal(v_height, "height")))
					} else {
						v_result = pyBinOp("-", pyLoadLocal(v_high, "high"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("/", pyBinOp("*", pyBinOp("*", 2.0, pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit"))), pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_right_mode, "right_mode"))), pyLoadLocal(v_height, "height"))}, nil))
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_low, "low"), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_high, "high"), pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_benford")) {
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				v_running = 0.0
				t81_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyInt(10)}, nil))
				for {
					t83_item, t84_ok := t81_iter.next()
					if !t84_ok {
						break
					}
					v_digit = t83_item
					t85_code := pyRunLoopBody(func() {
						v_running = pyAugAssign("+", pyLoadLocal(v_running, "running"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log10"), []any{pyBinOp("+", 1.0, pyBinOp("/", 1.0, pyLoadLocal(v_digit, "digit")))}, nil))
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_running, "running"))) {
							panic(pyReturnSignal{value: pyLoadLocal(v_digit, "digit")})
						}
					})
					if t85_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyInt(9)})
			}
			if pyTruthy(pyEq(v_name, "random_discrete_weibull")) {
				v_survival = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "残る割合"}, nil)
				v_shape = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "形"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_survival, "survival"), pyInt(0)), func() any {
					return pyOr(pyCompareOp(">=", pyLoadLocal(v_survival, "survival"), pyInt(1)), func() any { return pyCompareOp("<=", pyLoadLocal(v_shape, "shape"), pyInt(0)) })
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の残る割合は 0 以上 1 未満、形は正の数値で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_survival, "survival"), pyInt(0))) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				func() {
					defer func() {
						t87_exc := recover()
						if t87_exc == nil {
							return
						}
						if pyExcMatches(t87_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t87_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
							return
						}
						panic(t87_exc)
					}()
					v_drawn = pyBinOp("**", pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit"))}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyLoadLocal(v_survival, "survival")}, nil)), pyBinOp("/", 1.0, pyLoadLocal(v_shape, "shape")))
				}()
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_drawn, "drawn")}, nil))), func() any { return pyCompareOp(">", pyLoadLocal(v_drawn, "drawn"), pyInt(10000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "floor"), []any{pyLoadLocal(v_drawn, "drawn")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_discrete_laplace")) {
				v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は 0 より大きく書いてください")}, nil))
				}
				v_counts = &pyList{items: []any{}}
				t88_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(2)}, nil))
				for {
					t90_item, t91_ok := t88_iter.next()
					if !t91_ok {
						break
					}
					v__ = t90_item
					t92_code := pyRunLoopBody(func() {
						v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
						if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(1))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "append"), []any{pyInt(0)}, nil)
						} else {
							v_drawn = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "floor"), []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit"))}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_probability, "probability"))}, nil))}, nil)
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_drawn, "drawn"), pyInt(10000000))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "append"), []any{pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_drawn, "drawn")}, nil)}, nil)
						}
					})
					if t92_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyBinOp("-", pySubscript(pyLoadLocal(v_counts, "counts"), pyInt(0)), pySubscript(pyLoadLocal(v_counts, "counts"), pyInt(1)))})
			}
			if pyTruthy(pyEq(v_name, "random_folded_normal")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_deviation = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "標準偏差"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_deviation, "deviation"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の標準偏差は 0 以上で書いてください")}, nil))
				}
				v_result = pyCall(pyBuiltin("abs"), []any{pyBinOp("+", pyLoadLocal(v_mean, "mean"), pyBinOp("*", pyLoadLocal(v_deviation, "deviation"), pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)))}, nil)
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_truncated_laplace")) {
				v_location = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "位置"}, nil)
				v_scale = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "尺度"}, nil)
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_scale, "scale"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high")) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の尺度は 0 以上、下限は上限以下で書いてください")}, nil))
				}
				v_width = pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_low, "low"), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_high, "high"), pyLoadLocal(v_location, "location")}, nil)}, nil)})
				}
				if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_low, "low"), pyLoadLocal(v_location, "location"))) {
					v_span = pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "expm1"), []any{pyBinOp("/", pyUnary("-", pyLoadLocal(v_width, "width")), pyLoadLocal(v_scale, "scale"))}, nil))
					v_result = pyBinOp("-", pyLoadLocal(v_low, "low"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyBinOp("*", pyUnary("-", pyLoadLocal(v_unit, "unit")), pyLoadLocal(v_span, "span"))}, nil)))
				} else {
					if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_high, "high"), pyLoadLocal(v_location, "location"))) {
						v_span = pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "expm1"), []any{pyBinOp("/", pyUnary("-", pyLoadLocal(v_width, "width")), pyLoadLocal(v_scale, "scale"))}, nil))
						v_result = pyBinOp("+", pyLoadLocal(v_high, "high"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyBinOp("*", pyUnary("-", pyLoadLocal(v_unit, "unit")), pyLoadLocal(v_span, "span"))}, nil)))
					} else {
						v_lower = pyBinOp("*", 0.5, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_low, "low"), pyLoadLocal(v_location, "location")), pyLoadLocal(v_scale, "scale"))}, nil))
						v_upper = pyBinOp("-", 1.0, pyBinOp("*", 0.5, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyBinOp("/", pyUnary("-", pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_location, "location"))), pyLoadLocal(v_scale, "scale"))}, nil)))
						v_point = pyBinOp("+", pyLoadLocal(v_lower, "lower"), pyBinOp("*", pyLoadLocal(v_unit, "unit"), pyBinOp("-", pyLoadLocal(v_upper, "upper"), pyLoadLocal(v_lower, "lower"))))
						if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_point, "point"), pyInt(0))) {
							panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
						}
						if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_point, "point"), pyInt(1))) {
							panic(pyReturnSignal{value: pyLoadLocal(v_high, "high")})
						}
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_point, "point"), 0.5)) {
							v_result = pyBinOp("+", pyLoadLocal(v_location, "location"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("*", 2.0, pyLoadLocal(v_point, "point"))}, nil)))
						} else {
							v_result = pyBinOp("-", pyLoadLocal(v_location, "location"), pyBinOp("*", pyLoadLocal(v_scale, "scale"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("*", 2.0, pyBinOp("-", 1.0, pyLoadLocal(v_point, "point")))}, nil)))
						}
					}
				}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_low, "low"), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_high, "high"), pyLoadLocal(v_result, "result")}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_circular_uniform")) {
				panic(pyReturnSignal{value: pyBinOp("*", pyBinOp("*", 2.0, pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi")), pyCall(pyAttr(v_self, "_random_unit"), nil, nil))})
			}
			if pyTruthy(pyEq(v_name, "random_beta_geometric")) {
				v_alpha = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "α"}, nil)
				v_beta = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "β"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_alpha, "alpha"), pyInt(0)), func() any { return pyCompareOp("<=", pyLoadLocal(v_beta, "beta"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の α と β は正の数値で書いてください")}, nil))
				}
				v_first = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_alpha, "alpha")}, nil)
				v_second = pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_beta, "beta")}, nil)
				v_total = pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_total, "total"), pyInt(0)), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				v_probability = pyBinOp("/", pyLoadLocal(v_first, "first"), pyLoadLocal(v_total, "total"))
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_probability, "probability"), pyInt(1))) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				v_drawn = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "floor"), []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit"))}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_probability, "probability"))}, nil))}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_drawn, "drawn"), pyInt(10000000))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_drawn, "drawn")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_exponential_logarithmic")) {
				v_probability = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "確率"}, nil)
				v_rate = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "率"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_probability, "probability"), pyInt(0)), func() any {
					return pyOr(pyCompareOp(">=", pyLoadLocal(v_probability, "probability"), pyInt(1)), func() any { return pyCompareOp("<=", pyLoadLocal(v_rate, "rate"), pyInt(0)) })
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は 0 以上 1 未満、率は正の数値で書いてください")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					v_count = pyInt(1)
				} else {
					v_factor = pyBinOp("/", pyUnary("-", 1.0), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log1p"), []any{pyUnary("-", pyLoadLocal(v_probability, "probability"))}, nil))
					v_term = pyBinOp("*", pyLoadLocal(v_factor, "factor"), pyLoadLocal(v_probability, "probability"))
					v_running = pyLoadLocal(v_term, "term")
					v_count = pyInt(1)
					for pyTruthy(pyCompareOp(">=", pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_running, "running"))) {
						t94_code := pyRunLoopBody(func() {
							v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyInt(1))
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(1000000))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
							}
							v_term = pyAugAssign("*", pyLoadLocal(v_term, "term"), pyBinOp("/", pyBinOp("*", pyLoadLocal(v_probability, "probability"), pyBinOp("-", pyLoadLocal(v_count, "count"), pyInt(1))), pyLoadLocal(v_count, "count")))
							v_running = pyAugAssign("+", pyLoadLocal(v_running, "running"), pyLoadLocal(v_term, "term"))
						})
						if t94_code == 1 {
							break
						}
					}
				}
				v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "fsum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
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
								v__ = t95_item
								return pyBinOp("/", pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil)), pyLoadLocal(v_rate, "rate")), true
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
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_galton_watson")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_generations = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "世代数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_mean, "mean"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_mean, "mean"), pyInt(100)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均は 0 から 100 までで書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_generations, "generations"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_generations, "generations"), pyInt(1000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の世代数は 0 から 1000 までで書いてください")}, nil))
				}
				v_population = pyInt(1)
				t97_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_generations, "generations")}, nil))
				for {
					t99_item, t100_ok := t97_iter.next()
					if !t100_ok {
						break
					}
					v__ = t99_item
					t101_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyLoadLocal(v_population, "population"), pyInt(0))) {
							panic(pyBreakSignal{})
						}
						v_population = pyCall(pyBuiltin("sum"), []any{func() any {
							var v__ any = pyUnbound
							_ = v__
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_population, "population")}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t102_item, t103_ok := it0.next()
										if !t103_ok {
											it0 = nil
											return nil, false
										}
										v__ = t102_item
										return pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_mean, "mean")}, nil), true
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
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_population, "population"), pyInt(100000))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
					})
					if t101_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_population, "population")})
			}
			if pyTruthy(pyEq(v_name, "random_compound_poisson")) {
				v_average = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_amount_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "金額の平均"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_average, "average"), pyInt(0)), func() any {
					return pyOr(pyCompareOp(">", pyLoadLocal(v_average, "average"), pyInt(100)), func() any { return pyCompareOp("<=", pyLoadLocal(v_amount_mean, "amount_mean"), pyInt(0)) })
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の平均は 0 から 100 まで、金額の平均は正の数値で書いてください")}, nil))
				}
				v_count = pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_average, "average")}, nil)
				v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "fsum"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t104_item, t105_ok := it0.next()
								if !t105_ok {
									it0 = nil
									return nil, false
								}
								v__ = t104_item
								return pyBinOp("*", pyUnary("-", pyLoadLocal(v_amount_mean, "amount_mean")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil)), true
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
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_rounded_normal")) {
				v_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "平均"}, nil)
				v_deviation = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "標準偏差"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_deviation, "deviation"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の標準偏差は 0 以上で書いてください")}, nil))
				}
				v_drawn = pyBinOp("+", pyLoadLocal(v_mean, "mean"), pyBinOp("*", pyLoadLocal(v_deviation, "deviation"), pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_drawn, "drawn")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "floor"), []any{pyBinOp("+", pyLoadLocal(v_drawn, "drawn"), 0.5)}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_delaporte", "random_zero_inflated_negative_binomial"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "random_delaporte")) {
					v_poisson_mean = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "ポアソン平均"}, nil)
					v_successes = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "成功回数"}, nil)
					v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
					if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_poisson_mean, "poisson_mean"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_poisson_mean, "poisson_mean"), pyInt(100)) })) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のポアソン平均は 0 から 100 までで書いてください")}, nil))
					}
					v_base = pyCall(pyAttr(v_self, "_random_poisson_count"), []any{pyLoadLocal(v_poisson_mean, "poisson_mean")}, nil)
				} else {
					v_zero_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "0 の確率"}, nil)
					v_successes = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "成功回数"}, nil)
					v_probability = pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
					if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_zero_probability, "zero_probability"))) {
						if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_successes, "successes"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_successes, "successes"), pyInt(100000)) })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の成功回数は 0 から 100000 までで書いてください")}, nil))
						}
						if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は 0 より大きく書いてください")}, nil))
						}
						panic(pyReturnSignal{value: pyInt(0)})
					}
					v_base = pyInt(0)
				}
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_successes, "successes"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_successes, "successes"), pyInt(100000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の成功回数は 0 から 100000 までで書いてください")}, nil))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_probability, "probability"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は 0 より大きく書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_successes, "successes"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_probability, "probability"), pyInt(1)) })) {
					_ = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					panic(pyReturnSignal{value: pyLoadLocal(v_base, "base")})
				}
				v_denominator = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_probability, "probability"))}, nil)
				v_failures = pyInt(0)
				t106_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_successes, "successes")}, nil))
				for {
					t108_item, t109_ok := t106_iter.next()
					if !t109_ok {
						break
					}
					v__ = t108_item
					t110_code := pyRunLoopBody(func() {
						v_failures = pyAugAssign("+", pyLoadLocal(v_failures, "failures"), pyCall(pyBuiltin("int"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "floor"), []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil), pyLoadLocal(v_denominator, "denominator"))}, nil)}, nil))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_failures, "failures"), pyInt(10000000))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
						}
					})
					if t110_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_base, "base"), pyLoadLocal(v_failures, "failures"))})
			}
			if pyTruthy(pyEq(v_name, "random_multinomial")) {
				v_trials = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "回数"}, nil)
				v_probabilities = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_trials, "trials"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_trials, "trials"), pyInt(1000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の回数は 0 から 1000000 までで書いてください")}, nil))
				}
				if pyTruthy((!pyTruthy(pyLoadLocal(v_probabilities, "probabilities")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は空でないリストで書いてください")}, nil))
				}
				v_checked_probabilities = &pyList{items: []any{}}
				t111_iter := pyIterate(pyLoadLocal(v_probabilities, "probabilities"))
				for {
					t113_item, t114_ok := t111_iter.next()
					if !t114_ok {
						break
					}
					v_probability = t113_item
					t115_code := pyRunLoopBody(func() {
						v_value = pyCall(pyAttr(v_self, "_finite_bound"), []any{pyLoadLocal(v_probability, "probability"), v_line, v_name, "確率"}, nil)
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率は 0 以上で書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_checked_probabilities, "checked_probabilities"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t115_code == 1 {
						break
					}
				}
				v_total_probability = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "fsum"), []any{pyLoadLocal(v_checked_probabilities, "checked_probabilities")}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_total_probability, "total_probability"), pyInt(0)), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_total_probability, "total_probability")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の確率の合計は正の有限の数値で書いてください")}, nil))
				}
				v_counts = pyBinOp("*", &pyList{items: []any{pyInt(0)}}, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_checked_probabilities, "checked_probabilities")}, nil))
				t116_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_trials, "trials")}, nil))
				for {
					t118_item, t119_ok := t116_iter.next()
					if !t119_ok {
						break
					}
					v__ = t118_item
					t120_code := pyRunLoopBody(func() {
						v_point = pyBinOp("*", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_total_probability, "total_probability"))
						v_running = 0.0
						t121_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_checked_probabilities, "checked_probabilities")}, nil))
						t122_broke := false
						for {
							t123_item, t124_ok := t121_iter.next()
							if !t124_ok {
								break
							}
							t125_unpack := pyUnpack(t123_item, 2)
							v_index = t125_unpack[0]
							v_probability = t125_unpack[1]
							t126_code := pyRunLoopBody(func() {
								v_running = pyAugAssign("+", pyLoadLocal(v_running, "running"), pyLoadLocal(v_probability, "probability"))
								if pyTruthy(pyCompareOp("<", pyLoadLocal(v_point, "point"), pyLoadLocal(v_running, "running"))) {
									t127_obj := pyLoadLocal(v_counts, "counts")
									t128_idx := pyLoadLocal(v_index, "index")
									pySetItem(t127_obj, t128_idx, pyAugAssign("+", pySubscript(t127_obj, t128_idx), pyInt(1)))
									panic(pyBreakSignal{})
								}
							})
							if t126_code == 1 {
								t122_broke = true
								break
							}
						}
						if !t122_broke {
							t129_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_checked_probabilities, "checked_probabilities")}, nil), pyInt(1)), pyUnary("-", pyInt(1)), pyUnary("-", pyInt(1))}, nil))
							for {
								t131_item, t132_ok := t129_iter.next()
								if !t132_ok {
									break
								}
								v_index = t131_item
								t133_code := pyRunLoopBody(func() {
									if pyTruthy(pyCompareOp(">", pySubscript(pyLoadLocal(v_checked_probabilities, "checked_probabilities"), pyLoadLocal(v_index, "index")), pyInt(0))) {
										t134_obj := pyLoadLocal(v_counts, "counts")
										t135_idx := pyLoadLocal(v_index, "index")
										pySetItem(t134_obj, t135_idx, pyAugAssign("+", pySubscript(t134_obj, t135_idx), pyInt(1)))
										panic(pyBreakSignal{})
									}
								})
								if t133_code == 1 {
									break
								}
							}
						}
					})
					if t120_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_counts, "counts")})
			}
			if pyTruthy(pyEq(v_name, "random_dirichlet")) {
				v_alphas = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_alphas, "alphas")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の α は空でないリストで書いてください")}, nil))
				}
				v_checked_alphas = &pyList{items: []any{}}
				t136_iter := pyIterate(pyLoadLocal(v_alphas, "alphas"))
				for {
					t138_item, t139_ok := t136_iter.next()
					if !t139_ok {
						break
					}
					v_alpha = t138_item
					t140_code := pyRunLoopBody(func() {
						v_value = pyCall(pyAttr(v_self, "_finite_bound"), []any{pyLoadLocal(v_alpha, "alpha"), v_line, v_name, "α"}, nil)
						if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_value, "value"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の α は正の数値で書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_checked_alphas, "checked_alphas"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t140_code == 1 {
						break
					}
				}
				v_drawn = func() any {
					var v_alpha any = pyUnbound
					_ = v_alpha
					var items []any
					t141_iter := pyIterate(pyLoadLocal(v_checked_alphas, "checked_alphas"))
					for {
						t142_item, t143_ok := t141_iter.next()
						if !t143_ok {
							break
						}
						v_alpha = t142_item
						items = append(items, pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyLoadLocal(v_alpha, "alpha")}, nil))
					}
					return &pyList{items: items}
				}()
				v_total_drawn = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "fsum"), []any{pyLoadLocal(v_drawn, "drawn")}, nil)
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_total_drawn, "total_drawn"), pyInt(0)), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_total_drawn, "total_drawn")}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t144_iter := pyIterate(pyLoadLocal(v_drawn, "drawn"))
					for {
						t145_item, t146_ok := t144_iter.next()
						if !t146_ok {
							break
						}
						v_value = t145_item
						items = append(items, pyBinOp("/", pyLoadLocal(v_value, "value"), pyLoadLocal(v_total_drawn, "total_drawn")))
					}
					return &pyList{items: items}
				}()})
			}
			v_steps = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "歩数"}, nil)
			if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_steps, "steps"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_steps, "steps"), pyInt(1000000)) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_walk の歩数は 0 から 1000000 までで書いてください")}, nil))
			}
			v_position = pyInt(0)
			v_walk = &pyList{items: []any{}}
			t147_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_steps, "steps")}, nil))
			for {
				t149_item, t150_ok := t147_iter.next()
				if !t150_ok {
					break
				}
				v__ = t149_item
				t151_code := pyRunLoopBody(func() {
					v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyCond(pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)), func() any { return pyInt(1) }, func() any { return pyUnary("-", pyInt(1)) }))
					_ = pyCall(pyAttr(pyLoadLocal(v_walk, "walk"), "append"), []any{pyLoadLocal(v_position, "position")}, nil)
				})
				if t151_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_walk, "walk")})
		})
	}}, "_random_poisson_count": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t152_bound := pyBind("_random_poisson_count", []string{"average"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t152_bound
		v_average := t152_bound[0]
		var v_count any = pyUnbound
		var v_limit any = pyUnbound
		var v_product any = pyUnbound
		_ = v_average
		_ = v_count
		_ = v_limit
		_ = v_product
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_average, pyInt(0))) {
				_ = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				panic(pyReturnSignal{value: pyInt(0)})
			}
			v_limit = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "exp"), []any{pyUnary("-", v_average)}, nil)
			v_count = pyInt(0)
			v_product = 1.0
			for pyTruthy(true) {
				t154_code := pyRunLoopBody(func() {
					v_product = pyAugAssign("*", pyLoadLocal(v_product, "product"), pyCall(pyAttr(v_self, "_random_unit"), nil, nil))
					if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_product, "product"), pyLoadLocal(v_limit, "limit"))) {
						panic(pyReturnSignal{value: pyLoadLocal(v_count, "count")})
					}
					v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyInt(1))
				})
				if t154_code == 1 {
					break
				}
			}
		})
	}}, "_random_standard_normal": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t155_bound := pyBind("_random_standard_normal", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t155_bound
		var v_first any = pyUnbound
		var v_second any = pyUnbound
		_ = v_first
		_ = v_second
		_ = v_self
		return pyRunFunc(func() {
			v_first = pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))
			v_second = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
			panic(pyReturnSignal{value: pyBinOp("*", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", pyUnary("-", 2.0), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyLoadLocal(v_first, "first")}, nil))}, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "cos"), []any{pyBinOp("*", pyBinOp("*", 2.0, pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "pi")), pyLoadLocal(v_second, "second"))}, nil))})
		})
	}}, "_random_gamma_shape": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t156_bound := pyBind("_random_gamma_shape", []string{"shape"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t156_bound
		v_shape := t156_bound[0]
		var v_adjusted any = pyUnbound
		var v_base any = pyUnbound
		var v_cubed any = pyUnbound
		var v_factor any = pyUnbound
		var v_standard any = pyUnbound
		var v_unit any = pyUnbound
		_ = v_adjusted
		_ = v_base
		_ = v_cubed
		_ = v_factor
		_ = v_self
		_ = v_shape
		_ = v_standard
		_ = v_unit
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", v_shape, pyInt(1))) {
				panic(pyReturnSignal{value: pyBinOp("*", pyCall(pyAttr(v_self, "_random_gamma_shape"), []any{pyBinOp("+", v_shape, 1.0)}, nil), pyBinOp("**", pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil)), pyBinOp("/", 1.0, v_shape)))})
			}
			v_adjusted = pyBinOp("-", v_shape, pyBinOp("/", 1.0, 3.0))
			v_factor = pyBinOp("/", 1.0, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "sqrt"), []any{pyBinOp("*", 9.0, pyLoadLocal(v_adjusted, "adjusted"))}, nil))
			for pyTruthy(true) {
				t158_code := pyRunLoopBody(func() {
					v_standard = pyCall(pyAttr(v_self, "_random_standard_normal"), nil, nil)
					v_base = pyBinOp("+", 1.0, pyBinOp("*", pyLoadLocal(v_factor, "factor"), pyLoadLocal(v_standard, "standard")))
					if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_base, "base"), pyInt(0))) {
						panic(pyContinueSignal{})
					}
					v_cubed = pyBinOp("**", pyLoadLocal(v_base, "base"), pyInt(3))
					v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_unit, "unit"), pyBinOp("-", 1.0, pyBinOp("*", 0.0331, pyBinOp("**", pyLoadLocal(v_standard, "standard"), pyInt(4)))))) {
						panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_adjusted, "adjusted"), pyLoadLocal(v_cubed, "cubed"))})
					}
					if pyTruthy(pyCompareOp("<", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyLoadLocal(v_unit, "unit"))}, nil), pyBinOp("+", pyBinOp("*", 0.5, pyBinOp("**", pyLoadLocal(v_standard, "standard"), pyInt(2))), pyBinOp("*", pyLoadLocal(v_adjusted, "adjusted"), pyBinOp("+", pyBinOp("-", 1.0, pyLoadLocal(v_cubed, "cubed")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "log"), []any{pyLoadLocal(v_cubed, "cubed")}, nil)))))) {
						panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_adjusted, "adjusted"), pyLoadLocal(v_cubed, "cubed"))})
					}
				})
				if t158_code == 1 {
					break
				}
			}
		})
	}}, "_finite_bound": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t159_bound := pyBind("_finite_bound", []string{"value", "line", "name", "label"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t159_bound
		v_value := t159_bound[0]
		v_line := t159_bound[1]
		v_name := t159_bound[2]
		v_label := t159_bound[3]
		var v_result any = pyUnbound
		_ = v_label
		_ = v_line
		_ = v_name
		_ = v_result
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_random_distribution__is_number, "_is_number"), []any{v_value}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_label, 0, ""), "は数値で書いてください")}, nil))
			}
			func() {
				defer func() {
					t161_exc := recover()
					if t161_exc == nil {
						return
					}
					if pyExcMatches(t161_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t161_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_label, 0, ""), "が大きすぎます")}, nil))
						return
					}
					panic(t161_exc)
				}()
				v_result = pyCall(pyBuiltin("float"), []any{v_value}, nil)
			}()
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_distribution_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_distribution_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_label, 0, ""), "は有限の数値で書いてください")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_random_unit": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t162_bound := pyBind("_random_unit", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t162_bound
		_ = v_self
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyBinOp("*", pyBinOp(">>", pyCall(pyAttr(v_self, "_next_random"), nil, nil), pyInt(11)), pyBinOp("/", 1.0, pyBinOp("<<", pyInt(1), pyInt(53))))})
		})
	}}}, t1_classVars)
	asl__evaluator_random_distribution__RandomDistributionMixin = t163_class
}
