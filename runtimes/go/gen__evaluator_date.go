// 📌 生成コード: src/asl/_evaluator_date.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_date_AslRuntimeError any = pyUnbound
var asl__evaluator_date__DATE_TEXT any = pyUnbound
var asl__evaluator_date__DateMixin any = pyUnbound
var asl__evaluator_date__LIST_RESULT_LIMIT any = pyUnbound
var asl__evaluator_date__TIME_TEXT any = pyUnbound
var asl__evaluator_date__WEEKDAY_NAMES any = pyUnbound
var asl__evaluator_date_datetime any = pyUnbound

func aslInit__evaluator_date() {
	__name__ := "asl._evaluator_date"
	_ = __name__
	asl__evaluator_date_datetime = pyModuleOf("datetime")
	asl__evaluator_date__DATE_TEXT = pyLoadGlobal(asl__evaluator_common__DATE_TEXT, "_DATE_TEXT")
	asl__evaluator_date__LIST_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT")
	asl__evaluator_date__TIME_TEXT = pyLoadGlobal(asl__evaluator_common__TIME_TEXT, "_TIME_TEXT")
	asl__evaluator_date__WEEKDAY_NAMES = pyLoadGlobal(asl__evaluator_common__WEEKDAY_NAMES, "_WEEKDAY_NAMES")
	asl__evaluator_date_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	t1_classVars := map[string]any{}
	t286_class := pyMakeClass("_DateMixin", []any{}, map[string]*pyMethod{"_date_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_date_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v__ any = pyUnbound
		var v_age any = pyUnbound
		var v_amount any = pyUnbound
		var v_base any = pyUnbound
		var v_birth any = pyUnbound
		var v_bounds any = pyUnbound
		var v_cells any = pyUnbound
		var v_chosen any = pyUnbound
		var v_chosen_has_time any = pyUnbound
		var v_count any = pyUnbound
		var v_day any = pyUnbound
		var v_days any = pyUnbound
		var v_difference any = pyUnbound
		var v_elapsed any = pyUnbound
		var v_elapsed_days any = pyUnbound
		var v_end any = pyUnbound
		var v_end_year any = pyUnbound
		var v_era any = pyUnbound
		var v_era_year any = pyUnbound
		var v_first any = pyUnbound
		var v_first_day any = pyUnbound
		var v_first_end any = pyUnbound
		var v_first_index any = pyUnbound
		var v_first_month any = pyUnbound
		var v_first_start any = pyUnbound
		var v_fiscal any = pyUnbound
		var v_full_weeks any = pyUnbound
		var v_half_index any = pyUnbound
		var v_has_time any = pyUnbound
		var v_hour any = pyUnbound
		var v_index any = pyUnbound
		var v_is_leap_year any = pyUnbound
		var v_iso any = pyUnbound
		var v_label any = pyUnbound
		var v_labels any = pyUnbound
		var v_last any = pyUnbound
		var v_last_index any = pyUnbound
		var v_last_month any = pyUnbound
		var v_last_week any = pyUnbound
		var v_leap_years any = pyUnbound
		var v_leap_years_through any = pyUnbound
		var v_lower any = pyUnbound
		var v_lower_has_time any = pyUnbound
		var v_matched any = pyUnbound
		var v_matches any = pyUnbound
		var v_minute any = pyUnbound
		var v_moment any = pyUnbound
		var v_moments any = pyUnbound
		var v_month any = pyUnbound
		var v_month_days any = pyUnbound
		var v_months any = pyUnbound
		var v_nth any = pyUnbound
		var v_offset any = pyUnbound
		var v_on any = pyUnbound
		var v_ordinal any = pyUnbound
		var v_overlap_end any = pyUnbound
		var v_overlap_start any = pyUnbound
		var v_parts any = pyUnbound
		var v_pattern any = pyUnbound
		var v_period_days any = pyUnbound
		var v_period_index any = pyUnbound
		var v_period_months any = pyUnbound
		var v_quarter_days any = pyUnbound
		var v_quarter_index any = pyUnbound
		var v_rest any = pyUnbound
		var v_second any = pyUnbound
		var v_second_end any = pyUnbound
		var v_second_start any = pyUnbound
		var v_seconds any = pyUnbound
		var v_shifted any = pyUnbound
		var v_sign any = pyUnbound
		var v_span any = pyUnbound
		var v_start any = pyUnbound
		var v_start_index any = pyUnbound
		var v_start_year any = pyUnbound
		var v_target any = pyUnbound
		var v_text any = pyUnbound
		var v_unit any = pyUnbound
		var v_upper any = pyUnbound
		var v_upper_has_time any = pyUnbound
		var v_value any = pyUnbound
		var v_week any = pyUnbound
		var v_weekday any = pyUnbound
		var v_weekend any = pyUnbound
		var v_weeks any = pyUnbound
		var v_whole any = pyUnbound
		var v_year any = pyUnbound
		var v_year_days any = pyUnbound
		_ = v__
		_ = v_age
		_ = v_amount
		_ = v_base
		_ = v_birth
		_ = v_bounds
		_ = v_cells
		_ = v_chosen
		_ = v_chosen_has_time
		_ = v_count
		_ = v_day
		_ = v_days
		_ = v_difference
		_ = v_elapsed
		_ = v_elapsed_days
		_ = v_end
		_ = v_end_year
		_ = v_era
		_ = v_era_year
		_ = v_first
		_ = v_first_day
		_ = v_first_end
		_ = v_first_index
		_ = v_first_month
		_ = v_first_start
		_ = v_fiscal
		_ = v_full_weeks
		_ = v_half_index
		_ = v_has_time
		_ = v_hour
		_ = v_index
		_ = v_is_leap_year
		_ = v_iso
		_ = v_label
		_ = v_labels
		_ = v_last
		_ = v_last_index
		_ = v_last_month
		_ = v_last_week
		_ = v_leap_years
		_ = v_leap_years_through
		_ = v_line
		_ = v_lower
		_ = v_lower_has_time
		_ = v_matched
		_ = v_matches
		_ = v_minute
		_ = v_moment
		_ = v_moments
		_ = v_month
		_ = v_month_days
		_ = v_months
		_ = v_name
		_ = v_nth
		_ = v_offset
		_ = v_on
		_ = v_ordinal
		_ = v_overlap_end
		_ = v_overlap_start
		_ = v_parts
		_ = v_pattern
		_ = v_period_days
		_ = v_period_index
		_ = v_period_months
		_ = v_quarter_days
		_ = v_quarter_index
		_ = v_rest
		_ = v_second
		_ = v_second_end
		_ = v_second_start
		_ = v_seconds
		_ = v_self
		_ = v_shifted
		_ = v_sign
		_ = v_span
		_ = v_start
		_ = v_start_index
		_ = v_start_year
		_ = v_target
		_ = v_text
		_ = v_unit
		_ = v_upper
		_ = v_upper_has_time
		_ = v_value
		_ = v_values
		_ = v_week
		_ = v_weekday
		_ = v_weekend
		_ = v_weeks
		_ = v_whole
		_ = v_year
		_ = v_year_days
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "today")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(v_self, "_current_moment"), nil, nil), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "now")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyCall(pyAttr(v_self, "_current_moment"), nil, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"date", "datetime"}}, v_name)) {
				v_labels = &pyTuple{items: []any{"年", "月", "日", "時", "分", "秒"}}
				v_parts = func() any {
					var v_label any = pyUnbound
					_ = v_label
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t3_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{v_values, pyLoadLocal(v_labels, "labels")}, pyKwargs("strict", false)))
					for {
						t4_item, t5_ok := t3_iter.next()
						if !t5_ok {
							break
						}
						t6_unpack := pyUnpack(t4_item, 2)
						v_value = t6_unpack[0]
						v_label = t6_unpack[1]
						items = append(items, pyCall(pyAttr(v_self, "_require_integer"), []any{pyLoadLocal(v_value, "value"), v_line, v_name, pyLoadLocal(v_label, "label")}, nil))
					}
					return &pyList{items: items}
				}()
				v_moment = pyCall(pyAttr(v_self, "_make_moment"), []any{pyLoadLocal(v_parts, "parts"), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "date")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil), "isoformat"), nil, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_moment, "moment")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"year", "month", "day", "hour", "minute", "second", "weekday"}}, v_name)) {
				t7_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t7_unpack[0]
				v__ = t7_unpack[1]
				if pyTruthy(pyEq(v_name, "weekday")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadGlobal(asl__evaluator_date__WEEKDAY_NAMES, "_WEEKDAY_NAMES"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil))})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("getattr"), []any{pyLoadLocal(v_moment, "moment"), v_name}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"add_months", "add_years"}}, v_name)) {
				t8_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t8_unpack[0]
				v_has_time = t8_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_months = pyCond(pyTruthy(pyEq(v_name, "add_months")), func() any { return pyLoadLocal(v_amount, "amount") }, func() any { return pyBinOp("*", pyLoadLocal(v_amount, "amount"), pyInt(12)) })
				v_shifted = pyCall(pyAttr(v_self, "_shift_months"), []any{pyLoadLocal(v_moment, "moment"), pyLoadLocal(v_months, "months")}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_shifted, "shifted"), nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"add_days", "add_weeks", "add_hours", "add_minutes", "add_seconds"}}, v_name)) {
				t9_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t9_unpack[0]
				v_has_time = t9_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_unit = pyCall(pyAttr(v_name, "removeprefix"), []any{"add_"}, nil)
				func() {
					defer func() {
						t11_exc := recover()
						if t11_exc == nil {
							return
						}
						if pyExcMatches(t11_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t11_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
							return
						}
						panic(t11_exc)
					}()
					v_shifted = pyBinOp("+", pyLoadLocal(v_moment, "moment"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs(nil, pyDictLiteral(pyLoadLocal(v_unit, "unit"), pyLoadLocal(v_amount, "amount")))))
				}()
				if pyTruthy(pyOr(pyLoadLocal(v_has_time, "has_time"), func() any { return (!pyContains(&pyTuple{items: []any{"days", "weeks"}}, pyLoadLocal(v_unit, "unit"))) })) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"months_between", "years_between"}}, v_name)) {
				t12_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t12_unpack[0]
				v__ = t12_unpack[1]
				t13_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t13_unpack[0]
				v__ = t13_unpack[1]
				v_months = pyCall(pyAttr(v_self, "_complete_months"), []any{pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil)}, nil)
				if pyTruthy(pyEq(v_name, "months_between")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_months, "months")})
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_months, "months"), pyInt(0))), func() any { return pyBinOp("//", pyLoadLocal(v_months, "months"), pyInt(12)) }, func() any {
					return pyUnary("-", pyBinOp("//", pyUnary("-", pyLoadLocal(v_months, "months")), pyInt(12)))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"weekday_number", "is_weekend", "is_leap_year", "days_in_month", "start_of_month", "end_of_month"}}, v_name)) {
				t14_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t14_unpack[0]
				v_has_time = t14_unpack[1]
				if pyTruthy(pyEq(v_name, "weekday_number")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "isoweekday"), nil, nil)})
				}
				if pyTruthy(pyEq(v_name, "is_weekend")) {
					panic(pyReturnSignal{value: pyCompareOp(">=", pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil), pyInt(5))})
				}
				if pyTruthy(pyEq(v_name, "is_leap_year")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "days_in_month")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyAttr(pyLoadLocal(v_moment, "moment"), "month")}, nil)})
				}
				if pyTruthy(pyEq(v_name, "start_of_month")) {
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("day", pyInt(1)))
				} else {
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("day", pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyAttr(pyLoadLocal(v_moment, "moment"), "month")}, nil)))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"weekday_short", "is_weekday", "day_of_year", "week_of_year", "quarter", "date_text"}}, v_name)) {
				t15_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t15_unpack[0]
				v__ = t15_unpack[1]
				if pyTruthy(pyEq(v_name, "weekday_short")) {
					panic(pyReturnSignal{value: pySubscript(pySubscript(pyLoadGlobal(asl__evaluator_date__WEEKDAY_NAMES, "_WEEKDAY_NAMES"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil)), pyInt(0))})
				}
				if pyTruthy(pyEq(v_name, "is_weekday")) {
					panic(pyReturnSignal{value: pyCompareOp("<", pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil), pyInt(5))})
				}
				if pyTruthy(pyEq(v_name, "day_of_year")) {
					panic(pyReturnSignal{value: pyAttr(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "timetuple"), nil, nil), "tm_yday")})
				}
				if pyTruthy(pyEq(v_name, "week_of_year")) {
					panic(pyReturnSignal{value: pySubscript(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "isocalendar"), nil, nil), pyInt(1))})
				}
				if pyTruthy(pyEq(v_name, "quarter")) {
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), pyInt(3)), pyInt(1))})
				}
				panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyAttr(pyLoadLocal(v_moment, "moment"), "year"), 0, ""), "年", pyFStrValue(pyAttr(pyLoadLocal(v_moment, "moment"), "month"), 0, ""), "月", pyFStrValue(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), 0, ""), "日（", pyFStrValue(pySubscript(pyLoadGlobal(asl__evaluator_date__WEEKDAY_NAMES, "_WEEKDAY_NAMES"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil)), 0, ""), "）")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_week", "end_of_week", "start_of_year", "end_of_year"}}, v_name)) {
				t16_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t16_unpack[0]
				v_has_time = t16_unpack[1]
				if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_week", "end_of_week"}}, v_name)) {
					v_offset = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil)
					if pyTruthy(pyEq(v_name, "end_of_week")) {
						v_offset = pyAugAssign("-", pyLoadLocal(v_offset, "offset"), pyInt(6))
					}
					func() {
						defer func() {
							t18_exc := recover()
							if t18_exc == nil {
								return
							}
							if pyExcMatches(t18_exc, pyBuiltin("OverflowError")) {
								pyCurrentExc = append(pyCurrentExc, t18_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
								return
							}
							panic(t18_exc)
						}()
						v_shifted = pyBinOp("-", pyLoadLocal(v_moment, "moment"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyLoadLocal(v_offset, "offset"))))
					}()
				} else {
					if pyTruthy(pyEq(v_name, "start_of_year")) {
						v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("month", pyInt(1), "day", pyInt(1)))
					} else {
						v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("month", pyInt(12), "day", pyInt(31)))
					}
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"minutes_between", "hours_between", "weeks_between", "business_days_between"}}, v_name)) {
				t19_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t19_unpack[0]
				v__ = t19_unpack[1]
				t20_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t20_unpack[0]
				v__ = t20_unpack[1]
				if pyTruthy(pyEq(v_name, "weeks_between")) {
					v_days = pyAttr(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil)), "days")
					v_weeks = pyBinOp("//", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_days, "days")}, nil), pyInt(7))
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_days, "days"), pyInt(0))), func() any { return pyUnary("-", pyLoadLocal(v_weeks, "weeks")) }, func() any { return pyLoadLocal(v_weeks, "weeks") })})
				}
				if pyTruthy(pyEq(v_name, "business_days_between")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_business_days_between"), []any{pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil)}, nil)})
				}
				v_difference = pyBinOp("-", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start"))
				v_seconds = pyBinOp("+", pyBinOp("*", pyAttr(pyLoadLocal(v_difference, "difference"), "days"), pyInt(86400)), pyAttr(pyLoadLocal(v_difference, "difference"), "seconds"))
				v_unit = pyCond(pyTruthy(pyEq(v_name, "minutes_between")), func() any { return pyInt(60) }, func() any { return pyInt(3600) })
				v_whole = pyBinOp("//", pyCall(pyBuiltin("abs"), []any{pyLoadLocal(v_seconds, "seconds")}, nil), pyLoadLocal(v_unit, "unit"))
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_seconds, "seconds"), pyInt(0))), func() any { return pyUnary("-", pyLoadLocal(v_whole, "whole")) }, func() any { return pyLoadLocal(v_whole, "whole") })})
			}
			if pyTruthy(pyEq(v_name, "add_business_days")) {
				t21_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t21_unpack[0]
				v_has_time = t21_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_shifted = pyCall(pyAttr(v_self, "_shift_business_days"), []any{pyLoadLocal(v_moment, "moment"), pyLoadLocal(v_amount, "amount")}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_shifted, "shifted"), nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "duration_text")) {
				v_seconds = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "秒数"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_duration_text"), []any{pyLoadLocal(v_seconds, "seconds")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_valid_date", "is_valid_datetime"}}, v_name)) {
				v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_matched = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date__DATE_TEXT, "_DATE_TEXT"), "fullmatch"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "strip"), nil, nil)}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_matched, "matched"), nil)) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy((!pyEq((!pyIs(pySubscript(pyCall(pyAttr(pyLoadLocal(v_matched, "matched"), "groups"), nil, nil), pyInt(3)), nil)), pyEq(v_name, "is_valid_datetime")))) {
					panic(pyReturnSignal{value: false})
				}
				func() {
					defer func() {
						t23_exc := recover()
						if t23_exc == nil {
							return
						}
						if pyExcMatches(t23_exc, pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError")) {
							pyCurrentExc = append(pyCurrentExc, t23_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
							return
						}
						panic(t23_exc)
					}()
					_ = pyCall(pyAttr(v_self, "_parse_moment"), []any{pyLoadLocal(v_text, "text"), v_line, v_name}, nil)
				}()
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_before", "is_after", "is_same_day"}}, v_name)) {
				t24_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_first = t24_unpack[0]
				v__ = t24_unpack[1]
				t25_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_second = t25_unpack[0]
				v__ = t25_unpack[1]
				if pyTruthy(pyEq(v_name, "is_same_day")) {
					panic(pyReturnSignal{value: pyEq(pyCall(pyAttr(pyLoadLocal(v_first, "first"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_second, "second"), "date"), nil, nil))})
				}
				if pyTruthy(pyEq(v_name, "is_before")) {
					panic(pyReturnSignal{value: pyCompareOp("<", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))})
				}
				panic(pyReturnSignal{value: pyCompareOp(">", pyLoadLocal(v_first, "first"), pyLoadLocal(v_second, "second"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_between_dates", "clamp_date"}}, v_name)) {
				t26_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t26_unpack[0]
				v_has_time = t26_unpack[1]
				t27_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_lower = t27_unpack[0]
				v_lower_has_time = t27_unpack[1]
				t28_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil), 2)
				v_upper = t28_unpack[0]
				v_upper_has_time = t28_unpack[1]
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_upper, "upper"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の下限は上限以下で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "is_between_dates")) {
					panic(pyReturnSignal{value: func() bool {
						t29_cmp := pyLoadLocal(v_lower, "lower")
						t30_cmp := pyLoadLocal(v_moment, "moment")
						if !pyCompareOp("<=", t29_cmp, t30_cmp) {
							return false
						}
						t31_cmp := pyLoadLocal(v_upper, "upper")
						if !pyCompareOp("<=", t30_cmp, t31_cmp) {
							return false
						}
						return true
					}()})
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_moment, "moment"), pyLoadLocal(v_lower, "lower"))) {
					t32_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_lower, "lower"), pyLoadLocal(v_lower_has_time, "lower_has_time")}}, 2)
					v_chosen = t32_unpack[0]
					v_chosen_has_time = t32_unpack[1]
				} else {
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_moment, "moment"), pyLoadLocal(v_upper, "upper"))) {
						t33_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_upper, "upper"), pyLoadLocal(v_upper_has_time, "upper_has_time")}}, 2)
						v_chosen = t33_unpack[0]
						v_chosen_has_time = t33_unpack[1]
					} else {
						t34_unpack := pyUnpack(&pyTuple{items: []any{pyLoadLocal(v_moment, "moment"), pyLoadLocal(v_has_time, "has_time")}}, 2)
						v_chosen = t34_unpack[0]
						v_chosen_has_time = t34_unpack[1]
					}
				}
				if pyTruthy(pyLoadLocal(v_chosen_has_time, "chosen_has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_chosen, "chosen")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_chosen, "chosen"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "date_range")) {
				t35_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t35_unpack[0]
				v__ = t35_unpack[1]
				t36_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t36_unpack[0]
				v__ = t36_unpack[1]
				v_count = pyBinOp("+", pyAttr(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil)), "days"), pyInt(1))
				if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_count, "count"), pyInt(0))) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_count, "count"), pyLoadGlobal(asl__evaluator_date__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": date_range の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_date__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT"), 0, ""), " 個までです")}, nil))
				}
				v_first_day = pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil)
				panic(pyReturnSignal{value: func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var items []any
					t37_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_count, "count")}, nil))
					for {
						t38_item, t39_ok := t37_iter.next()
						if !t39_ok {
							break
						}
						v_offset = t38_item
						items = append(items, pyCall(pyAttr(pyBinOp("+", pyLoadLocal(v_first_day, "first_day"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyLoadLocal(v_offset, "offset")))), "isoformat"), nil, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "nth_weekday_of_month")) {
				v_year = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "年"}, nil)
				v_month = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "月"}, nil)
				v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "曜日番号"}, nil)
				v_nth = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name, "何番目か"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t40_cmp := pyInt(1)
					t41_cmp := pyLoadLocal(v_weekday, "weekday")
					if !pyCompareOp("<=", t40_cmp, t41_cmp) {
						return false
					}
					t42_cmp := pyInt(7)
					if !pyCompareOp("<=", t41_cmp, t42_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": nth_weekday_of_month の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
				}
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_nth, "nth"), pyInt(0)), func() any {
					return (!pyTruthy(func() bool {
						t43_cmp := pyUnary("-", pyInt(5))
						t44_cmp := pyLoadLocal(v_nth, "nth")
						if !pyCompareOp("<=", t43_cmp, t44_cmp) {
							return false
						}
						t45_cmp := pyInt(5)
						if !pyCompareOp("<=", t44_cmp, t45_cmp) {
							return false
						}
						return true
					}()))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": nth_weekday_of_month の何番目かは1 から 5、または末尾から数える -1 から -5 で書いてください")}, nil))
				}
				v_first = pyCall(pyAttr(pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month"), pyInt(1)}}, v_line, v_name}, nil), "date"), nil, nil)
				v_month_days = pyCall(pyAttr(v_self, "_days_in_month"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month")}, nil)
				v_matches = func() any {
					var v_day any = pyUnbound
					_ = v_day
					var items []any
					t46_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_month_days, "month_days"), pyInt(1))}, nil))
					for {
						t47_item, t48_ok := t46_iter.next()
						if !t48_ok {
							break
						}
						v_day = t47_item
						if pyTruthy(pyEq(pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_first, "first"), "replace"), nil, pyKwargs("day", pyLoadLocal(v_day, "day"))), "isoweekday"), nil, nil), pyLoadLocal(v_weekday, "weekday"))) {
							items = append(items, pyLoadLocal(v_day, "day"))
						}
					}
					return &pyList{items: items}
				}()
				v_index = pyCond(pyTruthy(pyCompareOp(">", pyLoadLocal(v_nth, "nth"), pyInt(0))), func() any { return pyBinOp("-", pyLoadLocal(v_nth, "nth"), pyInt(1)) }, func() any {
					return pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil), pyLoadLocal(v_nth, "nth"))
				})
				if pyTruthy((!pyTruthy(func() bool {
					t49_cmp := pyInt(0)
					t50_cmp := pyLoadLocal(v_index, "index")
					if !pyCompareOp("<=", t49_cmp, t50_cmp) {
						return false
					}
					t51_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matches, "matches")}, nil)
					if !pyCompareOp("<", t50_cmp, t51_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": nth_weekday_of_month のその曜日はその月にありません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_first, "first"), "replace"), nil, pyKwargs("day", pySubscript(pyLoadLocal(v_matches, "matches"), pyLoadLocal(v_index, "index")))), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_quarter", "end_of_quarter"}}, v_name)) {
				t52_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t52_unpack[0]
				v_has_time = t52_unpack[1]
				v_first_month = pyBinOp("+", pyBinOp("*", pyBinOp("//", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), pyInt(3)), pyInt(3)), pyInt(1))
				if pyTruthy(pyEq(v_name, "start_of_quarter")) {
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("month", pyLoadLocal(v_first_month, "first_month"), "day", pyInt(1)))
				} else {
					v_last_month = pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(2))
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("month", pyLoadLocal(v_last_month, "last_month"), "day", pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_last_month, "last_month")}, nil)))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "age_on")) {
				t53_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_birth = t53_unpack[0]
				v__ = t53_unpack[1]
				t54_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_on = t54_unpack[0]
				v__ = t54_unpack[1]
				if pyTruthy(pyCompareOp("<", pyCall(pyAttr(pyLoadLocal(v_on, "on"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_birth, "birth"), "date"), nil, nil))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": age_on の対象日は誕生日以降で書いてください")}, nil))
				}
				v_age = pyBinOp("-", pyAttr(pyLoadLocal(v_on, "on"), "year"), pyAttr(pyLoadLocal(v_birth, "birth"), "year"))
				if pyTruthy(pyCompareOp("<", &pyTuple{items: []any{pyAttr(pyLoadLocal(v_on, "on"), "month"), pyAttr(pyLoadLocal(v_on, "on"), "day")}}, &pyTuple{items: []any{pyAttr(pyLoadLocal(v_birth, "birth"), "month"), pyAttr(pyLoadLocal(v_birth, "birth"), "day")}})) {
					v_age = pyAugAssign("-", pyLoadLocal(v_age, "age"), pyInt(1))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_age, "age")})
			}
			if pyTruthy(pyEq(v_name, "month_calendar")) {
				v_year = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "年"}, nil)
				v_month = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "月"}, nil)
				v_first = pyCall(pyAttr(pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month"), pyInt(1)}}, v_line, v_name}, nil), "date"), nil, nil)
				v_cells = pyBinOp("+", pyBinOp("*", &pyList{items: []any{pyInt(0)}}, pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil)), pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyCall(pyAttr(v_self, "_days_in_month"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month")}, nil), pyInt(1))}, nil)}, nil))
				for pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_cells, "cells")}, nil), pyInt(7))) {
					t56_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_cells, "cells"), "append"), []any{pyInt(0)}, nil)
					})
					if t56_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t57_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_cells, "cells")}, nil), pyInt(7)}, nil))
					for {
						t58_item, t59_ok := t57_iter.next()
						if !t59_ok {
							break
						}
						v_index = t58_item
						items = append(items, pySubscript(pyLoadLocal(v_cells, "cells"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(7)), step: nil}))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "days_in_year")) {
				t60_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t60_unpack[0]
				v__ = t60_unpack[1]
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year")}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) })})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"next_weekday", "prev_weekday"}}, v_name)) {
				t61_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t61_unpack[0]
				v_has_time = t61_unpack[1]
				v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t62_cmp := pyInt(1)
					t63_cmp := pyLoadLocal(v_weekday, "weekday")
					if !pyCompareOp("<=", t62_cmp, t63_cmp) {
						return false
					}
					t64_cmp := pyInt(7)
					if !pyCompareOp("<=", t63_cmp, t64_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "next_weekday")) {
					v_offset = pyOr(pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "isoweekday"), nil, nil)), pyInt(7)), func() any { return pyInt(7) })
				} else {
					v_offset = pyUnary("-", pyOr(pyBinOp("%", pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "isoweekday"), nil, nil), pyLoadLocal(v_weekday, "weekday")), pyInt(7)), func() any { return pyInt(7) }))
				}
				func() {
					defer func() {
						t66_exc := recover()
						if t66_exc == nil {
							return
						}
						if pyExcMatches(t66_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t66_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
							return
						}
						panic(t66_exc)
					}()
					v_shifted = pyBinOp("+", pyLoadLocal(v_moment, "moment"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyLoadLocal(v_offset, "offset"))))
				}()
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"fiscal_year", "fiscal_quarter"}}, v_name)) {
				t67_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t67_unpack[0]
				v__ = t67_unpack[1]
				if pyTruthy(pyEq(v_name, "fiscal_year")) {
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4)), pyInt(12)), pyInt(3)), pyInt(1))})
			}
			if pyTruthy(pyEq(v_name, "japanese_era")) {
				t68_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t68_unpack[0]
				v__ = t68_unpack[1]
				v_day = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)
				t69_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{"令和", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyInt(2019), pyInt(5), pyInt(1)}, nil)}}, &pyTuple{items: []any{"平成", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyInt(1989), pyInt(1), pyInt(8)}, nil)}}, &pyTuple{items: []any{"昭和", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyInt(1926), pyInt(12), pyInt(25)}, nil)}}, &pyTuple{items: []any{"大正", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyInt(1912), pyInt(7), pyInt(30)}, nil)}}, &pyTuple{items: []any{"明治", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyInt(1868), pyInt(9), pyInt(8)}, nil)}}}})
				for {
					t71_item, t72_ok := t69_iter.next()
					if !t72_ok {
						break
					}
					t73_unpack := pyUnpack(t71_item, 2)
					v_era = t73_unpack[0]
					v_start = t73_unpack[1]
					t74_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_day, "day"), pyLoadLocal(v_start, "start"))) {
							v_era_year = pyBinOp("+", pyBinOp("-", pyAttr(pyLoadLocal(v_day, "day"), "year"), pyAttr(pyLoadLocal(v_start, "start"), "year")), pyInt(1))
							v_label = pyCond(pyTruthy(pyEq(pyLoadLocal(v_era_year, "era_year"), pyInt(1))), func() any { return "元" }, func() any { return pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_era_year, "era_year")}, nil) })
							panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyLoadLocal(v_era, "era"), 0, ""), pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""), "年")})
						}
					})
					if t74_code == 1 {
						break
					}
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": japanese_era は明治（1868-09-08）以降の日付で書いてください")}, nil))
			}
			if pyTruthy(pyEq(v_name, "eto")) {
				t75_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t75_unpack[0]
				v__ = t75_unpack[1]
				v_index = pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(4)), pyInt(60))
				panic(pyReturnSignal{value: pyBinOp("+", pySubscript("甲乙丙丁戊己庚辛壬癸", pyBinOp("%", pyLoadLocal(v_index, "index"), pyInt(10))), pySubscript("子丑寅卯辰巳午未申酉戌亥", pyBinOp("%", pyLoadLocal(v_index, "index"), pyInt(12))))})
			}
			if pyTruthy(pyEq(v_name, "zodiac_sign")) {
				t76_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t76_unpack[0]
				v__ = t76_unpack[1]
				v_bounds = &pyTuple{items: []any{&pyTuple{items: []any{pyInt(1), pyInt(20), "水瓶座"}}, &pyTuple{items: []any{pyInt(2), pyInt(19), "魚座"}}, &pyTuple{items: []any{pyInt(3), pyInt(21), "牡羊座"}}, &pyTuple{items: []any{pyInt(4), pyInt(20), "牡牛座"}}, &pyTuple{items: []any{pyInt(5), pyInt(21), "双子座"}}, &pyTuple{items: []any{pyInt(6), pyInt(22), "蟹座"}}, &pyTuple{items: []any{pyInt(7), pyInt(23), "獅子座"}}, &pyTuple{items: []any{pyInt(8), pyInt(23), "乙女座"}}, &pyTuple{items: []any{pyInt(9), pyInt(23), "天秤座"}}, &pyTuple{items: []any{pyInt(10), pyInt(24), "蠍座"}}, &pyTuple{items: []any{pyInt(11), pyInt(23), "射手座"}}, &pyTuple{items: []any{pyInt(12), pyInt(22), "山羊座"}}}}
				v_sign = "山羊座"
				t77_iter := pyIterate(pyLoadLocal(v_bounds, "bounds"))
				for {
					t79_item, t80_ok := t77_iter.next()
					if !t80_ok {
						break
					}
					t81_unpack := pyUnpack(t79_item, 3)
					v_month = t81_unpack[0]
					v_day = t81_unpack[1]
					v_label = t81_unpack[2]
					t82_code := pyRunLoopBody(func() {
						if pyTruthy(pyCompareOp(">=", &pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}}, &pyTuple{items: []any{pyLoadLocal(v_month, "month"), pyLoadLocal(v_day, "day")}})) {
							v_sign = pyLoadLocal(v_label, "label")
						}
					})
					if t82_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_sign, "sign")})
			}
			if pyTruthy(pyEq(v_name, "season")) {
				t83_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t83_unpack[0]
				v__ = t83_unpack[1]
				panic(pyReturnSignal{value: pySubscript(&pyTuple{items: []any{"冬", "春", "夏", "秋"}}, pyBinOp("//", pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(12)), pyInt(3)))})
			}
			if pyTruthy(pyEq(v_name, "relative_day_text")) {
				t84_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t84_unpack[0]
				v__ = t84_unpack[1]
				t85_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_base = t85_unpack[0]
				v__ = t85_unpack[1]
				v_difference = pyAttr(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_base, "base"), "date"), nil, nil)), "days")
				v_labels = pyDictLiteral(pyUnary("-", pyInt(2)), "一昨日", pyUnary("-", pyInt(1)), "昨日", pyInt(0), "今日", pyInt(1), "明日", pyInt(2), "明後日")
				if pyTruthy(pyContains(pyLoadLocal(v_labels, "labels"), pyLoadLocal(v_difference, "difference"))) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_labels, "labels"), pyLoadLocal(v_difference, "difference"))})
				}
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_difference, "difference"), pyInt(0))) {
					panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyLoadLocal(v_difference, "difference"), 0, ""), "日後")})
				}
				panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyUnary("-", pyLoadLocal(v_difference, "difference")), 0, ""), "日前")})
			}
			if pyTruthy(pyEq(v_name, "overlap_days")) {
				v_moments = func() any {
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t86_iter := pyIterate(v_values)
					for {
						t87_item, t88_ok := t86_iter.next()
						if !t88_ok {
							break
						}
						v_value = t87_item
						items = append(items, pyCall(pyAttr(pySubscript(pyCall(pyAttr(v_self, "_parse_moment"), []any{pyLoadLocal(v_value, "value"), v_line, v_name}, nil), pyInt(0)), "date"), nil, nil))
					}
					return &pyList{items: items}
				}()
				t89_unpack := pyUnpack(pyLoadLocal(v_moments, "moments"), 4)
				v_first_start = t89_unpack[0]
				v_first_end = t89_unpack[1]
				v_second_start = t89_unpack[2]
				v_second_end = t89_unpack[3]
				if pyTruthy(pyOr(pyCompareOp(">", pyLoadLocal(v_first_start, "first_start"), pyLoadLocal(v_first_end, "first_end")), func() any {
					return pyCompareOp(">", pyLoadLocal(v_second_start, "second_start"), pyLoadLocal(v_second_end, "second_end"))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": overlap_days の開始は終了以下で書いてください")}, nil))
				}
				v_overlap_start = pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_first_start, "first_start"), pyLoadLocal(v_second_start, "second_start")}, nil)
				v_overlap_end = pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_first_end, "first_end"), pyLoadLocal(v_second_end, "second_end")}, nil)
				if pyTruthy(pyCompareOp(">", pyLoadLocal(v_overlap_start, "overlap_start"), pyLoadLocal(v_overlap_end, "overlap_end"))) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyAttr(pyBinOp("-", pyLoadLocal(v_overlap_end, "overlap_end"), pyLoadLocal(v_overlap_start, "overlap_start")), "days"), pyInt(1))})
			}
			if pyTruthy(pyEq(v_name, "month_range")) {
				t90_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t90_unpack[0]
				v__ = t90_unpack[1]
				t91_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t91_unpack[0]
				v__ = t91_unpack[1]
				v_first_index = pyBinOp("-", pyBinOp("+", pyBinOp("*", pyAttr(pyLoadLocal(v_start, "start"), "year"), pyInt(12)), pyAttr(pyLoadLocal(v_start, "start"), "month")), pyInt(1))
				v_last_index = pyBinOp("-", pyBinOp("+", pyBinOp("*", pyAttr(pyLoadLocal(v_end, "end"), "year"), pyInt(12)), pyAttr(pyLoadLocal(v_end, "end"), "month")), pyInt(1))
				panic(pyReturnSignal{value: func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t92_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first_index, "first_index"), pyBinOp("+", pyLoadLocal(v_last_index, "last_index"), pyInt(1))}, nil))
					for {
						t93_item, t94_ok := t92_iter.next()
						if !t94_ok {
							break
						}
						v_index = t93_item
						items = append(items, pyFStr(pyFStrValue(pyBinOp("//", pyLoadLocal(v_index, "index"), pyInt(12)), 0, "04d"), "-", pyFStrValue(pyBinOp("+", pyBinOp("%", pyLoadLocal(v_index, "index"), pyInt(12)), pyInt(1)), 0, "02d")))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "is_valid_time")) {
				v_value = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				v_matched = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date__TIME_TEXT, "_TIME_TEXT"), "fullmatch"), []any{pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil)}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_matched, "matched"), nil)) {
					panic(pyReturnSignal{value: false})
				}
				t97_unpack := pyUnpack(func() any {
					var v_group any = pyUnbound
					_ = v_group
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_matched, "matched"), "groups"), nil, nil))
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
								v_group = t95_item
								return pyCond(pyTruthy((!pyIs(pyLoadLocal(v_group, "group"), nil))), func() any { return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_group, "group")}, nil) }, func() any { return pyInt(0) }), true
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
				}(), 3)
				v_hour = t97_unpack[0]
				v_minute = t97_unpack[1]
				v_second = t97_unpack[2]
				panic(pyReturnSignal{value: pyAnd(pyCompareOp("<=", pyLoadLocal(v_hour, "hour"), pyInt(23)), func() any {
					return pyAnd(pyCompareOp("<=", pyLoadLocal(v_minute, "minute"), pyInt(59)), func() any { return pyCompareOp("<=", pyLoadLocal(v_second, "second"), pyInt(59)) })
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"time_of_day", "seconds_since_midnight"}}, v_name)) {
				t98_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t98_unpack[0]
				v__ = t98_unpack[1]
				if pyTruthy(pyEq(v_name, "time_of_day")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "strftime"), []any{"%H:%M:%S"}, nil)})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyBinOp("*", pyAttr(pyLoadLocal(v_moment, "moment"), "hour"), pyInt(3600)), pyBinOp("*", pyAttr(pyLoadLocal(v_moment, "moment"), "minute"), pyInt(60))), pyAttr(pyLoadLocal(v_moment, "moment"), "second"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_same_month", "is_same_year"}}, v_name)) {
				t99_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_first = t99_unpack[0]
				v__ = t99_unpack[1]
				t100_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_second = t100_unpack[0]
				v__ = t100_unpack[1]
				if pyTruthy(pyEq(v_name, "is_same_year")) {
					panic(pyReturnSignal{value: pyEq(pyAttr(pyLoadLocal(v_first, "first"), "year"), pyAttr(pyLoadLocal(v_second, "second"), "year"))})
				}
				panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_first, "first"), "year"), pyAttr(pyLoadLocal(v_first, "first"), "month")}}, &pyTuple{items: []any{pyAttr(pyLoadLocal(v_second, "second"), "year"), pyAttr(pyLoadLocal(v_second, "second"), "month")}})})
			}
			if pyTruthy(pyEq(v_name, "half_year")) {
				t101_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t101_unpack[0]
				v__ = t101_unpack[1]
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(6))), func() any { return pyInt(1) }, func() any { return pyInt(2) })})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_fiscal_year", "end_of_fiscal_year"}}, v_name)) {
				t102_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t102_unpack[0]
				v_has_time = t102_unpack[1]
				v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
				if pyTruthy(pyEq(v_name, "start_of_fiscal_year")) {
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": start_of_fiscal_year の結果が日付の範囲を超えました")}, nil))
					}
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("year", pyLoadLocal(v_fiscal, "fiscal"), "month", pyInt(4), "day", pyInt(1)))
				} else {
					if pyTruthy(pyCompareOp(">", pyBinOp("+", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1)), pyInt(9999))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": end_of_fiscal_year の結果が日付の範囲を超えました")}, nil))
					}
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("year", pyBinOp("+", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1)), "month", pyInt(3), "day", pyInt(31)))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"weekday_count_in_month", "business_days_in_month"}}, v_name)) {
				v_year = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "年"}, nil)
				v_month = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "月"}, nil)
				v_first = pyCall(pyAttr(pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month"), pyInt(1)}}, v_line, v_name}, nil), "date"), nil, nil)
				v_month_days = pyCall(pyAttr(v_self, "_days_in_month"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month")}, nil)
				if pyTruthy(pyEq(v_name, "business_days_in_month")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_day any = pyUnbound
						_ = v_day
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_month_days, "month_days"), pyInt(1))}, nil))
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
									v_day = t103_item
									if !(pyTruthy(pyCompareOp("<", pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_first, "first"), "replace"), nil, pyKwargs("day", pyLoadLocal(v_day, "day"))), "weekday"), nil, nil), pyInt(5)))) {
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
				v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "曜日番号"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t105_cmp := pyInt(1)
					t106_cmp := pyLoadLocal(v_weekday, "weekday")
					if !pyCompareOp("<=", t105_cmp, t106_cmp) {
						return false
					}
					t107_cmp := pyInt(7)
					if !pyCompareOp("<=", t106_cmp, t107_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": weekday_count_in_month の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_day any = pyUnbound
					_ = v_day
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyLoadLocal(v_month_days, "month_days"), pyInt(1))}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t108_item, t109_ok := it0.next()
								if !t109_ok {
									it0 = nil
									return nil, false
								}
								v_day = t108_item
								if !(pyTruthy(pyEq(pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_first, "first"), "replace"), nil, pyKwargs("day", pyLoadLocal(v_day, "day"))), "isoweekday"), nil, nil), pyLoadLocal(v_weekday, "weekday")))) {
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"days_remaining_in_month", "days_remaining_in_year"}}, v_name)) {
				t110_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t110_unpack[0]
				v__ = t110_unpack[1]
				if pyTruthy(pyEq(v_name, "days_remaining_in_month")) {
					panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyAttr(pyLoadLocal(v_moment, "moment"), "month")}, nil), pyAttr(pyLoadLocal(v_moment, "moment"), "day"))})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year")}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) }), pyAttr(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "timetuple"), nil, nil), "tm_yday"))})
			}
			if pyTruthy(pyEq(v_name, "iso_week_text")) {
				t111_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t111_unpack[0]
				v__ = t111_unpack[1]
				v_iso = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil), "isocalendar"), nil, nil)
				panic(pyReturnSignal{value: pyFStr(pyFStrValue(pySubscript(pyLoadLocal(v_iso, "iso"), pyInt(0)), 0, "04d"), "-W", pyFStrValue(pySubscript(pyLoadLocal(v_iso, "iso"), pyInt(1)), 0, "02d"), "-", pyFStrValue(pySubscript(pyLoadLocal(v_iso, "iso"), pyInt(2)), 0, ""))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_same_week", "is_same_quarter", "is_same_fiscal_year"}}, v_name)) {
				t112_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_first = t112_unpack[0]
				v__ = t112_unpack[1]
				t113_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_second = t113_unpack[0]
				v__ = t113_unpack[1]
				if pyTruthy(pyEq(v_name, "is_same_week")) {
					panic(pyReturnSignal{value: pyEq(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "date"), nil, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil)))), pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_second, "second"), "date"), nil, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyCall(pyAttr(pyLoadLocal(v_second, "second"), "weekday"), nil, nil)))))})
				}
				if pyTruthy(pyEq(v_name, "is_same_quarter")) {
					panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_first, "first"), "year"), pyBinOp("//", pyBinOp("-", pyAttr(pyLoadLocal(v_first, "first"), "month"), pyInt(1)), pyInt(3))}}, &pyTuple{items: []any{pyAttr(pyLoadLocal(v_second, "second"), "year"), pyBinOp("//", pyBinOp("-", pyAttr(pyLoadLocal(v_second, "second"), "month"), pyInt(1)), pyInt(3))}})})
				}
				panic(pyReturnSignal{value: pyEq(pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_first, "first"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_first, "first"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_first, "first"), "year"), pyInt(1)) }), pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_second, "second"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_second, "second"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_second, "second"), "year"), pyInt(1)) }))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_half_year", "end_of_half_year"}}, v_name)) {
				t114_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t114_unpack[0]
				v_has_time = t114_unpack[1]
				if pyTruthy(pyEq(v_name, "start_of_half_year")) {
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("month", pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(6))), func() any { return pyInt(1) }, func() any { return pyInt(7) }), "day", pyInt(1)))
				} else {
					if pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(6))) {
						v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("month", pyInt(6), "day", pyInt(30)))
					} else {
						v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("month", pyInt(12), "day", pyInt(31)))
					}
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"days_in_quarter", "days_remaining_in_quarter", "days_remaining_in_fiscal_year"}}, v_name)) {
				t115_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t115_unpack[0]
				v__ = t115_unpack[1]
				if pyTruthy(pyEq(v_name, "days_remaining_in_fiscal_year")) {
					v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
					if pyTruthy(pyCompareOp(">", pyBinOp("+", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1)), pyInt(9999))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
					}
					v_end = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyBinOp("+", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1)), pyInt(3), pyInt(31)}, nil)
					panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyLoadLocal(v_end, "end"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days")})
				}
				v_first_month = pyBinOp("+", pyBinOp("*", pyBinOp("//", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), pyInt(3)), pyInt(3)), pyInt(1))
				if pyTruthy(pyEq(v_name, "days_in_quarter")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_month any = pyUnbound
						_ = v_month
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first_month, "first_month"), pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(3))}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t116_item, t117_ok := it0.next()
									if !t117_ok {
										it0 = nil
										return nil, false
									}
									v_month = t116_item
									return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_month, "month")}, nil), true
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
				v_last_month = pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(2))
				v_end = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_last_month, "last_month"), pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_last_month, "last_month")}, nil)}, nil)
				panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyLoadLocal(v_end, "end"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"business_days_in_year", "weekend_days_in_month", "weekend_days_in_year"}}, v_name)) {
				v_year = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "年"}, nil)
				if pyTruthy(pyEq(v_name, "weekend_days_in_month")) {
					v_month = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "月"}, nil)
					v_first = pyCall(pyAttr(pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month"), pyInt(1)}}, v_line, v_name}, nil), "date"), nil, nil)
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_day any = pyUnbound
						_ = v_day
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyBinOp("+", pyCall(pyAttr(v_self, "_days_in_month"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month")}, nil), pyInt(1))}, nil))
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
									v_day = t118_item
									if !(pyTruthy(pyCompareOp(">=", pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_first, "first"), "replace"), nil, pyKwargs("day", pyLoadLocal(v_day, "day"))), "weekday"), nil, nil), pyInt(5)))) {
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
				v_first = pyCall(pyAttr(pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyInt(1), pyInt(1)}}, v_line, v_name}, nil), "date"), nil, nil)
				v_year_days = pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyLoadLocal(v_year, "year")}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) })
				v_weekend = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_year_days, "year_days")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t120_item, t121_ok := it0.next()
								if !t121_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t120_item
								if !(pyTruthy(pyCompareOp(">=", pyCall(pyAttr(pyBinOp("+", pyLoadLocal(v_first, "first"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyLoadLocal(v_offset, "offset")))), "weekday"), nil, nil), pyInt(5)))) {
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
				if pyTruthy(pyEq(v_name, "weekend_days_in_year")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_year_days, "year_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyEq(v_name, "date_from_day_of_year")) {
				v_year = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "年"}, nil)
				v_ordinal = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "年内の通日"}, nil)
				v_first = pyCall(pyAttr(pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyInt(1), pyInt(1)}}, v_line, v_name}, nil), "date"), nil, nil)
				v_year_days = pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyLoadLocal(v_year, "year")}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) })
				if pyTruthy((!pyTruthy(func() bool {
					t122_cmp := pyInt(1)
					t123_cmp := pyLoadLocal(v_ordinal, "ordinal")
					if !pyCompareOp("<=", t122_cmp, t123_cmp) {
						return false
					}
					t124_cmp := pyLoadLocal(v_year_days, "year_days")
					if !pyCompareOp("<=", t123_cmp, t124_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": date_from_day_of_year の年内の通日は 1 から ", pyFStrValue(pyLoadLocal(v_year_days, "year_days"), 0, ""), " の範囲で書いてください")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyBinOp("+", pyLoadLocal(v_first, "first"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyBinOp("-", pyLoadLocal(v_ordinal, "ordinal"), pyInt(1))))), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "time_from_seconds")) {
				v_seconds = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "秒数"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t125_cmp := pyInt(0)
					t126_cmp := pyLoadLocal(v_seconds, "seconds")
					if !pyCompareOp("<=", t125_cmp, t126_cmp) {
						return false
					}
					t127_cmp := pyInt(86399)
					if !pyCompareOp("<=", t126_cmp, t127_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": time_from_seconds の秒数は0 から 86399 の範囲で書いてください")}, nil))
				}
				t128_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_seconds, "seconds"), pyInt(3600)}, nil), 2)
				v_hour = t128_unpack[0]
				v_rest = t128_unpack[1]
				t129_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_rest, "rest"), pyInt(60)}, nil), 2)
				v_minute = t129_unpack[0]
				v_second = t129_unpack[1]
				panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyLoadLocal(v_hour, "hour"), 0, "02d"), ":", pyFStrValue(pyLoadLocal(v_minute, "minute"), 0, "02d"), ":", pyFStrValue(pyLoadLocal(v_second, "second"), 0, "02d"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_same_half_year", "is_same_fiscal_quarter"}}, v_name)) {
				t130_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_first = t130_unpack[0]
				v__ = t130_unpack[1]
				t131_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_second = t131_unpack[0]
				v__ = t131_unpack[1]
				if pyTruthy(pyEq(v_name, "is_same_half_year")) {
					panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_first, "first"), "year"), pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_first, "first"), "month"), pyInt(6))), func() any { return pyInt(1) }, func() any { return pyInt(2) })}}, &pyTuple{items: []any{pyAttr(pyLoadLocal(v_second, "second"), "year"), pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_second, "second"), "month"), pyInt(6))), func() any { return pyInt(1) }, func() any { return pyInt(2) })}})})
				}
				panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_first, "first"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_first, "first"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_first, "first"), "year"), pyInt(1)) }), pyBinOp("//", pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_first, "first"), "month"), pyInt(4)), pyInt(12)), pyInt(3))}}, &pyTuple{items: []any{pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_second, "second"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_second, "second"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_second, "second"), "year"), pyInt(1)) }), pyBinOp("//", pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_second, "second"), "month"), pyInt(4)), pyInt(12)), pyInt(3))}})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_first_day_of_month", "is_last_day_of_month"}}, v_name)) {
				t132_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t132_unpack[0]
				v__ = t132_unpack[1]
				if pyTruthy(pyEq(v_name, "is_first_day_of_month")) {
					panic(pyReturnSignal{value: pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(1))})
				}
				panic(pyReturnSignal{value: pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyAttr(pyLoadLocal(v_moment, "moment"), "month")}, nil))})
			}
			if pyTruthy(pyEq(v_name, "add_quarters")) {
				t133_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t133_unpack[0]
				v_has_time = t133_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_shifted = pyCall(pyAttr(v_self, "_shift_months"), []any{pyLoadLocal(v_moment, "moment"), pyBinOp("*", pyLoadLocal(v_amount, "amount"), pyInt(3))}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_shifted, "shifted"), nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "quarters_between")) {
				t134_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t134_unpack[0]
				v__ = t134_unpack[1]
				t135_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t135_unpack[0]
				v__ = t135_unpack[1]
				v_months = pyCall(pyAttr(v_self, "_complete_months"), []any{pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil)}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_months, "months"), pyInt(0))), func() any { return pyBinOp("//", pyLoadLocal(v_months, "months"), pyInt(3)) }, func() any {
					return pyUnary("-", pyBinOp("//", pyUnary("-", pyLoadLocal(v_months, "months")), pyInt(3)))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"days_in_half_year", "days_remaining_in_half_year", "days_in_fiscal_year"}}, v_name)) {
				t136_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t136_unpack[0]
				v__ = t136_unpack[1]
				if pyTruthy(pyEq(v_name, "days_in_fiscal_year")) {
					v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyBinOp("+", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1))}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) })})
				}
				v_first_month = pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(6))), func() any { return pyInt(1) }, func() any { return pyInt(7) })
				if pyTruthy(pyEq(v_name, "days_in_half_year")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
						var v_month any = pyUnbound
						_ = v_month
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first_month, "first_month"), pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(6))}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t137_item, t138_ok := it0.next()
									if !t138_ok {
										it0 = nil
										return nil, false
									}
									v_month = t137_item
									return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_month, "month")}, nil), true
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
				v_end = pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(6))), func() any {
					return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(6), pyInt(30)}, nil)
				}, func() any {
					return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(12), pyInt(31)}, nil)
				})
				panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyLoadLocal(v_end, "end"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"business_days_in_quarter", "weekend_days_in_quarter"}}, v_name)) {
				t139_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t139_unpack[0]
				v__ = t139_unpack[1]
				v_first_month = pyBinOp("+", pyBinOp("*", pyBinOp("//", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), pyInt(3)), pyInt(3)), pyInt(1))
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_first_month, "first_month"), pyInt(1)}, nil)
				v_quarter_days = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_month any = pyUnbound
					_ = v_month
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first_month, "first_month"), pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(3))}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t140_item, t141_ok := it0.next()
								if !t141_ok {
									it0 = nil
									return nil, false
								}
								v_month = t140_item
								return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_month, "month")}, nil), true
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
				v_weekend = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_quarter_days, "quarter_days")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t142_item, t143_ok := it0.next()
								if !t143_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t142_item
								if !(pyTruthy(pyCompareOp(">=", pyCall(pyAttr(pyBinOp("+", pyLoadLocal(v_first, "first"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyLoadLocal(v_offset, "offset")))), "weekday"), nil, nil), pyInt(5)))) {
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
				if pyTruthy(pyEq(v_name, "weekend_days_in_quarter")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_quarter_days, "quarter_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyEq(v_name, "weekday_count_in_year")) {
				v_year = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "年"}, nil)
				v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
				v_first = pyCall(pyAttr(pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyInt(1), pyInt(1)}}, v_line, v_name}, nil), "date"), nil, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t144_cmp := pyInt(1)
					t145_cmp := pyLoadLocal(v_weekday, "weekday")
					if !pyCompareOp("<=", t144_cmp, t145_cmp) {
						return false
					}
					t146_cmp := pyInt(7)
					if !pyCompareOp("<=", t145_cmp, t146_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": weekday_count_in_year の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
				}
				v_offset = pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_first, "first"), "isoweekday"), nil, nil)), pyInt(7))
				v_year_days = pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyLoadLocal(v_year, "year")}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) })
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_year_days, "year_days"), pyInt(1)), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(1))})
			}
			if pyTruthy(pyEq(v_name, "date_from_iso_week")) {
				v_year = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name, "ISO の年"}, nil)
				v_week = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "ISO 週"}, nil)
				v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "曜日番号"}, nil)
				_ = pyCall(pyAttr(v_self, "_make_moment"), []any{&pyList{items: []any{pyLoadLocal(v_year, "year"), pyInt(1), pyInt(1)}}, v_line, v_name}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t147_cmp := pyInt(1)
					t148_cmp := pyLoadLocal(v_weekday, "weekday")
					if !pyCompareOp("<=", t147_cmp, t148_cmp) {
						return false
					}
					t149_cmp := pyInt(7)
					if !pyCompareOp("<=", t148_cmp, t149_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": date_from_iso_week の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
				}
				v_last_week = pySubscript(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_year, "year"), pyInt(12), pyInt(28)}, nil), "isocalendar"), nil, nil), pyInt(1))
				if pyTruthy((!pyTruthy(func() bool {
					t150_cmp := pyInt(1)
					t151_cmp := pyLoadLocal(v_week, "week")
					if !pyCompareOp("<=", t150_cmp, t151_cmp) {
						return false
					}
					t152_cmp := pyLoadLocal(v_last_week, "last_week")
					if !pyCompareOp("<=", t151_cmp, t152_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": date_from_iso_week の ISO 週は1 から ", pyFStrValue(pyLoadLocal(v_last_week, "last_week"), 0, ""), " の範囲で書いてください")}, nil))
				}
				func() {
					defer func() {
						t154_exc := recover()
						if t154_exc == nil {
							return
						}
						if pyExcMatches(t154_exc, pyBuiltin("ValueError")) {
							pyCurrentExc = append(pyCurrentExc, t154_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
							return
						}
						panic(t154_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), "fromisocalendar"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_week, "week"), pyLoadLocal(v_weekday, "weekday")}, nil), "isoformat"), nil, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_first_day_of_year", "is_last_day_of_year", "days_remaining_in_week"}}, v_name)) {
				t155_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t155_unpack[0]
				v__ = t155_unpack[1]
				if pyTruthy(pyEq(v_name, "is_first_day_of_year")) {
					panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}}, &pyTuple{items: []any{pyInt(1), pyInt(1)}})})
				}
				if pyTruthy(pyEq(v_name, "is_last_day_of_year")) {
					panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}}, &pyTuple{items: []any{pyInt(12), pyInt(31)}})})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyInt(6), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil))})
			}
			if pyTruthy(pyEq(v_name, "is_same_time")) {
				t156_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_first = t156_unpack[0]
				v__ = t156_unpack[1]
				t157_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_second = t157_unpack[0]
				v__ = t157_unpack[1]
				panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_first, "first"), "hour"), pyAttr(pyLoadLocal(v_first, "first"), "minute"), pyAttr(pyLoadLocal(v_first, "first"), "second")}}, &pyTuple{items: []any{pyAttr(pyLoadLocal(v_second, "second"), "hour"), pyAttr(pyLoadLocal(v_second, "second"), "minute"), pyAttr(pyLoadLocal(v_second, "second"), "second")}})})
			}
			if pyTruthy(pyEq(v_name, "add_half_years")) {
				t158_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t158_unpack[0]
				v_has_time = t158_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_shifted = pyCall(pyAttr(v_self, "_shift_months"), []any{pyLoadLocal(v_moment, "moment"), pyBinOp("*", pyLoadLocal(v_amount, "amount"), pyInt(6))}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_shifted, "shifted"), nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "half_years_between")) {
				t159_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t159_unpack[0]
				v__ = t159_unpack[1]
				t160_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t160_unpack[0]
				v__ = t160_unpack[1]
				v_months = pyCall(pyAttr(v_self, "_complete_months"), []any{pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil)}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_months, "months"), pyInt(0))), func() any { return pyBinOp("//", pyLoadLocal(v_months, "months"), pyInt(6)) }, func() any {
					return pyUnary("-", pyBinOp("//", pyUnary("-", pyLoadLocal(v_months, "months")), pyInt(6)))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"business_days_in_half_year", "weekend_days_in_half_year", "business_days_in_fiscal_year", "weekend_days_in_fiscal_year"}}, v_name)) {
				t161_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t161_unpack[0]
				v__ = t161_unpack[1]
				if pyTruthy(pyCall(pyAttr(v_name, "endswith"), []any{"_half_year"}, nil)) {
					v_first_month = pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(6))), func() any { return pyInt(1) }, func() any { return pyInt(7) })
					v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_first_month, "first_month"), pyInt(1)}, nil)
					v_period_days = pyCall(pyBuiltin("sum"), []any{func() any {
						var v_month any = pyUnbound
						_ = v_month
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first_month, "first_month"), pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(6))}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t162_item, t163_ok := it0.next()
									if !t163_ok {
										it0 = nil
										return nil, false
									}
									v_month = t162_item
									return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_month, "month")}, nil), true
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
					v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
					}
					v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_fiscal, "fiscal"), pyInt(4), pyInt(1)}, nil)
					v_period_days = pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyBinOp("+", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1))}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) })
				}
				v_weekend = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_period_days, "period_days")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t164_item, t165_ok := it0.next()
								if !t165_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t164_item
								if !(pyTruthy(pyCompareOp(">=", pyBinOp("%", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(5)))) {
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
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"weekend_"}, nil)) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyEq(v_name, "weekday_count_in_quarter")) {
				t166_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t166_unpack[0]
				v__ = t166_unpack[1]
				v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t167_cmp := pyInt(1)
					t168_cmp := pyLoadLocal(v_weekday, "weekday")
					if !pyCompareOp("<=", t167_cmp, t168_cmp) {
						return false
					}
					t169_cmp := pyInt(7)
					if !pyCompareOp("<=", t168_cmp, t169_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": weekday_count_in_quarter の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
				}
				v_first_month = pyBinOp("+", pyBinOp("*", pyBinOp("//", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), pyInt(3)), pyInt(3)), pyInt(1))
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_first_month, "first_month"), pyInt(1)}, nil)
				v_quarter_days = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_month any = pyUnbound
					_ = v_month
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first_month, "first_month"), pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(3))}, nil))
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
								v_month = t170_item
								return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_month, "month")}, nil), true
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
				v_offset = pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_first, "first"), "isoweekday"), nil, nil)), pyInt(7))
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_quarter_days, "quarter_days"), pyInt(1)), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(1))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_fiscal_quarter", "end_of_fiscal_quarter"}}, v_name)) {
				t172_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t172_unpack[0]
				v_has_time = t172_unpack[1]
				v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
				v_quarter_index = pyBinOp("//", pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4)), pyInt(12)), pyInt(3))
				v_start_index = pyBinOp("+", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fiscal, "fiscal"), pyInt(12)), pyInt(3)), pyBinOp("*", pyLoadLocal(v_quarter_index, "quarter_index"), pyInt(3)))
				if pyTruthy(pyEq(v_name, "end_of_fiscal_quarter")) {
					v_start_index = pyAugAssign("+", pyLoadLocal(v_start_index, "start_index"), pyInt(2))
				}
				t173_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_start_index, "start_index"), pyInt(12)}, nil), 2)
				v_year = t173_unpack[0]
				v_month = t173_unpack[1]
				v_month = pyAugAssign("+", pyLoadLocal(v_month, "month"), pyInt(1))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_year, "year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_day = pyCond(pyTruthy(pyEq(v_name, "start_of_fiscal_quarter")), func() any { return pyInt(1) }, func() any {
					return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month")}, nil)
				})
				v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("year", pyLoadLocal(v_year, "year"), "month", pyLoadLocal(v_month, "month"), "day", pyLoadLocal(v_day, "day")))
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_first_day_of_quarter", "is_last_day_of_quarter", "is_leap_day"}}, v_name)) {
				t174_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t174_unpack[0]
				v__ = t174_unpack[1]
				if pyTruthy(pyEq(v_name, "is_first_day_of_quarter")) {
					panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(3)), pyInt(1)), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(1)) })})
				}
				if pyTruthy(pyEq(v_name, "is_last_day_of_quarter")) {
					panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(3)), pyInt(0)), func() any {
						return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyAttr(pyLoadLocal(v_moment, "moment"), "month")}, nil))
					})})
				}
				panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}}, &pyTuple{items: []any{pyInt(2), pyInt(29)}})})
			}
			if pyTruthy(pyEq(v_name, "add_decades")) {
				t175_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t175_unpack[0]
				v_has_time = t175_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_shifted = pyCall(pyAttr(v_self, "_shift_months"), []any{pyLoadLocal(v_moment, "moment"), pyBinOp("*", pyLoadLocal(v_amount, "amount"), pyInt(120))}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_shifted, "shifted"), nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "decades_between")) {
				t176_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t176_unpack[0]
				v__ = t176_unpack[1]
				t177_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t177_unpack[0]
				v__ = t177_unpack[1]
				v_months = pyCall(pyAttr(v_self, "_complete_months"), []any{pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil)}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_months, "months"), pyInt(0))), func() any { return pyBinOp("//", pyLoadLocal(v_months, "months"), pyInt(120)) }, func() any {
					return pyUnary("-", pyBinOp("//", pyUnary("-", pyLoadLocal(v_months, "months")), pyInt(120)))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"days_in_fiscal_quarter", "days_remaining_in_fiscal_quarter", "business_days_in_fiscal_quarter", "weekend_days_in_fiscal_quarter"}}, v_name)) {
				t178_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t178_unpack[0]
				v__ = t178_unpack[1]
				v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
				v_quarter_index = pyBinOp("//", pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4)), pyInt(12)), pyInt(3))
				v_start_index = pyBinOp("+", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fiscal, "fiscal"), pyInt(12)), pyInt(3)), pyBinOp("*", pyLoadLocal(v_quarter_index, "quarter_index"), pyInt(3)))
				t179_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_start_index, "start_index"), pyInt(12)}, nil), 2)
				v_year = t179_unpack[0]
				v_month = t179_unpack[1]
				v_month = pyAugAssign("+", pyLoadLocal(v_month, "month"), pyInt(1))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_year, "year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month"), pyInt(1)}, nil)
				v_period_days = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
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
								t180_item, t181_ok := it0.next()
								if !t181_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t180_item
								return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyBinOp("//", pyBinOp("+", pyLoadLocal(v_start_index, "start_index"), pyLoadLocal(v_offset, "offset")), pyInt(12)), pyBinOp("+", pyBinOp("%", pyBinOp("+", pyLoadLocal(v_start_index, "start_index"), pyLoadLocal(v_offset, "offset")), pyInt(12)), pyInt(1))}, nil), true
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
				if pyTruthy(pyEq(v_name, "days_in_fiscal_quarter")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_period_days, "period_days")})
				}
				if pyTruthy(pyEq(v_name, "days_remaining_in_fiscal_quarter")) {
					v_end = pyBinOp("+", pyLoadLocal(v_first, "first"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyInt(1)))))
					panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyLoadLocal(v_end, "end"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days")})
				}
				v_weekend = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_period_days, "period_days")}, nil))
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
								v_offset = t182_item
								if !(pyTruthy(pyCompareOp(">=", pyBinOp("%", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(5)))) {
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
				if pyTruthy(pyEq(v_name, "weekend_days_in_fiscal_quarter")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"weekday_count_in_half_year", "weekday_count_in_fiscal_year"}}, v_name)) {
				t184_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t184_unpack[0]
				v__ = t184_unpack[1]
				v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
				if pyTruthy((!pyTruthy(func() bool {
					t185_cmp := pyInt(1)
					t186_cmp := pyLoadLocal(v_weekday, "weekday")
					if !pyCompareOp("<=", t185_cmp, t186_cmp) {
						return false
					}
					t187_cmp := pyInt(7)
					if !pyCompareOp("<=", t186_cmp, t187_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
				}
				if pyTruthy(pyEq(v_name, "weekday_count_in_half_year")) {
					v_first_month = pyCond(pyTruthy(pyCompareOp("<=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(6))), func() any { return pyInt(1) }, func() any { return pyInt(7) })
					v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_first_month, "first_month"), pyInt(1)}, nil)
					v_period_days = pyCall(pyBuiltin("sum"), []any{func() any {
						var v_month any = pyUnbound
						_ = v_month
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_first_month, "first_month"), pyBinOp("+", pyLoadLocal(v_first_month, "first_month"), pyInt(6))}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t188_item, t189_ok := it0.next()
									if !t189_ok {
										it0 = nil
										return nil, false
									}
									v_month = t188_item
									return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_month, "month")}, nil), true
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
					v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
					}
					v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_fiscal, "fiscal"), pyInt(4), pyInt(1)}, nil)
					v_period_days = pyCond(pyTruthy(pyCall(pyAttr(v_self, "_is_leap_year"), []any{pyBinOp("+", pyLoadLocal(v_fiscal, "fiscal"), pyInt(1))}, nil)), func() any { return pyInt(366) }, func() any { return pyInt(365) })
				}
				v_offset = pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_first, "first"), "isoweekday"), nil, nil)), pyInt(7))
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyInt(1)), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(1))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_fiscal_half_year", "end_of_fiscal_half_year"}}, v_name)) {
				t190_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t190_unpack[0]
				v_has_time = t190_unpack[1]
				v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
				v_half_index = pyBinOp("//", pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4)), pyInt(12)), pyInt(6))
				v_start_index = pyBinOp("+", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fiscal, "fiscal"), pyInt(12)), pyInt(3)), pyBinOp("*", pyLoadLocal(v_half_index, "half_index"), pyInt(6)))
				if pyTruthy(pyEq(v_name, "end_of_fiscal_half_year")) {
					v_start_index = pyAugAssign("+", pyLoadLocal(v_start_index, "start_index"), pyInt(5))
				}
				t191_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_start_index, "start_index"), pyInt(12)}, nil), 2)
				v_year = t191_unpack[0]
				v_month = t191_unpack[1]
				v_month = pyAugAssign("+", pyLoadLocal(v_month, "month"), pyInt(1))
				if pyTruthy((!pyTruthy(func() bool {
					t192_cmp := pyInt(1)
					t193_cmp := pyLoadLocal(v_year, "year")
					if !pyCompareOp("<=", t192_cmp, t193_cmp) {
						return false
					}
					t194_cmp := pyInt(9999)
					if !pyCompareOp("<=", t193_cmp, t194_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_day = pyCond(pyTruthy(pyEq(v_name, "start_of_fiscal_half_year")), func() any { return pyInt(1) }, func() any {
					return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month")}, nil)
				})
				v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("year", pyLoadLocal(v_year, "year"), "month", pyLoadLocal(v_month, "month"), "day", pyLoadLocal(v_day, "day")))
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_first_day_of_fiscal_year", "is_last_day_of_fiscal_year", "is_first_day_of_fiscal_half_year", "is_last_day_of_fiscal_half_year", "fiscal_half_year"}}, v_name)) {
				t195_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t195_unpack[0]
				v__ = t195_unpack[1]
				if pyTruthy(pyEq(v_name, "is_first_day_of_fiscal_year")) {
					panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}}, &pyTuple{items: []any{pyInt(4), pyInt(1)}})})
				}
				if pyTruthy(pyEq(v_name, "is_last_day_of_fiscal_year")) {
					panic(pyReturnSignal{value: pyEq(&pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}}, &pyTuple{items: []any{pyInt(3), pyInt(31)}})})
				}
				if pyTruthy(pyEq(v_name, "is_first_day_of_fiscal_half_year")) {
					panic(pyReturnSignal{value: pyAnd(pyContains(&pyTuple{items: []any{pyInt(4), pyInt(10)}}, pyAttr(pyLoadLocal(v_moment, "moment"), "month")), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(1)) })})
				}
				if pyTruthy(pyEq(v_name, "is_last_day_of_fiscal_half_year")) {
					panic(pyReturnSignal{value: pyContains(&pyTuple{items: []any{&pyTuple{items: []any{pyInt(9), pyInt(30)}}, &pyTuple{items: []any{pyInt(3), pyInt(31)}}}}, &pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}})})
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(func() bool {
					t196_cmp := pyInt(4)
					t197_cmp := pyAttr(pyLoadLocal(v_moment, "moment"), "month")
					if !pyCompareOp("<=", t196_cmp, t197_cmp) {
						return false
					}
					t198_cmp := pyInt(9)
					if !pyCompareOp("<=", t197_cmp, t198_cmp) {
						return false
					}
					return true
				}()), func() any { return pyInt(1) }, func() any { return pyInt(2) })})
			}
			if pyTruthy(pyEq(v_name, "add_centuries")) {
				t199_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t199_unpack[0]
				v_has_time = t199_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_shifted = pyCall(pyAttr(v_self, "_shift_months"), []any{pyLoadLocal(v_moment, "moment"), pyBinOp("*", pyLoadLocal(v_amount, "amount"), pyInt(1200))}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_shifted, "shifted"), nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "centuries_between")) {
				t200_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t200_unpack[0]
				v__ = t200_unpack[1]
				t201_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t201_unpack[0]
				v__ = t201_unpack[1]
				v_months = pyCall(pyAttr(v_self, "_complete_months"), []any{pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil)}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_months, "months"), pyInt(0))), func() any { return pyBinOp("//", pyLoadLocal(v_months, "months"), pyInt(1200)) }, func() any {
					return pyUnary("-", pyBinOp("//", pyUnary("-", pyLoadLocal(v_months, "months")), pyInt(1200)))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"days_in_fiscal_half_year", "days_remaining_in_fiscal_half_year", "business_days_in_fiscal_half_year", "weekend_days_in_fiscal_half_year", "weekday_count_in_fiscal_quarter", "weekday_count_in_fiscal_half_year"}}, v_name)) {
				t202_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t202_unpack[0]
				v__ = t202_unpack[1]
				v_weekday = nil
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"weekday_count"}, nil)) {
					v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
					if pyTruthy((!pyTruthy(func() bool {
						t203_cmp := pyInt(1)
						t204_cmp := pyLoadLocal(v_weekday, "weekday")
						if !pyCompareOp("<=", t203_cmp, t204_cmp) {
							return false
						}
						t205_cmp := pyInt(7)
						if !pyCompareOp("<=", t204_cmp, t205_cmp) {
							return false
						}
						return true
					}()))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
					}
				}
				v_fiscal = pyCond(pyTruthy(pyCompareOp(">=", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4))), func() any { return pyAttr(pyLoadLocal(v_moment, "moment"), "year") }, func() any { return pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1)) })
				v_period_months = pyCond(pyTruthy(pyEq(v_name, "weekday_count_in_fiscal_quarter")), func() any { return pyInt(3) }, func() any { return pyInt(6) })
				v_period_index = pyBinOp("//", pyBinOp("%", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(4)), pyInt(12)), pyLoadLocal(v_period_months, "period_months"))
				v_start_index = pyBinOp("+", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fiscal, "fiscal"), pyInt(12)), pyInt(3)), pyBinOp("*", pyLoadLocal(v_period_index, "period_index"), pyLoadLocal(v_period_months, "period_months")))
				t206_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_start_index, "start_index"), pyInt(12)}, nil), 2)
				v_year = t206_unpack[0]
				v_month = t206_unpack[1]
				v_month = pyAugAssign("+", pyLoadLocal(v_month, "month"), pyInt(1))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_year, "year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month"), pyInt(1)}, nil)
				v_period_days = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_period_months, "period_months")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t207_item, t208_ok := it0.next()
								if !t208_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t207_item
								return pyCall(pyAttr(v_self, "_days_in_month"), []any{pyBinOp("//", pyBinOp("+", pyLoadLocal(v_start_index, "start_index"), pyLoadLocal(v_offset, "offset")), pyInt(12)), pyBinOp("+", pyBinOp("%", pyBinOp("+", pyLoadLocal(v_start_index, "start_index"), pyLoadLocal(v_offset, "offset")), pyInt(12)), pyInt(1))}, nil), true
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
				if pyTruthy(pyEq(v_name, "days_in_fiscal_half_year")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_period_days, "period_days")})
				}
				if pyTruthy(pyEq(v_name, "days_remaining_in_fiscal_half_year")) {
					v_elapsed = pyAttr(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil), pyLoadLocal(v_first, "first")), "days")
					panic(pyReturnSignal{value: pyBinOp("-", pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyInt(1)), pyLoadLocal(v_elapsed, "elapsed"))})
				}
				if pyTruthy((!pyIs(pyLoadLocal(v_weekday, "weekday"), nil))) {
					v_offset = pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_first, "first"), "isoweekday"), nil, nil)), pyInt(7))
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyInt(1)), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(1))})
				}
				v_weekend = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_period_days, "period_days")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t209_item, t210_ok := it0.next()
								if !t210_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t209_item
								if !(pyTruthy(pyCompareOp(">=", pyBinOp("%", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(5)))) {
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
				if pyTruthy(pyEq(v_name, "weekend_days_in_fiscal_half_year")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_first_day_of_half_year", "is_last_day_of_half_year", "is_first_day_of_week", "is_last_day_of_week"}}, v_name)) {
				t211_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t211_unpack[0]
				v__ = t211_unpack[1]
				if pyTruthy(pyEq(v_name, "is_first_day_of_half_year")) {
					panic(pyReturnSignal{value: pyAnd(pyContains(&pyTuple{items: []any{pyInt(1), pyInt(7)}}, pyAttr(pyLoadLocal(v_moment, "moment"), "month")), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(1)) })})
				}
				if pyTruthy(pyEq(v_name, "is_last_day_of_half_year")) {
					panic(pyReturnSignal{value: pyContains(&pyTuple{items: []any{&pyTuple{items: []any{pyInt(6), pyInt(30)}}, &pyTuple{items: []any{pyInt(12), pyInt(31)}}}}, &pyTuple{items: []any{pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}})})
				}
				if pyTruthy(pyEq(v_name, "is_first_day_of_week")) {
					panic(pyReturnSignal{value: pyEq(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil), pyInt(0))})
				}
				panic(pyReturnSignal{value: pyEq(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "weekday"), nil, nil), pyInt(6))})
			}
			if pyTruthy(pyEq(v_name, "add_millennia")) {
				t212_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t212_unpack[0]
				v_has_time = t212_unpack[1]
				v_amount = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "足す数"}, nil)
				v_shifted = pyCall(pyAttr(v_self, "_shift_months"), []any{pyLoadLocal(v_moment, "moment"), pyBinOp("*", pyLoadLocal(v_amount, "amount"), pyInt(12000))}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_shifted, "shifted"), nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "millennia_between")) {
				t213_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t213_unpack[0]
				v__ = t213_unpack[1]
				t214_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t214_unpack[0]
				v__ = t214_unpack[1]
				v_months = pyCall(pyAttr(v_self, "_complete_months"), []any{pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil)}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCompareOp(">=", pyLoadLocal(v_months, "months"), pyInt(0))), func() any { return pyBinOp("//", pyLoadLocal(v_months, "months"), pyInt(12000)) }, func() any {
					return pyUnary("-", pyBinOp("//", pyUnary("-", pyLoadLocal(v_months, "months")), pyInt(12000)))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_decade", "end_of_decade", "days_in_decade", "days_remaining_in_decade", "business_days_in_decade", "weekend_days_in_decade", "weekday_count_in_decade"}}, v_name)) {
				t215_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t215_unpack[0]
				v_has_time = t215_unpack[1]
				v_weekday = nil
				if pyTruthy(pyEq(v_name, "weekday_count_in_decade")) {
					v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
					if pyTruthy((!pyTruthy(func() bool {
						t216_cmp := pyInt(1)
						t217_cmp := pyLoadLocal(v_weekday, "weekday")
						if !pyCompareOp("<=", t216_cmp, t217_cmp) {
							return false
						}
						t218_cmp := pyInt(7)
						if !pyCompareOp("<=", t217_cmp, t218_cmp) {
							return false
						}
						return true
					}()))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
					}
				}
				v_start_year = pyBinOp("*", pyBinOp("//", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(10)), pyInt(10))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start_year, "start_year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_start_year, "start_year"), pyInt(1), pyInt(1)}, nil)
				v_last = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyBinOp("+", pyLoadLocal(v_start_year, "start_year"), pyInt(9)), pyInt(12), pyInt(31)}, nil)
				if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_decade", "end_of_decade"}}, v_name)) {
					v_target = pyCond(pyTruthy(pyEq(v_name, "start_of_decade")), func() any { return pyLoadLocal(v_first, "first") }, func() any { return pyLoadLocal(v_last, "last") })
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("year", pyAttr(pyLoadLocal(v_target, "target"), "year"), "month", pyAttr(pyLoadLocal(v_target, "target"), "month"), "day", pyAttr(pyLoadLocal(v_target, "target"), "day")))
					if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
				}
				v_period_days = pyBinOp("+", pyAttr(pyBinOp("-", pyLoadLocal(v_last, "last"), pyLoadLocal(v_first, "first")), "days"), pyInt(1))
				if pyTruthy(pyEq(v_name, "days_in_decade")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_period_days, "period_days")})
				}
				if pyTruthy(pyEq(v_name, "days_remaining_in_decade")) {
					panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyLoadLocal(v_last, "last"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days")})
				}
				if pyTruthy((!pyIs(pyLoadLocal(v_weekday, "weekday"), nil))) {
					v_offset = pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_first, "first"), "isoweekday"), nil, nil)), pyInt(7))
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyInt(1)), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(1))})
				}
				v_weekend = pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_period_days, "period_days")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t219_item, t220_ok := it0.next()
								if !t220_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t219_item
								if !(pyTruthy(pyCompareOp(">=", pyBinOp("%", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(5)))) {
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
				if pyTruthy(pyEq(v_name, "weekend_days_in_decade")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_first_day_of_decade", "is_last_day_of_decade", "is_first_day_of_century", "is_last_day_of_century"}}, v_name)) {
				t221_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t221_unpack[0]
				v__ = t221_unpack[1]
				if pyTruthy(pyEq(v_name, "is_first_day_of_decade")) {
					panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(10)), pyInt(0)), func() any {
						return pyAnd(pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(1)) })
					})})
				}
				if pyTruthy(pyEq(v_name, "is_last_day_of_decade")) {
					panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(10)), pyInt(9)), func() any {
						return pyAnd(pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(12)), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(31)) })
					})})
				}
				if pyTruthy(pyEq(v_name, "is_first_day_of_century")) {
					panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(100)), pyInt(0)), func() any {
						return pyAnd(pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(1)) })
					})})
				}
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(100)), pyInt(99)), func() any {
					return pyAnd(pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(12)), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(31)) })
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_same_decade", "is_same_century"}}, v_name)) {
				t222_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t222_unpack[0]
				v__ = t222_unpack[1]
				t223_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t223_unpack[0]
				v__ = t223_unpack[1]
				v_span = pyCond(pyTruthy(pyEq(v_name, "is_same_decade")), func() any { return pyInt(10) }, func() any { return pyInt(100) })
				panic(pyReturnSignal{value: pyEq(pyBinOp("//", pyAttr(pyLoadLocal(v_start, "start"), "year"), pyLoadLocal(v_span, "span")), pyBinOp("//", pyAttr(pyLoadLocal(v_end, "end"), "year"), pyLoadLocal(v_span, "span")))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_century", "end_of_century", "days_in_century", "days_remaining_in_century", "business_days_in_century", "weekend_days_in_century", "weekday_count_in_century"}}, v_name)) {
				t224_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t224_unpack[0]
				v_has_time = t224_unpack[1]
				v_weekday = nil
				if pyTruthy(pyEq(v_name, "weekday_count_in_century")) {
					v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
					if pyTruthy((!pyTruthy(func() bool {
						t225_cmp := pyInt(1)
						t226_cmp := pyLoadLocal(v_weekday, "weekday")
						if !pyCompareOp("<=", t225_cmp, t226_cmp) {
							return false
						}
						t227_cmp := pyInt(7)
						if !pyCompareOp("<=", t226_cmp, t227_cmp) {
							return false
						}
						return true
					}()))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
					}
				}
				v_start_year = pyBinOp("*", pyBinOp("//", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(100)), pyInt(100))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start_year, "start_year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_start_year, "start_year"), pyInt(1), pyInt(1)}, nil)
				v_last = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyBinOp("+", pyLoadLocal(v_start_year, "start_year"), pyInt(99)), pyInt(12), pyInt(31)}, nil)
				if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_century", "end_of_century"}}, v_name)) {
					v_target = pyCond(pyTruthy(pyEq(v_name, "start_of_century")), func() any { return pyLoadLocal(v_first, "first") }, func() any { return pyLoadLocal(v_last, "last") })
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("year", pyAttr(pyLoadLocal(v_target, "target"), "year"), "month", pyAttr(pyLoadLocal(v_target, "target"), "month"), "day", pyAttr(pyLoadLocal(v_target, "target"), "day")))
					if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
				}
				v_period_days = pyBinOp("+", pyAttr(pyBinOp("-", pyLoadLocal(v_last, "last"), pyLoadLocal(v_first, "first")), "days"), pyInt(1))
				if pyTruthy(pyEq(v_name, "days_in_century")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_period_days, "period_days")})
				}
				if pyTruthy(pyEq(v_name, "days_remaining_in_century")) {
					panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyLoadLocal(v_last, "last"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days")})
				}
				if pyTruthy((!pyIs(pyLoadLocal(v_weekday, "weekday"), nil))) {
					v_offset = pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_first, "first"), "isoweekday"), nil, nil)), pyInt(7))
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyInt(1)), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(1))})
				}
				t228_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_period_days, "period_days"), pyInt(7)}, nil), 2)
				v_full_weeks = t228_unpack[0]
				v_rest = t228_unpack[1]
				v_weekend = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_full_weeks, "full_weeks"), pyInt(2)), pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_rest, "rest")}, nil))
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
								v_offset = t229_item
								if !(pyTruthy(pyCompareOp(">=", pyBinOp("%", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(5)))) {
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
				}()}, nil))
				if pyTruthy(pyEq(v_name, "weekend_days_in_century")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_first_day_of_millennium", "is_last_day_of_millennium"}}, v_name)) {
				t231_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t231_unpack[0]
				v__ = t231_unpack[1]
				if pyTruthy(pyEq(v_name, "is_first_day_of_millennium")) {
					panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1000)), pyInt(0)), func() any {
						return pyAnd(pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(1)), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(1)) })
					})})
				}
				panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1000)), pyInt(999)), func() any {
					return pyAnd(pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyInt(12)), func() any { return pyEq(pyAttr(pyLoadLocal(v_moment, "moment"), "day"), pyInt(31)) })
				})})
			}
			if pyTruthy(pyEq(v_name, "is_same_millennium")) {
				t232_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t232_unpack[0]
				v__ = t232_unpack[1]
				t233_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t233_unpack[0]
				v__ = t233_unpack[1]
				panic(pyReturnSignal{value: pyEq(pyBinOp("//", pyAttr(pyLoadLocal(v_start, "start"), "year"), pyInt(1000)), pyBinOp("//", pyAttr(pyLoadLocal(v_end, "end"), "year"), pyInt(1000)))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"decade_start_year", "century_start_year", "millennium_start_year"}}, v_name)) {
				t234_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t234_unpack[0]
				v__ = t234_unpack[1]
				v_span = pySubscript(pyDictLiteral("decade_start_year", pyInt(10), "century_start_year", pyInt(100), "millennium_start_year", pyInt(1000)), v_name)
				panic(pyReturnSignal{value: pyBinOp("*", pyBinOp("//", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_span, "span")), pyLoadLocal(v_span, "span"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_millennium", "end_of_millennium", "days_in_millennium", "days_remaining_in_millennium", "business_days_in_millennium", "weekend_days_in_millennium", "weekday_count_in_millennium"}}, v_name)) {
				t235_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t235_unpack[0]
				v_has_time = t235_unpack[1]
				v_weekday = nil
				if pyTruthy(pyEq(v_name, "weekday_count_in_millennium")) {
					v_weekday = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "曜日番号"}, nil)
					if pyTruthy((!pyTruthy(func() bool {
						t236_cmp := pyInt(1)
						t237_cmp := pyLoadLocal(v_weekday, "weekday")
						if !pyCompareOp("<=", t236_cmp, t237_cmp) {
							return false
						}
						t238_cmp := pyInt(7)
						if !pyCompareOp("<=", t237_cmp, t238_cmp) {
							return false
						}
						return true
					}()))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の曜日番号は月曜が 1、日曜が 7 の範囲で書いてください")}, nil))
					}
				}
				v_start_year = pyBinOp("*", pyBinOp("//", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyInt(1000)), pyInt(1000))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start_year, "start_year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_start_year, "start_year"), pyInt(1), pyInt(1)}, nil)
				v_last = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyBinOp("+", pyLoadLocal(v_start_year, "start_year"), pyInt(999)), pyInt(12), pyInt(31)}, nil)
				if pyTruthy(pyContains(&pyTuple{items: []any{"start_of_millennium", "end_of_millennium"}}, v_name)) {
					v_target = pyCond(pyTruthy(pyEq(v_name, "start_of_millennium")), func() any { return pyLoadLocal(v_first, "first") }, func() any { return pyLoadLocal(v_last, "last") })
					v_shifted = pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("year", pyAttr(pyLoadLocal(v_target, "target"), "year"), "month", pyAttr(pyLoadLocal(v_target, "target"), "month"), "day", pyAttr(pyLoadLocal(v_target, "target"), "day")))
					if pyTruthy(pyLoadLocal(v_has_time, "has_time")) {
						panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_moment"), []any{pyLoadLocal(v_shifted, "shifted")}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_shifted, "shifted"), "date"), nil, nil), "isoformat"), nil, nil)})
				}
				v_period_days = pyBinOp("+", pyAttr(pyBinOp("-", pyLoadLocal(v_last, "last"), pyLoadLocal(v_first, "first")), "days"), pyInt(1))
				if pyTruthy(pyEq(v_name, "days_in_millennium")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_period_days, "period_days")})
				}
				if pyTruthy(pyEq(v_name, "days_remaining_in_millennium")) {
					panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyLoadLocal(v_last, "last"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days")})
				}
				if pyTruthy((!pyIs(pyLoadLocal(v_weekday, "weekday"), nil))) {
					v_offset = pyBinOp("%", pyBinOp("-", pyLoadLocal(v_weekday, "weekday"), pyCall(pyAttr(pyLoadLocal(v_first, "first"), "isoweekday"), nil, nil)), pyInt(7))
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("//", pyBinOp("-", pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyInt(1)), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(1))})
				}
				t239_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_period_days, "period_days"), pyInt(7)}, nil), 2)
				v_full_weeks = t239_unpack[0]
				v_rest = t239_unpack[1]
				v_weekend = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_full_weeks, "full_weeks"), pyInt(2)), pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_rest, "rest")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t240_item, t241_ok := it0.next()
								if !t241_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t240_item
								if !(pyTruthy(pyCompareOp(">=", pyBinOp("%", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(5)))) {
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
				}()}, nil))
				if pyTruthy(pyEq(v_name, "weekend_days_in_millennium")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_period_days, "period_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"decade_end_year", "century_end_year", "millennium_end_year", "year_in_decade", "year_in_century", "year_in_millennium", "years_elapsed_in_decade", "years_elapsed_in_century", "years_elapsed_in_millennium", "years_remaining_in_decade", "years_remaining_in_century", "years_remaining_in_millennium", "leap_years_in_decade", "leap_years_in_century", "leap_years_in_millennium"}}, v_name)) {
				t242_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t242_unpack[0]
				v__ = t242_unpack[1]
				v_span = pyInt(10)
				if pyTruthy(pyContains(v_name, "century")) {
					v_span = pyInt(100)
				} else {
					if pyTruthy(pyContains(v_name, "millennium")) {
						v_span = pyInt(1000)
					}
				}
				v_start_year = pyBinOp("*", pyBinOp("//", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_span, "span")), pyLoadLocal(v_span, "span"))
				v_end_year = pyBinOp("-", pyBinOp("+", pyLoadLocal(v_start_year, "start_year"), pyLoadLocal(v_span, "span")), pyInt(1))
				if pyTruthy(pyCall(pyAttr(v_name, "endswith"), []any{"_end_year"}, nil)) {
					panic(pyReturnSignal{value: pyLoadLocal(v_end_year, "end_year")})
				}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"year_in_"}, nil)) {
					panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_start_year, "start_year")), pyInt(1))})
				}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"years_elapsed_in_"}, nil)) {
					panic(pyReturnSignal{value: pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_start_year, "start_year"))})
				}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"years_remaining_in_"}, nil)) {
					panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_end_year, "end_year"), pyAttr(pyLoadLocal(v_moment, "moment"), "year"))})
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start_year, "start_year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_leap_years_through = &pyFunc{name: "leap_years_through", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t243_bound := pyBind("leap_years_through", []string{"year"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t243_bound
					v_year := t243_bound[0]
					_ = v_year
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("-", pyBinOp("//", v_year, pyInt(4)), pyBinOp("//", v_year, pyInt(100))), pyBinOp("//", v_year, pyInt(400)))})
					})
				}}
				panic(pyReturnSignal{value: pyBinOp("-", pyCall(pyLoadLocal(v_leap_years_through, "leap_years_through"), []any{pyLoadLocal(v_end_year, "end_year")}, nil), pyCall(pyLoadLocal(v_leap_years_through, "leap_years_through"), []any{pyBinOp("-", pyLoadLocal(v_start_year, "start_year"), pyInt(1))}, nil))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"days_elapsed_in_decade", "days_elapsed_in_century", "days_elapsed_in_millennium", "months_elapsed_in_decade", "months_elapsed_in_century", "months_elapsed_in_millennium", "months_remaining_in_decade", "months_remaining_in_century", "months_remaining_in_millennium", "common_years_in_decade", "common_years_in_century", "common_years_in_millennium", "first_leap_year_in_decade", "first_leap_year_in_century", "first_leap_year_in_millennium"}}, v_name)) {
				t244_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t244_unpack[0]
				v__ = t244_unpack[1]
				v_span = pyInt(10)
				if pyTruthy(pyContains(v_name, "century")) {
					v_span = pyInt(100)
				} else {
					if pyTruthy(pyContains(v_name, "millennium")) {
						v_span = pyInt(1000)
					}
				}
				v_start_year = pyBinOp("*", pyBinOp("//", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_span, "span")), pyLoadLocal(v_span, "span"))
				v_end_year = pyBinOp("-", pyBinOp("+", pyLoadLocal(v_start_year, "start_year"), pyLoadLocal(v_span, "span")), pyInt(1))
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"months_elapsed_in_"}, nil)) {
					panic(pyReturnSignal{value: pyBinOp("-", pyBinOp("+", pyBinOp("*", pyBinOp("-", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_start_year, "start_year")), pyInt(12)), pyAttr(pyLoadLocal(v_moment, "moment"), "month")), pyInt(1))})
				}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"months_remaining_in_"}, nil)) {
					panic(pyReturnSignal{value: pyBinOp("-", pyBinOp("+", pyBinOp("*", pyBinOp("-", pyLoadLocal(v_end_year, "end_year"), pyAttr(pyLoadLocal(v_moment, "moment"), "year")), pyInt(12)), pyInt(12)), pyAttr(pyLoadLocal(v_moment, "moment"), "month"))})
				}
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start_year, "start_year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"days_elapsed_in_"}, nil)) {
					panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_start_year, "start_year"), pyInt(1), pyInt(1)}, nil)), "days")})
				}
				v_is_leap_year = &pyFunc{name: "is_leap_year", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t245_bound := pyBind("is_leap_year", []string{"year"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t245_bound
					v_year := t245_bound[0]
					_ = v_year
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", v_year, pyInt(4)), pyInt(0)), func() any {
							return pyOr((!pyEq(pyBinOp("%", v_year, pyInt(100)), pyInt(0))), func() any { return pyEq(pyBinOp("%", v_year, pyInt(400)), pyInt(0)) })
						})})
					})
				}}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"first_leap_year_in_"}, nil)) {
					t246_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_start_year, "start_year"), pyBinOp("+", pyLoadLocal(v_end_year, "end_year"), pyInt(1))}, nil))
					for {
						t248_item, t249_ok := t246_iter.next()
						if !t249_ok {
							break
						}
						v_year = t248_item
						t250_code := pyRunLoopBody(func() {
							if pyTruthy(pyCall(pyLoadLocal(v_is_leap_year, "is_leap_year"), []any{pyLoadLocal(v_year, "year")}, nil)) {
								panic(pyReturnSignal{value: pyLoadLocal(v_year, "year")})
							}
						})
						if t250_code == 1 {
							break
						}
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_leap_years_through = &pyFunc{name: "leap_years_through", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t251_bound := pyBind("leap_years_through", []string{"year"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t251_bound
					v_year := t251_bound[0]
					_ = v_year
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("-", pyBinOp("//", v_year, pyInt(4)), pyBinOp("//", v_year, pyInt(100))), pyBinOp("//", v_year, pyInt(400)))})
					})
				}}
				v_leap_years = pyBinOp("-", pyCall(pyLoadLocal(v_leap_years_through, "leap_years_through"), []any{pyLoadLocal(v_end_year, "end_year")}, nil), pyCall(pyLoadLocal(v_leap_years_through, "leap_years_through"), []any{pyBinOp("-", pyLoadLocal(v_start_year, "start_year"), pyInt(1))}, nil))
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_span, "span"), pyLoadLocal(v_leap_years, "leap_years"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"months_in_decade", "months_in_century", "months_in_millennium", "weeks_elapsed_in_decade", "weeks_elapsed_in_century", "weeks_elapsed_in_millennium", "weeks_remaining_in_decade", "weeks_remaining_in_century", "weeks_remaining_in_millennium", "business_days_elapsed_in_decade", "business_days_elapsed_in_century", "business_days_elapsed_in_millennium", "weekend_days_elapsed_in_decade", "weekend_days_elapsed_in_century", "weekend_days_elapsed_in_millennium"}}, v_name)) {
				t252_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_moment = t252_unpack[0]
				v__ = t252_unpack[1]
				v_span = pyInt(10)
				if pyTruthy(pyContains(v_name, "century")) {
					v_span = pyInt(100)
				} else {
					if pyTruthy(pyContains(v_name, "millennium")) {
						v_span = pyInt(1000)
					}
				}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"months_in_"}, nil)) {
					panic(pyReturnSignal{value: pyBinOp("*", pyLoadLocal(v_span, "span"), pyInt(12))})
				}
				v_start_year = pyBinOp("*", pyBinOp("//", pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyLoadLocal(v_span, "span")), pyLoadLocal(v_span, "span"))
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_start_year, "start_year"), pyInt(1))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果が日付の範囲を超えました")}, nil))
				}
				v_first = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyLoadLocal(v_start_year, "start_year"), pyInt(1), pyInt(1)}, nil)
				v_elapsed_days = pyAttr(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil), pyLoadLocal(v_first, "first")), "days")
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"weeks_elapsed_in_"}, nil)) {
					panic(pyReturnSignal{value: pyBinOp("//", pyLoadLocal(v_elapsed_days, "elapsed_days"), pyInt(7))})
				}
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"weeks_remaining_in_"}, nil)) {
					v_last = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date"), []any{pyBinOp("-", pyBinOp("+", pyLoadLocal(v_start_year, "start_year"), pyLoadLocal(v_span, "span")), pyInt(1)), pyInt(12), pyInt(31)}, nil)
					panic(pyReturnSignal{value: pyBinOp("//", pyAttr(pyBinOp("-", pyLoadLocal(v_last, "last"), pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "date"), nil, nil)), "days"), pyInt(7))})
				}
				t253_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_elapsed_days, "elapsed_days"), pyInt(7)}, nil), 2)
				v_full_weeks = t253_unpack[0]
				v_rest = t253_unpack[1]
				v_weekend = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_full_weeks, "full_weeks"), pyInt(2)), pyCall(pyBuiltin("sum"), []any{func() any {
					var v_offset any = pyUnbound
					_ = v_offset
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_rest, "rest")}, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t254_item, t255_ok := it0.next()
								if !t255_ok {
									it0 = nil
									return nil, false
								}
								v_offset = t254_item
								if !(pyTruthy(pyCompareOp(">=", pyBinOp("%", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_first, "first"), "weekday"), nil, nil), pyLoadLocal(v_offset, "offset")), pyInt(7)), pyInt(5)))) {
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
				}()}, nil))
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"weekend_days_elapsed_in_"}, nil)) {
					panic(pyReturnSignal{value: pyLoadLocal(v_weekend, "weekend")})
				}
				panic(pyReturnSignal{value: pyBinOp("-", pyLoadLocal(v_elapsed_days, "elapsed_days"), pyLoadLocal(v_weekend, "weekend"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"days_between", "seconds_between"}}, v_name)) {
				t256_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
				v_start = t256_unpack[0]
				v__ = t256_unpack[1]
				t257_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil), 2)
				v_end = t257_unpack[0]
				v__ = t257_unpack[1]
				v_difference = pyBinOp("-", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start"))
				if pyTruthy(pyEq(v_name, "days_between")) {
					panic(pyReturnSignal{value: pyAttr(pyBinOp("-", pyCall(pyAttr(pyLoadLocal(v_end, "end"), "date"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_start, "start"), "date"), nil, nil)), "days")})
				}
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("*", pyAttr(pyLoadLocal(v_difference, "difference"), "days"), pyInt(86400)), pyAttr(pyLoadLocal(v_difference, "difference"), "seconds"))})
			}
			t258_unpack := pyUnpack(pyCall(pyAttr(v_self, "_parse_moment"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil), 2)
			v_moment = t258_unpack[0]
			v__ = t258_unpack[1]
			v_pattern = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_format_with_pattern"), []any{pyLoadLocal(v_moment, "moment"), pyLoadLocal(v_pattern, "pattern")}, nil)})
		})
	}}, "_current_moment": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t259_bound := pyBind("_current_moment", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t259_bound
		var v_moment any = pyUnbound
		_ = v_moment
		_ = v_self
		return pyRunFunc(func() {
			v_moment = pyCall(pyAttr(v_self, "_clock"), nil, nil)
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_moment, "moment"), pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "datetime")}, nil)) {
				if pyTruthy((!pyIs(pyAttr(pyLoadLocal(v_moment, "moment"), "tzinfo"), nil))) {
					v_moment = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "astimezone"), nil, nil), "replace"), nil, pyKwargs("tzinfo", nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "replace"), nil, pyKwargs("microsecond", pyInt(0)))})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_moment, "moment"), pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "date")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "datetime"), []any{pyAttr(pyLoadLocal(v_moment, "moment"), "year"), pyAttr(pyLoadLocal(v_moment, "moment"), "month"), pyAttr(pyLoadLocal(v_moment, "moment"), "day")}, nil)})
			}
			pyRaise(pyCall(pyBuiltin("TypeError"), []any{"clock は datetime を返してください"}, nil))
		})
	}}, "_format_moment": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t260_bound := pyBind("_format_moment", []string{"moment"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t260_bound
		v_moment := t260_bound[0]
		_ = v_moment
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyAttr(v_moment, "year"), 0, "04d"), "-", pyFStrValue(pyAttr(v_moment, "month"), 0, "02d"), "-", pyFStrValue(pyAttr(v_moment, "day"), 0, "02d"), " ", pyFStrValue(pyAttr(v_moment, "hour"), 0, "02d"), ":", pyFStrValue(pyAttr(v_moment, "minute"), 0, "02d"), ":", pyFStrValue(pyAttr(v_moment, "second"), 0, "02d"))})
		})
	}}, "_make_moment": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t261_bound := pyBind("_make_moment", []string{"parts", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t261_bound
		v_parts := t261_bound[0]
		v_line := t261_bound[1]
		v_name := t261_bound[2]
		var v_padded any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_padded
		_ = v_parts
		return pyRunFunc(func() {
			v_padded = pyBinOp("+", v_parts, pyBinOp("*", &pyList{items: []any{pyInt(0)}}, pyBinOp("-", pyInt(6), pyCall(pyBuiltin("len"), []any{v_parts}, nil))))
			func() {
				defer func() {
					t263_exc := recover()
					if t263_exc == nil {
						return
					}
					if pyExcMatches(t263_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t263_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_date_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の日付・時刻は存在しません（月・日・時・分・秒の範囲を確認してください）")}, nil))
						return
					}
					panic(t263_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "datetime"), pyArgList(pyStarArg(pyLoadLocal(v_padded, "padded"))), nil)})
			}()
		})
	}}, "_format_with_pattern": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t264_bound := pyBind("_format_with_pattern", []string{"moment", "pattern"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t264_bound
		v_moment := t264_bound[0]
		v_pattern := t264_bound[1]
		var v_replacements any = pyUnbound
		var v_result any = pyUnbound
		var v_token any = pyUnbound
		_ = v_moment
		_ = v_pattern
		_ = v_replacements
		_ = v_result
		_ = v_token
		return pyRunFunc(func() {
			v_replacements = pyDictLiteral("YYYY", pyFStrValue(pyAttr(v_moment, "year"), 0, "04d"), "MM", pyFStrValue(pyAttr(v_moment, "month"), 0, "02d"), "DD", pyFStrValue(pyAttr(v_moment, "day"), 0, "02d"), "HH", pyFStrValue(pyAttr(v_moment, "hour"), 0, "02d"), "mm", pyFStrValue(pyAttr(v_moment, "minute"), 0, "02d"), "ss", pyFStrValue(pyAttr(v_moment, "second"), 0, "02d"), "W", pySubscript(pySubscript(pyLoadGlobal(asl__evaluator_date__WEEKDAY_NAMES, "_WEEKDAY_NAMES"), pyCall(pyAttr(v_moment, "weekday"), nil, nil)), pyInt(0)))
			v_result = v_pattern
			t265_iter := pyIterate(&pyTuple{items: []any{"YYYY", "MM", "DD", "HH", "mm", "ss", "W"}})
			for {
				t267_item, t268_ok := t265_iter.next()
				if !t268_ok {
					break
				}
				v_token = t267_item
				t269_code := pyRunLoopBody(func() {
					v_result = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "replace"), []any{pyLoadLocal(v_token, "token"), pySubscript(pyLoadLocal(v_replacements, "replacements"), pyLoadLocal(v_token, "token"))}, nil)
				})
				if t269_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_is_leap_year": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t270_bound := pyBind("_is_leap_year", []string{"year"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t270_bound
		v_year := t270_bound[0]
		_ = v_year
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyAnd(pyEq(pyBinOp("%", v_year, pyInt(4)), pyInt(0)), func() any {
				return pyOr((!pyEq(pyBinOp("%", v_year, pyInt(100)), pyInt(0))), func() any { return pyEq(pyBinOp("%", v_year, pyInt(400)), pyInt(0)) })
			})})
		})
	}}, "_duration_text": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t271_bound := pyBind("_duration_text", []string{"seconds"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t271_bound
		v_seconds := t271_bound[0]
		var v_amount any = pyUnbound
		var v_label any = pyUnbound
		var v_parts any = pyUnbound
		var v_rest any = pyUnbound
		var v_sign any = pyUnbound
		var v_unit any = pyUnbound
		_ = v_amount
		_ = v_label
		_ = v_parts
		_ = v_rest
		_ = v_seconds
		_ = v_sign
		_ = v_unit
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_seconds, pyInt(0))) {
				panic(pyReturnSignal{value: "0秒"})
			}
			v_sign = pyCond(pyTruthy(pyCompareOp("<", v_seconds, pyInt(0))), func() any { return "-" }, func() any { return "" })
			v_rest = pyCall(pyBuiltin("abs"), []any{v_seconds}, nil)
			v_parts = &pyList{items: []any{}}
			t272_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{pyInt(86400), "日"}}, &pyTuple{items: []any{pyInt(3600), "時間"}}, &pyTuple{items: []any{pyInt(60), "分"}}, &pyTuple{items: []any{pyInt(1), "秒"}}}})
			for {
				t274_item, t275_ok := t272_iter.next()
				if !t275_ok {
					break
				}
				t276_unpack := pyUnpack(t274_item, 2)
				v_unit = t276_unpack[0]
				v_label = t276_unpack[1]
				t277_code := pyRunLoopBody(func() {
					t278_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_rest, "rest"), pyLoadLocal(v_unit, "unit")}, nil), 2)
					v_amount = t278_unpack[0]
					v_rest = t278_unpack[1]
					if pyTruthy(pyLoadLocal(v_amount, "amount")) {
						_ = pyCall(pyAttr(pyLoadLocal(v_parts, "parts"), "append"), []any{pyFStr(pyFStrValue(pyLoadLocal(v_amount, "amount"), 0, ""), pyFStrValue(pyLoadLocal(v_label, "label"), 0, ""))}, nil)
					}
				})
				if t277_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_sign, "sign"), pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_parts, "parts")}, nil))})
		})
	}}, "_shift_business_days": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t279_bound := pyBind("_shift_business_days", []string{"moment", "amount"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t279_bound
		v_moment := t279_bound[0]
		v_amount := t279_bound[1]
		var v_current any = pyUnbound
		var v_remaining any = pyUnbound
		var v_step any = pyUnbound
		_ = v_amount
		_ = v_current
		_ = v_moment
		_ = v_remaining
		_ = v_step
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_amount, pyInt(0))) {
				panic(pyReturnSignal{value: v_moment})
			}
			v_step = pyCond(pyTruthy(pyCompareOp(">", v_amount, pyInt(0))), func() any { return pyInt(1) }, func() any { return pyUnary("-", pyInt(1)) })
			v_remaining = pyCall(pyBuiltin("abs"), []any{v_amount}, nil)
			v_current = v_moment
			func() {
				defer func() {
					t281_exc := recover()
					if t281_exc == nil {
						return
					}
					if pyExcMatches(t281_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t281_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: nil})
						return
					}
					panic(t281_exc)
				}()
				for pyTruthy(pyCompareOp(">", pyLoadLocal(v_remaining, "remaining"), pyInt(5))) {
					t283_code := pyRunLoopBody(func() {
						v_current = pyAugAssign("+", pyLoadLocal(v_current, "current"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyBinOp("*", pyInt(7), pyLoadLocal(v_step, "step")))))
						v_remaining = pyAugAssign("-", pyLoadLocal(v_remaining, "remaining"), pyInt(5))
					})
					if t283_code == 1 {
						break
					}
				}
				for pyTruthy(pyLoadLocal(v_remaining, "remaining")) {
					t285_code := pyRunLoopBody(func() {
						v_current = pyAugAssign("+", pyLoadLocal(v_current, "current"), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_date_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyLoadLocal(v_step, "step"))))
						if pyTruthy(pyCompareOp("<", pyCall(pyAttr(pyLoadLocal(v_current, "current"), "weekday"), nil, nil), pyInt(5))) {
							v_remaining = pyAugAssign("-", pyLoadLocal(v_remaining, "remaining"), pyInt(1))
						}
					})
					if t285_code == 1 {
						break
					}
				}
			}()
			panic(pyReturnSignal{value: pyLoadLocal(v_current, "current")})
		})
	}}}, t1_classVars)
	asl__evaluator_date__DateMixin = t286_class
}
