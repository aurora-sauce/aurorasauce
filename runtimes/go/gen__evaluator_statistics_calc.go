// 📌 生成コード: src/asl/_evaluator_statistics_calc.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_statistics_calc_AslRuntimeError any = pyUnbound
var asl__evaluator_statistics_calc__StatisticsCalcMixin any = pyUnbound
var asl__evaluator_statistics_calc__is_number any = pyUnbound
var asl__evaluator_statistics_calc_math any = pyUnbound

func aslInit__evaluator_statistics_calc() {
	__name__ := "asl._evaluator_statistics_calc"
	_ = __name__
	asl__evaluator_statistics_calc_math = pyModuleOf("math")
	asl__evaluator_statistics_calc_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_statistics_calc__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t169_class := pyMakeClass("_StatisticsCalcMixin", []any{}, map[string]*pyMethod{"_require_numeric_list": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_require_numeric_list", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_value := t2_bound[0]
		v_line := t2_bound[1]
		v_name := t2_bound[2]
		var v_item any = pyUnbound
		var v_target any = pyUnbound
		_ = v_item
		_ = v_line
		_ = v_name
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_target = pyCall(pyAttr(v_self, "_require_list"), []any{v_value, v_line, v_name}, nil)
			if pyTruthy((!pyTruthy(pyLoadLocal(v_target, "target")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 空のリストの", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
			}
			t3_iter := pyIterate(pyLoadLocal(v_target, "target"))
			for {
				t5_item, t6_ok := t3_iter.next()
				if !t6_ok {
					break
				}
				v_item = t5_item
				t7_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc__is_number, "_is_number"), []any{pyLoadLocal(v_item, "item")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは数値だけのリストです")}, nil))
					}
					if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " できるのは有限の数値だけのリストです")}, nil))
					}
				})
				if t7_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_target, "target")})
		})
	}}, "_sum_statistic": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t8_bound := pyBind("_sum_statistic", []string{"values"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t8_bound
		v_values := t8_bound[0]
		var v_items any = pyUnbound
		var v_largest any = pyUnbound
		_ = v_items
		_ = v_largest
		_ = v_values
		return pyRunFunc(func() {
			v_items = pyCall(pyBuiltin("list"), []any{v_values}, nil)
			if pyTruthy(pyCall(pyBuiltin("all"), []any{func() any {
				var v_item any = pyUnbound
				_ = v_item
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
							t9_item, t10_ok := it0.next()
							if !t10_ok {
								it0 = nil
								return nil, false
							}
							v_item = t9_item
							return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("int")}, nil), true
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
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{pyLoadLocal(v_items, "items")}, nil)})
			}
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_item any = pyUnbound
				_ = v_item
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
							t11_item, t12_ok := it0.next()
							if !t12_ok {
								it0 = nil
								return nil, false
							}
							v_item = t11_item
							return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("float")}, nil), func() any {
								return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "isfinite"), []any{pyLoadLocal(v_item, "item")}, nil)))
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
			}()}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{pyLoadLocal(v_items, "items")}, nil)})
			}
			func() {
				defer func() {
					t14_exc := recover()
					if t14_exc == nil {
						return
					}
					if pyExcMatches(t14_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t14_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
							var v_item any = pyUnbound
							_ = v_item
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
										t15_item, t16_ok := it0.next()
										if !t16_ok {
											it0 = nil
											return nil, false
										}
										v_item = t15_item
										return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("int")}, nil), func() any {
											return pyCompareOp(">", pyCall(pyAttr(pyLoadLocal(v_item, "item"), "bit_length"), nil, nil), pyInt(1024))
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
						}()}, nil)) {
							pyReraise()
						}
						v_largest = pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_items, "items")}, pyKwargs("key", pyBuiltin("abs")))
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "copysign"), []any{pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "inf"), pyLoadLocal(v_largest, "largest")}, nil)})
						return
					}
					panic(t14_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "fsum"), []any{pyLoadLocal(v_items, "items")}, nil)})
			}()
		})
	}}, "_finite_statistic": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t17_bound := pyBind("_finite_statistic", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t17_bound
		v_value := t17_bound[0]
		v_line := t17_bound[1]
		_ = v_line
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "isfinite"), []any{v_value}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_average_ranks": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t18_bound := pyBind("_average_ranks", []string{"target"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t18_bound
		v_target := t18_bound[0]
		var v_end any = pyUnbound
		var v_item any = pyUnbound
		var v_ordered any = pyUnbound
		var v_position any = pyUnbound
		var v_rank any = pyUnbound
		var v_result any = pyUnbound
		var v_start any = pyUnbound
		_ = v_end
		_ = v_item
		_ = v_ordered
		_ = v_position
		_ = v_rank
		_ = v_result
		_ = v_start
		_ = v_target
		return pyRunFunc(func() {
			v_ordered = pyCall(pyBuiltin("sorted"), []any{v_target}, nil)
			v_result = pyBinOp("*", &pyList{items: []any{pyInt(0)}}, pyCall(pyBuiltin("len"), []any{v_target}, nil))
			v_start = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil))) {
				t20_code := pyRunLoopBody(func() {
					v_end = pyLoadLocal(v_start, "start")
					for pyTruthy(pyAnd(pyCompareOp("<", pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_ordered, "ordered")}, nil)), func() any {
						return pyEq(pySubscript(pyLoadLocal(v_ordered, "ordered"), pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1))), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_start, "start")))
					})) {
						t22_code := pyRunLoopBody(func() {
							v_end = pyAugAssign("+", pyLoadLocal(v_end, "end"), pyInt(1))
						})
						if t22_code == 1 {
							break
						}
					}
					v_rank = pyBinOp("/", pyBinOp("+", pyBinOp("+", pyBinOp("+", pyLoadLocal(v_start, "start"), pyInt(1)), pyLoadLocal(v_end, "end")), pyInt(1)), pyInt(2))
					if pyTruthy(pyEq(pyLoadLocal(v_rank, "rank"), pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_rank, "rank")}, nil))) {
						v_rank = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_rank, "rank")}, nil)
					}
					t23_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_target}, nil))
					for {
						t25_item, t26_ok := t23_iter.next()
						if !t26_ok {
							break
						}
						t27_unpack := pyUnpack(t25_item, 2)
						v_position = t27_unpack[0]
						v_item = t27_unpack[1]
						t28_code := pyRunLoopBody(func() {
							if pyTruthy(pyEq(pyLoadLocal(v_item, "item"), pySubscript(pyLoadLocal(v_ordered, "ordered"), pyLoadLocal(v_start, "start")))) {
								pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_position, "position"), pyLoadLocal(v_rank, "rank"))
							}
						})
						if t28_code == 1 {
							break
						}
					}
					v_start = pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1))
				})
				if t20_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_paired_statistics": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t29_bound := pyBind("_paired_statistics", []string{"name", "target", "other_value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t29_bound
		v_name := t29_bound[0]
		v_target := t29_bound[1]
		v_other_value := t29_bound[2]
		v_line := t29_bound[3]
		var v_divisor any = pyUnbound
		var v_mean any = pyUnbound
		var v_other any = pyUnbound
		var v_other_mean any = pyUnbound
		var v_paired any = pyUnbound
		var v_result any = pyUnbound
		var v_spread any = pyUnbound
		_ = v_divisor
		_ = v_line
		_ = v_mean
		_ = v_name
		_ = v_other
		_ = v_other_mean
		_ = v_other_value
		_ = v_paired
		_ = v_result
		_ = v_self
		_ = v_spread
		_ = v_target
		return pyRunFunc(func() {
			v_other = pyCall(pyAttr(v_self, "_require_numeric_list"), []any{v_other_value, v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"mann_whitney_u", "cliffs_delta", "common_language_effect_size"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_group_rank_statistics"), []any{v_name, v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"pooled_standard_deviation", "cohens_d", "hedges_g"}}, v_name)) {
				if pyTruthy(pyOr(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(2)), func() any {
					return pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil), pyInt(2))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のリストにはどちらも 2 個以上の数値が必要です")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_pooled_statistics"), []any{v_name, v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "glass_delta")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_glass_delta"), []any{v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"kolmogorov_smirnov_statistic", "wasserstein_distance"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_distribution_distance"), []any{v_name, v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の 2 つのリストは同じ長さにしてください")}, nil))
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"dot_product", "euclidean_distance", "manhattan_distance", "cosine_similarity", "chebyshev_distance"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_vector_statistics"), []any{v_name, v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy(pyAnd(pyEq(v_name, "sample_covariance"), func() any { return pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(2)) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には 2 個以上の数値が必要です")}, nil))
			}
			if pyTruthy(pyEq(v_name, "kendall_tau")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_kendall_tau"), []any{v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "gamma_correlation")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_gamma_correlation"), []any{v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "theil_sen_slope")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_theil_sen_slope"), []any{v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"linear_slope", "linear_intercept", "r_squared", "spearman_correlation"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_regression_statistics"), []any{v_name, v_target, pyLoadLocal(v_other, "other"), v_line}, nil)})
			}
			func() {
				defer func() {
					t31_exc := recover()
					if t31_exc == nil {
						return
					}
					if pyExcMatches(t31_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t31_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t31_exc)
				}()
				v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_target}, nil))
				v_other_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_other, "other")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil))
				v_paired = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_pair any = pyUnbound
					_ = v_pair
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, pyLoadLocal(v_other, "other")}, pyKwargs("strict", true)))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t32_item, t33_ok := it0.next()
								if !t33_ok {
									it0 = nil
									return nil, false
								}
								t34_unpack := pyUnpack(t32_item, 2)
								v_item = t34_unpack[0]
								v_pair = t34_unpack[1]
								return pyBinOp("*", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyBinOp("-", pyLoadLocal(v_pair, "pair"), pyLoadLocal(v_other_mean, "other_mean"))), true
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
				if pyTruthy((!pyEq(v_name, "correlation"))) {
					v_divisor = pyCond(pyTruthy(pyEq(v_name, "sample_covariance")), func() any { return pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(1)) }, func() any { return pyCall(pyBuiltin("len"), []any{v_target}, nil) })
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_paired, "paired"), pyLoadLocal(v_divisor, "divisor")), v_line}, nil)})
				}
				v_spread = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "sqrt"), []any{pyBinOp("*", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_target)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t35_item, t36_ok := it0.next()
								if !t36_ok {
									it0 = nil
									return nil, false
								}
								v_item = t35_item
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
				}()}, nil), pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_pair any = pyUnbound
					_ = v_pair
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_other, "other"))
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
								v_pair = t37_item
								return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_pair, "pair"), pyLoadLocal(v_other_mean, "other_mean")), pyInt(2)), true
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
				}()}, nil))}, nil)
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_spread, "spread"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストを含むcorrelation は求められません")}, nil))
			}
			v_result = pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyLoadLocal(v_paired, "paired"), pyLoadLocal(v_spread, "spread")), v_line}, nil)
			panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyLoadLocal(v_result, "result")}, nil)}, nil)})
		})
	}}, "_regression_statistics": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t39_bound := pyBind("_regression_statistics", []string{"name", "target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t39_bound
		v_name := t39_bound[0]
		v_target := t39_bound[1]
		v_other := t39_bound[2]
		v_line := t39_bound[3]
		var v_mean any = pyUnbound
		var v_other_mean any = pyUnbound
		var v_paired any = pyUnbound
		var v_ranked any = pyUnbound
		var v_ranked_other any = pyUnbound
		var v_result any = pyUnbound
		var v_slope any = pyUnbound
		var v_spread any = pyUnbound
		var v_total any = pyUnbound
		_ = v_line
		_ = v_mean
		_ = v_name
		_ = v_other
		_ = v_other_mean
		_ = v_paired
		_ = v_ranked
		_ = v_ranked_other
		_ = v_result
		_ = v_self
		_ = v_slope
		_ = v_spread
		_ = v_target
		_ = v_total
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(2))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " には 2 個以上の数値が必要です")}, nil))
			}
			if pyTruthy(pyEq(v_name, "spearman_correlation")) {
				if pyTruthy(pyOr(pyCall(pyBuiltin("all"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_target)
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
								v_item = t42_item
								return pyEq(pyLoadLocal(v_item, "item"), pySubscript(v_target, pyInt(0))), true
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
						it0 = pyIterate(v_other)
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t40_item, t41_ok := it0.next()
									if !t41_ok {
										it0 = nil
										return nil, false
									}
									v_item = t40_item
									return pyEq(pyLoadLocal(v_item, "item"), pySubscript(v_other, pyInt(0))), true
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
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストを含むspearman_correlation は求められません")}, nil))
				}
				v_ranked = pyCall(pyAttr(v_self, "_average_ranks"), []any{v_target}, nil)
				v_ranked_other = pyCall(pyAttr(v_self, "_average_ranks"), []any{v_other}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_paired_statistics"), []any{"correlation", pyLoadLocal(v_ranked, "ranked"), pyLoadLocal(v_ranked_other, "ranked_other"), v_line}, nil)})
			}
			func() {
				defer func() {
					t45_exc := recover()
					if t45_exc == nil {
						return
					}
					if pyExcMatches(t45_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t45_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t45_exc)
				}()
				v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_target}, nil))
				v_other_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_other}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil))
				v_spread = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_target)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t46_item, t47_ok := it0.next()
								if !t47_ok {
									it0 = nil
									return nil, false
								}
								v_item = t46_item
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
				if pyTruthy(pyEq(pyLoadLocal(v_spread, "spread"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストを横軸にした", pyFStrValue(v_name, 0, ""), "は求められません")}, nil))
				}
				v_paired = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_pair any = pyUnbound
					_ = v_pair
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, v_other}, pyKwargs("strict", true)))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t48_item, t49_ok := it0.next()
								if !t49_ok {
									it0 = nil
									return nil, false
								}
								t50_unpack := pyUnpack(t48_item, 2)
								v_item = t50_unpack[0]
								v_pair = t50_unpack[1]
								return pyBinOp("*", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyBinOp("-", pyLoadLocal(v_pair, "pair"), pyLoadLocal(v_other_mean, "other_mean"))), true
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
				v_slope = pyBinOp("/", pyLoadLocal(v_paired, "paired"), pyLoadLocal(v_spread, "spread"))
				if pyTruthy(pyEq(v_name, "linear_slope")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_slope, "slope"), v_line}, nil)})
				}
				if pyTruthy(pyEq(v_name, "linear_intercept")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("-", pyLoadLocal(v_other_mean, "other_mean"), pyBinOp("*", pyLoadLocal(v_slope, "slope"), pyLoadLocal(v_mean, "mean"))), v_line}, nil)})
				}
				v_total = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_pair any = pyUnbound
					_ = v_pair
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_other)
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
								v_pair = t51_item
								return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_pair, "pair"), pyLoadLocal(v_other_mean, "other_mean")), pyInt(2)), true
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
				if pyTruthy(pyEq(pyLoadLocal(v_total, "total"), pyInt(0))) {
					panic(pyReturnSignal{value: 1.0})
				}
				v_result = pyBinOp("/", pyBinOp("*", pyLoadLocal(v_paired, "paired"), pyLoadLocal(v_paired, "paired")), pyBinOp("*", pyLoadLocal(v_spread, "spread"), pyLoadLocal(v_total, "total")))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{0.0, pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
			}()
		})
	}}, "_pooled_statistics": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t53_bound := pyBind("_pooled_statistics", []string{"name", "target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t53_bound
		v_name := t53_bound[0]
		v_target := t53_bound[1]
		v_other := t53_bound[2]
		v_line := t53_bound[3]
		var v_effect any = pyUnbound
		var v_mean any = pyUnbound
		var v_other_mean any = pyUnbound
		var v_pooled any = pyUnbound
		var v_squared any = pyUnbound
		_ = v_effect
		_ = v_line
		_ = v_mean
		_ = v_name
		_ = v_other
		_ = v_other_mean
		_ = v_pooled
		_ = v_self
		_ = v_squared
		_ = v_target
		return pyRunFunc(func() {
			func() {
				defer func() {
					t55_exc := recover()
					if t55_exc == nil {
						return
					}
					if pyExcMatches(t55_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t55_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t55_exc)
				}()
				v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_target}, nil))
				v_other_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_other}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil))
				v_squared = pyBinOp("+", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_target)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t56_item, t57_ok := it0.next()
								if !t57_ok {
									it0 = nil
									return nil, false
								}
								v_item = t56_item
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
				}()}, nil), pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_other)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t58_item, t59_ok := it0.next()
								if !t59_ok {
									it0 = nil
									return nil, false
								}
								v_item = t58_item
								return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_other_mean, "other_mean")), pyInt(2)), true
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
				v_pooled = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "sqrt"), []any{pyBinOp("/", pyLoadLocal(v_squared, "squared"), pyBinOp("-", pyBinOp("+", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil)), pyInt(2)))}, nil)
				if pyTruthy(pyEq(v_name, "pooled_standard_deviation")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_pooled, "pooled"), v_line}, nil)})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_pooled, "pooled"), pyInt(0))) {
					if pyTruthy(pyEq(pyLoadLocal(v_mean, "mean"), pyLoadLocal(v_other_mean, "other_mean"))) {
						panic(pyReturnSignal{value: 0.0})
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ばらつきの無いリスト同士の", pyFStrValue(v_name, 0, ""), " は求められません")}, nil))
				}
				v_effect = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_mean, "mean"), pyLoadLocal(v_other_mean, "other_mean")), pyLoadLocal(v_pooled, "pooled"))
				if pyTruthy(pyEq(v_name, "hedges_g")) {
					v_effect = pyAugAssign("*", pyLoadLocal(v_effect, "effect"), pyBinOp("-", pyInt(1), pyBinOp("/", pyInt(3), pyBinOp("-", pyBinOp("*", pyInt(4), pyBinOp("+", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil))), pyInt(9)))))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_effect, "effect"), v_line}, nil)})
			}()
		})
	}}, "_kendall_tau": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t60_bound := pyBind("_kendall_tau", []string{"target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t60_bound
		v_target := t60_bound[0]
		v_other := t60_bound[1]
		v_line := t60_bound[2]
		var v_concordant any = pyUnbound
		var v_denominator any = pyUnbound
		var v_discordant any = pyUnbound
		var v_first any = pyUnbound
		var v_other_order any = pyUnbound
		var v_pairs any = pyUnbound
		var v_result any = pyUnbound
		var v_second any = pyUnbound
		var v_target_order any = pyUnbound
		var v_tied_other any = pyUnbound
		var v_tied_target any = pyUnbound
		_ = v_concordant
		_ = v_denominator
		_ = v_discordant
		_ = v_first
		_ = v_line
		_ = v_other
		_ = v_other_order
		_ = v_pairs
		_ = v_result
		_ = v_second
		_ = v_self
		_ = v_target
		_ = v_target_order
		_ = v_tied_other
		_ = v_tied_target
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(2))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": kendall_tau には 2 個以上の数値が必要です")}, nil))
			}
			if pyTruthy(pyCompareOp(">", pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(1))), pyInt(2)), pyInt(1000000))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": kendall_tau の要素数が多すぎます")}, nil))
			}
			v_concordant = pyInt(0)
			v_discordant = pyInt(0)
			v_tied_target = pyInt(0)
			v_tied_other = pyInt(0)
			t61_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{v_target}, nil)}, nil))
			for {
				t63_item, t64_ok := t61_iter.next()
				if !t64_ok {
					break
				}
				v_first = t63_item
				t65_code := pyRunLoopBody(func() {
					t66_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyLoadLocal(v_first, "first"), pyInt(1)), pyCall(pyBuiltin("len"), []any{v_target}, nil)}, nil))
					for {
						t68_item, t69_ok := t66_iter.next()
						if !t69_ok {
							break
						}
						v_second = t68_item
						t70_code := pyRunLoopBody(func() {
							v_target_order = pyBinOp("-", pyCompareOp(">", pySubscript(v_target, pyLoadLocal(v_first, "first")), pySubscript(v_target, pyLoadLocal(v_second, "second"))), pyCompareOp("<", pySubscript(v_target, pyLoadLocal(v_first, "first")), pySubscript(v_target, pyLoadLocal(v_second, "second"))))
							v_other_order = pyBinOp("-", pyCompareOp(">", pySubscript(v_other, pyLoadLocal(v_first, "first")), pySubscript(v_other, pyLoadLocal(v_second, "second"))), pyCompareOp("<", pySubscript(v_other, pyLoadLocal(v_first, "first")), pySubscript(v_other, pyLoadLocal(v_second, "second"))))
							if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_target_order, "target_order"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_other_order, "other_order"), pyInt(0)) })) {
								panic(pyContinueSignal{})
							}
							if pyTruthy(pyEq(pyLoadLocal(v_target_order, "target_order"), pyInt(0))) {
								v_tied_target = pyAugAssign("+", pyLoadLocal(v_tied_target, "tied_target"), pyInt(1))
							} else {
								if pyTruthy(pyEq(pyLoadLocal(v_other_order, "other_order"), pyInt(0))) {
									v_tied_other = pyAugAssign("+", pyLoadLocal(v_tied_other, "tied_other"), pyInt(1))
								} else {
									if pyTruthy(pyEq(pyLoadLocal(v_target_order, "target_order"), pyLoadLocal(v_other_order, "other_order"))) {
										v_concordant = pyAugAssign("+", pyLoadLocal(v_concordant, "concordant"), pyInt(1))
									} else {
										v_discordant = pyAugAssign("+", pyLoadLocal(v_discordant, "discordant"), pyInt(1))
									}
								}
							}
						})
						if t70_code == 1 {
							break
						}
					}
				})
				if t65_code == 1 {
					break
				}
			}
			v_pairs = pyBinOp("+", pyLoadLocal(v_concordant, "concordant"), pyLoadLocal(v_discordant, "discordant"))
			v_denominator = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "sqrt"), []any{pyBinOp("*", pyBinOp("+", pyLoadLocal(v_pairs, "pairs"), pyLoadLocal(v_tied_target, "tied_target")), pyBinOp("+", pyLoadLocal(v_pairs, "pairs"), pyLoadLocal(v_tied_other, "tied_other")))}, nil)
			if pyTruthy(pyEq(pyLoadLocal(v_denominator, "denominator"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストを含むkendall_tau は求められません")}, nil))
			}
			v_result = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_concordant, "concordant"), pyLoadLocal(v_discordant, "discordant")), pyLoadLocal(v_denominator, "denominator"))
			panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyLoadLocal(v_result, "result")}, nil)}, nil)})
		})
	}}, "_distribution_distance": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t71_bound := pyBind("_distribution_distance", []string{"name", "target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t71_bound
		v_name := t71_bound[0]
		v_target := t71_bound[1]
		v_other := t71_bound[2]
		v_line := t71_bound[3]
		var v_difference any = pyUnbound
		var v_point any = pyUnbound
		var v_points any = pyUnbound
		var v_position any = pyUnbound
		var v_total any = pyUnbound
		_ = v_difference
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_point
		_ = v_points
		_ = v_position
		_ = v_self
		_ = v_target
		_ = v_total
		return pyRunFunc(func() {
			v_points = pyCall(pyBuiltin("sorted"), []any{pyBinOp("|", pyCall(pyBuiltin("set"), []any{v_target}, nil), pyCall(pyBuiltin("set"), []any{v_other}, nil))}, nil)
			func() {
				defer func() {
					t73_exc := recover()
					if t73_exc == nil {
						return
					}
					if pyExcMatches(t73_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t73_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t73_exc)
				}()
				if pyTruthy(pyEq(v_name, "kolmogorov_smirnov_statistic")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{func() any {
						var v_point any = pyUnbound
						_ = v_point
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_points, "points"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t74_item, t75_ok := it0.next()
									if !t75_ok {
										it0 = nil
										return nil, false
									}
									v_point = t74_item
									return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
										var v_item any = pyUnbound
										_ = v_item
										var it0 *pyIter
										innerActive0 := false
										_ = innerActive0
										it0 = pyIterate(v_target)
										done := false
										var pull func(level int) (any, bool)
										pull = func(level int) (any, bool) {
											switch level {
											case 0:
												for {
													t76_item, t77_ok := it0.next()
													if !t77_ok {
														it0 = nil
														return nil, false
													}
													v_item = t76_item
													if !(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_item, "item"), pyLoadLocal(v_point, "point")))) {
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
									}()}, nil), pyCall(pyBuiltin("len"), []any{v_target}, nil)), pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
										var v_item any = pyUnbound
										_ = v_item
										var it0 *pyIter
										innerActive0 := false
										_ = innerActive0
										it0 = pyIterate(v_other)
										done := false
										var pull func(level int) (any, bool)
										pull = func(level int) (any, bool) {
											switch level {
											case 0:
												for {
													t78_item, t79_ok := it0.next()
													if !t79_ok {
														it0 = nil
														return nil, false
													}
													v_item = t78_item
													if !(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_item, "item"), pyLoadLocal(v_point, "point")))) {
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
									}()}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil)))}, nil), true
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
				v_total = 0.0
				t80_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_points, "points")}, nil), pyInt(1))}, nil))
				for {
					t82_item, t83_ok := t80_iter.next()
					if !t83_ok {
						break
					}
					v_position = t82_item
					t84_code := pyRunLoopBody(func() {
						v_point = pySubscript(pyLoadLocal(v_points, "points"), pyLoadLocal(v_position, "position"))
						v_difference = pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
							var v_item any = pyUnbound
							_ = v_item
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(v_target)
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t85_item, t86_ok := it0.next()
										if !t86_ok {
											it0 = nil
											return nil, false
										}
										v_item = t85_item
										if !(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_item, "item"), pyLoadLocal(v_point, "point")))) {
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{v_target}, nil)), pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
							var v_item any = pyUnbound
							_ = v_item
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(v_other)
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t87_item, t88_ok := it0.next()
										if !t88_ok {
											it0 = nil
											return nil, false
										}
										v_item = t87_item
										if !(pyTruthy(pyCompareOp("<=", pyLoadLocal(v_item, "item"), pyLoadLocal(v_point, "point")))) {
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
						}()}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil)))}, nil)
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyBinOp("*", pyLoadLocal(v_difference, "difference"), pyBinOp("-", pySubscript(pyLoadLocal(v_points, "points"), pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1))), pyLoadLocal(v_point, "point"))))
					})
					if t84_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_total, "total"), v_line}, nil)})
			}()
		})
	}}, "_group_rank_statistics": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t89_bound := pyBind("_group_rank_statistics", []string{"name", "target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t89_bound
		v_name := t89_bound[0]
		v_target := t89_bound[1]
		v_other := t89_bound[2]
		v_line := t89_bound[3]
		var v_equal any = pyUnbound
		var v_greater any = pyUnbound
		var v_item any = pyUnbound
		var v_less any = pyUnbound
		var v_pair any = pyUnbound
		_ = v_equal
		_ = v_greater
		_ = v_item
		_ = v_less
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_pair
		_ = v_self
		_ = v_target
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp(">", pyBinOp("*", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil)), pyInt(1000000))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の要素数が多すぎます")}, nil))
			}
			v_greater = pyInt(0)
			v_less = pyInt(0)
			v_equal = pyInt(0)
			t90_iter := pyIterate(v_target)
			for {
				t92_item, t93_ok := t90_iter.next()
				if !t93_ok {
					break
				}
				v_item = t92_item
				t94_code := pyRunLoopBody(func() {
					t95_iter := pyIterate(v_other)
					for {
						t97_item, t98_ok := t95_iter.next()
						if !t98_ok {
							break
						}
						v_pair = t97_item
						t99_code := pyRunLoopBody(func() {
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair"))) {
								v_greater = pyAugAssign("+", pyLoadLocal(v_greater, "greater"), pyInt(1))
							} else {
								if pyTruthy(pyCompareOp("<", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair"))) {
									v_less = pyAugAssign("+", pyLoadLocal(v_less, "less"), pyInt(1))
								} else {
									v_equal = pyAugAssign("+", pyLoadLocal(v_equal, "equal"), pyInt(1))
								}
							}
						})
						if t99_code == 1 {
							break
						}
					}
				})
				if t94_code == 1 {
					break
				}
			}
			if pyTruthy(pyEq(v_name, "mann_whitney_u")) {
				panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_greater, "greater"), pyBinOp("/", pyLoadLocal(v_equal, "equal"), pyInt(2)))})
			}
			if pyTruthy(pyEq(v_name, "common_language_effect_size")) {
				panic(pyReturnSignal{value: pyBinOp("/", pyBinOp("+", pyLoadLocal(v_greater, "greater"), pyBinOp("/", pyLoadLocal(v_equal, "equal"), pyInt(2))), pyBinOp("*", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil)))})
			}
			panic(pyReturnSignal{value: pyBinOp("/", pyBinOp("-", pyLoadLocal(v_greater, "greater"), pyLoadLocal(v_less, "less")), pyBinOp("*", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil)))})
		})
	}}, "_vector_statistics": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t100_bound := pyBind("_vector_statistics", []string{"name", "target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t100_bound
		v_name := t100_bound[0]
		v_target := t100_bound[1]
		v_other := t100_bound[2]
		v_line := t100_bound[3]
		var v_other_length any = pyUnbound
		var v_result any = pyUnbound
		var v_target_length any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_other_length
		_ = v_result
		_ = v_self
		_ = v_target
		_ = v_target_length
		return pyRunFunc(func() {
			func() {
				defer func() {
					t102_exc := recover()
					if t102_exc == nil {
						return
					}
					if pyExcMatches(t102_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t102_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t102_exc)
				}()
				if pyTruthy(pyEq(v_name, "dot_product")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_pair any = pyUnbound
						_ = v_pair
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, v_other}, pyKwargs("strict", true)))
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
									t105_unpack := pyUnpack(t103_item, 2)
									v_item = t105_unpack[0]
									v_pair = t105_unpack[1]
									return pyBinOp("*", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair")), true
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
					}()}, nil), v_line}, nil)})
				}
				if pyTruthy(pyEq(v_name, "manhattan_distance")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_pair any = pyUnbound
						_ = v_pair
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, v_other}, pyKwargs("strict", true)))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t106_item, t107_ok := it0.next()
									if !t107_ok {
										it0 = nil
										return nil, false
									}
									t108_unpack := pyUnpack(t106_item, 2)
									v_item = t108_unpack[0]
									v_pair = t108_unpack[1]
									return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair"))}, nil), true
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
					}()}, nil), v_line}, nil)})
				}
				if pyTruthy(pyEq(v_name, "chebyshev_distance")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyBuiltin("max"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_pair any = pyUnbound
						_ = v_pair
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, v_other}, pyKwargs("strict", true)))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t109_item, t110_ok := it0.next()
									if !t110_ok {
										it0 = nil
										return nil, false
									}
									t111_unpack := pyUnpack(t109_item, 2)
									v_item = t111_unpack[0]
									v_pair = t111_unpack[1]
									return pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair"))}, nil), true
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
					}()}, nil), v_line}, nil)})
				}
				if pyTruthy(pyEq(v_name, "euclidean_distance")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "sqrt"), []any{pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_pair any = pyUnbound
						_ = v_pair
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, v_other}, pyKwargs("strict", true)))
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
									t114_unpack := pyUnpack(t112_item, 2)
									v_item = t114_unpack[0]
									v_pair = t114_unpack[1]
									return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair")), pyInt(2)), true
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
					}()}, nil)}, nil), v_line}, nil)})
				}
				v_target_length = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "sqrt"), []any{pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_target)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t115_item, t116_ok := it0.next()
								if !t116_ok {
									it0 = nil
									return nil, false
								}
								v_item = t115_item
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
				}()}, nil)}, nil)
				v_other_length = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "sqrt"), []any{pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_other)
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
								v_item = t117_item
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
				}()}, nil)}, nil)
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_target_length, "target_length"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_other_length, "other_length"), pyInt(0)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 全部 0 のリストを含むcosine_similarity は求められません")}, nil))
				}
				v_result = pyBinOp("/", pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_pair any = pyUnbound
					_ = v_pair
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, v_other}, pyKwargs("strict", true)))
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
								t121_unpack := pyUnpack(t119_item, 2)
								v_item = t121_unpack[0]
								v_pair = t121_unpack[1]
								return pyBinOp("*", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair")), true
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
				}()}, nil), pyLoadLocal(v_target_length, "target_length")), pyLoadLocal(v_other_length, "other_length"))
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyLoadLocal(v_result, "result"), v_line}, nil)}, nil)}, nil)})
			}()
		})
	}}, "_gamma_correlation": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t122_bound := pyBind("_gamma_correlation", []string{"target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t122_bound
		v_target := t122_bound[0]
		v_other := t122_bound[1]
		v_line := t122_bound[2]
		var v_concordant any = pyUnbound
		var v_discordant any = pyUnbound
		var v_first any = pyUnbound
		var v_other_order any = pyUnbound
		var v_result any = pyUnbound
		var v_second any = pyUnbound
		var v_target_order any = pyUnbound
		_ = v_concordant
		_ = v_discordant
		_ = v_first
		_ = v_line
		_ = v_other
		_ = v_other_order
		_ = v_result
		_ = v_second
		_ = v_self
		_ = v_target
		_ = v_target_order
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(2))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": gamma_correlation には 2 個以上の数値が必要です")}, nil))
			}
			if pyTruthy(pyCompareOp(">", pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(1))), pyInt(2)), pyInt(1000000))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": gamma_correlation の要素数が多すぎます")}, nil))
			}
			v_concordant = pyInt(0)
			v_discordant = pyInt(0)
			t123_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{v_target}, nil)}, nil))
			for {
				t125_item, t126_ok := t123_iter.next()
				if !t126_ok {
					break
				}
				v_first = t125_item
				t127_code := pyRunLoopBody(func() {
					t128_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyLoadLocal(v_first, "first"), pyInt(1)), pyCall(pyBuiltin("len"), []any{v_target}, nil)}, nil))
					for {
						t130_item, t131_ok := t128_iter.next()
						if !t131_ok {
							break
						}
						v_second = t130_item
						t132_code := pyRunLoopBody(func() {
							v_target_order = pyBinOp("-", pyCompareOp(">", pySubscript(v_target, pyLoadLocal(v_first, "first")), pySubscript(v_target, pyLoadLocal(v_second, "second"))), pyCompareOp("<", pySubscript(v_target, pyLoadLocal(v_first, "first")), pySubscript(v_target, pyLoadLocal(v_second, "second"))))
							v_other_order = pyBinOp("-", pyCompareOp(">", pySubscript(v_other, pyLoadLocal(v_first, "first")), pySubscript(v_other, pyLoadLocal(v_second, "second"))), pyCompareOp("<", pySubscript(v_other, pyLoadLocal(v_first, "first")), pySubscript(v_other, pyLoadLocal(v_second, "second"))))
							if pyTruthy(pyOr(pyEq(pyLoadLocal(v_target_order, "target_order"), pyInt(0)), func() any { return pyEq(pyLoadLocal(v_other_order, "other_order"), pyInt(0)) })) {
								panic(pyContinueSignal{})
							}
							if pyTruthy(pyEq(pyLoadLocal(v_target_order, "target_order"), pyLoadLocal(v_other_order, "other_order"))) {
								v_concordant = pyAugAssign("+", pyLoadLocal(v_concordant, "concordant"), pyInt(1))
							} else {
								v_discordant = pyAugAssign("+", pyLoadLocal(v_discordant, "discordant"), pyInt(1))
							}
						})
						if t132_code == 1 {
							break
						}
					}
				})
				if t127_code == 1 {
					break
				}
			}
			if pyTruthy(pyEq(pyBinOp("+", pyLoadLocal(v_concordant, "concordant"), pyLoadLocal(v_discordant, "discordant")), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 同点でない組の無いリスト同士のgamma_correlation は求められません")}, nil))
			}
			v_result = pyBinOp("/", pyBinOp("-", pyLoadLocal(v_concordant, "concordant"), pyLoadLocal(v_discordant, "discordant")), pyBinOp("+", pyLoadLocal(v_concordant, "concordant"), pyLoadLocal(v_discordant, "discordant")))
			panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyUnary("-", 1.0), pyCall(pyBuiltin("min"), []any{1.0, pyLoadLocal(v_result, "result")}, nil)}, nil)})
		})
	}}, "_theil_sen_slope": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t133_bound := pyBind("_theil_sen_slope", []string{"target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t133_bound
		v_target := t133_bound[0]
		v_other := t133_bound[1]
		v_line := t133_bound[2]
		var v_slopes any = pyUnbound
		_ = v_line
		_ = v_other
		_ = v_self
		_ = v_slopes
		_ = v_target
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(2))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": theil_sen_slope には 2 個以上の数値が必要です")}, nil))
			}
			if pyTruthy(pyCompareOp(">", pyBinOp("//", pyBinOp("*", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(1))), pyInt(2)), pyInt(1000000))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": theil_sen_slope の要素数が多すぎます")}, nil))
			}
			func() {
				defer func() {
					t135_exc := recover()
					if t135_exc == nil {
						return
					}
					if pyExcMatches(t135_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t135_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t135_exc)
				}()
				v_slopes = pyCall(pyBuiltin("sorted"), []any{func() any {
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
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{v_target}, nil)}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								if innerActive0 {
									t136_value, t137_found := pull(1)
									if t137_found {
										return t136_value, true
									}
									innerActive0 = false
								}
								t138_item, t139_ok := it0.next()
								if !t139_ok {
									it0 = nil
									return nil, false
								}
								v_first = t138_item
								innerActive0 = true
								t140_value, t141_found := pull(1)
								if t141_found {
									return t140_value, true
								}
								innerActive0 = false
							}
						case 1:
							for {
								if it1 == nil {
									it1 = pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("+", pyLoadLocal(v_first, "first"), pyInt(1)), pyCall(pyBuiltin("len"), []any{v_target}, nil)}, nil))
								}
								t142_item, t143_ok := it1.next()
								if !t143_ok {
									it1 = nil
									return nil, false
								}
								v_second = t142_item
								if !(pyTruthy((!pyEq(pySubscript(v_target, pyLoadLocal(v_second, "second")), pySubscript(v_target, pyLoadLocal(v_first, "first")))))) {
									continue
								}
								return pyBinOp("/", pyBinOp("-", pySubscript(v_other, pyLoadLocal(v_second, "second")), pySubscript(v_other, pyLoadLocal(v_first, "first"))), pyBinOp("-", pySubscript(v_target, pyLoadLocal(v_second, "second")), pySubscript(v_target, pyLoadLocal(v_first, "first")))), true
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
			if pyTruthy((!pyTruthy(pyLoadLocal(v_slopes, "slopes")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストを横軸にしたtheil_sen_slopeは求められません")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyCall(pyAttr(v_self, "_percentile_value"), []any{pyLoadLocal(v_slopes, "slopes"), pyInt(50), v_line}, nil), v_line}, nil)})
		})
	}}, "_minkowski_distance": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t144_bound := pyBind("_minkowski_distance", []string{"target", "other_value", "exponent", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t144_bound
		v_target := t144_bound[0]
		v_other_value := t144_bound[1]
		v_exponent := t144_bound[2]
		v_line := t144_bound[3]
		var v_differences any = pyUnbound
		var v_largest any = pyUnbound
		var v_other any = pyUnbound
		var v_scaled any = pyUnbound
		_ = v_differences
		_ = v_exponent
		_ = v_largest
		_ = v_line
		_ = v_other
		_ = v_other_value
		_ = v_scaled
		_ = v_self
		_ = v_target
		return pyRunFunc(func() {
			v_other = pyCall(pyAttr(v_self, "_require_numeric_list"), []any{v_other_value, v_line, "minkowski_distance"}, nil)
			if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": minkowski_distance の 2 つのリストは同じ長さにしてください")}, nil))
			}
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc__is_number, "_is_number"), []any{v_exponent}, nil))), func() any {
				return pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_exponent, pyBuiltin("float")}, nil), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "isfinite"), []any{v_exponent}, nil)))
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": minkowski_distance の指数は有限の数値で書いてください")}, nil))
			}
			if pyTruthy(pyCompareOp("<", v_exponent, pyInt(1))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": minkowski_distance の指数は 1 以上で書いてください")}, nil))
			}
			func() {
				defer func() {
					t146_exc := recover()
					if t146_exc == nil {
						return
					}
					if pyExcMatches(t146_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t146_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t146_exc)
				}()
				v_differences = func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_pair any = pyUnbound
					_ = v_pair
					var items []any
					t147_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, pyLoadLocal(v_other, "other")}, pyKwargs("strict", true)))
					for {
						t148_item, t149_ok := t147_iter.next()
						if !t149_ok {
							break
						}
						t150_unpack := pyUnpack(t148_item, 2)
						v_item = t150_unpack[0]
						v_pair = t150_unpack[1]
						items = append(items, pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_pair, "pair"))}, nil))
					}
					return &pyList{items: items}
				}()
				v_largest = pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_differences, "differences")}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_largest, "largest"), pyInt(0))) {
					panic(pyReturnSignal{value: 0.0})
				}
				v_scaled = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_difference any = pyUnbound
					_ = v_difference
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_differences, "differences"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t151_item, t152_ok := it0.next()
								if !t152_ok {
									it0 = nil
									return nil, false
								}
								v_difference = t151_item
								return pyBinOp("**", pyBinOp("/", pyLoadLocal(v_difference, "difference"), pyLoadLocal(v_largest, "largest")), v_exponent), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("*", pyLoadLocal(v_largest, "largest"), pyBinOp("**", pyLoadLocal(v_scaled, "scaled"), pyBinOp("/", pyInt(1), v_exponent))), v_line}, nil)})
			}()
		})
	}}, "_glass_delta": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t153_bound := pyBind("_glass_delta", []string{"target", "other", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t153_bound
		v_target := t153_bound[0]
		v_other := t153_bound[1]
		v_line := t153_bound[2]
		var v_deviation any = pyUnbound
		var v_mean any = pyUnbound
		var v_other_mean any = pyUnbound
		_ = v_deviation
		_ = v_line
		_ = v_mean
		_ = v_other
		_ = v_other_mean
		_ = v_self
		_ = v_target
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_other}, nil), pyInt(2))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": glass_delta の 2 つ目のリストには 2 個以上の数値が必要です")}, nil))
			}
			func() {
				defer func() {
					t155_exc := recover()
					if t155_exc == nil {
						return
					}
					if pyExcMatches(t155_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t155_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t155_exc)
				}()
				v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_target}, nil))
				v_other_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_other}, nil), pyCall(pyBuiltin("len"), []any{v_other}, nil))
				v_deviation = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "sqrt"), []any{pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_other)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t156_item, t157_ok := it0.next()
								if !t157_ok {
									it0 = nil
									return nil, false
								}
								v_item = t156_item
								return pyBinOp("**", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_other_mean, "other_mean")), pyInt(2)), true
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
				}()}, nil), pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_other}, nil), pyInt(1)))}, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_deviation, "deviation"), pyInt(0))) {
					if pyTruthy(pyEq(pyLoadLocal(v_mean, "mean"), pyLoadLocal(v_other_mean, "other_mean"))) {
						panic(pyReturnSignal{value: 0.0})
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ばらつきの無い対照群とのglass_delta は求められません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("/", pyBinOp("-", pyLoadLocal(v_mean, "mean"), pyLoadLocal(v_other_mean, "other_mean")), pyLoadLocal(v_deviation, "deviation")), v_line}, nil)})
			}()
		})
	}}, "_linear_predict": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t158_bound := pyBind("_linear_predict", []string{"target", "other_value", "value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t158_bound
		v_target := t158_bound[0]
		v_other_value := t158_bound[1]
		v_value := t158_bound[2]
		v_line := t158_bound[3]
		var v_mean any = pyUnbound
		var v_other any = pyUnbound
		var v_other_mean any = pyUnbound
		var v_paired any = pyUnbound
		var v_slope any = pyUnbound
		var v_spread any = pyUnbound
		_ = v_line
		_ = v_mean
		_ = v_other
		_ = v_other_mean
		_ = v_other_value
		_ = v_paired
		_ = v_self
		_ = v_slope
		_ = v_spread
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_other = pyCall(pyAttr(v_self, "_require_numeric_list"), []any{v_other_value, v_line, "linear_predict"}, nil)
			if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": linear_predict の 2 つのリストは同じ長さにしてください")}, nil))
			}
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc__is_number, "_is_number"), []any{v_value}, nil))), func() any {
				return pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "isfinite"), []any{v_value}, nil)))
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": linear_predict の値は有限の数値で書いてください")}, nil))
			}
			if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{v_target}, nil), pyInt(2))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": linear_predict には 2 個以上の数値が必要です")}, nil))
			}
			func() {
				defer func() {
					t160_exc := recover()
					if t160_exc == nil {
						return
					}
					if pyExcMatches(t160_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t160_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t160_exc)
				}()
				v_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{v_target}, nil), pyCall(pyBuiltin("len"), []any{v_target}, nil))
				v_other_mean = pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{pyLoadLocal(v_other, "other")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other, "other")}, nil))
				v_spread = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_target)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t161_item, t162_ok := it0.next()
								if !t162_ok {
									it0 = nil
									return nil, false
								}
								v_item = t161_item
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
				if pyTruthy(pyEq(pyLoadLocal(v_spread, "spread"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 一定の値だけのリストを横軸にしたlinear_predictは求められません")}, nil))
				}
				v_paired = pyCall(pyAttr(v_self, "_sum_statistic"), []any{func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_pair any = pyUnbound
					_ = v_pair
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_target, pyLoadLocal(v_other, "other")}, pyKwargs("strict", true)))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t163_item, t164_ok := it0.next()
								if !t164_ok {
									it0 = nil
									return nil, false
								}
								t165_unpack := pyUnpack(t163_item, 2)
								v_item = t165_unpack[0]
								v_pair = t165_unpack[1]
								return pyBinOp("*", pyBinOp("-", pyLoadLocal(v_item, "item"), pyLoadLocal(v_mean, "mean")), pyBinOp("-", pyLoadLocal(v_pair, "pair"), pyLoadLocal(v_other_mean, "other_mean"))), true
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
				v_slope = pyBinOp("/", pyLoadLocal(v_paired, "paired"), pyLoadLocal(v_spread, "spread"))
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_finite_statistic"), []any{pyBinOp("+", pyLoadLocal(v_other_mean, "other_mean"), pyBinOp("*", pyLoadLocal(v_slope, "slope"), pyBinOp("-", v_value, pyLoadLocal(v_mean, "mean")))), v_line}, nil)})
			}()
		})
	}}, "_percentile_value": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t166_bound := pyBind("_percentile_value", []string{"ordered", "percent", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t166_bound
		v_ordered := t166_bound[0]
		v_percent := t166_bound[1]
		v_line := t166_bound[2]
		var v_fraction any = pyUnbound
		var v_lower any = pyUnbound
		var v_position any = pyUnbound
		var v_result any = pyUnbound
		_ = v_fraction
		_ = v_line
		_ = v_lower
		_ = v_ordered
		_ = v_percent
		_ = v_position
		_ = v_result
		return pyRunFunc(func() {
			v_position = pyBinOp("/", pyBinOp("*", pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_ordered}, nil), pyInt(1)), v_percent), pyInt(100))
			v_lower = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "floor"), []any{pyLoadLocal(v_position, "position")}, nil)
			v_fraction = pyBinOp("-", pyLoadLocal(v_position, "position"), pyLoadLocal(v_lower, "lower"))
			if pyTruthy(pyOr(pyEq(pyLoadLocal(v_fraction, "fraction"), pyInt(0)), func() any {
				return pyEq(pySubscript(v_ordered, pyLoadLocal(v_lower, "lower")), pySubscript(v_ordered, pyBinOp("+", pyLoadLocal(v_lower, "lower"), pyInt(1))))
			})) {
				panic(pyReturnSignal{value: pySubscript(v_ordered, pyLoadLocal(v_lower, "lower"))})
			}
			func() {
				defer func() {
					t168_exc := recover()
					if t168_exc == nil {
						return
					}
					if pyExcMatches(t168_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t168_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t168_exc)
				}()
				v_result = pyBinOp("+", pySubscript(v_ordered, pyLoadLocal(v_lower, "lower")), pyBinOp("*", pyLoadLocal(v_fraction, "fraction"), pyBinOp("-", pySubscript(v_ordered, pyBinOp("+", pyLoadLocal(v_lower, "lower"), pyInt(1))), pySubscript(v_ordered, pyLoadLocal(v_lower, "lower")))))
			}()
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_result, "result"), pyBuiltin("float")}, nil), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_statistics_calc_math, "math"), "isfinite"), []any{pyLoadLocal(v_result, "result")}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_statistics_calc_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}}, t1_classVars)
	asl__evaluator_statistics_calc__StatisticsCalcMixin = t169_class
}
