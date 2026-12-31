// 📌 生成コード: src/asl/_evaluator_statistics.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_statistics_AslRuntimeError any = pyUnbound
var asl__evaluator_statistics__StatisticsMixin any = pyUnbound
var asl__evaluator_statistics__is_number any = pyUnbound
var asl__evaluator_statistics_math any = pyUnbound

func aslInit__evaluator_statistics() {
	__name__ := "asl._evaluator_statistics"
	_ = __name__
	asl__evaluator_statistics_math = pyModuleOf("math")
	asl__evaluator_statistics_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_statistics__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t433_class := pyMakeClass("_StatisticsMixin", []any{}, map[string]*pyMethod{"_statistics_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_statistics_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_accumulated any = pyUnbound
		var v_alpha any = pyUnbound
		var v_averages any = pyUnbound
		var v_below any = pyUnbound
		var v_bins any = pyUnbound
		var v_bits any = pyUnbound
		var v_bottom any = pyUnbound
		var v_bounds any = pyUnbound
		var v_center any = pyUnbound
		var v_competition any = pyUnbound
		var v_concentration any = pyUnbound
		var v_count any = pyUnbound
		var v_counts any = pyUnbound
		var v_cumulative any = pyUnbound
		var v_current any = pyUnbound
		var v_cut any = pyUnbound
		var v_denominator any = pyUnbound
		var v_dense any = pyUnbound
		var v_deviation any = pyUnbound
		var v_deviations any = pyUnbound
		var v_differences any = pyUnbound
		var v_distinct any = pyUnbound
		var v_divisor any = pyUnbound
		var v_end any = pyUnbound
		var v_entropy any = pyUnbound
		var v_epsilon any = pyUnbound
		var v_equal any = pyUnbound
		var v_equivalent any = pyUnbound
		var v_exponent any = pyUnbound
		var v_first any = pyUnbound
		var v_half any = pyUnbound
		var v_high any = pyUnbound
		var v_highest any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_kept any = pyUnbound
		var v_lag any = pyUnbound
		var v_low any = pyUnbound
		var v_mad any = pyUnbound
		var v_mean any = pyUnbound
		var v_medians any = pyUnbound
		var v_mode any = pyUnbound
		var v_moment any = pyUnbound
		var v_ninetieth any = pyUnbound
		var v_numerator any = pyUnbound
		var v_order any = pyUnbound
		var v_ordered any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		var v_percent any = pyUnbound
		var v_percents any = pyUnbound
		var v_position any = pyUnbound
		var v_rank any = pyUnbound
		var v_ratio any = pyUnbound
		var v_result any = pyUnbound
		var v_sample any = pyUnbound
		var v_scale any = pyUnbound
		var v_share any = pyUnbound
		var v_shares any = pyUnbound
		var v_spread any = pyUnbound
		var v_squared any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_tenth any = pyUnbound
		var v_third any = pyUnbound
		var v_total any = pyUnbound
		var v_total_weight any = pyUnbound
		var v_value any = pyUnbound
		var v_variance any = pyUnbound
		var v_weight any = pyUnbound
		var v_weighted any = pyUnbound
		var v_weighted_mean any = pyUnbound
		var v_weighted_variance any = pyUnbound
		var v_weights any = pyUnbound
		var v_width any = pyUnbound
		var v_window any = pyUnbound
		var v_winners any = pyUnbound
		_ = v_accumulated
		_ = v_alpha
		_ = v_averages
		_ = v_below
		_ = v_bins
		_ = v_bits
		_ = v_bottom
		_ = v_bounds
		_ = v_center
		_ = v_competition
		_ = v_concentration
		_ = v_count
		_ = v_counts
		_ = v_cumulative
		_ = v_current
		_ = v_cut
		_ = v_denominator
		_ = v_dense
		_ = v_deviation
		_ = v_deviations
		_ = v_differences
		_ = v_distinct
		_ = v_divisor
		_ = v_end
		_ = v_entropy
		_ = v_epsilon
		_ = v_equal
		_ = v_equivalent
		_ = v_exponent
		_ = v_first
		_ = v_half
		_ = v_high
		_ = v_highest
		_ = v_index
		_ = v_item
		_ = v_kept
		_ = v_lag
		_ = v_line
		_ = v_low
		_ = v_mad
		_ = v_mean
		_ = v_medians
		_ = v_mode
		_ = v_moment
		_ = v_name
		_ = v_ninetieth
		_ = v_numerator
		_ = v_order
		_ = v_ordered
		_ = v_part
		_ = v_parts
		_ = v_percent
		_ = v_percents
		_ = v_position
		_ = v_rank
		_ = v_ratio
		_ = v_result
		_ = v_sample
		_ = v_scale
		_ = v_self
		_ = v_share
		_ = v_shares
		_ = v_spread
		_ = v_squared
		_ = v_start
		_ = v_target
		_ = v_tenth
		_ = v_third
		_ = v_total
		_ = v_total_weight
		_ = v_value
		_ = v_values
		_ = v_variance
		_ = v_weight
		_ = v_weighted
		_ = v_weighted_mean
		_ = v_weighted_variance
		_ = v_weights
		_ = v_width
		_ = v_window
		_ = v_winners
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_numeric_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"mode", "modes"}}, v_name)) {
				v_counts = pyDictLiteral()
				t3_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t5_item, t6_ok := t3_iter.next()
					if !t6_ok {
						break
					}
					v_item = t5_item
					t7_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_item, "item"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_item, "item"), pyInt(0)}, nil), pyInt(1)))
					})
					if t7_code == 1 {
						break
					}
				}
				v_highest = pyCall(pyBuiltin("max"), []any{pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "values"), nil, nil)}, nil)
				v_winners = pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_count any = pyUnbound
					_ = v_count
					var v_value any = pyUnbound
					_ = v_value
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "items"), nil, nil))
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
								t10_unpack := pyUnpack(t8_item, 2)
								v_value = t10_unpack[0]
								v_count = t10_unpack[1]
								if !(pyTruthy(pyEq(pyLoadLocal(v_count, "count"), pyLoadLocal(v_highest, "highest")))) {
									continue
								}
								return pyLoadLocal(v_value, "value"), true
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
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "mode")), func() any { return pySubscript(pyLoadLocal(v_winners, "winners"), pyInt(0)) }, func() any { return pyLoadLocal(v_winners, "winners") })})
			}
			v_ordered = pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_target, "target")}, nil)
			if pyTruthy(pyEq(v_name, "minimum")) {
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0))})
			}
			if pyTruthy(pyEq(v_name, "maximum")) {
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1)))})
			}
			if pyTruthy(pyEq(v_name, "median")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "quartiles")) {
				panic(pyReturnSignal{value: &pyList{items: []any{pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(25), v_line}, nil), pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil), pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(75), v_line}, nil)}}})
			}
			if pyTruthy(pyEq(v_name, "percentile")) {
				v_percent = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_percent, "percent")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_percent, "percent"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_percent, "percent")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": percentile の百分位は有限の数値で書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_percent, "percent"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_percent, "percent"), pyInt(100)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": percentile の百分位は 0 から 100 の間で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_percent, "percent"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "cumulative_average")) {
				func() {
					defer func() {
						t12_exc := recover()
						if t12_exc == nil {
							return
						}
						if pyExcMatches(t12_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t12_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t12_exc)
					}()
					v_result = &pyList{items: []any{}}
					v_total = pyInt(0)
					t13_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_target, "target")}, pyKwargs("start", pyInt(1))))
					for {
						t15_item, t16_ok := t13_iter.next()
						if !t16_ok {
							break
						}
						t17_unpack := pyUnpack(t15_item, 2)
						v_position = t17_unpack[0]
						v_item = t17_unpack[1]
						t18_code := pyRunLoopBody(func() {
							v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_item, "item"))
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_total, "total"), pyLoadLocal(v_position, "position")), v_line}, nil)}, nil)
						})
						if t18_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"cumulative_product", "cumulative_maximum", "cumulative_minimum", "successive_differences", "relative_frequencies"}}, v_name)) {
				func() {
					defer func() {
						t20_exc := recover()
						if t20_exc == nil {
							return
						}
						if pyExcMatches(t20_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t20_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t20_exc)
					}()
					if pyTruthy(pyEq(v_name, "successive_differences")) {
						panic(pyReturnSignal{value: func() any {
							var v_position any = pyUnbound
							_ = v_position
							var items []any
							t21_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
							for {
								t22_item, t23_ok := t21_iter.next()
								if !t23_ok {
									break
								}
								v_position = t22_item
								items = append(items, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1))), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position"))), v_line}, nil))
							}
							return &pyList{items: items}
						}()})
					}
					if pyTruthy(pyEq(v_name, "relative_frequencies")) {
						v_counts = pyDictLiteral()
						t24_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t26_item, t27_ok := t24_iter.next()
							if !t27_ok {
								break
							}
							v_item = t26_item
							t28_code := pyRunLoopBody(func() {
								pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_item, "item"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_item, "item"), pyInt(0)}, nil), pyInt(1)))
							})
							if t28_code == 1 {
								break
							}
						}
						panic(pyReturnSignal{value: func() any {
							var v_value any = pyUnbound
							_ = v_value
							var items []any
							t29_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_counts, "counts")}, nil))
							for {
								t30_item, t31_ok := t29_iter.next()
								if !t31_ok {
									break
								}
								v_value = t30_item
								items = append(items, &pyList{items: []any{pyLoadLocal(v_value, "value"), pyBinOp("/", pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_value, "value")), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}})
							}
							return &pyList{items: items}
						}()})
					}
					v_result = &pyList{items: []any{}}
					v_current = pySubscript(pyLoadLocal(v_target, "target"), pyInt(0))
					t32_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t34_item, t35_ok := t32_iter.next()
						if !t35_ok {
							break
						}
						v_item = t34_item
						t36_code := pyRunLoopBody(func() {
							if pyTruthy(pyEq(v_name, "cumulative_product")) {
								if pyTruthy(pyLoadLocal(v_result, "result")) {
									v_current = pyBinOp("*", pyLoadLocal(v_current, "current"), pyLoadLocal(v_item, "item"))
								}
							} else {
								if pyTruthy(pyEq(v_name, "cumulative_maximum")) {
									v_current = pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_current, "current"), pyLoadLocal(v_item, "item")}, nil)
								} else {
									v_current = pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_current, "current"), pyLoadLocal(v_item, "item")}, nil)
								}
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_current, "current"), v_line}, nil)}, nil)
						})
						if t36_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"five_number_summary", "quartile_deviation", "bowley_skewness"}}, v_name)) {
				v_first = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(25), v_line}, nil)
				v_center = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)
				v_third = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(75), v_line}, nil)
				if pyTruthy(pyEq(v_name, "five_number_summary")) {
					panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0)), pyLoadLocal(v_first, "first"), pyLoadLocal(v_center, "center"), pyLoadLocal(v_third, "third"), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1)))}}})
				}
				if pyTruthy(pyEq(v_name, "quartile_deviation")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")), pyInt(2)), v_line}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 四分位範囲が 0 のリストのbowley_skewness は求められません")}, nil))
				}
				v_result = pyBinOp("/", pyBinOp("-", pyBinOp("+", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")), pyBinOp("*", pyInt(2), pyLoadLocal(v_center, "center"))), pyBinOp("-", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "median_skewness")) {
				func() {
					defer func() {
						t38_exc := recover()
						if t38_exc == nil {
							return
						}
						if pyExcMatches(t38_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t38_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t38_exc)
					}()
					v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					v_squared = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t39_item, t40_ok := it0.next()
									if !t40_ok {
										it0 = nil
										return nil, false
									}
									v_item = t39_item
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					if pyTruthy(pyEq(pyLoadLocal(v_squared, "squared"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストのmedian_skewness は求められません")}, nil))
					}
					v_center = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("*", pyInt(3), pyBinOp("-", pyLoadLocal(v_mean, "mean"), pyLoadLocal(v_center, "center"))), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_squared, "squared")}, nil)), v_line}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"herfindahl_index", "simpson_diversity", "top_share", "bottom_share"}}, v_name)) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t41_item, t42_ok := it0.next()
								if !t42_ok {
									it0 = nil
									return nil, false
								}
								v_item = t41_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは0 以上の数値だけのリストです")}, nil))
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
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t44_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の合計は正の数値にしてください")}, nil))
					}
					if pyTruthy(pyContains(&pyTuple{items: []any{"top_share", "bottom_share"}}, v_name)) {
						v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
						if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(1)), func() any {
							return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 1 以上で要素数以下にしてください")}, nil))
						}
						v_part = pyCond(pyTruthy(pyEq(v_name, "top_share")), func() any {
							return pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyUnary("-", pyLoadLocal(v_count, "count")), stop: nil, step: nil})
						}, func() any {
							return pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})
						})
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_total, "total")), v_line}, nil)})
					}
					v_concentration = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t45_item, t46_ok := it0.next()
									if !t46_ok {
										it0 = nil
										return nil, false
									}
									v_item = t45_item
									return pyBinOp("**", pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_total, "total")), pyInt(2)), true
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
					if pyTruthy(pyEq(v_name, "herfindahl_index")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_concentration, "concentration"), v_line}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pyInt(1), pyLoadLocal(v_concentration, "concentration")), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "minkowski_distance")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_minkowski_distance"), []any{pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), pySubscript(v_values, pyInt(2)), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "linear_predict")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_linear_predict"), []any{pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), pySubscript(v_values, pyInt(2)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"covariance", "sample_covariance", "correlation", "linear_slope", "linear_intercept", "r_squared", "spearman_correlation", "kendall_tau", "mann_whitney_u", "cliffs_delta", "pooled_standard_deviation", "cohens_d", "hedges_g", "dot_product", "euclidean_distance", "manhattan_distance", "cosine_similarity", "glass_delta", "chebyshev_distance", "theil_sen_slope", "gamma_correlation", "kolmogorov_smirnov_statistic", "wasserstein_distance", "common_language_effect_size"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_paired_statistics"), []any{v_name, pyLoadLocal(v_target, "target"), pySubscript(v_values, pyInt(1)), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "value_range")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0))), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "interquartile_range")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(75), v_line}, nil), pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(25), v_line}, nil)), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "deciles")) {
				panic(pyReturnSignal{value: func() any {
					var v_percent any = pyUnbound
					_ = v_percent
					var items []any
					t47_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(10), pyInt(100), pyInt(10)}, nil))
					for {
						t48_item, t49_ok := t47_iter.next()
						if !t49_ok {
							break
						}
						v_percent = t48_item
						items = append(items, pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_percent, "percent"), v_line}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "quintiles")) {
				panic(pyReturnSignal{value: func() any {
					var v_percent any = pyUnbound
					_ = v_percent
					var items []any
					t50_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(20), pyInt(100), pyInt(20)}, nil))
					for {
						t51_item, t52_ok := t50_iter.next()
						if !t52_ok {
							break
						}
						v_percent = t51_item
						items = append(items, pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_percent, "percent"), v_line}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "midrange")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("+", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0)), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1)))), pyInt(2)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"midhinge", "trimean", "iqr_outliers"}}, v_name)) {
				v_first = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(25), v_line}, nil)
				v_third = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(75), v_line}, nil)
				if pyTruthy(pyEq(v_name, "midhinge")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_third, "third")), pyInt(2)), v_line}, nil)})
				}
				if pyTruthy(pyEq(v_name, "trimean")) {
					v_center = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("+", pyBinOp("+", pyLoadLocal(v_first, "first"), pyBinOp("*", pyInt(2), pyLoadLocal(v_center, "center"))), pyLoadLocal(v_third, "third")), pyInt(4)), v_line}, nil)})
				}
				v_spread = pyBinOp("-", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first"))
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t53_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t54_item, t55_ok := t53_iter.next()
						if !t55_ok {
							break
						}
						v_item = t54_item
						if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_item, "item"), pyBinOp("-", pyLoadLocal(v_first, "first"), pyBinOp("*", 1.5, pyLoadLocal(v_spread, "spread")))), func() any {
							return pyCompareOp(">", pyLoadLocal(v_item, "item"), pyBinOp("+", pyLoadLocal(v_third, "third"), pyBinOp("*", 1.5, pyLoadLocal(v_spread, "spread"))))
						})) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"ranks", "dense_ranks", "competition_ranks"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "ranks")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_average_ranks"), []any{pyLoadLocal(v_target, "target")}, nil)})
				}
				v_distinct = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)
				if pyTruthy(pyEq(v_name, "dense_ranks")) {
					v_dense = func() any {
						var v_position any = pyUnbound
						_ = v_position
						var v_value any = pyUnbound
						_ = v_value
						result := pyNewDict()
						t56_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_distinct, "distinct")}, nil))
						for {
							t57_item, t58_ok := t56_iter.next()
							if !t58_ok {
								break
							}
							t59_unpack := pyUnpack(t57_item, 2)
							v_position = t59_unpack[0]
							v_value = t59_unpack[1]
							pyDictSet(result, pyLoadLocal(v_value, "value"), pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)))
						}
						return result
					}()
					panic(pyReturnSignal{value: func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t60_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t61_item, t62_ok := t60_iter.next()
							if !t62_ok {
								break
							}
							v_item = t61_item
							items = append(items, pySubscript(pyLoadLocal(v_dense, "dense"), pyLoadLocal(v_item, "item")))
						}
						return &pyList{items: items}
					}()})
				}
				v_competition = func() any {
					var v_value any = pyUnbound
					_ = v_value
					result := pyNewDict()
					t63_iter := pyIterate(pyLoadLocal(v_distinct, "distinct"))
					for {
						t64_item, t65_ok := t63_iter.next()
						if !t65_ok {
							break
						}
						v_value = t64_item
						pyDictSet(result, pyLoadLocal(v_value, "value"), pyBinOp("+", pyInt(1), pyCall(pyBuiltin("sum"), []any{func() any {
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
										t66_item, t67_ok := it0.next()
										if !t67_ok {
											it0 = nil
											return nil, false
										}
										v_item = t66_item
										if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_item, "item"), pyLoadLocal(v_value, "value")))) {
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
				}()
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t68_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t69_item, t70_ok := t68_iter.next()
						if !t70_ok {
							break
						}
						v_item = t69_item
						items = append(items, pySubscript(pyLoadLocal(v_competition, "competition"), pyLoadLocal(v_item, "item")))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "percentile_rank")) {
				v_value = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": percentile_rank の値は有限の数値で書いてください")}, nil))
				}
				v_below = pyCall(pyBuiltin("sum"), []any{func() any {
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
								t71_item, t72_ok := it0.next()
								if !t72_ok {
									it0 = nil
									return nil, false
								}
								v_item = t71_item
								if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_item, "item"), pyLoadLocal(v_value, "value")))) {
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
				}()}, nil)
				v_equal = pyCall(pyBuiltin("sum"), []any{func() any {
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
								t73_item, t74_ok := it0.next()
								if !t74_ok {
									it0 = nil
									return nil, false
								}
								v_item = t73_item
								if !(pyTruthy(pyEq(pyLoadLocal(v_item, "item"), pyLoadLocal(v_value, "value")))) {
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
				}()}, nil)
				panic(pyReturnSignal{value: pyBinOp("*", pyBinOp("/", pyBinOp("+", pyLoadLocal(v_below, "below"), pyBinOp("/", pyLoadLocal(v_equal, "equal"), pyInt(2))), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), pyInt(100))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"skewness", "excess_kurtosis", "z_scores"}}, v_name)) {
				func() {
					defer func() {
						t76_exc := recover()
						if t76_exc == nil {
							return
						}
						if pyExcMatches(t76_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t76_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t76_exc)
					}()
					v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					v_squared = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t77_item, t78_ok := it0.next()
									if !t78_ok {
										it0 = nil
										return nil, false
									}
									v_item = t77_item
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				}()
				if pyTruthy(pyEq(v_name, "z_scores")) {
					if pyTruthy(pyEq(pyLoadLocal(v_squared, "squared"), pyInt(0))) {
						panic(pyReturnSignal{value: pyBinOp("*", &pyList{items: []any{0.0}}, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))})
					}
					v_deviation = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_squared, "squared")}, nil)
					panic(pyReturnSignal{value: func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t79_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t80_item, t81_ok := t79_iter.next()
							if !t81_ok {
								break
							}
							v_item = t80_item
							items = append(items, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyLoadLocal(v_deviation, "deviation")), v_line}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_squared, "squared"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストの", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
				}
				func() {
					defer func() {
						t83_exc := recover()
						if t83_exc == nil {
							return
						}
						if pyExcMatches(t83_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t83_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t83_exc)
					}()
					if pyTruthy(pyEq(v_name, "skewness")) {
						v_moment = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t84_item, t85_ok := it0.next()
										if !t85_ok {
											it0 = nil
											return nil, false
										}
										v_item = t84_item
										return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(3)), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_moment, "moment"), pyBinOp("**", pyLoadLocal(v_squared, "squared"), 1.5)), v_line}, nil)})
					}
					v_moment = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t86_item, t87_ok := it0.next()
									if !t87_ok {
										it0 = nil
										return nil, false
									}
									v_item = t86_item
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(4)), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pyBinOp("/", pyLoadLocal(v_moment, "moment"), pyBinOp("**", pyLoadLocal(v_squared, "squared"), pyInt(2))), pyInt(3)), v_line}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"rolling_sum", "rolling_minimum", "rolling_maximum", "rolling_median"}}, v_name)) {
				v_window = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "窓の大きさ"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_window, "window"), pyInt(1)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_window, "window"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の窓の大きさは 1 以上で要素数以下にしてください")}, nil))
				}
				func() {
					defer func() {
						t89_exc := recover()
						if t89_exc == nil {
							return
						}
						if pyExcMatches(t89_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t89_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t89_exc)
					}()
					v_result = &pyList{items: []any{}}
					t90_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_window, "window")), pyInt(1))}, nil))
					for {
						t92_item, t93_ok := t90_iter.next()
						if !t93_ok {
							break
						}
						v_start = t92_item
						t94_code := pyRunLoopBody(func() {
							v_part = pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_window, "window")), step: nil})
							if pyTruthy(pyEq(v_name, "rolling_sum")) {
								v_value = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_part, "part")}, nil)
							} else {
								if pyTruthy(pyEq(v_name, "rolling_minimum")) {
									v_value = pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_part, "part")}, nil)
								} else {
									if pyTruthy(pyEq(v_name, "rolling_maximum")) {
										v_value = pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_part, "part")}, nil)
									} else {
										v_value = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(50), v_line}, nil)
									}
								}
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)}, nil)
						})
						if t94_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}()
			}
			if pyTruthy(pyEq(v_name, "quantiles")) {
				v_parts = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "分ける数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_parts, "parts"), pyInt(2)), func() any { return pyCompareOp(">", pyLoadLocal(v_parts, "parts"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": quantiles の分ける数は 2 から 10000 までの整数で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t95_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyLoadLocal(v_parts, "parts")}, nil))
					for {
						t96_item, t97_ok := t95_iter.next()
						if !t97_ok {
							break
						}
						v_position = t96_item
						items = append(items, pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyBinOp("/", pyBinOp("*", pyInt(100), pyLoadLocal(v_position, "position")), pyLoadLocal(v_parts, "parts")), v_line}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "min_max_normalize")) {
				v_low = pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0))
				v_spread = pyBinOp("-", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1))), pyLoadLocal(v_low, "low"))
				if pyTruthy(pyEq(pyLoadLocal(v_spread, "spread"), pyInt(0))) {
					panic(pyReturnSignal{value: pyBinOp("*", &pyList{items: []any{0.0}}, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))})
				}
				func() {
					defer func() {
						t99_exc := recover()
						if t99_exc == nil {
							return
						}
						if pyExcMatches(t99_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t99_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t99_exc)
					}()
					panic(pyReturnSignal{value: func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t100_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t101_item, t102_ok := t100_iter.next()
							if !t102_ok {
								break
							}
							v_item = t101_item
							items = append(items, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_low, "low")), pyLoadLocal(v_spread, "spread")), v_line}, nil))
						}
						return &pyList{items: items}
					}()})
				}()
			}
			if pyTruthy(pyEq(v_name, "robust_z_scores")) {
				v_center = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)
				v_deviations = pyCall(pyBuiltin("sorted"), []any{func() any {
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
								t103_item, t104_ok := it0.next()
								if !t104_ok {
									it0 = nil
									return nil, false
								}
								v_item = t103_item
								return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center"))}, nil), true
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
				v_scale = pyBinOp("*", 1.4826, pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_deviations, "deviations"), pyInt(50), v_line}, nil))
				if pyTruthy(pyEq(pyLoadLocal(v_scale, "scale"), pyInt(0))) {
					if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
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
									t105_item, t106_ok := it0.next()
									if !t106_ok {
										it0 = nil
										return nil, false
									}
									v_item = t105_item
									return pyEq(pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center")), true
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
						panic(pyReturnSignal{value: pyBinOp("*", &pyList{items: []any{0.0}}, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))})
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 中央絶対偏差が 0 のリストのrobust_z_scores は求められません")}, nil))
				}
				func() {
					defer func() {
						t108_exc := recover()
						if t108_exc == nil {
							return
						}
						if pyExcMatches(t108_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t108_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t108_exc)
					}()
					panic(pyReturnSignal{value: func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t109_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t110_item, t111_ok := t109_iter.next()
							if !t111_ok {
								break
							}
							v_item = t110_item
							items = append(items, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center")), pyLoadLocal(v_scale, "scale")), v_line}, nil))
						}
						return &pyList{items: items}
					}()})
				}()
			}
			if pyTruthy(pyEq(v_name, "quartile_coefficient_of_dispersion")) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t112_item, t113_ok := it0.next()
								if !t113_ok {
									it0 = nil
									return nil, false
								}
								v_item = t112_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは0 以上の数値だけのリストです")}, nil))
				}
				v_first = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(25), v_line}, nil)
				v_third = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(75), v_line}, nil)
				if pyTruthy(pyEq(pyBinOp("+", pyLoadLocal(v_first, "first"), pyLoadLocal(v_third, "third")), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 第 1・第 3 四分位数がどちらも 0 のリストのquartile_coefficient_of_dispersion は求められません")}, nil))
				}
				v_result = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")), pyBinOp("+", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "mean_difference")) {
				if pyTruthy(pyCompareOp(">", pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))), pyInt(2)), pyInt(1000000))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": mean_difference の要素数が多すぎます")}, nil))
				}
				func() {
					defer func() {
						t115_exc := recover()
						if t115_exc == nil {
							return
						}
						if pyExcMatches(t115_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t115_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t115_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_first any = pyUnbound
						_ = v_first
						var v_second any = pyUnbound
						_ = v_second
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						var it1 *pyIter
						innerActive1 := false
						_ = innerActive1
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									if innerActive0 {
										t116_value, t117_found := pull(1)
										if t117_found {
											return t116_value, true
										}
										innerActive0 = false
									}
									t118_item, t119_ok := it0.next()
									if !t119_ok {
										it0 = nil
										return nil, false
									}
									v_first = t118_item
									innerActive0 = true
									t120_value, t121_found := pull(1)
									if t121_found {
										return t120_value, true
									}
									innerActive0 = false
								}
							case 1:
								for {
									if it1 == nil {
										it1 = pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyLoadLocal(v_first, "first"), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
									}
									t122_item, t123_ok := it1.next()
									if !t123_ok {
										it1 = nil
										return nil, false
									}
									v_second = t122_item
									return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_first, "first")), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_second, "second")))}, nil), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("*", pyInt(2), pyLoadLocal(v_total, "total")), pyBinOp("**", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "power_mean")) {
				v_exponent = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_exponent, "exponent")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_exponent, "exponent"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_exponent, "exponent")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": power_mean の指数は有限の数値で書いてください")}, nil))
				}
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t124_item, t125_ok := it0.next()
								if !t125_ok {
									it0 = nil
									return nil, false
								}
								v_item = t124_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": power_mean できるのは0 以上の数値だけのリストです")}, nil))
				}
				if pyTruthy(pyAnd(pyCompareOp("<=", pyLoadLocal(v_exponent, "exponent"), pyInt(0)), func() any {
					return pyCall(pyBuiltin("any"), []any{func() any {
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
									t126_item, t127_ok := it0.next()
									if !t127_ok {
										it0 = nil
										return nil, false
									}
									v_item = t126_item
									return pyEq(pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 指数が 0 以下の power_mean には 0 を含められません")}, nil))
				}
				func() {
					defer func() {
						t129_exc := recover()
						if t129_exc == nil {
							return
						}
						if pyExcMatches(t129_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t129_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t129_exc)
					}()
					if pyTruthy(pyEq(pyLoadLocal(v_exponent, "exponent"), pyInt(0))) {
						v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "exp"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t130_item, t131_ok := it0.next()
										if !t131_ok {
											it0 = nil
											return nil, false
										}
										v_item = t130_item
										return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}, nil)
					} else {
						v_result = pyBinOp("**", pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t132_item, t133_ok := it0.next()
										if !t133_ok {
											it0 = nil
											return nil, false
										}
										v_item = t132_item
										return pyBinOp("**", pyLoadLocal(v_item, "item"), pyLoadLocal(v_exponent, "exponent")), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), pyBinOp("/", pyInt(1), pyLoadLocal(v_exponent, "exponent")))
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "contraharmonic_mean")) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t134_item, t135_ok := it0.next()
								if !t135_ok {
									it0 = nil
									return nil, false
								}
								v_item = t134_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": contraharmonic_mean できるのは 0 以上の数値だけのリストです")}, nil))
				}
				func() {
					defer func() {
						t137_exc := recover()
						if t137_exc == nil {
							return
						}
						if pyExcMatches(t137_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t137_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t137_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": contraharmonic_mean の合計は正の数値にしてください")}, nil))
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t138_item, t139_ok := it0.next()
									if !t139_ok {
										it0 = nil
										return nil, false
									}
									v_item = t138_item
									return pyBinOp("**", pyLoadLocal(v_item, "item"), pyInt(2)), true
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
					}()}, nil), pyLoadLocal(v_total, "total")), v_line}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"interquartile_mean", "olympic_mean"}}, v_name)) {
				if pyTruthy(pyAnd(pyEq(v_name, "olympic_mean"), func() any {
					return pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(3))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": olympic_mean には 3 個以上の数値が必要です")}, nil))
				}
				if pyTruthy(pyEq(v_name, "olympic_mean")) {
					v_kept = pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyInt(1), stop: pyUnary("-", pyInt(1)), step: nil})
				} else {
					v_cut = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyInt(4))
					v_kept = pyCond(pyTruthy(pyLoadLocal(v_cut, "cut")), func() any {
						return pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyLoadLocal(v_cut, "cut"), stop: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_cut, "cut")), step: nil})
					}, func() any { return pyLoadLocal(v_ordered, "ordered") })
				}
				func() {
					defer func() {
						t141_exc := recover()
						if t141_exc == nil {
							return
						}
						if pyExcMatches(t141_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t141_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t141_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_kept, "kept")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kept, "kept")}, nil)), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "octiles")) {
				panic(pyReturnSignal{value: func() any {
					var v_percent any = pyUnbound
					_ = v_percent
					var items []any
					t142_iter := pyIterate(&pyTuple{items: []any{12.5, pyInt(25), 37.5, pyInt(50), 62.5, pyInt(75), 87.5}})
					for {
						t143_item, t144_ok := t142_iter.next()
						if !t144_ok {
							break
						}
						v_percent = t143_item
						items = append(items, pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_percent, "percent"), v_line}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"interdecile_range", "kelly_skewness", "moors_kurtosis"}}, v_name)) {
				v_tenth = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(10), v_line}, nil)
				v_ninetieth = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(90), v_line}, nil)
				if pyTruthy(pyEq(v_name, "interdecile_range")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pyLoadLocal(v_ninetieth, "ninetieth"), pyLoadLocal(v_tenth, "tenth")), v_line}, nil)})
				}
				if pyTruthy(pyEq(v_name, "kelly_skewness")) {
					if pyTruthy(pyEq(pyLoadLocal(v_ninetieth, "ninetieth"), pyLoadLocal(v_tenth, "tenth"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 第 1・第 9 十分位数が同じリストの kelly_skewness は求められません")}, nil))
					}
					v_center = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)
					v_result = pyBinOp("/", pyBinOp("-", pyBinOp("+", pyLoadLocal(v_ninetieth, "ninetieth"), pyLoadLocal(v_tenth, "tenth")), pyBinOp("*", pyInt(2), pyLoadLocal(v_center, "center"))), pyBinOp("-", pyLoadLocal(v_ninetieth, "ninetieth"), pyLoadLocal(v_tenth, "tenth")))
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
				}
				v_first = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(25), v_line}, nil)
				v_third = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(75), v_line}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 四分位範囲が 0 のリストのmoors_kurtosis は求められません")}, nil))
				}
				v_result = pyBinOp("/", pyBinOp("+", pyBinOp("-", pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), 87.5, v_line}, nil), pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), 62.5, v_line}, nil)), pyBinOp("-", pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), 37.5, v_line}, nil), pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), 12.5, v_line}, nil))), pyBinOp("-", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")))
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "cumulative_frequencies")) {
				v_counts = pyDictLiteral()
				t145_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t147_item, t148_ok := t145_iter.next()
					if !t148_ok {
						break
					}
					v_item = t147_item
					t149_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_item, "item"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_item, "item"), pyInt(0)}, nil), pyInt(1)))
					})
					if t149_code == 1 {
						break
					}
				}
				v_result = &pyList{items: []any{}}
				v_cumulative = pyInt(0)
				t150_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_counts, "counts")}, nil))
				for {
					t152_item, t153_ok := t150_iter.next()
					if !t153_ok {
						break
					}
					v_value = t152_item
					t154_code := pyRunLoopBody(func() {
						v_cumulative = pyAugAssign("+", pyLoadLocal(v_cumulative, "cumulative"), pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_value, "value")))
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{&pyList{items: []any{pyLoadLocal(v_value, "value"), pyBinOp("/", pyLoadLocal(v_cumulative, "cumulative"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}}}, nil)
					})
					if t154_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "lorenz_curve")) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t155_item, t156_ok := it0.next()
								if !t156_ok {
									it0 = nil
									return nil, false
								}
								v_item = t155_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": lorenz_curve できるのは0 以上の数値だけのリストです")}, nil))
				}
				func() {
					defer func() {
						t158_exc := recover()
						if t158_exc == nil {
							return
						}
						if pyExcMatches(t158_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t158_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t158_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": lorenz_curve の合計は正の数値にしてください")}, nil))
					}
					v_result = &pyList{items: []any{&pyList{items: []any{0.0, 0.0}}}}
					v_cumulative = pyInt(0)
					t159_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_ordered, "ordered")}, pyKwargs("start", pyInt(1))))
					for {
						t161_item, t162_ok := t159_iter.next()
						if !t162_ok {
							break
						}
						t163_unpack := pyUnpack(t161_item, 2)
						v_position = t163_unpack[0]
						v_item = t163_unpack[1]
						t164_code := pyRunLoopBody(func() {
							v_cumulative = pyAugAssign("+", pyLoadLocal(v_cumulative, "cumulative"), pyLoadLocal(v_item, "item"))
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{&pyList{items: []any{pyBinOp("/", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_cumulative, "cumulative"), pyLoadLocal(v_total, "total")), v_line}, nil)}}}, nil)
						})
						if t164_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"frequency_table", "mode_count"}}, v_name)) {
				v_counts = pyDictLiteral()
				t165_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t167_item, t168_ok := t165_iter.next()
					if !t168_ok {
						break
					}
					v_item = t167_item
					t169_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_item, "item"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_item, "item"), pyInt(0)}, nil), pyInt(1)))
					})
					if t169_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(v_name, "mode_count")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "values"), nil, nil)}, nil)})
				}
				panic(pyReturnSignal{value: func() any {
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t170_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_counts, "counts")}, nil))
					for {
						t171_item, t172_ok := t170_iter.next()
						if !t172_ok {
							break
						}
						v_value = t171_item
						items = append(items, &pyList{items: []any{pyLoadLocal(v_value, "value"), pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_value, "value"))}})
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"percentage_below", "percentage_above", "percentage_between"}}, v_name)) {
				v_bounds = &pyList{items: []any{}}
				t173_iter := pyIterate(pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t175_item, t176_ok := t173_iter.next()
					if !t176_ok {
						break
					}
					v_value = t175_item
					t177_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))), func() any {
							return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
							})
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界は有限の数値で書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_bounds, "bounds"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t177_code == 1 {
						break
					}
				}
				if pyTruthy(pyAnd(pyEq(v_name, "percentage_between"), func() any {
					return pyCompareOp(">", pySubscript(pyLoadLocal(v_bounds, "bounds"), pyInt(0)), pySubscript(pyLoadLocal(v_bounds, "bounds"), pyInt(1)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": percentage_between の下限は上限以下にしてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "percentage_below")) {
					v_count = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t178_item, t179_ok := it0.next()
									if !t179_ok {
										it0 = nil
										return nil, false
									}
									v_item = t178_item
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
					}()}, nil)
				} else {
					if pyTruthy(pyEq(v_name, "percentage_above")) {
						v_count = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t180_item, t181_ok := it0.next()
										if !t181_ok {
											it0 = nil
											return nil, false
										}
										v_item = t180_item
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
						}()}, nil)
					} else {
						v_count = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t182_item, t183_ok := it0.next()
										if !t183_ok {
											it0 = nil
											return nil, false
										}
										v_item = t182_item
										if !(pyTruthy(func() bool {
											t184_cmp := pySubscript(pyLoadLocal(v_bounds, "bounds"), pyInt(0))
											t185_cmp := pyLoadLocal(v_item, "item")
											if !pyCompareOp("<=", t184_cmp, t185_cmp) {
												return false
											}
											t186_cmp := pySubscript(pyLoadLocal(v_bounds, "bounds"), pyInt(1))
											if !pyCompareOp("<=", t185_cmp, t186_cmp) {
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
						}()}, nil)
					}
				}
				panic(pyReturnSignal{value: pyBinOp("*", pyBinOp("/", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), pyInt(100))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"trimmed_values", "winsorized_values"}}, v_name)) {
				v_percent = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_percent, "percent")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_percent, "percent"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_percent, "percent")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の割合は有限の数値で書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_percent, "percent"), pyInt(0)), func() any { return pyCompareOp(">=", pyLoadLocal(v_percent, "percent"), pyInt(50)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の割合は 0 以上 50 未満で書いてください")}, nil))
				}
				v_cut = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "floor"), []any{pyBinOp("/", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_percent, "percent")), pyInt(100))}, nil)
				if pyTruthy(pyEq(v_name, "trimmed_values")) {
					if pyTruthy(pyEq(pyLoadLocal(v_cut, "cut"), pyInt(0))) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_ordered, "ordered")}, nil)})
					}
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyLoadLocal(v_cut, "cut"), stop: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_cut, "cut")), step: nil})})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_cut, "cut"), pyInt(0))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)})
				}
				v_low = pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_cut, "cut"))
				v_high = pySubscript(pyLoadLocal(v_ordered, "ordered"), pyBinOp("-", pyUnary("-", pyLoadLocal(v_cut, "cut")), pyInt(1)))
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t187_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t188_item, t189_ok := t187_iter.next()
						if !t189_ok {
							break
						}
						v_item = t188_item
						items = append(items, pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_item, "item"), pyLoadLocal(v_low, "low")}, nil), pyLoadLocal(v_high, "high")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"rolling_variance", "rolling_standard_deviation", "rolling_range"}}, v_name)) {
				v_window = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "窓の大きさ"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_window, "window"), pyInt(1)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_window, "window"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の窓の大きさは 1 以上で要素数以下にしてください")}, nil))
				}
				func() {
					defer func() {
						t191_exc := recover()
						if t191_exc == nil {
							return
						}
						if pyExcMatches(t191_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t191_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t191_exc)
					}()
					v_result = &pyList{items: []any{}}
					t192_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_window, "window")), pyInt(1))}, nil))
					for {
						t194_item, t195_ok := t192_iter.next()
						if !t195_ok {
							break
						}
						v_start = t194_item
						t196_code := pyRunLoopBody(func() {
							v_part = pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_window, "window")), step: nil})
							if pyTruthy(pyEq(v_name, "rolling_range")) {
								v_value = pyBinOp("-", pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_part, "part")}, nil), pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_part, "part")}, nil))
							} else {
								v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_window, "window"))
								v_value = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
									var v_item any = pyUnbound
									_ = v_item
									var it0 *pyIter
									innerActive0 := false
									_ = innerActive0
									it0 = pyIterate(pyLoadLocal(v_part, "part"))
									done := false
									var pull func(level int) (any, bool)
									pull = func(level int) (any, bool) {
										switch level {
										case 0:
											for {
												t197_item, t198_ok := it0.next()
												if !t198_ok {
													it0 = nil
													return nil, false
												}
												v_item = t197_item
												return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
								}()}, nil), pyLoadLocal(v_window, "window"))
								if pyTruthy(pyEq(v_name, "rolling_standard_deviation")) {
									v_value = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_value, "value")}, nil)
								}
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)}, nil)
						})
						if t196_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"cumulative_variance", "cumulative_standard_deviation"}}, v_name)) {
				func() {
					defer func() {
						t200_exc := recover()
						if t200_exc == nil {
							return
						}
						if pyExcMatches(t200_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t200_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t200_exc)
					}()
					v_result = &pyList{items: []any{}}
					t201_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
					for {
						t203_item, t204_ok := t201_iter.next()
						if !t204_ok {
							break
						}
						v_end = t203_item
						t205_code := pyRunLoopBody(func() {
							v_part = pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_end, "end"), step: nil})
							v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_end, "end"))
							v_value = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
								var v_item any = pyUnbound
								_ = v_item
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyLoadLocal(v_part, "part"))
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
											v_item = t206_item
											return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
							}()}, nil), pyLoadLocal(v_end, "end"))
							if pyTruthy(pyEq(v_name, "cumulative_standard_deviation")) {
								v_value = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_value, "value")}, nil)
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_value, "value"), v_line}, nil)}, nil)
						})
						if t205_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}()
			}
			if pyTruthy(pyEq(v_name, "hoover_index")) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t208_item, t209_ok := it0.next()
								if !t209_ok {
									it0 = nil
									return nil, false
								}
								v_item = t208_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": hoover_index できるのは0 以上の数値だけのリストです")}, nil))
				}
				func() {
					defer func() {
						t211_exc := recover()
						if t211_exc == nil {
							return
						}
						if pyExcMatches(t211_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t211_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t211_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": hoover_index の合計は正の数値にしてください")}, nil))
					}
					v_result = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t212_item, t213_ok := it0.next()
									if !t213_ok {
										it0 = nil
										return nil, false
									}
									v_item = t212_item
									return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_total, "total")), pyBinOp("/", pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)))}, nil), true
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
					}()}, nil), pyInt(2))
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"atkinson_index", "theil_index", "palma_ratio", "index_of_dispersion"}}, v_name)) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t214_item, t215_ok := it0.next()
								if !t215_ok {
									it0 = nil
									return nil, false
								}
								v_item = t214_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは0 以上の数値だけのリストです")}, nil))
				}
				func() {
					defer func() {
						t217_exc := recover()
						if t217_exc == nil {
							return
						}
						if pyExcMatches(t217_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t217_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t217_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の合計は正の数値にしてください")}, nil))
					}
					v_mean = pyBinOp("/", pyLoadLocal(v_total, "total"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					if pyTruthy(pyEq(v_name, "index_of_dispersion")) {
						v_variance = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t218_item, t219_ok := it0.next()
										if !t219_ok {
											it0 = nil
											return nil, false
										}
										v_item = t218_item
										return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_variance, "variance"), pyLoadLocal(v_mean, "mean")), v_line}, nil)})
					}
					if pyTruthy(pyEq(v_name, "theil_index")) {
						v_result = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t220_item, t221_ok := it0.next()
										if !t221_ok {
											it0 = nil
											return nil, false
										}
										v_item = t220_item
										if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyInt(0)))) {
											continue
										}
										return pyBinOp("*", pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log"), []any{pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean"))}, nil)), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
						panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)})
					}
					if pyTruthy(pyEq(v_name, "palma_ratio")) {
						v_share = &pyFunc{name: "share", fn: func(args []any, kwargs map[string]any) any {
							defer pyEnter()()
							t222_bound := pyBind("share", []string{"fraction", "from_top"}, []any{}, []string{}, []any{}, args, kwargs)
							_ = t222_bound
							v_fraction := t222_bound[0]
							v_from_top := t222_bound[1]
							var v_item any = pyUnbound
							var v_part any = pyUnbound
							var v_remaining any = pyUnbound
							var v_taken any = pyUnbound
							var v_values any = pyUnbound
							_ = v_fraction
							_ = v_from_top
							_ = v_item
							_ = v_part
							_ = v_remaining
							_ = v_taken
							_ = v_values
							return pyRunFunc(func() {
								v_values = pyCond(pyTruthy(v_from_top), func() any { return pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_ordered, "ordered")}, nil) }, func() any { return pyLoadLocal(v_ordered, "ordered") })
								v_remaining = pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), v_fraction)
								v_part = 0.0
								t223_iter := pyIterate(pyLoadLocal(v_values, "values"))
								for {
									t225_item, t226_ok := t223_iter.next()
									if !t226_ok {
										break
									}
									v_item = t225_item
									t227_code := pyRunLoopBody(func() {
										v_taken = pyCall(pyBuiltin("min"), []any{1.0, pyLoadLocal(v_remaining, "remaining")}, nil)
										v_part = pyAugAssign("+", pyLoadLocal(v_part, "part"), pyBinOp("*", pyLoadLocal(v_item, "item"), pyLoadLocal(v_taken, "taken")))
										v_remaining = pyAugAssign("-", pyLoadLocal(v_remaining, "remaining"), pyLoadLocal(v_taken, "taken"))
										if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_remaining, "remaining"), pyInt(0))) {
											panic(pyBreakSignal{})
										}
									})
									if t227_code == 1 {
										break
									}
								}
								panic(pyReturnSignal{value: pyBinOp("/", pyLoadLocal(v_part, "part"), pyLoadLocal(v_total, "total"))})
							})
						}}
						v_bottom = pyCall(pyLoadLocal(v_share, "share"), []any{0.4, false}, nil)
						if pyTruthy(pyEq(pyLoadLocal(v_bottom, "bottom"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 下位 40% の合計が 0 のリストの palma_ratio は求められません")}, nil))
						}
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyLoadLocal(v_share, "share"), []any{0.1, true}, nil), pyLoadLocal(v_bottom, "bottom")), v_line}, nil)})
					}
					v_epsilon = pySubscript(v_values, pyInt(1))
					if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_epsilon, "epsilon")}, nil))), func() any {
						return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_epsilon, "epsilon"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_epsilon, "epsilon")}, nil)))
						})
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": atkinson_index の不平等回避度は有限の数値で書いてください")}, nil))
					}
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_epsilon, "epsilon"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": atkinson_index の不平等回避度は 0 以上で書いてください")}, nil))
					}
					if pyTruthy(pyEq(pyLoadLocal(v_epsilon, "epsilon"), pyInt(0))) {
						panic(pyReturnSignal{value: 0.0})
					}
					if pyTruthy(pyAnd(pyCompareOp(">=", pyLoadLocal(v_epsilon, "epsilon"), pyInt(1)), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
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
										t228_item, t229_ok := it0.next()
										if !t229_ok {
											it0 = nil
											return nil, false
										}
										v_item = t228_item
										return pyEq(pyLoadLocal(v_item, "item"), pyInt(0)), true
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
						panic(pyReturnSignal{value: 1.0})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_epsilon, "epsilon"), pyInt(1))) {
						v_equivalent = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "exp"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t230_item, t231_ok := it0.next()
										if !t231_ok {
											it0 = nil
											return nil, false
										}
										v_item = t230_item
										return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log"), []any{pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean"))}, nil), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}, nil)
					} else {
						v_equivalent = pyBinOp("**", pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t232_item, t233_ok := it0.next()
										if !t233_ok {
											it0 = nil
											return nil, false
										}
										v_item = t232_item
										return pyBinOp("**", pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyBinOp("-", pyInt(1), pyLoadLocal(v_epsilon, "epsilon"))), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), pyBinOp("/", pyInt(1), pyBinOp("-", pyInt(1), pyLoadLocal(v_epsilon, "epsilon"))))
					}
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pyInt(1), pyLoadLocal(v_equivalent, "equivalent")), v_line}, nil)}, nil)}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "percentile_ratio")) {
				v_percents = &pyList{items: []any{}}
				t234_iter := pyIterate(pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t236_item, t237_ok := t234_iter.next()
					if !t237_ok {
						break
					}
					v_value = t236_item
					t238_code := pyRunLoopBody(func() {
						if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))), func() any {
							return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
							})
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": percentile_ratio の百分位は有限の数値で書いてください")}, nil))
						}
						if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(100)) })) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": percentile_ratio の百分位は 0 から 100 の間で書いてください")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_percents, "percents"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
					})
					if t238_code == 1 {
						break
					}
				}
				if pyTruthy(pyCompareOp("<", pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(0)), pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(1)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": percentile_ratio の高い側の百分位は低い側以上にしてください")}, nil))
				}
				v_denominator = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(1)), v_line}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 低い側の百分位数が 0 のリストの percentile_ratio は求められません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(0)), v_line}, nil), pyLoadLocal(v_denominator, "denominator")), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"relative_mean_deviation", "pearson_mode_skewness"}}, v_name)) {
				func() {
					defer func() {
						t240_exc := recover()
						if t240_exc == nil {
							return
						}
						if pyExcMatches(t240_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t240_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t240_exc)
					}()
					v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					if pyTruthy(pyEq(v_name, "relative_mean_deviation")) {
						if pyTruthy(pyEq(pyLoadLocal(v_mean, "mean"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 平均が 0 のリストのrelative_mean_deviation は求められません")}, nil))
						}
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
										t241_item, t242_ok := it0.next()
										if !t242_ok {
											it0 = nil
											return nil, false
										}
										v_item = t241_item
										return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean"))}, nil), true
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_mean, "mean")}, nil)), v_line}, nil)})
					}
					v_variance = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t243_item, t244_ok := it0.next()
									if !t244_ok {
										it0 = nil
										return nil, false
									}
									v_item = t243_item
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					if pyTruthy(pyEq(pyLoadLocal(v_variance, "variance"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストのpearson_mode_skewness は求められません")}, nil))
					}
					v_counts = pyDictLiteral()
					t245_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t247_item, t248_ok := t245_iter.next()
						if !t248_ok {
							break
						}
						v_item = t247_item
						t249_code := pyRunLoopBody(func() {
							pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_item, "item"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_item, "item"), pyInt(0)}, nil), pyInt(1)))
						})
						if t249_code == 1 {
							break
						}
					}
					v_highest = pyCall(pyBuiltin("max"), []any{pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "values"), nil, nil)}, nil)
					v_mode = pyCall(pyBuiltin("min"), []any{func() any {
						var v_count any = pyUnbound
						_ = v_count
						var v_value any = pyUnbound
						_ = v_value
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "items"), nil, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t250_item, t251_ok := it0.next()
									if !t251_ok {
										it0 = nil
										return nil, false
									}
									t252_unpack := pyUnpack(t250_item, 2)
									v_value = t252_unpack[0]
									v_count = t252_unpack[1]
									if !(pyTruthy(pyEq(pyLoadLocal(v_count, "count"), pyLoadLocal(v_highest, "highest")))) {
										continue
									}
									return pyLoadLocal(v_value, "value"), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_mean, "mean"), pyLoadLocal(v_mode, "mode")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_variance, "variance")}, nil)), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "hodges_lehmann_estimator")) {
				if pyTruthy(pyCompareOp(">", pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))), pyInt(2)), pyInt(1000000))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": hodges_lehmann_estimator の要素数が多すぎます")}, nil))
				}
				func() {
					defer func() {
						t254_exc := recover()
						if t254_exc == nil {
							return
						}
						if pyExcMatches(t254_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t254_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t254_exc)
					}()
					v_averages = pyCall(pyBuiltin("sorted"), []any{func() any {
						var v_first any = pyUnbound
						_ = v_first
						var v_second any = pyUnbound
						_ = v_second
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						var it1 *pyIter
						innerActive1 := false
						_ = innerActive1
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									if innerActive0 {
										t255_value, t256_found := pull(1)
										if t256_found {
											return t255_value, true
										}
										innerActive0 = false
									}
									t257_item, t258_ok := it0.next()
									if !t258_ok {
										it0 = nil
										return nil, false
									}
									v_first = t257_item
									innerActive0 = true
									t259_value, t260_found := pull(1)
									if t260_found {
										return t259_value, true
									}
									innerActive0 = false
								}
							case 1:
								for {
									if it1 == nil {
										it1 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first, "first"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
									}
									t261_item, t262_ok := it1.next()
									if !t262_ok {
										it1 = nil
										return nil, false
									}
									v_second = t261_item
									return pyBinOp("/", pyBinOp("+", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_first, "first")), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_second, "second"))), pyInt(2)), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_averages, "averages"), pyInt(50), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "shorth_mean")) {
				v_width = pyBinOp("+", pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyInt(2)), pyInt(1))
				v_start = pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_width, "width")), pyInt(1))}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t263_bound := pyBind("<lambda>", []string{"position"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t263_bound
					v_position := t263_bound[0]
					_ = v_position
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyBinOp("-", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyBinOp("-", pyBinOp("+", v_position, pyLoadLocal(v_width, "width")), pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), v_position))})
					})
				}}))
				v_part = pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_width, "width")), step: nil})
				func() {
					defer func() {
						t265_exc := recover()
						if t265_exc == nil {
							return
						}
						if pyExcMatches(t265_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t265_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t265_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_width, "width")), v_line}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"autocorrelation", "durbin_watson_statistic"}}, v_name)) {
				if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には 2 個以上の数値が必要です")}, nil))
				}
				v_lag = pyInt(1)
				if pyTruthy(pyEq(v_name, "autocorrelation")) {
					v_lag = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "ずらす数"}, nil)
					if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_lag, "lag"), pyInt(1)), func() any {
						return pyCompareOp(">=", pyLoadLocal(v_lag, "lag"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": autocorrelation のずらす数は 1 以上で要素数未満にしてください")}, nil))
					}
				}
				func() {
					defer func() {
						t267_exc := recover()
						if t267_exc == nil {
							return
						}
						if pyExcMatches(t267_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t267_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t267_exc)
					}()
					v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					v_squared = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t268_item, t269_ok := it0.next()
									if !t269_ok {
										it0 = nil
										return nil, false
									}
									v_item = t268_item
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
					if pyTruthy(pyEq(pyLoadLocal(v_squared, "squared"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストの", pyFStrValue(v_name, 0, ""), " は求められません")}, nil))
					}
					if pyTruthy(pyEq(v_name, "autocorrelation")) {
						v_result = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
							var v_position any = pyUnbound
							_ = v_position
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_lag, "lag"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t270_item, t271_ok := it0.next()
										if !t271_ok {
											it0 = nil
											return nil, false
										}
										v_position = t270_item
										return pyBinOp("*", pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position")), pyLoadLocal(v_mean, "mean")), pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyLoadLocal(v_position, "position"), pyLoadLocal(v_lag, "lag"))), pyLoadLocal(v_mean, "mean"))), true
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
						}()}, nil), pyLoadLocal(v_squared, "squared"))
						panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
					}
					v_result = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_position any = pyUnbound
						_ = v_position
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t272_item, t273_ok := it0.next()
									if !t273_ok {
										it0 = nil
										return nil, false
									}
									v_position = t272_item
									return pyBinOp("**", pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_position, "position")), pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("-", pyLoadLocal(v_position, "position"), pyInt(1)))), pyInt(2)), true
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
					}()}, nil), pyLoadLocal(v_squared, "squared"))
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "weighted_moving_average")) {
				v_window = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "窓の大きさ"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_window, "window"), pyInt(1)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_window, "window"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": weighted_moving_average の窓の大きさは 1 以上で要素数以下にしてください")}, nil))
				}
				func() {
					defer func() {
						t275_exc := recover()
						if t275_exc == nil {
							return
						}
						if pyExcMatches(t275_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t275_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t275_exc)
					}()
					v_denominator = pyBinOp("/", pyBinOp("*", pyLoadLocal(v_window, "window"), pyBinOp("+", pyLoadLocal(v_window, "window"), pyInt(1))), pyInt(2))
					panic(pyReturnSignal{value: func() any {
						var v_start any = pyUnbound
						_ = v_start
						var items []any
						t276_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_window, "window")), pyInt(1))}, nil))
						for {
							t277_item, t278_ok := t276_iter.next()
							if !t278_ok {
								break
							}
							v_start = t277_item
							items = append(items, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
								var v_offset any = pyUnbound
								_ = v_offset
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_window, "window")}, nil))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t279_item, t280_ok := it0.next()
											if !t280_ok {
												it0 = nil
												return nil, false
											}
											v_offset = t279_item
											return pyBinOp("*", pyBinOp("+", pyLoadLocal(v_offset, "offset"), pyInt(1)), pySubscript(pyLoadLocal(v_target, "target"), pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_offset, "offset")))), true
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
							}()}, nil), pyLoadLocal(v_denominator, "denominator")), v_line}, nil))
						}
						return &pyList{items: items}
					}()})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"interpercentile_range", "decile_ratio", "quartile_ratio", "coefficient_of_quartile_variation", "coefficient_of_range_variation"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "interpercentile_range")) {
					v_percents = &pyList{items: []any{}}
					t281_iter := pyIterate(pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil}))
					for {
						t283_item, t284_ok := t281_iter.next()
						if !t284_ok {
							break
						}
						v_value = t283_item
						t285_code := pyRunLoopBody(func() {
							if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil))), func() any {
								return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
									return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
								})
							})) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": interpercentile_range の百分位は有限の数値で書いてください")}, nil))
							}
							if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(100)) })) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": interpercentile_range の百分位は 0 から 100 の間で書いてください")}, nil))
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_percents, "percents"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
						})
						if t285_code == 1 {
							break
						}
					}
					if pyTruthy(pyCompareOp("<", pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(0)), pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(1)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": interpercentile_range の高い側の百分位は低い側以上にしてください")}, nil))
					}
					v_high = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(0)), v_line}, nil)
					v_low = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pySubscript(pyLoadLocal(v_percents, "percents"), pyInt(1)), v_line}, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")), v_line}, nil)})
				}
				if pyTruthy(pyEq(v_name, "decile_ratio")) {
					v_high = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(90), v_line}, nil)
					v_low = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(10), v_line}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_low, "low"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 10 百分位数が 0 のリストの decile_ratio は求められません")}, nil))
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")), v_line}, nil)})
				}
				if pyTruthy(pyContains(&pyTuple{items: []any{"quartile_ratio", "coefficient_of_quartile_variation"}}, v_name)) {
					v_first = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(25), v_line}, nil)
					v_third = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(75), v_line}, nil)
					if pyTruthy(pyEq(v_name, "quartile_ratio")) {
						if pyTruthy(pyEq(pyLoadLocal(v_first, "first"), pyInt(0))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 第 1 四分位数が 0 のリストの quartile_ratio は求められません")}, nil))
						}
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")), v_line}, nil)})
					}
					if pyTruthy(pyEq(pyBinOp("+", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 第 1 四分位数と第 3 四分位数の合計が 0 のリストのcoefficient_of_quartile_variation は求められません")}, nil))
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first")), pyBinOp("+", pyLoadLocal(v_third, "third"), pyLoadLocal(v_first, "first"))), v_line}, nil)})
				}
				if pyTruthy(pyEq(pyBinOp("+", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0))), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 最大値と最小値の合計が 0 のリストの coefficient_of_range_variation は求められません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0))), pyBinOp("+", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0)))), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"trimmed_variance", "winsorized_variance", "trimmed_standard_deviation", "winsorized_standard_deviation", "trimmed_sample_variance", "trimmed_sample_standard_deviation", "winsorized_sample_variance", "winsorized_sample_standard_deviation"}}, v_name)) {
				v_percent = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_percent, "percent")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_percent, "percent"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_percent, "percent")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の割合は有限の数値で書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_percent, "percent"), pyInt(0)), func() any { return pyCompareOp(">=", pyLoadLocal(v_percent, "percent"), pyInt(50)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の割合は 0 以上 50 未満で書いてください")}, nil))
				}
				v_cut = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "floor"), []any{pyBinOp("/", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_percent, "percent")), pyInt(100))}, nil)
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"winsorized_"}, nil)) {
					if pyTruthy(pyEq(pyLoadLocal(v_cut, "cut"), pyInt(0))) {
						v_part = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_target, "target")}, nil)
					} else {
						v_low = pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_cut, "cut"))
						v_high = pySubscript(pyLoadLocal(v_ordered, "ordered"), pyBinOp("-", pyUnary("-", pyLoadLocal(v_cut, "cut")), pyInt(1)))
						v_part = func() any {
							var v_item any = pyUnbound
							_ = v_item
							var items []any
							t286_iter := pyIterate(pyLoadLocal(v_target, "target"))
							for {
								t287_item, t288_ok := t286_iter.next()
								if !t288_ok {
									break
								}
								v_item = t287_item
								items = append(items, pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_item, "item"), pyLoadLocal(v_low, "low")}, nil), pyLoadLocal(v_high, "high")}, nil))
							}
							return &pyList{items: items}
						}()
					}
				} else {
					if pyTruthy(pyEq(pyLoadLocal(v_cut, "cut"), pyInt(0))) {
						v_part = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_ordered, "ordered")}, nil)
					} else {
						v_part = pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyLoadLocal(v_cut, "cut"), stop: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_cut, "cut")), step: nil})
					}
				}
				v_sample = pyContains(v_name, "_sample_")
				if pyTruthy(pyAnd(pyLoadLocal(v_sample, "sample"), func() any {
					return pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(2))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には両端を除いた後に 2 個以上の数値が必要です")}, nil))
				}
				func() {
					defer func() {
						t290_exc := recover()
						if t290_exc == nil {
							return
						}
						if pyExcMatches(t290_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t290_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t290_exc)
					}()
					v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_part, "part")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil))
					v_divisor = pyCond(pyTruthy(pyLoadLocal(v_sample, "sample")), func() any {
						return pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(1))
					}, func() any { return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil) })
					v_variance = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_part, "part"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t291_item, t292_ok := it0.next()
									if !t292_ok {
										it0 = nil
										return nil, false
									}
									v_item = t291_item
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
					}()}, nil), pyLoadLocal(v_divisor, "divisor"))
					if pyTruthy(pyCall(pyAttr(v_name, "endswith"), []any{"standard_deviation"}, nil)) {
						v_variance = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_variance, "variance")}, nil)
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_variance, "variance"), v_line}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"qn_scale_estimator", "sn_scale_estimator"}}, v_name)) {
				if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には 2 個以上の数値が必要です")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))), pyInt(2)), pyInt(1000000))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の要素数が多すぎます")}, nil))
				}
				func() {
					defer func() {
						t294_exc := recover()
						if t294_exc == nil {
							return
						}
						if pyExcMatches(t294_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t294_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t294_exc)
					}()
					if pyTruthy(pyEq(v_name, "qn_scale_estimator")) {
						v_differences = pyCall(pyBuiltin("sorted"), []any{func() any {
							var v_first any = pyUnbound
							_ = v_first
							var v_second any = pyUnbound
							_ = v_second
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							var it1 *pyIter
							innerActive1 := false
							_ = innerActive1
							it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										if innerActive0 {
											t295_value, t296_found := pull(1)
											if t296_found {
												return t295_value, true
											}
											innerActive0 = false
										}
										t297_item, t298_ok := it0.next()
										if !t298_ok {
											it0 = nil
											return nil, false
										}
										v_first = t297_item
										innerActive0 = true
										t299_value, t300_found := pull(1)
										if t300_found {
											return t299_value, true
										}
										innerActive0 = false
									}
								case 1:
									for {
										if it1 == nil {
											it1 = pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyLoadLocal(v_first, "first"), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
										}
										t301_item, t302_ok := it1.next()
										if !t302_ok {
											it1 = nil
											return nil, false
										}
										v_second = t301_item
										return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_first, "first")), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_second, "second")))}, nil), true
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
						v_half = pyBinOp("+", pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2)), pyInt(1))
						v_rank = pyBinOp("//", pyBinOp("*", pyLoadLocal(v_half, "half"), pyBinOp("-", pyLoadLocal(v_half, "half"), pyInt(1))), pyInt(2))
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("*", 2.2219, pySubscript(pyLoadLocal(v_differences, "differences"), pyBinOp("-", pyLoadLocal(v_rank, "rank"), pyInt(1)))), v_line}, nil)})
					}
					v_medians = &pyList{items: []any{}}
					t303_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t305_item, t306_ok := t303_iter.next()
						if !t306_ok {
							break
						}
						v_item = t305_item
						t307_code := pyRunLoopBody(func() {
							v_differences = pyCall(pyBuiltin("sorted"), []any{func() any {
								var v_other any = pyUnbound
								_ = v_other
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
											t308_item, t309_ok := it0.next()
											if !t309_ok {
												it0 = nil
												return nil, false
											}
											v_other = t308_item
											return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_other, "other"))}, nil), true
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
							_ = pyCall(pyAttr(pyLoadLocal(v_medians, "medians"), "append"), []any{pySubscript(pyLoadLocal(v_differences, "differences"), pyBinOp("//", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_differences, "differences")}, nil), pyInt(1)), pyInt(2)))}, nil)
						})
						if t307_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_medians, "medians"), "sort"), nil, nil)
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("*", 1.1926, pySubscript(pyLoadLocal(v_medians, "medians"), pyBinOp("//", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_medians, "medians")}, nil), pyInt(1)), pyInt(2)))), v_line}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"normalized_entropy", "renyi_entropy", "effective_number_of_species"}}, v_name)) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t310_item, t311_ok := it0.next()
								if !t311_ok {
									it0 = nil
									return nil, false
								}
								v_item = t310_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは0 以上の数値だけのリストです")}, nil))
				}
				v_order = nil
				if pyTruthy(pyEq(v_name, "renyi_entropy")) {
					v_order = pySubscript(v_values, pyInt(1))
					if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_order, "order")}, nil))), func() any {
						return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_order, "order"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_order, "order")}, nil)))
						})
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": renyi_entropy の次数は有限の数値で書いてください")}, nil))
					}
					if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_order, "order"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_order, "order"), pyInt(1)) })) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": renyi_entropy の次数は 0 以上で 1 以外にしてください")}, nil))
					}
				}
				func() {
					defer func() {
						t313_exc := recover()
						if t313_exc == nil {
							return
						}
						if pyExcMatches(t313_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t313_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t313_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の合計は正の数値にしてください")}, nil))
					}
					v_shares = func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t314_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t315_item, t316_ok := t314_iter.next()
							if !t316_ok {
								break
							}
							v_item = t315_item
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyInt(0))) {
								items = append(items, pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_total, "total")))
							}
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyEq(v_name, "renyi_entropy")) {
						if pyTruthy(pyEq(pyLoadLocal(v_order, "order"), pyInt(0))) {
							panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log2"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shares, "shares")}, nil)}, nil), v_line}, nil)})
						}
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("+", pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log2"), []any{pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
							var v_share any = pyUnbound
							_ = v_share
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_shares, "shares"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t317_item, t318_ok := it0.next()
										if !t318_ok {
											it0 = nil
											return nil, false
										}
										v_share = t317_item
										return pyBinOp("**", pyLoadLocal(v_share, "share"), pyLoadLocal(v_order, "order")), true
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
						}()}, nil)}, nil), pyBinOp("-", pyInt(1), pyLoadLocal(v_order, "order"))), 0.0), v_line}, nil)})
					}
					v_entropy = pyUnary("-", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_share any = pyUnbound
						_ = v_share
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_shares, "shares"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t319_item, t320_ok := it0.next()
									if !t320_ok {
										it0 = nil
										return nil, false
									}
									v_share = t319_item
									return pyBinOp("*", pyLoadLocal(v_share, "share"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log"), []any{pyLoadLocal(v_share, "share")}, nil)), true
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
					if pyTruthy(pyEq(v_name, "effective_number_of_species")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "exp"), []any{pyLoadLocal(v_entropy, "entropy")}, nil), v_line}, nil)})
					}
					if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))) {
						panic(pyReturnSignal{value: 0.0})
					}
					v_bits = pyUnary("-", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_share any = pyUnbound
						_ = v_share
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_shares, "shares"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t321_item, t322_ok := it0.next()
									if !t322_ok {
										it0 = nil
										return nil, false
									}
									v_share = t321_item
									return pyBinOp("*", pyLoadLocal(v_share, "share"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log2"), []any{pyLoadLocal(v_share, "share")}, nil)), true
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
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("+", pyBinOp("/", pyLoadLocal(v_bits, "bits"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log2"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)), 0.0), v_line}, nil)}, nil)}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"normalized_median_absolute_deviation", "shamos_scale_estimator", "biweight_location", "biweight_midvariance"}}, v_name)) {
				v_center = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)
				v_deviations = pyCall(pyBuiltin("sorted"), []any{func() any {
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
								t323_item, t324_ok := it0.next()
								if !t324_ok {
									it0 = nil
									return nil, false
								}
								v_item = t323_item
								return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center"))}, nil), true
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
				v_mad = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_deviations, "deviations"), pyInt(50), v_line}, nil)
				func() {
					defer func() {
						t326_exc := recover()
						if t326_exc == nil {
							return
						}
						if pyExcMatches(t326_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t326_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t326_exc)
					}()
					if pyTruthy(pyEq(v_name, "normalized_median_absolute_deviation")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("*", 1.4826, pyLoadLocal(v_mad, "mad")), v_line}, nil)})
					}
					if pyTruthy(pyEq(v_name, "shamos_scale_estimator")) {
						if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には 2 個以上の数値が必要です")}, nil))
						}
						if pyTruthy(pyCompareOp(">", pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))), pyInt(2)), pyInt(1000000))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の要素数が多すぎます")}, nil))
						}
						v_differences = pyCall(pyBuiltin("sorted"), []any{func() any {
							var v_first any = pyUnbound
							_ = v_first
							var v_second any = pyUnbound
							_ = v_second
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							var it1 *pyIter
							innerActive1 := false
							_ = innerActive1
							it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										if innerActive0 {
											t327_value, t328_found := pull(1)
											if t328_found {
												return t327_value, true
											}
											innerActive0 = false
										}
										t329_item, t330_ok := it0.next()
										if !t330_ok {
											it0 = nil
											return nil, false
										}
										v_first = t329_item
										innerActive0 = true
										t331_value, t332_found := pull(1)
										if t332_found {
											return t331_value, true
										}
										innerActive0 = false
									}
								case 1:
									for {
										if it1 == nil {
											it1 = pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyLoadLocal(v_first, "first"), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil))
										}
										t333_item, t334_ok := it1.next()
										if !t334_ok {
											it1 = nil
											return nil, false
										}
										v_second = t333_item
										return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_first, "first")), pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_second, "second")))}, nil), true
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
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("*", 1.048358, pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_differences, "differences"), pyInt(50), v_line}, nil)), v_line}, nil)})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_mad, "mad"), pyInt(0))) {
						if pyTruthy(pyEq(v_name, "biweight_location")) {
							panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyBuiltin("float"), []any{pyLoadLocal(v_center, "center")}, nil), v_line}, nil)})
						}
						panic(pyReturnSignal{value: 0.0})
					}
					if pyTruthy(pyEq(v_name, "biweight_location")) {
						v_weighted = &pyList{items: []any{}}
						v_weights = &pyList{items: []any{}}
						t335_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t337_item, t338_ok := t335_iter.next()
							if !t338_ok {
								break
							}
							v_item = t337_item
							t339_code := pyRunLoopBody(func() {
								v_ratio = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center")), pyBinOp("*", pyInt(6), pyLoadLocal(v_mad, "mad")))
								if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_ratio, "ratio")}, nil), pyInt(1))) {
									v_weight = pyBinOp("**", pyBinOp("-", pyInt(1), pyBinOp("**", pyLoadLocal(v_ratio, "ratio"), pyInt(2))), pyInt(2))
									_ = pyCall(pyAttr(pyLoadLocal(v_weighted, "weighted"), "append"), []any{pyBinOp("*", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center")), pyLoadLocal(v_weight, "weight"))}, nil)
									_ = pyCall(pyAttr(pyLoadLocal(v_weights, "weights"), "append"), []any{pyLoadLocal(v_weight, "weight")}, nil)
								}
							})
							if t339_code == 1 {
								break
							}
						}
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("+", pyLoadLocal(v_center, "center"), pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_weighted, "weighted")}, nil), pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_weights, "weights")}, nil))), v_line}, nil)})
					}
					v_numerator = &pyList{items: []any{}}
					v_denominator = &pyList{items: []any{}}
					t340_iter := pyIterate(pyLoadLocal(v_target, "target"))
					for {
						t342_item, t343_ok := t340_iter.next()
						if !t343_ok {
							break
						}
						v_item = t342_item
						t344_code := pyRunLoopBody(func() {
							v_ratio = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center")), pyBinOp("*", pyInt(9), pyLoadLocal(v_mad, "mad")))
							if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_ratio, "ratio")}, nil), pyInt(1))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_numerator, "numerator"), "append"), []any{pyBinOp("*", pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center")), pyInt(2)), pyBinOp("**", pyBinOp("-", pyInt(1), pyBinOp("**", pyLoadLocal(v_ratio, "ratio"), pyInt(2))), pyInt(4)))}, nil)
								_ = pyCall(pyAttr(pyLoadLocal(v_denominator, "denominator"), "append"), []any{pyBinOp("*", pyBinOp("-", pyInt(1), pyBinOp("**", pyLoadLocal(v_ratio, "ratio"), pyInt(2))), pyBinOp("-", pyInt(1), pyBinOp("*", pyInt(5), pyBinOp("**", pyLoadLocal(v_ratio, "ratio"), pyInt(2)))))}, nil)
							}
						})
						if t344_code == 1 {
							break
						}
					}
					v_bottom = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_denominator, "denominator")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_bottom, "bottom"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " は求められません")}, nil))
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_numerator, "numerator")}, nil)), pyBinOp("**", pyLoadLocal(v_bottom, "bottom"), pyInt(2))), v_line}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"tsallis_entropy", "hill_number", "inverse_simpson_index", "berger_parker_index"}}, v_name)) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t345_item, t346_ok := it0.next()
								if !t346_ok {
									it0 = nil
									return nil, false
								}
								v_item = t345_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは0 以上の数値だけのリストです")}, nil))
				}
				v_order = nil
				if pyTruthy(pyContains(&pyTuple{items: []any{"tsallis_entropy", "hill_number"}}, v_name)) {
					v_order = pySubscript(v_values, pyInt(1))
					if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_order, "order")}, nil))), func() any {
						return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_order, "order"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_order, "order")}, nil)))
						})
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の次数は有限の数値で書いてください")}, nil))
					}
					if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_order, "order"), pyInt(0)), func() any {
						return pyAnd(pyEq(v_name, "tsallis_entropy"), func() any { return pyEq(pyLoadLocal(v_order, "order"), pyInt(1)) })
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyBinOp("+", pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の次数は "), pyCond(pyTruthy(pyEq(v_name, "tsallis_entropy")), func() any { return "0 以上で 1 以外にしてください" }, func() any { return "0 以上で書いてください" }))}, nil))
					}
				}
				func() {
					defer func() {
						t348_exc := recover()
						if t348_exc == nil {
							return
						}
						if pyExcMatches(t348_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t348_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t348_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の合計は正の数値にしてください")}, nil))
					}
					v_shares = func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t349_iter := pyIterate(pyLoadLocal(v_target, "target"))
						for {
							t350_item, t351_ok := t349_iter.next()
							if !t351_ok {
								break
							}
							v_item = t350_item
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyInt(0))) {
								items = append(items, pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_total, "total")))
							}
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyEq(v_name, "berger_parker_index")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_shares, "shares")}, nil), v_line}, nil)})
					}
					if pyTruthy(pyEq(v_name, "inverse_simpson_index")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyInt(1), pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
							var v_share any = pyUnbound
							_ = v_share
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_shares, "shares"))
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
										v_share = t352_item
										return pyBinOp("**", pyLoadLocal(v_share, "share"), pyInt(2)), true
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
						}()}, nil)), v_line}, nil)})
					}
					if pyTruthy(pyEq(v_name, "hill_number")) {
						if pyTruthy(pyEq(pyLoadLocal(v_order, "order"), pyInt(0))) {
							panic(pyReturnSignal{value: pyCall(pyBuiltin("float"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shares, "shares")}, nil)}, nil)})
						}
						if pyTruthy(pyEq(pyLoadLocal(v_order, "order"), pyInt(1))) {
							v_entropy = pyUnary("-", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
								var v_share any = pyUnbound
								_ = v_share
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyLoadLocal(v_shares, "shares"))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t354_item, t355_ok := it0.next()
											if !t355_ok {
												it0 = nil
												return nil, false
											}
											v_share = t354_item
											return pyBinOp("*", pyLoadLocal(v_share, "share"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log"), []any{pyLoadLocal(v_share, "share")}, nil)), true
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
							panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "exp"), []any{pyLoadLocal(v_entropy, "entropy")}, nil), v_line}, nil)})
						}
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("**", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
							var v_share any = pyUnbound
							_ = v_share
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_shares, "shares"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t356_item, t357_ok := it0.next()
										if !t357_ok {
											it0 = nil
											return nil, false
										}
										v_share = t356_item
										return pyBinOp("**", pyLoadLocal(v_share, "share"), pyLoadLocal(v_order, "order")), true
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
						}()}, nil), pyBinOp("/", pyInt(1), pyBinOp("-", pyInt(1), pyLoadLocal(v_order, "order")))), v_line}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("+", pyBinOp("/", pyBinOp("-", pyInt(1), pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_share any = pyUnbound
						_ = v_share
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_shares, "shares"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t358_item, t359_ok := it0.next()
									if !t359_ok {
										it0 = nil
										return nil, false
									}
									v_share = t358_item
									return pyBinOp("**", pyLoadLocal(v_share, "share"), pyLoadLocal(v_order, "order")), true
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
					}()}, nil)), pyBinOp("*", pyBinOp("-", pyLoadLocal(v_order, "order"), pyInt(1)), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log"), []any{pyInt(2)}, nil))), 0.0), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "cumulative_median")) {
				panic(pyReturnSignal{value: func() any {
					var v_end any = pyUnbound
					_ = v_end
					var items []any
					t360_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))}, nil))
					for {
						t361_item, t362_ok := t360_iter.next()
						if !t362_ok {
							break
						}
						v_end = t361_item
						items = append(items, pyCall(pyAttr(v_self, "_percentile_value"), []any{pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: nil, stop: pyLoadLocal(v_end, "end"), step: nil})}, nil), pyInt(50), v_line}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "moving_average")) {
				v_window = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "窓の大きさ"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_window, "window"), pyInt(1)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_window, "window"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": moving_average の窓の大きさは 1 以上で要素数以下にしてください")}, nil))
				}
				func() {
					defer func() {
						t364_exc := recover()
						if t364_exc == nil {
							return
						}
						if pyExcMatches(t364_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t364_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t364_exc)
					}()
					panic(pyReturnSignal{value: func() any {
						var v_start any = pyUnbound
						_ = v_start
						var items []any
						t365_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_window, "window")), pyInt(1))}, nil))
						for {
							t366_item, t367_ok := t365_iter.next()
							if !t367_ok {
								break
							}
							v_start = t366_item
							items = append(items, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_window, "window")), step: nil})}, nil), pyLoadLocal(v_window, "window")), v_line}, nil))
						}
						return &pyList{items: items}
					}()})
				}()
			}
			if pyTruthy(pyEq(v_name, "exponential_moving_average")) {
				v_alpha = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_alpha, "alpha")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_alpha, "alpha"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_alpha, "alpha")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": exponential_moving_average の重みは有限の数値で書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_alpha, "alpha"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_alpha, "alpha"), pyInt(1)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": exponential_moving_average の重みは 0 より大きく 1 以下で書いてください")}, nil))
				}
				func() {
					defer func() {
						t369_exc := recover()
						if t369_exc == nil {
							return
						}
						if pyExcMatches(t369_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t369_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t369_exc)
					}()
					v_result = &pyList{items: []any{pyCall(pyBuiltin("float"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyInt(0))}, nil)}}
					t370_iter := pyIterate(pySubscript(pyLoadLocal(v_target, "target"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
					for {
						t372_item, t373_ok := t370_iter.next()
						if !t373_ok {
							break
						}
						v_item = t372_item
						t374_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("+", pyBinOp("*", pyLoadLocal(v_alpha, "alpha"), pyLoadLocal(v_item, "item")), pyBinOp("*", pyBinOp("-", pyInt(1), pyLoadLocal(v_alpha, "alpha")), pySubscript(pyLoadLocal(v_result, "result"), pyUnary("-", pyInt(1))))), v_line}, nil)}, nil)
						})
						if t374_code == 1 {
							break
						}
					}
					panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"gini_coefficient", "shannon_entropy"}}, v_name)) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t375_item, t376_ok := it0.next()
								if !t376_ok {
									it0 = nil
									return nil, false
								}
								v_item = t375_item
								return pyCompareOp("<", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは0 以上の数値だけのリストです")}, nil))
				}
				func() {
					defer func() {
						t378_exc := recover()
						if t378_exc == nil {
							return
						}
						if pyExcMatches(t378_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t378_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t378_exc)
					}()
					v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil)
					if pyTruthy(pyEq(v_name, "gini_coefficient")) {
						if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
							panic(pyReturnSignal{value: 0.0})
						}
						v_weighted = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
							var v_item any = pyUnbound
							_ = v_item
							var v_position any = pyUnbound
							_ = v_position
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_ordered, "ordered")}, nil))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t379_item, t380_ok := it0.next()
										if !t380_ok {
											it0 = nil
											return nil, false
										}
										t381_unpack := pyUnpack(t379_item, 2)
										v_position = t381_unpack[0]
										v_item = t381_unpack[1]
										return pyBinOp("*", pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), pyLoadLocal(v_item, "item")), true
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
						v_result = pyBinOp("-", pyBinOp("/", pyBinOp("*", pyInt(2), pyLoadLocal(v_weighted, "weighted")), pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyLoadLocal(v_total, "total"))), pyBinOp("/", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)))
						panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": shannon_entropy の合計は正の数値にしてください")}, nil))
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("+", pyUnary("-", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t382_item, t383_ok := it0.next()
									if !t383_ok {
										it0 = nil
										return nil, false
									}
									v_item = t382_item
									if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyInt(0)))) {
										continue
									}
									return pyBinOp("*", pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_total, "total")), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log2"), []any{pyBinOp("/", pyLoadLocal(v_item, "item"), pyLoadLocal(v_total, "total"))}, nil)), true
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
					}()}, nil)), 0.0), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "standard_error")) {
				if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": standard_error には 2 個以上の数値が必要です")}, nil))
				}
				func() {
					defer func() {
						t385_exc := recover()
						if t385_exc == nil {
							return
						}
						if pyExcMatches(t385_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t385_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t385_exc)
					}()
					v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
					v_squared = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t386_item, t387_ok := it0.next()
									if !t387_ok {
										it0 = nil
										return nil, false
									}
									v_item = t386_item
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyBinOp("/", pyBinOp("/", pyLoadLocal(v_squared, "squared"), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}, nil), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "winsorized_mean")) {
				v_percent = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_percent, "percent")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_percent, "percent"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_percent, "percent")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": winsorized_mean の割合は有限の数値で書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_percent, "percent"), pyInt(0)), func() any { return pyCompareOp(">=", pyLoadLocal(v_percent, "percent"), pyInt(50)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": winsorized_mean の割合は 0 以上 50 未満で書いてください")}, nil))
				}
				v_cut = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "floor"), []any{pyBinOp("/", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_percent, "percent")), pyInt(100))}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_cut, "cut"), pyInt(0))) {
					v_kept = pyLoadLocal(v_ordered, "ordered")
				} else {
					v_kept = pyBinOp("+", pyBinOp("+", pyBinOp("*", &pyList{items: []any{pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_cut, "cut"))}}, pyLoadLocal(v_cut, "cut")), pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyLoadLocal(v_cut, "cut"), stop: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_cut, "cut")), step: nil})), pyBinOp("*", &pyList{items: []any{pySubscript(pyLoadLocal(v_ordered, "ordered"), pyBinOp("-", pyUnary("-", pyLoadLocal(v_cut, "cut")), pyInt(1)))}}, pyLoadLocal(v_cut, "cut")))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_kept, "kept")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kept, "kept")}, nil)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"weighted_mean", "weighted_variance", "weighted_standard_deviation", "weighted_median"}}, v_name)) {
				v_weights = pyCall(pyAttr(v_self, "_require_numeric_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_weights, "weights")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値と重みは同じ長さにしてください")}, nil))
				}
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
					var v_weight any = pyUnbound
					_ = v_weight
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_weights, "weights"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t388_item, t389_ok := it0.next()
								if !t389_ok {
									it0 = nil
									return nil, false
								}
								v_weight = t388_item
								return pyCompareOp("<", pyLoadLocal(v_weight, "weight"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の重みは0 以上の数値で書いてください")}, nil))
				}
				v_total_weight = pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_weights, "weights")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_total_weight, "total_weight"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の重みの合計は正の数値にしてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "weighted_median")) {
					v_accumulated = pyInt(0)
					t390_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_weights, "weights")}, pyKwargs("strict", true))}, nil))
					for {
						t392_item, t393_ok := t390_iter.next()
						if !t393_ok {
							break
						}
						t394_unpack := pyUnpack(t392_item, 2)
						v_item = t394_unpack[0]
						v_weight = t394_unpack[1]
						t395_code := pyRunLoopBody(func() {
							v_accumulated = pyAugAssign("+", pyLoadLocal(v_accumulated, "accumulated"), pyLoadLocal(v_weight, "weight"))
							if pyTruthy(pyCompareOp(">=", pyBinOp("*", pyLoadLocal(v_accumulated, "accumulated"), pyInt(2)), pyLoadLocal(v_total_weight, "total_weight"))) {
								panic(pyReturnSignal{value: pyLoadLocal(v_item, "item")})
							}
						})
						if t395_code == 1 {
							break
						}
					}
					pyRaise(pyCall(pyBuiltin("AssertionError"), []any{"到達しない"}, nil))
				}
				func() {
					defer func() {
						t397_exc := recover()
						if t397_exc == nil {
							return
						}
						if pyExcMatches(t397_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t397_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						panic(t397_exc)
					}()
					v_weighted_mean = pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "fsum"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_weight any = pyUnbound
						_ = v_weight
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_weights, "weights")}, pyKwargs("strict", true)))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t398_item, t399_ok := it0.next()
									if !t399_ok {
										it0 = nil
										return nil, false
									}
									t400_unpack := pyUnpack(t398_item, 2)
									v_item = t400_unpack[0]
									v_weight = t400_unpack[1]
									return pyBinOp("*", pyLoadLocal(v_item, "item"), pyLoadLocal(v_weight, "weight")), true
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
					}()}, nil), pyLoadLocal(v_total_weight, "total_weight"))
					if pyTruthy(pyEq(v_name, "weighted_mean")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_weighted_mean, "weighted_mean"), v_line}, nil)})
					}
					v_weighted_variance = pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "fsum"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_weight any = pyUnbound
						_ = v_weight
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_weights, "weights")}, pyKwargs("strict", true)))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t401_item, t402_ok := it0.next()
									if !t402_ok {
										it0 = nil
										return nil, false
									}
									t403_unpack := pyUnpack(t401_item, 2)
									v_item = t403_unpack[0]
									v_weight = t403_unpack[1]
									return pyBinOp("*", pyLoadLocal(v_weight, "weight"), pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_weighted_mean, "weighted_mean")), pyInt(2))), true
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
					}()}, nil), pyLoadLocal(v_total_weight, "total_weight"))
					if pyTruthy(pyEq(v_name, "weighted_variance")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_weighted_variance, "weighted_variance"), v_line}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_weighted_variance, "weighted_variance")}, nil), v_line}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "histogram_counts")) {
				v_bins = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_bins, "bins")}, nil))), func() any {
					return pyOr((!pyEq(pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_bins, "bins")}, nil), pyLoadLocal(v_bins, "bins"))), func() any {
						return pyOr(pyCompareOp("<", pyLoadLocal(v_bins, "bins"), pyInt(1)), func() any { return pyCompareOp(">", pyLoadLocal(v_bins, "bins"), pyInt(10000)) })
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": histogram_counts の区間数は 1 から 10000 までの整数で書いてください")}, nil))
				}
				v_counts = pyBinOp("*", &pyList{items: []any{pyInt(0)}}, pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_bins, "bins")}, nil))
				v_low = pySubscript(pyLoadLocal(v_ordered, "ordered"), pyInt(0))
				v_width = pyBinOp("/", pyBinOp("-", pySubscript(pyLoadLocal(v_ordered, "ordered"), pyUnary("-", pyInt(1))), pyLoadLocal(v_low, "low")), pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_bins, "bins")}, nil))
				t404_iter := pyIterate(pyLoadLocal(v_target, "target"))
				for {
					t406_item, t407_ok := t404_iter.next()
					if !t407_ok {
						break
					}
					v_item = t406_item
					t408_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
							t409_obj := pyLoadLocal(v_counts, "counts")
							t410_idx := pyInt(0)
							pySetItem(t409_obj, t410_idx, pyAugAssign("+", pySubscript(t409_obj, t410_idx), pyInt(1)))
						} else {
							v_index = pyCall(pyBuiltin("min"), []any{pyCall(pyBuiltin("int"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_low, "low")), pyLoadLocal(v_width, "width"))}, nil), pyBinOp("-", pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_bins, "bins")}, nil), pyInt(1))}, nil)
							t411_obj := pyLoadLocal(v_counts, "counts")
							t412_idx := pyLoadLocal(v_index, "index")
							pySetItem(t411_obj, t412_idx, pyAugAssign("+", pySubscript(t411_obj, t412_idx), pyInt(1)))
						}
					})
					if t408_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_counts, "counts")})
			}
			if pyTruthy(pyEq(v_name, "trimmed_mean")) {
				v_percent = pySubscript(v_values, pyInt(1))
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics__is_number, "_is_number"), []any{pyLoadLocal(v_percent, "percent")}, nil))), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_percent, "percent"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_percent, "percent")}, nil)))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": trimmed_mean の割合は有限の数値で書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_percent, "percent"), pyInt(0)), func() any { return pyCompareOp(">=", pyLoadLocal(v_percent, "percent"), pyInt(50)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": trimmed_mean の割合は 0 以上 50 未満で書いてください")}, nil))
				}
				v_cut = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "floor"), []any{pyBinOp("/", pyBinOp("*", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_percent, "percent")), pyInt(100))}, nil)
				v_kept = pySubscript(pyLoadLocal(v_ordered, "ordered"), &pySlice{start: pyLoadLocal(v_cut, "cut"), stop: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil), pyLoadLocal(v_cut, "cut")), step: nil})
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_kept, "kept")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_kept, "kept")}, nil)), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"geometric_mean", "harmonic_mean"}}, v_name)) {
				if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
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
								t413_item, t414_ok := it0.next()
								if !t414_ok {
									it0 = nil
									return nil, false
								}
								v_item = t413_item
								return pyCompareOp("<=", pyLoadLocal(v_item, "item"), pyInt(0)), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは正の数値だけのリストです")}, nil))
				}
				if pyTruthy(pyEq(v_name, "geometric_mean")) {
					if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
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
									t415_item, t416_ok := it0.next()
									if !t416_ok {
										it0 = nil
										return nil, false
									}
									v_item = t415_item
									return pyEq(pyLoadLocal(v_item, "item"), pySubscript(pyLoadLocal(v_target, "target"), pyInt(0))), true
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
						panic(pyReturnSignal{value: pyCall(pyBuiltin("float"), []any{pySubscript(pyLoadLocal(v_target, "target"), pyInt(0))}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "exp"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t417_item, t418_ok := it0.next()
									if !t418_ok {
										it0 = nil
										return nil, false
									}
									v_item = t417_item
									return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "log"), []any{pyLoadLocal(v_item, "item")}, nil), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}, nil), v_line}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
								t419_item, t420_ok := it0.next()
								if !t420_ok {
									it0 = nil
									return nil, false
								}
								v_item = t419_item
								return pyBinOp("/", pyInt(1), pyLoadLocal(v_item, "item")), true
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
				}()}, nil)), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "root_mean_square")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
								t421_item, t422_ok := it0.next()
								if !t422_ok {
									it0 = nil
									return nil, false
								}
								v_item = t421_item
								return pyBinOp("*", pyLoadLocal(v_item, "item"), pyLoadLocal(v_item, "item")), true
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
				}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}, nil), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "median_absolute_deviation")) {
				v_center = pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_ordered, "ordered"), pyInt(50), v_line}, nil)
				v_deviations = pyCall(pyBuiltin("sorted"), []any{func() any {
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
								t423_item, t424_ok := it0.next()
								if !t424_ok {
									it0 = nil
									return nil, false
								}
								v_item = t423_item
								return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_center, "center"))}, nil), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_deviations, "deviations"), pyInt(50), v_line}, nil), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"mean_absolute_deviation", "coefficient_of_variation"}}, v_name)) {
				v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				if pyTruthy(pyEq(v_name, "mean_absolute_deviation")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
									t425_item, t426_ok := it0.next()
									if !t426_ok {
										it0 = nil
										return nil, false
									}
									v_item = t425_item
									return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean"))}, nil), true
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
					}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)), v_line}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_mean, "mean"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 平均が 0 のリストのcoefficient_of_variation は求められません")}, nil))
				}
				v_deviation = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
								t427_item, t428_ok := it0.next()
								if !t428_ok {
									it0 = nil
									return nil, false
								}
								v_item = t427_item
								return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
				}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_deviation, "deviation"), pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_mean, "mean")}, nil)), v_line}, nil)})
			}
			v_sample = pyCall(pyAttr(v_name, "startswith"), []any{"sample_"}, nil)
			if pyTruthy(pyAnd(pyLoadLocal(v_sample, "sample"), func() any {
				return pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(2))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には 2 個以上の数値が必要です")}, nil))
			}
			func() {
				defer func() {
					t430_exc := recover()
					if t430_exc == nil {
						return
					}
					if pyExcMatches(t430_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t430_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t430_exc)
				}()
				v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil))
				v_squared = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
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
								t431_item, t432_ok := it0.next()
								if !t432_ok {
									it0 = nil
									return nil, false
								}
								v_item = t431_item
								return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyInt(2)), true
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
				v_divisor = pyCond(pyTruthy(pyLoadLocal(v_sample, "sample")), func() any {
					return pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), pyInt(1))
				}, func() any { return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil) })
				v_variance = pyBinOp("/", pyLoadLocal(v_squared, "squared"), pyLoadLocal(v_divisor, "divisor"))
			}()
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_variance, "variance"), pyBuiltin("float")}, nil), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "isfinite"), []any{pyLoadLocal(v_variance, "variance")}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
			}
			if pyTruthy(pyCall(pyAttr(v_name, "endswith"), []any{"variance"}, nil)) {
				panic(pyReturnSignal{value: pyLoadLocal(v_variance, "variance")})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_math, "math"), "sqrt"), []any{pyLoadLocal(v_variance, "variance")}, nil)})
		})
	}}}, t1_classVars)
	asl__evaluator_statistics__StatisticsMixin = t433_class
}
