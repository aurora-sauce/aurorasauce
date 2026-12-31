// 📌 生成コード: src/asl/_evaluator_random.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_random_AslRuntimeError any = pyUnbound
var asl__evaluator_random__MASK64 any = pyUnbound
var asl__evaluator_random__RandomMixin any = pyUnbound
var asl__evaluator_random__is_number any = pyUnbound
var asl__evaluator_random_hashlib any = pyUnbound
var asl__evaluator_random_math any = pyUnbound

func aslInit__evaluator_random() {
	__name__ := "asl._evaluator_random"
	_ = __name__
	asl__evaluator_random_hashlib = pyModuleOf("hashlib")
	asl__evaluator_random_math = pyModuleOf("math")
	asl__evaluator_random__MASK64 = pyLoadGlobal(asl__evaluator_common__MASK64, "_MASK64")
	asl__evaluator_random_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_random__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	t1_classVars := map[string]any{}
	t286_class := pyMakeClass("_RandomMixin", []any{}, map[string]*pyMethod{"_random_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_random_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_block any = pyUnbound
		var v_blocks any = pyUnbound
		var v_checked any = pyUnbound
		var v_chosen any = pyUnbound
		var v_chunks any = pyUnbound
		var v_count any = pyUnbound
		var v_cut any = pyUnbound
		var v_cuts any = pyUnbound
		var v_digest any = pyUnbound
		var v_duplicated any = pyUnbound
		var v_end any = pyUnbound
		var v_entrants any = pyUnbound
		var v_first any = pyUnbound
		var v_first_index any = pyUnbound
		var v_first_start any = pyUnbound
		var v_fixed any = pyUnbound
		var v_groups any = pyUnbound
		var v_high any = pyUnbound
		var v_index any = pyUnbound
		var v_inserted any = pyUnbound
		var v_item any = pyUnbound
		var v_items any = pyUnbound
		var v_keyed any = pyUnbound
		var v_keyed_order any = pyUnbound
		var v_length any = pyUnbound
		var v_low any = pyUnbound
		var v_merged any = pyUnbound
		var v_middle any = pyUnbound
		var v_moved any = pyUnbound
		var v_offset any = pyUnbound
		var v_order any = pyUnbound
		var v_other any = pyUnbound
		var v_others any = pyUnbound
		var v_paired any = pyUnbound
		var v_part any = pyUnbound
		var v_position any = pyUnbound
		var v_positions any = pyUnbound
		var v_positive any = pyUnbound
		var v_probability any = pyUnbound
		var v_remaining_first any = pyUnbound
		var v_remaining_second any = pyUnbound
		var v_removed any = pyUnbound
		var v_removed_set any = pyUnbound
		var v_replaced any = pyUnbound
		var v_rest any = pyUnbound
		var v_result any = pyUnbound
		var v_reversed_items any = pyUnbound
		var v_rotated any = pyUnbound
		var v_second any = pyUnbound
		var v_second_index any = pyUnbound
		var v_seed any = pyUnbound
		var v_segment any = pyUnbound
		var v_shuffled any = pyUnbound
		var v_shuffled_pairs any = pyUnbound
		var v_shuffled_segment any = pyUnbound
		var v_size any = pyUnbound
		var v_source any = pyUnbound
		var v_start any = pyUnbound
		var v_step any = pyUnbound
		var v_swapped any = pyUnbound
		var v_taken_positions any = pyUnbound
		var v_taken_set any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		var v_triple any = pyUnbound
		var v_triples any = pyUnbound
		var v_unit any = pyUnbound
		var v_value any = pyUnbound
		var v_weights any = pyUnbound
		var v_width any = pyUnbound
		var v_winners any = pyUnbound
		_ = v_block
		_ = v_blocks
		_ = v_checked
		_ = v_chosen
		_ = v_chunks
		_ = v_count
		_ = v_cut
		_ = v_cuts
		_ = v_digest
		_ = v_duplicated
		_ = v_end
		_ = v_entrants
		_ = v_first
		_ = v_first_index
		_ = v_first_start
		_ = v_fixed
		_ = v_groups
		_ = v_high
		_ = v_index
		_ = v_inserted
		_ = v_item
		_ = v_items
		_ = v_keyed
		_ = v_keyed_order
		_ = v_length
		_ = v_line
		_ = v_low
		_ = v_merged
		_ = v_middle
		_ = v_moved
		_ = v_name
		_ = v_offset
		_ = v_order
		_ = v_other
		_ = v_others
		_ = v_paired
		_ = v_part
		_ = v_position
		_ = v_positions
		_ = v_positive
		_ = v_probability
		_ = v_remaining_first
		_ = v_remaining_second
		_ = v_removed
		_ = v_removed_set
		_ = v_replaced
		_ = v_rest
		_ = v_result
		_ = v_reversed_items
		_ = v_rotated
		_ = v_second
		_ = v_second_index
		_ = v_seed
		_ = v_segment
		_ = v_self
		_ = v_shuffled
		_ = v_shuffled_pairs
		_ = v_shuffled_segment
		_ = v_size
		_ = v_source
		_ = v_start
		_ = v_step
		_ = v_swapped
		_ = v_taken_positions
		_ = v_taken_set
		_ = v_target
		_ = v_total
		_ = v_triple
		_ = v_triples
		_ = v_unit
		_ = v_value
		_ = v_values
		_ = v_weights
		_ = v_width
		_ = v_winners
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "seed")) {
				v_value = pySubscript(v_values, pyInt(0))
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)) {
					v_digest = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_hashlib, "hashlib"), "sha256"), []any{pyCall(pyAttr(pyLoadLocal(v_value, "value"), "encode"), []any{"utf-8"}, nil)}, nil), "digest"), nil, nil)
					pySetAttr(v_self, "_random_state", pyCall(pyAttr(pyBuiltin("int"), "from_bytes"), []any{pySubscript(pyLoadLocal(v_digest, "digest"), &pySlice{start: nil, stop: pyInt(8), step: nil}), "big"}, nil))
					panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
				}
				if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_random__is_number, "_is_number"), []any{pyLoadLocal(v_value, "value")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": seed の種は整数か文字列で書いてください")}, nil))
				}
				v_seed = pyCall(pyAttr(v_self, "_require_integer"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, "種"}, nil)
				pySetAttr(v_self, "_random_state", pyBinOp("&", pyLoadLocal(v_seed, "seed"), pyLoadGlobal(asl__evaluator_random__MASK64, "_MASK64")))
				panic(pyReturnSignal{value: pyLoadLocal(v_seed, "seed")})
			}
			if pyTruthy(pyEq(v_name, "random")) {
				v_low = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random の下限は上限以下で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">=", pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")), pyBinOp("<<", pyInt(1), pyInt(64)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random の範囲が大きすぎます")}, nil))
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_low, "low"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")), pyInt(1))}, nil))})
			}
			if pyTruthy(pyEq(v_name, "random_decimal")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_random_unit"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_decimal_between")) {
				v_low = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "下限"}, nil)
				v_high = pyCall(pyAttr(v_self, "_finite_bound"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_low, "low"), pyLoadLocal(v_high, "high"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				v_width = pyBinOp("-", pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low"))
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_math, "math"), "isfinite"), []any{pyLoadLocal(v_width, "width")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が大きすぎます")}, nil))
				}
				v_unit = pyCall(pyAttr(v_self, "_random_unit"), nil, nil)
				if pyTruthy(pyEq(pyLoadLocal(v_width, "width"), pyInt(0))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_low, "low")})
				}
				v_result = pyBinOp("+", pyLoadLocal(v_low, "low"), pyBinOp("*", pyLoadLocal(v_width, "width"), pyLoadLocal(v_unit, "unit")))
				if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_result, "result"), pyLoadLocal(v_high, "high"))) {
					v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_math, "math"), "nextafter"), []any{pyLoadLocal(v_high, "high"), pyLoadLocal(v_low, "low")}, nil)
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_result, "result"), pyLoadLocal(v_low, "low"))) {
					v_result = pyLoadLocal(v_low, "low")
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_chance", "random_normal", "random_triangular", "random_exponential", "random_poisson", "random_binomial", "random_geometric", "roll_dice", "random_lottery", "random_walk", "random_lognormal", "random_beta", "random_gamma", "random_weibull", "random_cauchy", "random_laplace", "random_negative_binomial", "random_hypergeometric", "random_student_t", "random_chi_squared", "random_f_distribution", "random_pareto", "random_rayleigh", "random_gumbel", "random_logistic", "random_multinomial", "random_dirichlet", "random_beta_prime", "random_burr", "random_frechet", "random_gompertz", "random_power", "random_von_mises", "random_inverse_gaussian", "random_bernoulli", "random_rademacher", "random_half_normal", "random_half_cauchy", "random_maxwell", "random_nakagami", "random_rice", "random_levy", "random_log_series", "random_zipf", "random_kumaraswamy", "random_arcsine", "random_wigner_semicircle", "random_yule_simon", "random_borel", "random_beta_binomial", "random_zero_inflated_poisson", "random_truncated_normal", "random_erlang", "random_inverse_gamma", "random_lomax", "random_hypsecant", "random_half_logistic", "random_reciprocal", "random_skellam", "random_sibuya", "random_chi", "random_log_logistic", "random_birnbaum_saunders", "random_raised_cosine", "random_continuous_bernoulli", "random_irwin_hall", "random_bates", "random_poisson_binomial", "random_exponential_power", "random_moyal", "random_asymmetric_laplace", "random_hermite", "random_polya_aeppli", "random_neyman_type_a", "random_discrete_uniform", "random_truncated_exponential", "random_lindley", "random_pert", "random_trapezoidal", "random_benford", "random_discrete_weibull", "random_discrete_laplace", "random_folded_normal", "random_truncated_laplace", "random_circular_uniform", "random_beta_geometric", "random_exponential_logarithmic", "random_galton_watson", "random_compound_poisson", "random_rounded_normal", "random_delaporte", "random_zero_inflated_negative_binomial"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_random_distribution_builtin"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_order")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(1000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_order の個数は 0 から 1000000 までで書いてください")}, nil))
				}
				v_order = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil)}, nil)
				t3_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_order, "order")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t5_item, t6_ok := t3_iter.next()
					if !t6_ok {
						break
					}
					v_index = t5_item
					t7_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t8_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_order, "order"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_order, "order"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_order, "order"), pyLoadLocal(v_index, "index"), t8_unpack[0])
						pySetItem(pyLoadLocal(v_order, "order"), pyLoadLocal(v_chosen, "chosen"), t8_unpack[1])
					})
					if t7_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_order, "order")})
			}
			v_items = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"weighted_choice", "weighted_choices", "weighted_sample", "weighted_order"}}, v_name)) {
				v_weights = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				t9_unpack := pyUnpack(pyCall(pyAttr(v_self, "_checked_weights"), []any{pyLoadLocal(v_items, "items"), pyLoadLocal(v_weights, "weights"), v_line, v_name}, nil), 2)
				v_checked = t9_unpack[0]
				v_total = t9_unpack[1]
				if pyTruthy(pyEq(v_name, "weighted_choices")) {
					v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "個数"}, nil)
					if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(1000000)) })) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": weighted_choices の個数は 0 から 1000000 までで書いてください")}, nil))
					}
					panic(pyReturnSignal{value: func() any {
						var v__ any = pyUnbound
						_ = v__
						var items []any
						t10_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
						for {
							t11_item, t12_ok := t10_iter.next()
							if !t12_ok {
								break
							}
							v__ = t11_item
							items = append(items, pyCall(pyAttr(v_self, "_weighted_pick"), []any{pyLoadLocal(v_items, "items"), pyLoadLocal(v_checked, "checked"), pyLoadLocal(v_total, "total")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "weighted_sample")) {
					v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "個数"}, nil)
					v_positive = pyCall(pyBuiltin("sum"), []any{func() any {
						var v_weight any = pyUnbound
						_ = v_weight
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
									t13_item, t14_ok := it0.next()
									if !t14_ok {
										it0 = nil
										return nil, false
									}
									v_weight = t13_item
									if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_weight, "weight"), pyInt(0)))) {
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
					if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
						return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyLoadLocal(v_positive, "positive"))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": weighted_sample の個数は 0 から ", pyFStrValue(pyLoadLocal(v_positive, "positive"), 0, ""), " までで書いてください")}, nil))
					}
					v_keyed = func() any {
						var v_index any = pyUnbound
						_ = v_index
						var v_item any = pyUnbound
						_ = v_item
						var v_weight any = pyUnbound
						_ = v_weight
						var items []any
						t15_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_items, "items"), pyLoadLocal(v_checked, "checked")}, pyKwargs("strict", true))}, nil))
						for {
							t16_item, t17_ok := t15_iter.next()
							if !t17_ok {
								break
							}
							t18_unpack := pyUnpack(t16_item, 2)
							v_index = t18_unpack[0]
							t19_unpack := pyUnpack(t18_unpack[1], 2)
							v_item = t19_unpack[0]
							v_weight = t19_unpack[1]
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_weight, "weight"), pyInt(0))) {
								items = append(items, &pyTuple{items: []any{pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil), pyLoadLocal(v_weight, "weight")), pyLoadLocal(v_index, "index"), pyLoadLocal(v_item, "item")}})
							}
						}
						return &pyList{items: items}
					}()
					_ = pyCall(pyAttr(pyLoadLocal(v_keyed, "keyed"), "sort"), nil, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t20_bound := pyBind("<lambda>", []string{"entry"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t20_bound
						v_entry := t20_bound[0]
						_ = v_entry
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: &pyTuple{items: []any{pyUnary("-", pySubscript(v_entry, pyInt(0))), pySubscript(v_entry, pyInt(1))}}})
						})
					}}))
					panic(pyReturnSignal{value: func() any {
						var v__ any = pyUnbound
						_ = v__
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t21_iter := pyIterate(pySubscript(pyLoadLocal(v_keyed, "keyed"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil}))
						for {
							t22_item, t23_ok := t21_iter.next()
							if !t23_ok {
								break
							}
							t24_unpack := pyUnpack(t22_item, 3)
							v__ = t24_unpack[0]
							v__ = t24_unpack[1]
							v_item = t24_unpack[2]
							items = append(items, pyLoadLocal(v_item, "item"))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "weighted_order")) {
					v_keyed_order = func() any {
						var v_index any = pyUnbound
						_ = v_index
						var v_item any = pyUnbound
						_ = v_item
						var v_weight any = pyUnbound
						_ = v_weight
						var items []any
						t25_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_items, "items"), pyLoadLocal(v_checked, "checked")}, pyKwargs("strict", true))}, nil))
						for {
							t26_item, t27_ok := t25_iter.next()
							if !t27_ok {
								break
							}
							t28_unpack := pyUnpack(t26_item, 2)
							v_index = t28_unpack[0]
							t29_unpack := pyUnpack(t28_unpack[1], 2)
							v_item = t29_unpack[0]
							v_weight = t29_unpack[1]
							items = append(items, &pyTuple{items: []any{pyCond(pyTruthy(pyCompareOp(">", pyLoadLocal(v_weight, "weight"), pyInt(0))), func() any {
								return pyBinOp("/", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_math, "math"), "log"), []any{pyBinOp("-", 1.0, pyCall(pyAttr(v_self, "_random_unit"), nil, nil))}, nil), pyLoadLocal(v_weight, "weight"))
							}, func() any { return pyUnary("-", pyAttr(pyLoadGlobal(asl__evaluator_random_math, "math"), "inf")) }), pyLoadLocal(v_index, "index"), pyLoadLocal(v_item, "item")}})
						}
						return &pyList{items: items}
					}()
					_ = pyCall(pyAttr(pyLoadLocal(v_keyed_order, "keyed_order"), "sort"), nil, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t30_bound := pyBind("<lambda>", []string{"entry"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t30_bound
						v_entry := t30_bound[0]
						_ = v_entry
						return pyRunFunc(func() {
							panic(pyReturnSignal{value: &pyTuple{items: []any{pyUnary("-", pySubscript(v_entry, pyInt(0))), pySubscript(v_entry, pyInt(1))}}})
						})
					}}))
					panic(pyReturnSignal{value: func() any {
						var v__ any = pyUnbound
						_ = v__
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t31_iter := pyIterate(pyLoadLocal(v_keyed_order, "keyed_order"))
						for {
							t32_item, t33_ok := t31_iter.next()
							if !t33_ok {
								break
							}
							t34_unpack := pyUnpack(t32_item, 3)
							v__ = t34_unpack[0]
							v__ = t34_unpack[1]
							v_item = t34_unpack[2]
							items = append(items, pyLoadLocal(v_item, "item"))
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_weighted_pick"), []any{pyLoadLocal(v_items, "items"), pyLoadLocal(v_checked, "checked"), pyLoadLocal(v_total, "total")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "random_pairs")) {
				v_shuffled_pairs = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				t35_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shuffled_pairs, "shuffled_pairs")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t37_item, t38_ok := t35_iter.next()
					if !t38_ok {
						break
					}
					v_index = t37_item
					t39_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t40_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_shuffled_pairs, "shuffled_pairs"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_shuffled_pairs, "shuffled_pairs"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_shuffled_pairs, "shuffled_pairs"), pyLoadLocal(v_index, "index"), t40_unpack[0])
						pySetItem(pyLoadLocal(v_shuffled_pairs, "shuffled_pairs"), pyLoadLocal(v_chosen, "chosen"), t40_unpack[1])
					})
					if t39_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t41_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shuffled_pairs, "shuffled_pairs")}, nil), pyInt(2)}, nil))
					for {
						t42_item, t43_ok := t41_iter.next()
						if !t43_ok {
							break
						}
						v_index = t42_item
						items = append(items, pySubscript(pyLoadLocal(v_shuffled_pairs, "shuffled_pairs"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(2)), step: nil}))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_rotation")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				v_offset = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)
				panic(pyReturnSignal{value: pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil}))})
			}
			if pyTruthy(pyEq(v_name, "random_interleave")) {
				v_others = pyCall(pyAttr(v_self, "_require_list"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_merged = &pyList{items: []any{}}
				v_first_index = pyInt(0)
				v_second_index = pyInt(0)
				for pyTruthy(pyAnd(pyCompareOp("<", pyLoadLocal(v_first_index, "first_index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)), func() any {
					return pyCompareOp("<", pyLoadLocal(v_second_index, "second_index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_others, "others")}, nil))
				})) {
					t45_code := pyRunLoopBody(func() {
						v_remaining_first = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_first_index, "first_index"))
						v_remaining_second = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_others, "others")}, nil), pyLoadLocal(v_second_index, "second_index"))
						if pyTruthy(pyCompareOp("<", pyBinOp("*", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyBinOp("+", pyLoadLocal(v_remaining_first, "remaining_first"), pyLoadLocal(v_remaining_second, "remaining_second"))), pyLoadLocal(v_remaining_first, "remaining_first"))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_merged, "merged"), "append"), []any{pySubscript(pyLoadLocal(v_items, "items"), pyLoadLocal(v_first_index, "first_index"))}, nil)
							v_first_index = pyAugAssign("+", pyLoadLocal(v_first_index, "first_index"), pyInt(1))
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_merged, "merged"), "append"), []any{pySubscript(pyLoadLocal(v_others, "others"), pyLoadLocal(v_second_index, "second_index"))}, nil)
							v_second_index = pyAugAssign("+", pyLoadLocal(v_second_index, "second_index"), pyInt(1))
						}
					})
					if t45_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_merged, "merged"), "extend"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_first_index, "first_index"), stop: nil, step: nil})}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_merged, "merged"), "extend"), []any{pySubscript(pyLoadLocal(v_others, "others"), &pySlice{start: pyLoadLocal(v_second_index, "second_index"), stop: nil, step: nil})}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_merged, "merged")})
			}
			if pyTruthy(pyEq(v_name, "random_subset")) {
				v_probability = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))), func() any {
					return pyCall(pyAttr(v_self, "_probability"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				}, func() any { return 0.5 })
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t46_iter := pyIterate(pyLoadLocal(v_items, "items"))
					for {
						t47_item, t48_ok := t46_iter.next()
						if !t48_ok {
							break
						}
						v_item = t47_item
						if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), pyLoadLocal(v_probability, "probability"))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_cut")) {
				v_offset = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil}), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil})}}})
			}
			if pyTruthy(pyEq(v_name, "random_adjacent_swap")) {
				v_swapped = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_swapped, "swapped")}, nil), pyInt(2))) {
					v_index = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_swapped, "swapped")}, nil), pyInt(1))}, nil)
					t49_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_swapped, "swapped"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), pySubscript(pyLoadLocal(v_swapped, "swapped"), pyLoadLocal(v_index, "index"))}}, 2)
					pySetItem(pyLoadLocal(v_swapped, "swapped"), pyLoadLocal(v_index, "index"), t49_unpack[0])
					pySetItem(pyLoadLocal(v_swapped, "swapped"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), t49_unpack[1])
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_swapped, "swapped")})
			}
			if pyTruthy(pyEq(v_name, "random_reverse_segment")) {
				v_reversed_items = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_reversed_items, "reversed_items")}, nil), pyInt(2))) {
					v_start = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_reversed_items, "reversed_items")}, nil)}, nil)
					v_end = pyBinOp("+", pyLoadLocal(v_start, "start"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_reversed_items, "reversed_items")}, nil), pyLoadLocal(v_start, "start"))}, nil))
					pySetItem(pyLoadLocal(v_reversed_items, "reversed_items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), step: nil}, pyCall(pyBuiltin("reversed"), []any{pySubscript(pyLoadLocal(v_reversed_items, "reversed_items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), step: nil})}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_reversed_items, "reversed_items")})
			}
			if pyTruthy(pyEq(v_name, "random_swap")) {
				v_swapped = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_swapped, "swapped")}, nil), pyInt(2))) {
					v_first = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_swapped, "swapped")}, nil)}, nil)
					v_second = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_swapped, "swapped")}, nil), pyInt(1))}, nil)
					if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_second, "second"), pyLoadLocal(v_first, "first"))) {
						v_second = pyAugAssign("+", pyLoadLocal(v_second, "second"), pyInt(1))
					}
					t50_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_swapped, "swapped"), pyLoadLocal(v_second, "second")), pySubscript(pyLoadLocal(v_swapped, "swapped"), pyLoadLocal(v_first, "first"))}}, 2)
					pySetItem(pyLoadLocal(v_swapped, "swapped"), pyLoadLocal(v_first, "first"), t50_unpack[0])
					pySetItem(pyLoadLocal(v_swapped, "swapped"), pyLoadLocal(v_second, "second"), t50_unpack[1])
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_swapped, "swapped")})
			}
			if pyTruthy(pyEq(v_name, "random_move")) {
				v_moved = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_moved, "moved")}, nil), pyInt(2))) {
					v_source = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_moved, "moved")}, nil)}, nil)
					v_item = pyCall(pyAttr(pyLoadLocal(v_moved, "moved"), "pop"), []any{pyLoadLocal(v_source, "source")}, nil)
					v_target = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_moved, "moved")}, nil)}, nil)
					if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_target, "target"), pyLoadLocal(v_source, "source"))) {
						v_target = pyAugAssign("+", pyLoadLocal(v_target, "target"), pyInt(1))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_moved, "moved"), "insert"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_item, "item")}, nil)
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_moved, "moved")})
			}
			if pyTruthy(pyEq(v_name, "random_insert")) {
				v_inserted = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_inserted, "inserted"), "insert"), []any{pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_inserted, "inserted")}, nil), pyInt(1))}, nil), pySubscript(v_values, pyInt(1))}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_inserted, "inserted")})
			}
			if pyTruthy(pyEq(v_name, "random_remove")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_remove の空のリストからは取り除けません")}, nil))
				}
				v_removed = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_removed, "removed"), "pop"), []any{pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_removed, "removed")}, nil)}, nil)}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_removed, "removed")})
			}
			if pyTruthy(pyEq(v_name, "random_groups")) {
				v_groups = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "グループ数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_groups, "groups"), pyInt(1)), func() any { return pyCompareOp(">", pyLoadLocal(v_groups, "groups"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_groups のグループ数は 1 から 10000 までで書いてください")}, nil))
				}
				v_result = func() any {
					var v__ any = pyUnbound
					_ = v__
					var items []any
					t51_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_groups, "groups")}, nil))
					for {
						t52_item, t53_ok := t51_iter.next()
						if !t53_ok {
							break
						}
						v__ = t52_item
						items = append(items, &pyList{items: []any{}})
					}
					return &pyList{items: items}
				}()
				t54_iter := pyIterate(pyLoadLocal(v_items, "items"))
				for {
					t56_item, t57_ok := t54_iter.next()
					if !t57_ok {
						break
					}
					v_item = t56_item
					t58_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pySubscript(pyLoadLocal(v_result, "result"), pyCall(pyAttr(v_self, "_random_below"), []any{pyLoadLocal(v_groups, "groups")}, nil)), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					})
					if t58_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_window")) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_size, "size"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_window の大きさは 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " までで書いてください")}, nil))
				}
				v_start = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_size, "size")), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil})})
			}
			if pyTruthy(pyEq(v_name, "random_chunks")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(1)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_chunks の個数は 1 から 10000 までで書いてください")}, nil))
				}
				v_cuts = pyCall(pyBuiltin("sorted"), []any{func() any {
					var v__ any = pyUnbound
					_ = v__
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyLoadLocal(v_count, "count"), pyInt(1))}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t59_item, t60_ok := it0.next()
								if !t60_ok {
									it0 = nil
									return nil, false
								}
								v__ = t59_item
								return pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil), true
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
				v_chunks = &pyList{items: []any{}}
				v_start = pyInt(0)
				t61_iter := pyIterate(pyLoadLocal(v_cuts, "cuts"))
				for {
					t63_item, t64_ok := t61_iter.next()
					if !t64_ok {
						break
					}
					v_cut = t63_item
					t65_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_chunks, "chunks"), "append"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_cut, "cut"), step: nil})}, nil)
						v_start = pyLoadLocal(v_cut, "cut")
					})
					if t65_code == 1 {
						break
					}
				}
				_ = pyCall(pyAttr(pyLoadLocal(v_chunks, "chunks"), "append"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: nil})}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_chunks, "chunks")})
			}
			if pyTruthy(pyEq(v_name, "random_replace")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_replace の空のリストでは置き換えられません")}, nil))
				}
				v_replaced = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				pySetItem(pyLoadLocal(v_replaced, "replaced"), pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_replaced, "replaced")}, nil)}, nil), pySubscript(v_values, pyInt(1)))
				panic(pyReturnSignal{value: pyLoadLocal(v_replaced, "replaced")})
			}
			if pyTruthy(pyEq(v_name, "random_duplicate")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_duplicate の空のリストからは複製できません")}, nil))
				}
				v_duplicated = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				v_index = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_duplicated, "duplicated")}, nil)}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_duplicated, "duplicated"), "insert"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), pySubscript(pyLoadLocal(v_duplicated, "duplicated"), pyLoadLocal(v_index, "index"))}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_duplicated, "duplicated")})
			}
			if pyTruthy(pyEq(v_name, "random_shuffle_segment")) {
				v_shuffled_segment = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shuffled_segment, "shuffled_segment")}, nil), pyInt(2))) {
					v_start = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shuffled_segment, "shuffled_segment")}, nil)}, nil)
					v_end = pyBinOp("+", pyLoadLocal(v_start, "start"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shuffled_segment, "shuffled_segment")}, nil), pyLoadLocal(v_start, "start"))}, nil))
					v_segment = pySubscript(pyLoadLocal(v_shuffled_segment, "shuffled_segment"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), step: nil})
					t66_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_segment, "segment")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
					for {
						t68_item, t69_ok := t66_iter.next()
						if !t69_ok {
							break
						}
						v_index = t68_item
						t70_code := pyRunLoopBody(func() {
							v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
							t71_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_segment, "segment"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_segment, "segment"), pyLoadLocal(v_index, "index"))}}, 2)
							pySetItem(pyLoadLocal(v_segment, "segment"), pyLoadLocal(v_index, "index"), t71_unpack[0])
							pySetItem(pyLoadLocal(v_segment, "segment"), pyLoadLocal(v_chosen, "chosen"), t71_unpack[1])
						})
						if t70_code == 1 {
							break
						}
					}
					pySetItem(pyLoadLocal(v_shuffled_segment, "shuffled_segment"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), step: nil}, pyLoadLocal(v_segment, "segment"))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_shuffled_segment, "shuffled_segment")})
			}
			if pyTruthy(pyEq(v_name, "random_prefix")) {
				v_length = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_length, "length"), step: nil})})
			}
			if pyTruthy(pyEq(v_name, "random_suffix")) {
				v_length = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_length, "length")), stop: nil, step: nil})})
			}
			if pyTruthy(pyEq(v_name, "random_extract")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_extract の個数は 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " までで書いてください")}, nil))
				}
				v_positions = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, nil)
				t72_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
				for {
					t74_item, t75_ok := t72_iter.next()
					if !t75_ok {
						break
					}
					v_index = t74_item
					t76_code := pyRunLoopBody(func() {
						v_chosen = pyBinOp("+", pyLoadLocal(v_index, "index"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_index, "index"))}, nil))
						t77_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"), t77_unpack[0])
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen"), t77_unpack[1])
					})
					if t76_code == 1 {
						break
					}
				}
				v_taken_positions = pySubscript(pyLoadLocal(v_positions, "positions"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})
				v_taken_set = pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_taken_positions, "taken_positions")}, nil)
				panic(pyReturnSignal{value: &pyList{items: []any{func() any {
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t78_iter := pyIterate(pyLoadLocal(v_taken_positions, "taken_positions"))
					for {
						t79_item, t80_ok := t78_iter.next()
						if !t80_ok {
							break
						}
						v_position = t79_item
						items = append(items, pySubscript(pyLoadLocal(v_items, "items"), pyLoadLocal(v_position, "position")))
					}
					return &pyList{items: items}
				}(), func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t81_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_items, "items")}, nil))
					for {
						t82_item, t83_ok := t81_iter.next()
						if !t83_ok {
							break
						}
						t84_unpack := pyUnpack(t82_item, 2)
						v_index = t84_unpack[0]
						v_item = t84_unpack[1]
						if pyTruthy((!pyContains(pyLoadLocal(v_taken_set, "taken_set"), pyLoadLocal(v_index, "index")))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()}}})
			}
			if pyTruthy(pyEq(v_name, "random_remove_many")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_remove_many の個数は 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " までで書いてください")}, nil))
				}
				v_positions = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, nil)
				t85_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
				for {
					t87_item, t88_ok := t85_iter.next()
					if !t88_ok {
						break
					}
					v_index = t87_item
					t89_code := pyRunLoopBody(func() {
						v_chosen = pyBinOp("+", pyLoadLocal(v_index, "index"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_index, "index"))}, nil))
						t90_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"), t90_unpack[0])
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen"), t90_unpack[1])
					})
					if t89_code == 1 {
						break
					}
				}
				v_removed_set = pyCall(pyBuiltin("set"), []any{pySubscript(pyLoadLocal(v_positions, "positions"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t91_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_items, "items")}, nil))
					for {
						t92_item, t93_ok := t91_iter.next()
						if !t93_ok {
							break
						}
						t94_unpack := pyUnpack(t92_item, 2)
						v_index = t94_unpack[0]
						v_item = t94_unpack[1]
						if pyTruthy((!pyContains(pyLoadLocal(v_removed_set, "removed_set"), pyLoadLocal(v_index, "index")))) {
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_rotate_segment")) {
				v_rotated = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_rotated, "rotated")}, nil), pyInt(2))) {
					v_start = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_rotated, "rotated")}, nil)}, nil)
					v_end = pyBinOp("+", pyLoadLocal(v_start, "start"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_rotated, "rotated")}, nil), pyLoadLocal(v_start, "start"))}, nil))
					v_segment = pySubscript(pyLoadLocal(v_rotated, "rotated"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), step: nil})
					if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_segment, "segment")}, nil), pyInt(2))) {
						v_offset = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_segment, "segment")}, nil)}, nil)
						v_segment = pyBinOp("+", pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil}))
						pySetItem(pyLoadLocal(v_rotated, "rotated"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1)), step: nil}, pyLoadLocal(v_segment, "segment"))
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_rotated, "rotated")})
			}
			if pyTruthy(pyEq(v_name, "random_segment")) {
				v_start = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				v_length = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_start, "start")), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_length, "length")), step: nil})})
			}
			if pyTruthy(pyEq(v_name, "random_drop_segment")) {
				v_start = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				v_length = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_start, "start")), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_length, "length")), stop: nil, step: nil}))})
			}
			if pyTruthy(pyEq(v_name, "random_stride")) {
				v_step = pyBinOp("+", pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("max"), []any{pyInt(1), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, nil), pyInt(1))
				v_offset = pyCall(pyAttr(v_self, "_random_below"), []any{pyLoadLocal(v_step, "step")}, nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: pyLoadLocal(v_step, "step")})})
			}
			if pyTruthy(pyEq(v_name, "random_reverse_prefix")) {
				v_length = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("reversed"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_length, "length"), step: nil})}, nil)}, nil), pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_length, "length"), stop: nil, step: nil}))})
			}
			if pyTruthy(pyEq(v_name, "random_reverse_suffix")) {
				v_length = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				v_start = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_length, "length"))
				panic(pyReturnSignal{value: pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("reversed"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: nil})}, nil)}, nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_shuffle_prefix", "random_shuffle_suffix", "random_rotate_prefix", "random_rotate_suffix"}}, v_name)) {
				v_length = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))}, nil)
				if pyTruthy(pyCall(pyAttr(v_name, "endswith"), []any{"_prefix"}, nil)) {
					v_part = pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_length, "length"), step: nil})}, nil)
					v_rest = pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_length, "length"), stop: nil, step: nil})
					if pyTruthy(pyEq(v_name, "random_shuffle_prefix")) {
						t95_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
						for {
							t97_item, t98_ok := t95_iter.next()
							if !t98_ok {
								break
							}
							v_index = t97_item
							t99_code := pyRunLoopBody(func() {
								v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
								t100_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_part, "part"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_part, "part"), pyLoadLocal(v_index, "index"))}}, 2)
								pySetItem(pyLoadLocal(v_part, "part"), pyLoadLocal(v_index, "index"), t100_unpack[0])
								pySetItem(pyLoadLocal(v_part, "part"), pyLoadLocal(v_chosen, "chosen"), t100_unpack[1])
							})
							if t99_code == 1 {
								break
							}
						}
					} else {
						if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(2))) {
							v_offset = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil)}, nil)
							v_part = pyBinOp("+", pySubscript(pyLoadLocal(v_part, "part"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_part, "part"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil}))
						}
					}
					panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_part, "part"), pyLoadLocal(v_rest, "rest"))})
				}
				v_start = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_length, "length"))
				v_part = pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: nil})}, nil)
				if pyTruthy(pyEq(v_name, "random_shuffle_suffix")) {
					t101_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
					for {
						t103_item, t104_ok := t101_iter.next()
						if !t104_ok {
							break
						}
						v_index = t103_item
						t105_code := pyRunLoopBody(func() {
							v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
							t106_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_part, "part"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_part, "part"), pyLoadLocal(v_index, "index"))}}, 2)
							pySetItem(pyLoadLocal(v_part, "part"), pyLoadLocal(v_index, "index"), t106_unpack[0])
							pySetItem(pyLoadLocal(v_part, "part"), pyLoadLocal(v_chosen, "chosen"), t106_unpack[1])
						})
						if t105_code == 1 {
							break
						}
					}
				} else {
					if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(2))) {
						v_offset = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil)}, nil)
						v_part = pyBinOp("+", pySubscript(pyLoadLocal(v_part, "part"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_part, "part"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil}))
					}
				}
				panic(pyReturnSignal{value: pyBinOp("+", pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_start, "start"), step: nil}), pyLoadLocal(v_part, "part"))})
			}
			if pyTruthy(pyEq(v_name, "random_interleave_halves")) {
				v_first_start = pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)
				v_middle = pyBinOp("//", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1)), pyInt(2))
				v_first = pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: nil, stop: pyLoadLocal(v_middle, "middle"), step: nil})
				v_second = pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: nil, step: nil})
				if pyTruthy((!pyTruthy(pyLoadLocal(v_first_start, "first_start")))) {
					t107_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_second, "second"), pyLoadLocal(v_first, "first")}}, 2)
					v_first = t107_unpack[0]
					v_second = t107_unpack[1]
				}
				v_result = &pyList{items: []any{}}
				t108_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("max"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_first, "first")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_second, "second")}, nil)}, nil)}, nil))
				for {
					t110_item, t111_ok := t108_iter.next()
					if !t111_ok {
						break
					}
					v_index = t110_item
					t112_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_first, "first")}, nil))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_first, "first"), pyLoadLocal(v_index, "index"))}, nil)
						}
						if pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_second, "second")}, nil))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pySubscript(pyLoadLocal(v_second, "second"), pyLoadLocal(v_index, "index"))}, nil)
						}
					})
					if t112_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_shuffle_even", "random_shuffle_odd"}}, v_name)) {
				v_offset = pyCond(pyTruthy(pyEq(v_name, "random_shuffle_even")), func() any { return pyInt(0) }, func() any { return pyInt(1) })
				v_positions = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_offset, "offset"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(2)}, nil)}, nil)
				v_part = func() any {
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t113_iter := pyIterate(pyLoadLocal(v_positions, "positions"))
					for {
						t114_item, t115_ok := t113_iter.next()
						if !t115_ok {
							break
						}
						v_position = t114_item
						items = append(items, pySubscript(pyLoadLocal(v_items, "items"), pyLoadLocal(v_position, "position")))
					}
					return &pyList{items: items}
				}()
				t116_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t118_item, t119_ok := t116_iter.next()
					if !t119_ok {
						break
					}
					v_index = t118_item
					t120_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t121_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_part, "part"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_part, "part"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_part, "part"), pyLoadLocal(v_index, "index"), t121_unpack[0])
						pySetItem(pyLoadLocal(v_part, "part"), pyLoadLocal(v_chosen, "chosen"), t121_unpack[1])
					})
					if t120_code == 1 {
						break
					}
				}
				v_shuffled = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				t122_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_part, "part")}, pyKwargs("strict", true)))
				for {
					t124_item, t125_ok := t122_iter.next()
					if !t125_ok {
						break
					}
					t126_unpack := pyUnpack(t124_item, 2)
					v_position = t126_unpack[0]
					v_item = t126_unpack[1]
					t127_code := pyRunLoopBody(func() {
						pySetItem(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_position, "position"), pyLoadLocal(v_item, "item"))
					})
					if t127_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_shuffled, "shuffled")})
			}
			if pyTruthy(pyEq(v_name, "random_shuffle_pairs")) {
				v_paired = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				t128_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_paired, "paired")}, nil), pyInt(1)), pyInt(2)}, nil))
				for {
					t130_item, t131_ok := t128_iter.next()
					if !t131_ok {
						break
					}
					v_index = t130_item
					t132_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)) {
							t133_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_paired, "paired"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))), pySubscript(pyLoadLocal(v_paired, "paired"), pyLoadLocal(v_index, "index"))}}, 2)
							pySetItem(pyLoadLocal(v_paired, "paired"), pyLoadLocal(v_index, "index"), t133_unpack[0])
							pySetItem(pyLoadLocal(v_paired, "paired"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), t133_unpack[1])
						}
					})
					if t132_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_paired, "paired")})
			}
			if pyTruthy(pyEq(v_name, "random_permute_blocks")) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の大きさは 1 以上で書いてください")}, nil))
				}
				v_blocks = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t134_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_size, "size")}, nil))
					for {
						t135_item, t136_ok := t134_iter.next()
						if !t136_ok {
							break
						}
						v_index = t135_item
						items = append(items, pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyLoadLocal(v_size, "size")), step: nil}))
					}
					return &pyList{items: items}
				}()
				t137_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_blocks, "blocks")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t139_item, t140_ok := t137_iter.next()
					if !t140_ok {
						break
					}
					v_index = t139_item
					t141_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t142_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_blocks, "blocks"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_blocks, "blocks"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_blocks, "blocks"), pyLoadLocal(v_index, "index"), t142_unpack[0])
						pySetItem(pyLoadLocal(v_blocks, "blocks"), pyLoadLocal(v_chosen, "chosen"), t142_unpack[1])
					})
					if t141_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_block any = pyUnbound
					_ = v_block
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t143_iter := pyIterate(pyLoadLocal(v_blocks, "blocks"))
					for {
						t144_item, t145_ok := t143_iter.next()
						if !t145_ok {
							break
						}
						v_block = t144_item
						t146_iter := pyIterate(pyLoadLocal(v_block, "block"))
						for {
							t147_item, t148_ok := t146_iter.next()
							if !t148_ok {
								break
							}
							v_item = t147_item
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_tournament")) {
				v_entrants = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(2))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_entrants, "entrants")})
				}
				t149_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t151_item, t152_ok := t149_iter.next()
					if !t152_ok {
						break
					}
					v_index = t151_item
					t153_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t154_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_index, "index"), t154_unpack[0])
						pySetItem(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_chosen, "chosen"), t154_unpack[1])
					})
					if t153_code == 1 {
						break
					}
				}
				v_winners = &pyList{items: []any{}}
				t155_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(1)), pyInt(2)}, nil))
				for {
					t157_item, t158_ok := t155_iter.next()
					if !t158_ok {
						break
					}
					v_index = t157_item
					t159_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)) {
							_ = pyCall(pyAttr(pyLoadLocal(v_winners, "winners"), "append"), []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_index, "index"))}, nil)
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_winners, "winners"), "append"), []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)))}, nil)
						}
					})
					if t159_code == 1 {
						break
					}
				}
				if pyTruthy(pyEq(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(2)), pyInt(1))) {
					_ = pyCall(pyAttr(pyLoadLocal(v_winners, "winners"), "append"), []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyUnary("-", pyInt(1)))}, nil)
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_winners, "winners")})
			}
			if pyTruthy(pyEq(v_name, "random_partition")) {
				v_groups = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "グループ数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_groups, "groups"), pyInt(1)), func() any { return pyCompareOp(">", pyLoadLocal(v_groups, "groups"), pyInt(10000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_partition のグループ数は 1 から 10000 までで書いてください")}, nil))
				}
				v_shuffled = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				t160_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shuffled, "shuffled")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t162_item, t163_ok := t160_iter.next()
					if !t163_ok {
						break
					}
					v_index = t162_item
					t164_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t165_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_index, "index"), t165_unpack[0])
						pySetItem(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_chosen, "chosen"), t165_unpack[1])
					})
					if t164_code == 1 {
						break
					}
				}
				v_result = func() any {
					var v__ any = pyUnbound
					_ = v__
					var items []any
					t166_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_groups, "groups")}, nil))
					for {
						t167_item, t168_ok := t166_iter.next()
						if !t168_ok {
							break
						}
						v__ = t167_item
						items = append(items, &pyList{items: []any{}})
					}
					return &pyList{items: items}
				}()
				t169_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_shuffled, "shuffled")}, nil))
				for {
					t171_item, t172_ok := t169_iter.next()
					if !t172_ok {
						break
					}
					t173_unpack := pyUnpack(t171_item, 2)
					v_index = t173_unpack[0]
					v_item = t173_unpack[1]
					t174_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pySubscript(pyLoadLocal(v_result, "result"), pyBinOp("%", pyLoadLocal(v_index, "index"), pyLoadLocal(v_groups, "groups"))), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					})
					if t174_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyEq(v_name, "random_derangement")) {
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_derangement は要素が 1 個のリストでは元の位置を避けられません")}, nil))
				}
				v_positions = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, nil)
				t175_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_positions, "positions")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t177_item, t178_ok := t175_iter.next()
					if !t178_ok {
						break
					}
					v_index = t177_item
					t179_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t180_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"), t180_unpack[0])
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen"), t180_unpack[1])
					})
					if t179_code == 1 {
						break
					}
				}
				v_fixed = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t181_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_positions, "positions")}, nil))
					for {
						t182_item, t183_ok := t181_iter.next()
						if !t183_ok {
							break
						}
						t184_unpack := pyUnpack(t182_item, 2)
						v_index = t184_unpack[0]
						v_position = t184_unpack[1]
						if pyTruthy(pyEq(pyLoadLocal(v_index, "index"), pyLoadLocal(v_position, "position"))) {
							items = append(items, pyLoadLocal(v_index, "index"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_fixed, "fixed")}, nil), pyInt(1))) {
					v_target = pySubscript(pyLoadLocal(v_fixed, "fixed"), pyInt(0))
					v_other = pyCond(pyTruthy((!pyEq(pyLoadLocal(v_target, "target"), pyInt(0)))), func() any { return pyInt(0) }, func() any { return pyInt(1) })
					t185_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_other, "other")), pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_target, "target"))}}, 2)
					pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_target, "target"), t185_unpack[0])
					pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_other, "other"), t185_unpack[1])
				} else {
					if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_fixed, "fixed")}, nil), pyInt(1))) {
						v_rotated = pyBinOp("+", pySubscript(pyLoadLocal(v_fixed, "fixed"), &pySlice{start: pyInt(1), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_fixed, "fixed"), &pySlice{start: nil, stop: pyInt(1), step: nil}))
						t186_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_fixed, "fixed"), pyLoadLocal(v_rotated, "rotated")}, pyKwargs("strict", true)))
						for {
							t188_item, t189_ok := t186_iter.next()
							if !t189_ok {
								break
							}
							t190_unpack := pyUnpack(t188_item, 2)
							v_index = t190_unpack[0]
							v_position = t190_unpack[1]
							t191_code := pyRunLoopBody(func() {
								pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"), pyLoadLocal(v_position, "position"))
							})
							if t191_code == 1 {
								break
							}
						}
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t192_iter := pyIterate(pyLoadLocal(v_positions, "positions"))
					for {
						t193_item, t194_ok := t192_iter.next()
						if !t194_ok {
							break
						}
						v_position = t193_item
						items = append(items, pySubscript(pyLoadLocal(v_items, "items"), pyLoadLocal(v_position, "position")))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"random_shuffle_blocks", "random_reverse_blocks", "random_rotate_blocks"}}, v_name)) {
				v_size = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の大きさは 1 以上で書いてください")}, nil))
				}
				v_blocks = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t195_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_size, "size")}, nil))
					for {
						t196_item, t197_ok := t195_iter.next()
						if !t197_ok {
							break
						}
						v_index = t196_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyLoadLocal(v_size, "size")), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()
				t198_iter := pyIterate(pyLoadLocal(v_blocks, "blocks"))
				for {
					t200_item, t201_ok := t198_iter.next()
					if !t201_ok {
						break
					}
					v_block = t200_item
					t202_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(v_name, "random_shuffle_blocks")) {
							t203_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_block, "block")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
							for {
								t205_item, t206_ok := t203_iter.next()
								if !t206_ok {
									break
								}
								v_index = t205_item
								t207_code := pyRunLoopBody(func() {
									v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
									t208_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_block, "block"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_block, "block"), pyLoadLocal(v_index, "index"))}}, 2)
									pySetItem(pyLoadLocal(v_block, "block"), pyLoadLocal(v_index, "index"), t208_unpack[0])
									pySetItem(pyLoadLocal(v_block, "block"), pyLoadLocal(v_chosen, "chosen"), t208_unpack[1])
								})
								if t207_code == 1 {
									break
								}
							}
						} else {
							if pyTruthy(pyEq(v_name, "random_reverse_blocks")) {
								if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)) {
									_ = pyCall(pyAttr(pyLoadLocal(v_block, "block"), "reverse"), nil, nil)
								}
							} else {
								v_offset = pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_block, "block")}, nil)}, nil)
								pySetItem(pyLoadLocal(v_block, "block"), &pySlice{start: nil, stop: nil, step: nil}, pyBinOp("+", pySubscript(pyLoadLocal(v_block, "block"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_block, "block"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil})))
							}
						}
					})
					if t202_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_block any = pyUnbound
					_ = v_block
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t209_iter := pyIterate(pyLoadLocal(v_blocks, "blocks"))
					for {
						t210_item, t211_ok := t209_iter.next()
						if !t211_ok {
							break
						}
						v_block = t210_item
						t212_iter := pyIterate(pyLoadLocal(v_block, "block"))
						for {
							t213_item, t214_ok := t212_iter.next()
							if !t214_ok {
								break
							}
							v_item = t213_item
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_shuffle_triples")) {
				v_triples = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t215_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyInt(3)}, nil))
					for {
						t216_item, t217_ok := t215_iter.next()
						if !t217_ok {
							break
						}
						v_index = t216_item
						items = append(items, pyCall(pyBuiltin("list"), []any{pySubscript(pyLoadLocal(v_items, "items"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(3)), step: nil})}, nil))
					}
					return &pyList{items: items}
				}()
				t218_iter := pyIterate(pyLoadLocal(v_triples, "triples"))
				for {
					t220_item, t221_ok := t218_iter.next()
					if !t221_ok {
						break
					}
					v_triple = t220_item
					t222_code := pyRunLoopBody(func() {
						t223_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_triple, "triple")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
						for {
							t225_item, t226_ok := t223_iter.next()
							if !t226_ok {
								break
							}
							v_index = t225_item
							t227_code := pyRunLoopBody(func() {
								v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
								t228_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_triple, "triple"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_triple, "triple"), pyLoadLocal(v_index, "index"))}}, 2)
								pySetItem(pyLoadLocal(v_triple, "triple"), pyLoadLocal(v_index, "index"), t228_unpack[0])
								pySetItem(pyLoadLocal(v_triple, "triple"), pyLoadLocal(v_chosen, "chosen"), t228_unpack[1])
							})
							if t227_code == 1 {
								break
							}
						}
					})
					if t222_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var v_triple any = pyUnbound
					_ = v_triple
					var items []any
					t229_iter := pyIterate(pyLoadLocal(v_triples, "triples"))
					for {
						t230_item, t231_ok := t229_iter.next()
						if !t231_ok {
							break
						}
						v_triple = t230_item
						t232_iter := pyIterate(pyLoadLocal(v_triple, "triple"))
						for {
							t233_item, t234_ok := t232_iter.next()
							if !t234_ok {
								break
							}
							v_item = t233_item
							items = append(items, pyLoadLocal(v_item, "item"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_knockout")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_knockout の空のリストからは選べません")}, nil))
				}
				v_entrants = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
				t235_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
				for {
					t237_item, t238_ok := t235_iter.next()
					if !t238_ok {
						break
					}
					v_index = t237_item
					t239_code := pyRunLoopBody(func() {
						v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
						t240_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_index, "index"), t240_unpack[0])
						pySetItem(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_chosen, "chosen"), t240_unpack[1])
					})
					if t239_code == 1 {
						break
					}
				}
				for pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(1))) {
					t242_code := pyRunLoopBody(func() {
						v_winners = &pyList{items: []any{}}
						t243_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(1)), pyInt(2)}, nil))
						for {
							t245_item, t246_ok := t243_iter.next()
							if !t246_ok {
								break
							}
							v_index = t245_item
							t247_code := pyRunLoopBody(func() {
								if pyTruthy(pyCompareOp("<", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), 0.5)) {
									_ = pyCall(pyAttr(pyLoadLocal(v_winners, "winners"), "append"), []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyLoadLocal(v_index, "index"))}, nil)
								} else {
									_ = pyCall(pyAttr(pyLoadLocal(v_winners, "winners"), "append"), []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)))}, nil)
								}
							})
							if t247_code == 1 {
								break
							}
						}
						if pyTruthy(pyEq(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entrants, "entrants")}, nil), pyInt(2)), pyInt(1))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_winners, "winners"), "append"), []any{pySubscript(pyLoadLocal(v_entrants, "entrants"), pyUnary("-", pyInt(1)))}, nil)
						}
						v_entrants = pyLoadLocal(v_winners, "winners")
					})
					if t242_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_entrants, "entrants"), pyInt(0))})
			}
			if pyTruthy(pyEq(v_name, "random_choices")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyInt(1000000)) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_choices の個数は 0 から 1000000 までで書いてください")}, nil))
				}
				if pyTruthy(pyAnd(pyLoadLocal(v_count, "count"), func() any { return (!pyTruthy(pyLoadLocal(v_items, "items"))) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_choices の空のリストからは選べません")}, nil))
				}
				panic(pyReturnSignal{value: func() any {
					var v__ any = pyUnbound
					_ = v__
					var items []any
					t248_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
					for {
						t249_item, t250_ok := t248_iter.next()
						if !t250_ok {
							break
						}
						v__ = t249_item
						items = append(items, pySubscript(pyLoadLocal(v_items, "items"), pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "random_choice")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_items, "items")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_choice の空のリストからは選べません")}, nil))
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_items, "items"), pyCall(pyAttr(v_self, "_random_below"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil))})
			}
			if pyTruthy(pyEq(v_name, "random_sample")) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": random_sample の個数は 0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), 0, ""), " までで書いてください")}, nil))
				}
				v_positions = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil)}, nil)}, nil)
				t251_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
				for {
					t253_item, t254_ok := t251_iter.next()
					if !t254_ok {
						break
					}
					v_index = t253_item
					t255_code := pyRunLoopBody(func() {
						v_chosen = pyBinOp("+", pyLoadLocal(v_index, "index"), pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_items, "items")}, nil), pyLoadLocal(v_index, "index"))}, nil))
						t256_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"))}}, 2)
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_index, "index"), t256_unpack[0])
						pySetItem(pyLoadLocal(v_positions, "positions"), pyLoadLocal(v_chosen, "chosen"), t256_unpack[1])
					})
					if t255_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_position any = pyUnbound
					_ = v_position
					var items []any
					t257_iter := pyIterate(pySubscript(pyLoadLocal(v_positions, "positions"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil}))
					for {
						t258_item, t259_ok := t257_iter.next()
						if !t259_ok {
							break
						}
						v_position = t258_item
						items = append(items, pySubscript(pyLoadLocal(v_items, "items"), pyLoadLocal(v_position, "position")))
					}
					return &pyList{items: items}
				}()})
			}
			v_shuffled = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_items, "items")}, nil)
			t260_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_shuffled, "shuffled")}, nil), pyInt(1)), pyInt(0), pyUnary("-", pyInt(1))}, nil))
			for {
				t262_item, t263_ok := t260_iter.next()
				if !t263_ok {
					break
				}
				v_index = t262_item
				t264_code := pyRunLoopBody(func() {
					v_chosen = pyCall(pyAttr(v_self, "_random_below"), []any{pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1))}, nil)
					t265_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_chosen, "chosen")), pySubscript(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_index, "index"))}}, 2)
					pySetItem(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_index, "index"), t265_unpack[0])
					pySetItem(pyLoadLocal(v_shuffled, "shuffled"), pyLoadLocal(v_chosen, "chosen"), t265_unpack[1])
				})
				if t264_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_shuffled, "shuffled")})
		})
	}}, "_checked_weights": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t266_bound := pyBind("_checked_weights", []string{"items", "weights", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t266_bound
		v_items := t266_bound[0]
		v_weights := t266_bound[1]
		v_line := t266_bound[2]
		v_name := t266_bound[3]
		var v_checked any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		var v_weight any = pyUnbound
		_ = v_checked
		_ = v_items
		_ = v_line
		_ = v_name
		_ = v_self
		_ = v_total
		_ = v_value
		_ = v_weight
		_ = v_weights
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(v_items))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の空のリストからは選べません")}, nil))
			}
			if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{v_weights}, nil), pyCall(pyBuiltin("len"), []any{v_items}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の重みは候補と同じ個数で書いてください")}, nil))
			}
			v_checked = &pyList{items: []any{}}
			t267_iter := pyIterate(v_weights)
			for {
				t269_item, t270_ok := t267_iter.next()
				if !t270_ok {
					break
				}
				v_weight = t269_item
				t271_code := pyRunLoopBody(func() {
					v_value = pyCall(pyAttr(v_self, "_finite_bound"), []any{pyLoadLocal(v_weight, "weight"), v_line, v_name, "重み"}, nil)
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_value, "value"), pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の重みは0 以上で書いてください")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_checked, "checked"), "append"), []any{pyLoadLocal(v_value, "value")}, nil)
				})
				if t271_code == 1 {
					break
				}
			}
			v_total = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_math, "math"), "fsum"), []any{pyLoadLocal(v_checked, "checked")}, nil)
			if pyTruthy(pyOr(pyCompareOp("<=", pyLoadLocal(v_total, "total"), pyInt(0)), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_random_math, "math"), "isfinite"), []any{pyLoadLocal(v_total, "total")}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の重みの合計は正の有限の数値で書いてください")}, nil))
			}
			panic(pyReturnSignal{value: &pyTuple{items: []any{pyLoadLocal(v_checked, "checked"), pyLoadLocal(v_total, "total")}}})
		})
	}}, "_weighted_pick": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t272_bound := pyBind("_weighted_pick", []string{"items", "checked", "total"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t272_bound
		v_items := t272_bound[0]
		v_checked := t272_bound[1]
		v_total := t272_bound[2]
		var v_item any = pyUnbound
		var v_point any = pyUnbound
		var v_running any = pyUnbound
		var v_weight any = pyUnbound
		_ = v_checked
		_ = v_item
		_ = v_items
		_ = v_point
		_ = v_running
		_ = v_self
		_ = v_total
		_ = v_weight
		return pyRunFunc(func() {
			v_point = pyBinOp("*", pyCall(pyAttr(v_self, "_random_unit"), nil, nil), v_total)
			v_running = 0.0
			t273_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{v_items, v_checked}, pyKwargs("strict", true)))
			for {
				t275_item, t276_ok := t273_iter.next()
				if !t276_ok {
					break
				}
				t277_unpack := pyUnpack(t275_item, 2)
				v_item = t277_unpack[0]
				v_weight = t277_unpack[1]
				t278_code := pyRunLoopBody(func() {
					v_running = pyAugAssign("+", pyLoadLocal(v_running, "running"), pyLoadLocal(v_weight, "weight"))
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_point, "point"), pyLoadLocal(v_running, "running"))) {
						panic(pyReturnSignal{value: pyLoadLocal(v_item, "item")})
					}
				})
				if t278_code == 1 {
					break
				}
			}
			t279_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyCall(pyBuiltin("reversed"), []any{v_items}, nil), pyCall(pyBuiltin("reversed"), []any{v_checked}, nil)}, pyKwargs("strict", true)))
			for {
				t281_item, t282_ok := t279_iter.next()
				if !t282_ok {
					break
				}
				t283_unpack := pyUnpack(t281_item, 2)
				v_item = t283_unpack[0]
				v_weight = t283_unpack[1]
				t284_code := pyRunLoopBody(func() {
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_weight, "weight"), pyInt(0))) {
						panic(pyReturnSignal{value: pyLoadLocal(v_item, "item")})
					}
				})
				if t284_code == 1 {
					break
				}
			}
			pyRaise(pyCall(pyBuiltin("AssertionError"), []any{"unreachable"}, nil))
		})
	}}, "_probability": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t285_bound := pyBind("_probability", []string{"value", "line", "name", "label"}, []any{"確率"}, []string{}, []any{}, args, kwargs)
		_ = t285_bound
		v_value := t285_bound[0]
		v_line := t285_bound[1]
		v_name := t285_bound[2]
		v_label := t285_bound[3]
		var v_result any = pyUnbound
		_ = v_label
		_ = v_line
		_ = v_name
		_ = v_result
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_result = pyCall(pyAttr(v_self, "_finite_bound"), []any{v_value, v_line, v_name, v_label}, nil)
			if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_result, "result"), pyInt(0)), func() any { return pyCompareOp(">", pyLoadLocal(v_result, "result"), pyInt(1)) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_random_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_label, 0, ""), "は 0 から 1 までで書いてください")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}}, t1_classVars)
	asl__evaluator_random__RandomMixin = t286_class
}
