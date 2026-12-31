// 📌 生成コード: src/asl/_evaluator_file_expansion.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_file_expansion_AslRuntimeError any = pyUnbound
var asl__evaluator_file_expansion_Path any = pyUnbound
var asl__evaluator_file_expansion__FileExpansionMixin any = pyUnbound
var asl__evaluator_file_expansion__path_suffix any = pyUnbound
var asl__evaluator_file_expansion_os any = pyUnbound

func aslInit__evaluator_file_expansion() {
	__name__ := "asl._evaluator_file_expansion"
	_ = __name__
	asl__evaluator_file_expansion_os = pyModuleOf("os")
	asl__evaluator_file_expansion_Path = pyAttr(pyModuleOf("pathlib"), "Path")
	asl__evaluator_file_expansion_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_file_expansion__path_suffix = pyLoadGlobal(asl__evaluator_common__path_suffix, "_path_suffix")
	t1_classVars := map[string]any{}
	t453_class := pyMakeClass("_FileExpansionMixin", []any{}, map[string]*pyMethod{"_require_extension": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t2_bound := pyBind("_require_extension", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_value := t2_bound[0]
		v_line := t2_bound[1]
		v_name := t2_bound[2]
		var v_extension any = pyUnbound
		_ = v_extension
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の拡張子は文字列で書いてください")}, nil))
			}
			v_extension = pyCall(pyAttr(v_value, "removeprefix"), []any{"."}, nil)
			if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_extension, "extension"))), func() any {
				return pyOr((!pyEq(pyLoadLocal(v_extension, "extension"), pyCall(pyAttr(pyLoadLocal(v_extension, "extension"), "strip"), nil, nil))), func() any {
					return pyCall(pyBuiltin("any"), []any{func() any {
						var v_mark any = pyUnbound
						_ = v_mark
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate("./\\\x00")
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t3_item, t4_ok := it0.next()
									if !t4_ok {
										it0 = nil
										return nil, false
									}
									v_mark = t3_item
									return pyContains(pyLoadLocal(v_extension, "extension"), pyLoadLocal(v_mark, "mark")), true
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
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の拡張子に区切りや点や空白は入れられません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_extension, "extension")})
		})
	}}, "_path_expansion5": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t5_bound := pyBind("_path_expansion5", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t5_bound
		v_name := t5_bound[0]
		v_values := t5_bound[1]
		v_line := t5_bound[2]
		var v_base any = pyUnbound
		var v_error any = pyUnbound
		var v_extension any = pyUnbound
		var v_home any = pyUnbound
		var v_new_name any = pyUnbound
		var v_parent any = pyUnbound
		var v_reserved any = pyUnbound
		var v_stem any = pyUnbound
		var v_stem_text any = pyUnbound
		var v_suffix any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		var v_value any = pyUnbound
		_ = v_base
		_ = v_error
		_ = v_extension
		_ = v_home
		_ = v_line
		_ = v_name
		_ = v_new_name
		_ = v_parent
		_ = v_reserved
		_ = v_self
		_ = v_stem
		_ = v_stem_text
		_ = v_suffix
		_ = v_target
		_ = v_target_text
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "is_valid_file_name")) {
				v_value = pySubscript(v_values, pyInt(0))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": is_valid_file_name の名前は文字列で書いてください")}, nil))
				}
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil))), func() any {
					return pyOr(pyContains(&pyTuple{items: []any{".", ".."}}, pyLoadLocal(v_value, "value")), func() any {
						return pyOr((!pyEq(pyLoadLocal(v_value, "value"), pyCall(pyAttr(pyLoadLocal(v_value, "value"), "strip"), nil, nil))), func() any {
							return pyOr(pyCall(pyAttr(pyLoadLocal(v_value, "value"), "endswith"), []any{"."}, nil), func() any {
								return pyOr(pyCall(pyBuiltin("any"), []any{func() any {
									var v_mark any = pyUnbound
									_ = v_mark
									var it0 *pyIter
									innerActive0 := false
									_ = innerActive0
									it0 = pyIterate("/\\<>:\"|?*\x00")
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
												v_mark = t8_item
												return pyContains(pyLoadLocal(v_value, "value"), pyLoadLocal(v_mark, "mark")), true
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
									return pyCall(pyBuiltin("any"), []any{func() any {
										var v_mark any = pyUnbound
										_ = v_mark
										var it0 *pyIter
										innerActive0 := false
										_ = innerActive0
										it0 = pyIterate(pyLoadLocal(v_value, "value"))
										done := false
										var pull func(level int) (any, bool)
										pull = func(level int) (any, bool) {
											switch level {
											case 0:
												for {
													t6_item, t7_ok := it0.next()
													if !t7_ok {
														it0 = nil
														return nil, false
													}
													v_mark = t6_item
													return pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_mark, "mark")}, nil), pyInt(32)), true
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
							})
						})
					})
				})) {
					panic(pyReturnSignal{value: false})
				}
				v_stem = pyCall(pyAttr(pySubscript(pyCall(pyAttr(pyLoadLocal(v_value, "value"), "split"), []any{".", pyInt(1)}, nil), pyInt(0)), "upper"), nil, nil)
				v_reserved = pyBinOp("|", pySetLiteral("CON", "PRN", "AUX", "NUL"), func() any {
					var v_number any = pyUnbound
					_ = v_number
					var v_prefix any = pyUnbound
					_ = v_prefix
					var items []any
					t10_iter := pyIterate(&pyTuple{items: []any{"COM", "LPT"}})
					for {
						t11_item, t12_ok := t10_iter.next()
						if !t12_ok {
							break
						}
						v_prefix = t11_item
						t13_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyInt(10)}, nil))
						for {
							t14_item, t15_ok := t13_iter.next()
							if !t15_ok {
								break
							}
							v_number = t14_item
							items = append(items, pyFStr(pyFStrValue(pyLoadLocal(v_prefix, "prefix"), 0, ""), pyFStrValue(pyLoadLocal(v_number, "number"), 0, "")))
						}
					}
					return pyToSet(items)
				}())
				panic(pyReturnSignal{value: (!pyContains(pyLoadLocal(v_reserved, "reserved"), pyLoadLocal(v_stem, "stem")))})
			}
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_target = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			if pyTruthy(pyEq(v_name, "expand_home_path")) {
				if pyTruthy(pyOr(pyEq(pyLoadLocal(v_target_text, "target_text"), "~"), func() any {
					return pyCall(pyAttr(pyLoadLocal(v_target_text, "target_text"), "startswith"), []any{&pyTuple{items: []any{"~/", "~\\"}}}, nil)
				})) {
					func() {
						defer func() {
							t17_exc := recover()
							if t17_exc == nil {
								return
							}
							if pyExcMatches(t17_exc, &pyTuple{items: []any{pyBuiltin("OSError"), pyBuiltin("RuntimeError")}}) {
								pyCurrentExc = append(pyCurrentExc, t17_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t17_exc
								defer func() {
									v_error = pyUnbound
								}()
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ホームフォルダを確かめられません (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
								return
							}
							panic(t17_exc)
						}()
						v_home = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), "home"), nil, nil)
					}()
					if pyTruthy(pyEq(pyLoadLocal(v_target_text, "target_text"), "~")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_home, "home")}, nil)})
					}
					panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_home, "home"), pySubscript(pyLoadLocal(v_target_text, "target_text"), &pySlice{start: pyInt(2), stop: nil, step: nil})}, nil)}, nil)})
				}
				if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target_text, "target_text"), "startswith"), []any{"~"}, nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": expand_home_path は先頭の「~」だけを広げられます（「~名前」の形は書けません）")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_target_text, "target_text")})
			}
			if pyTruthy(pyOr((!pyTruthy(pyAttr(pyLoadLocal(v_target, "target"), "name"))), func() any {
				return pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name"))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには名前が必要です")}, nil))
			}
			v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
			if pyTruthy(pyEq(v_name, "ensure_extension")) {
				v_extension = pyCall(pyAttr(v_self, "_require_extension"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil), pyFStr(".", pyFStrValue(pyLoadLocal(v_extension, "extension"), 0, "")))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_target_text, "target_text")})
				}
				v_base = pyLoadLocal(v_target_text, "target_text")
				if pyTruthy(pyCall(pyAttr(pyAttr(pyLoadLocal(v_target, "target"), "name"), "endswith"), []any{"."}, nil)) {
					v_base = pySubscript(pyLoadLocal(v_target_text, "target_text"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})
				}
				panic(pyReturnSignal{value: pyFStr(pyFStrValue(pyLoadLocal(v_base, "base"), 0, ""), ".", pyFStrValue(pyLoadLocal(v_extension, "extension"), 0, ""))})
			}
			if pyTruthy(pyEq(v_name, "remove_extension")) {
				v_stem = pyAttr(pyLoadLocal(v_target, "target"), "stem")
				if pyTruthy(pyAnd((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil))), func() any {
					return pyAnd(pyCall(pyAttr(pyAttr(pyLoadLocal(v_target, "target"), "name"), "endswith"), []any{"."}, nil), func() any {
						return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name")))
					})
				})) {
					v_stem = pySubscript(pyAttr(pyLoadLocal(v_target, "target"), "name"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})
				}
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return pyLoadLocal(v_stem, "stem") }, func() any {
					return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_stem, "stem")}, nil)}, nil)
				})})
			}
			v_stem_text = pySubscript(v_values, pyInt(1))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_stem_text, "stem_text"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": with_path_stem の名前は文字列で書いてください")}, nil))
			}
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_stem_text, "stem_text"), "strip"), nil, nil))), func() any {
				return pyOr(pyContains(&pyTuple{items: []any{".", ".."}}, pyLoadLocal(v_stem_text, "stem_text")), func() any {
					return pyOr((!pyEq(pyLoadLocal(v_stem_text, "stem_text"), pyCall(pyAttr(pyLoadLocal(v_stem_text, "stem_text"), "strip"), nil, nil))), func() any {
						return pyOr(pyCall(pyAttr(pyLoadLocal(v_stem_text, "stem_text"), "endswith"), []any{"."}, nil), func() any {
							return pyCall(pyBuiltin("any"), []any{func() any {
								var v_mark any = pyUnbound
								_ = v_mark
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate("/\\\x00")
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t18_item, t19_ok := it0.next()
											if !t19_ok {
												it0 = nil
												return nil, false
											}
											v_mark = t18_item
											return pyContains(pyLoadLocal(v_stem_text, "stem_text"), pyLoadLocal(v_mark, "mark")), true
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
					})
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": with_path_stem の名前に区切りは入れられません")}, nil))
			}
			v_suffix = pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil)
			if pyTruthy(pyAnd((!pyTruthy(pyLoadLocal(v_suffix, "suffix"))), func() any {
				return pyAnd(pyCall(pyAttr(pyAttr(pyLoadLocal(v_target, "target"), "name"), "endswith"), []any{"."}, nil), func() any {
					return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name")))
				})
			})) {
				v_suffix = "."
			}
			v_new_name = pyFStr(pyFStrValue(pyLoadLocal(v_stem_text, "stem_text"), 0, ""), pyFStrValue(pyLoadLocal(v_suffix, "suffix"), 0, ""))
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return pyLoadLocal(v_new_name, "new_name") }, func() any {
				return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_new_name, "new_name")}, nil)}, nil)
			})})
		})
	}}, "_file_expansion5": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t20_bound := pyBind("_file_expansion5", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t20_bound
		v_name := t20_bound[0]
		v_values := t20_bound[1]
		v_path := t20_bound[2]
		v_path_text := t20_bound[3]
		v_line := t20_bound[4]
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_extension any = pyUnbound
		_ = v_entries
		_ = v_error
		_ = v_extension
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t22_exc := recover()
					if t22_exc == nil {
						return
					}
					if pyExcMatches(t22_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t22_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t22_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t22_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			if pyTruthy(pyEq(v_name, "count_entries")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entries, "entries")}, nil)})
			}
			v_extension = pyCall(pyAttr(v_self, "_require_extension"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
				var v_entry any = pyUnbound
				_ = v_entry
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t23_item, t24_ok := it0.next()
							if !t24_ok {
								it0 = nil
								return nil, false
							}
							v_entry = t23_item
							if !(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any {
								return pyAnd((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))), func() any {
									return pyEq(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_entry, "entry")}, nil), pyFStr(".", pyFStrValue(pyLoadLocal(v_extension, "extension"), 0, "")))
								})
							}))) {
								continue
							}
							return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
	}}, "_path_expansion6": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t25_bound := pyBind("_path_expansion6", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t25_bound
		v_name := t25_bound[0]
		v_values := t25_bound[1]
		v_line := t25_bound[2]
		var v_candidate any = pyUnbound
		var v_candidate_name any = pyUnbound
		var v_cleaned any = pyUnbound
		var v_dot any = pyUnbound
		var v_error any = pyUnbound
		var v_head any = pyUnbound
		var v_home any = pyUnbound
		var v_new_name any = pyUnbound
		var v_normalized any = pyUnbound
		var v_number any = pyUnbound
		var v_other_text any = pyUnbound
		var v_parent any = pyUnbound
		var v_relative any = pyUnbound
		var v_reserved any = pyUnbound
		var v_rest any = pyUnbound
		var v_stem any = pyUnbound
		var v_suffix any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		var v_value any = pyUnbound
		_ = v_candidate
		_ = v_candidate_name
		_ = v_cleaned
		_ = v_dot
		_ = v_error
		_ = v_head
		_ = v_home
		_ = v_line
		_ = v_name
		_ = v_new_name
		_ = v_normalized
		_ = v_number
		_ = v_other_text
		_ = v_parent
		_ = v_relative
		_ = v_reserved
		_ = v_rest
		_ = v_self
		_ = v_stem
		_ = v_suffix
		_ = v_target
		_ = v_target_text
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "sanitize_file_name")) {
				v_value = pySubscript(v_values, pyInt(0))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": sanitize_file_name の名前は文字列で書いてください")}, nil))
				}
				v_cleaned = pyCall(pyAttr(pyCall(pyAttr("", "join"), []any{func() any {
					var v_mark any = pyUnbound
					_ = v_mark
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_value, "value"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t26_item, t27_ok := it0.next()
								if !t27_ok {
									it0 = nil
									return nil, false
								}
								v_mark = t26_item
								return pyCond(pyTruthy(pyOr(pyContains("/\\<>:\"|?*", pyLoadLocal(v_mark, "mark")), func() any {
									return pyCompareOp("<", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_mark, "mark")}, nil), pyInt(32))
								})), func() any { return "_" }, func() any { return pyLoadLocal(v_mark, "mark") }), true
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
				}()}, nil), "strip"), nil, nil)
				v_cleaned = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_cleaned, "cleaned"), "rstrip"), []any{". "}, nil), "strip"), nil, nil)
				if pyTruthy(pyContains(&pyTuple{items: []any{"", ".", ".."}}, pyLoadLocal(v_cleaned, "cleaned"))) {
					panic(pyReturnSignal{value: "_"})
				}
				v_stem = pyCall(pyAttr(pySubscript(pyCall(pyAttr(pyLoadLocal(v_cleaned, "cleaned"), "split"), []any{".", pyInt(1)}, nil), pyInt(0)), "upper"), nil, nil)
				v_reserved = pyBinOp("|", pySetLiteral("CON", "PRN", "AUX", "NUL"), func() any {
					var v_number any = pyUnbound
					_ = v_number
					var v_prefix any = pyUnbound
					_ = v_prefix
					var items []any
					t28_iter := pyIterate(&pyTuple{items: []any{"COM", "LPT"}})
					for {
						t29_item, t30_ok := t28_iter.next()
						if !t30_ok {
							break
						}
						v_prefix = t29_item
						t31_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(1), pyInt(10)}, nil))
						for {
							t32_item, t33_ok := t31_iter.next()
							if !t33_ok {
								break
							}
							v_number = t32_item
							items = append(items, pyFStr(pyFStrValue(pyLoadLocal(v_prefix, "prefix"), 0, ""), pyFStrValue(pyLoadLocal(v_number, "number"), 0, "")))
						}
					}
					return pyToSet(items)
				}())
				if pyTruthy(pyContains(pyLoadLocal(v_reserved, "reserved"), pyLoadLocal(v_stem, "stem"))) {
					t34_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_cleaned, "cleaned"), "partition"), []any{"."}, nil), 3)
					v_head = t34_unpack[0]
					v_dot = t34_unpack[1]
					v_rest = t34_unpack[2]
					v_cleaned = pyFStr(pyFStrValue(pyLoadLocal(v_head, "head"), 0, ""), "_", pyFStrValue(pyLoadLocal(v_dot, "dot"), 0, ""), pyFStrValue(pyLoadLocal(v_rest, "rest"), 0, ""))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_cleaned, "cleaned")})
			}
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_target = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			if pyTruthy(pyEq(v_name, "is_same_entry")) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				func() {
					defer func() {
						t36_exc := recover()
						if t36_exc == nil {
							return
						}
						if pyExcMatches(t36_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t36_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t36_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "samefile"), []any{pyLoadLocal(v_target, "target"), pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)}, nil)})
				}()
			}
			if pyTruthy(pyEq(v_name, "contract_home_path")) {
				if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_absolute"), nil, nil)))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_target_text, "target_text")})
				}
				v_normalized = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)}, nil)
				func() {
					defer func() {
						t38_exc := recover()
						if t38_exc == nil {
							return
						}
						if pyExcMatches(t38_exc, &pyTuple{items: []any{pyBuiltin("OSError"), pyBuiltin("RuntimeError")}}) {
							pyCurrentExc = append(pyCurrentExc, t38_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t38_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ホームフォルダを確かめられません (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
							return
						}
						panic(t38_exc)
					}()
					v_home = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyCall(pyBuiltin("str"), []any{pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), "home"), nil, nil)}, nil)}, nil)}, nil)
				}()
				if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), pyLoadLocal(v_home, "home"))) {
					panic(pyReturnSignal{value: "~"})
				}
				func() {
					defer func() {
						t40_exc := recover()
						if t40_exc == nil {
							return
						}
						if pyExcMatches(t40_exc, pyBuiltin("ValueError")) {
							pyCurrentExc = append(pyCurrentExc, t40_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: pyLoadLocal(v_target_text, "target_text")})
						}
						panic(t40_exc)
					}()
					v_relative = pyCall(pyAttr(pyLoadLocal(v_normalized, "normalized"), "relative_to"), []any{pyLoadLocal(v_home, "home")}, nil)
				}()
				panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{"~", pyLoadLocal(v_relative, "relative")}, nil)}, nil)})
			}
			if pyTruthy(pyOr((!pyTruthy(pyAttr(pyLoadLocal(v_target, "target"), "name"))), func() any {
				return pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name"))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには名前が必要です")}, nil))
			}
			v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"lower_path_extension", "upper_path_extension"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil)))) {
					panic(pyReturnSignal{value: pyLoadLocal(v_target_text, "target_text")})
				}
				v_suffix = pyCond(pyTruthy(pyEq(v_name, "lower_path_extension")), func() any {
					return pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil), "lower"), nil, nil)
				}, func() any {
					return pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil), "upper"), nil, nil)
				})
				v_new_name = pyFStr(pyFStrValue(pyAttr(pyLoadLocal(v_target, "target"), "stem"), 0, ""), pyFStrValue(pyLoadLocal(v_suffix, "suffix"), 0, ""))
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return pyLoadLocal(v_new_name, "new_name") }, func() any {
					return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_new_name, "new_name")}, nil)}, nil)
				})})
			}
			if pyTruthy(pyAnd((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_symlink"), nil, nil))), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "exists"), nil, nil))) })) {
				panic(pyReturnSignal{value: pyLoadLocal(v_target_text, "target_text")})
			}
			v_stem = pyAttr(pyLoadLocal(v_target, "target"), "stem")
			v_suffix = pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil)
			if pyTruthy(pyAnd((!pyTruthy(pyLoadLocal(v_suffix, "suffix"))), func() any {
				return pyAnd(pyCall(pyAttr(pyAttr(pyLoadLocal(v_target, "target"), "name"), "endswith"), []any{"."}, nil), func() any {
					return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name")))
				})
			})) {
				v_stem = pySubscript(pyAttr(pyLoadLocal(v_target, "target"), "name"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})
				v_suffix = "."
			}
			v_number = pyInt(1)
			for pyTruthy(true) {
				t42_code := pyRunLoopBody(func() {
					v_candidate_name = pyFStr(pyFStrValue(pyLoadLocal(v_stem, "stem"), 0, ""), "-", pyFStrValue(pyLoadLocal(v_number, "number"), 0, ""), pyFStrValue(pyLoadLocal(v_suffix, "suffix"), 0, ""))
					v_candidate = pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any {
						return pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_candidate_name, "candidate_name")}, nil)
					}, func() any {
						return pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_candidate_name, "candidate_name")}, nil)
					})
					if pyTruthy(pyAnd((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_candidate, "candidate"), "is_symlink"), nil, nil))), func() any {
						return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_candidate, "candidate"), "exists"), nil, nil)))
					})) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_candidate, "candidate")}, nil)})
					}
					v_number = pyAugAssign("+", pyLoadLocal(v_number, "number"), pyInt(1))
				})
				if t42_code == 1 {
					break
				}
			}
		})
	}}, "_file_expansion6": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t43_bound := pyBind("_file_expansion6", []string{"name", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t43_bound
		v_name := t43_bound[0]
		v_path := t43_bound[1]
		v_path_text := t43_bound[2]
		v_line := t43_bound[3]
		var v_counts any = pyUnbound
		var v_entries any = pyUnbound
		var v_entry any = pyUnbound
		var v_error any = pyUnbound
		var v_extension any = pyUnbound
		_ = v_counts
		_ = v_entries
		_ = v_entry
		_ = v_error
		_ = v_extension
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t45_exc := recover()
					if t45_exc == nil {
						return
					}
					if pyExcMatches(t45_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t45_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t45_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t45_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			if pyTruthy(pyEq(v_name, "list_hidden_entries")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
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
								v_entry = t46_item
								if !(pyTruthy(pyCall(pyAttr(pyAttr(pyLoadLocal(v_entry, "entry"), "name"), "startswith"), []any{"."}, nil))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			if pyTruthy(pyEq(v_name, "list_symlinks")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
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
								v_entry = t48_item
								if !(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			if pyTruthy(pyEq(v_name, "count_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t50_item, t51_ok := it0.next()
								if !t51_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t50_item
								if !(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) }))) {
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
			if pyTruthy(pyEq(v_name, "count_folders")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t52_item, t53_ok := it0.next()
								if !t53_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t52_item
								if !(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_dir"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) }))) {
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
			v_counts = pyDictLiteral()
			t54_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
			for {
				t56_item, t57_ok := t54_iter.next()
				if !t57_ok {
					break
				}
				v_entry = t56_item
				t58_code := pyRunLoopBody(func() {
					if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
						v_extension = pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_entry, "entry")}, nil), "removeprefix"), []any{"."}, nil)
						pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_extension, "extension"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_extension, "extension"), pyInt(0)}, nil), pyInt(1)))
					}
				})
				if t58_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				result := pyNewDict()
				t59_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_counts, "counts")}, nil))
				for {
					t60_item, t61_ok := t59_iter.next()
					if !t61_ok {
						break
					}
					v_key = t60_item
					pyDictSet(result, pyLoadLocal(v_key, "key"), pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_key, "key")))
				}
				return result
			}()})
		})
	}}, "_path_expansion7": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t62_bound := pyBind("_path_expansion7", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t62_bound
		v_name := t62_bound[0]
		v_values := t62_bound[1]
		v_line := t62_bound[2]
		var v_limit any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_other any = pyUnbound
		var v_other_normalized any = pyUnbound
		var v_other_text any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		var v_position any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_limit
		_ = v_line
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_other
		_ = v_other_normalized
		_ = v_other_text
		_ = v_part
		_ = v_parts
		_ = v_position
		_ = v_self
		_ = v_target
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_target = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"has_same_extension", "has_same_folder"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_other = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)
				if pyTruthy(pyEq(v_name, "has_same_extension")) {
					panic(pyReturnSignal{value: pyEq(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil), pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_other, "other")}, nil))})
				}
				if pyTruthy((!pyEq(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_absolute"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_other, "other"), "is_absolute"), nil, nil)))) {
					panic(pyReturnSignal{value: false})
				}
				v_other_normalized = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)}, nil)
				panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parent")}, nil), pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_other_normalized, "other_normalized"), "parent")}, nil))})
			}
			if pyTruthy(pyEq(v_name, "parent_path")) {
				if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
					panic(pyReturnSignal{value: "."})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parent")}, nil)})
			}
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t63_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t64_item, t65_ok := t63_iter.next()
					if !t65_ok {
						break
					}
					v_part = t64_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil)
			v_limit = pyCond(pyTruthy(pyEq(v_name, "insert_path_part")), func() any { return pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil) }, func() any {
				return pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(1))
			})
			if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
				return pyCompareOp(">", pyLoadLocal(v_position, "position"), pyLoadLocal(v_limit, "limit"))
			})) {
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_limit, "limit"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには取り除ける部分がありません")}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置が範囲外です（0 から ", pyFStrValue(pyLoadLocal(v_limit, "limit"), 0, ""), " までです）")}, nil))
			}
			if pyTruthy(pyEq(v_name, "remove_path_part")) {
				pyDelItem(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_position, "position"))
			} else {
				v_part = pySubscript(v_values, pyInt(2))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_part, "part"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の部分は文字列で書いてください")}, nil))
				}
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_part, "part"), "strip"), nil, nil))), func() any {
					return pyOr(pyContains(&pyTuple{items: []any{".", ".."}}, pyLoadLocal(v_part, "part")), func() any {
						return pyOr((!pyEq(pyLoadLocal(v_part, "part"), pyCall(pyAttr(pyLoadLocal(v_part, "part"), "strip"), nil, nil))), func() any {
							return pyCall(pyBuiltin("any"), []any{func() any {
								var v_mark any = pyUnbound
								_ = v_mark
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate("/\\\x00")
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
											v_mark = t66_item
											return pyContains(pyLoadLocal(v_part, "part"), pyLoadLocal(v_mark, "mark")), true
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
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の部分に区切りは入れられません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "insert_path_part")) {
					_ = pyCall(pyAttr(pyLoadLocal(v_parts, "parts"), "insert"), []any{pyLoadLocal(v_position, "position"), pyLoadLocal(v_part, "part")}, nil)
				} else {
					pySetItem(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_position, "position"), pyLoadLocal(v_part, "part"))
				}
			}
			if pyTruthy(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyArg(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")), pyStarArg(pyLoadLocal(v_parts, "parts"))), nil)}, nil)})
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_parts, "parts")), func() any {
				return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyStarArg(pyLoadLocal(v_parts, "parts"))), nil)}, nil)
			}, func() any { return "." })})
		})
	}}, "_file_expansion7": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t68_bound := pyBind("_file_expansion7", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t68_bound
		v_name := t68_bound[0]
		v_values := t68_bound[1]
		v_path := t68_bound[2]
		v_path_text := t68_bound[3]
		v_line := t68_bound[4]
		var v_entries any = pyUnbound
		var v_entry any = pyUnbound
		var v_error any = pyUnbound
		var v_other any = pyUnbound
		var v_other_text any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		var v_total any = pyUnbound
		_ = v_entries
		_ = v_entry
		_ = v_error
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_other_text
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_target
		_ = v_target_text
		_ = v_total
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "is_regular_file")) {
				func() {
					defer func() {
						t70_exc := recover()
						if t70_exc == nil {
							return
						}
						if pyExcMatches(t70_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t70_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t70_exc)
					}()
					panic(pyReturnSignal{value: pyAnd(pyCall(pyAttr(v_path, "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_path, "is_symlink"), nil, nil))) })})
				}()
			}
			if pyTruthy(pyEq(v_name, "is_regular_folder")) {
				func() {
					defer func() {
						t72_exc := recover()
						if t72_exc == nil {
							return
						}
						if pyExcMatches(t72_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t72_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t72_exc)
					}()
					panic(pyReturnSignal{value: pyAnd(pyCall(pyAttr(v_path, "is_dir"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_path, "is_symlink"), nil, nil))) })})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_newer_file", "is_larger_file"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_other = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)
				t73_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{v_path, v_path_text}}, &pyTuple{items: []any{pyLoadLocal(v_other, "other"), pyLoadLocal(v_other_text, "other_text")}}}})
				for {
					t75_item, t76_ok := t73_iter.next()
					if !t76_ok {
						break
					}
					t77_unpack := pyUnpack(t75_item, 2)
					v_target = t77_unpack[0]
					v_target_text = t77_unpack[1]
					t78_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_dir"), nil, nil)) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルではありません（フォルダです）: ", pyFStrValue(pyLoadLocal(v_target_text, "target_text"), 0, ""))}, nil))
						}
						if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_file"), nil, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルが見つかりません: ", pyFStrValue(pyLoadLocal(v_target_text, "target_text"), 0, ""))}, nil))
						}
					})
					if t78_code == 1 {
						break
					}
				}
				func() {
					defer func() {
						t80_exc := recover()
						if t80_exc == nil {
							return
						}
						if pyExcMatches(t80_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t80_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t80_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
							return
						}
						panic(t80_exc)
					}()
					if pyTruthy(pyEq(v_name, "is_newer_file")) {
						panic(pyReturnSignal{value: pyCompareOp(">", pyAttr(pyCall(pyAttr(v_path, "stat"), nil, nil), "st_mtime"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_other, "other"), "stat"), nil, nil), "st_mtime"))})
					}
					panic(pyReturnSignal{value: pyCompareOp(">", pyAttr(pyCall(pyAttr(v_path, "stat"), nil, nil), "st_size"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_other, "other"), "stat"), nil, nil), "st_size"))})
				}()
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t82_exc := recover()
					if t82_exc == nil {
						return
					}
					if pyExcMatches(t82_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t82_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t82_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t82_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			if pyTruthy(pyEq(v_name, "count_hidden_entries")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t83_item, t84_ok := it0.next()
								if !t84_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t83_item
								if !(pyTruthy(pyCall(pyAttr(pyAttr(pyLoadLocal(v_entry, "entry"), "name"), "startswith"), []any{"."}, nil))) {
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
			if pyTruthy(pyEq(v_name, "count_symlinks")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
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
								v_entry = t85_item
								if !(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) {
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
			v_total = pyInt(0)
			func() {
				defer func() {
					t88_exc := recover()
					if t88_exc == nil {
						return
					}
					if pyExcMatches(t88_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t88_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t88_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t88_exc)
				}()
				t89_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
				for {
					t91_item, t92_ok := t89_iter.next()
					if !t92_ok {
						break
					}
					v_entry = t91_item
					t93_code := pyRunLoopBody(func() {
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size"))
						}
					})
					if t93_code == 1 {
						break
					}
				}
			}()
			panic(pyReturnSignal{value: pyLoadLocal(v_total, "total")})
		})
	}}, "_path_expansion8": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t94_bound := pyBind("_path_expansion8", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t94_bound
		v_name := t94_bound[0]
		v_values := t94_bound[1]
		v_line := t94_bound[2]
		var v_count any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_other_normalized any = pyUnbound
		var v_other_parts any = pyUnbound
		var v_other_path any = pyUnbound
		var v_other_text any = pyUnbound
		var v_parts any = pyUnbound
		var v_position any = pyUnbound
		var v_rebuild any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_count
		_ = v_line
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_other_normalized
		_ = v_other_parts
		_ = v_other_path
		_ = v_other_text
		_ = v_parts
		_ = v_position
		_ = v_rebuild
		_ = v_self
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t95_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t96_item, t97_ok := t95_iter.next()
					if !t97_ok {
						break
					}
					v_part = t96_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			v_rebuild = &pyFunc{name: "rebuild", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t98_bound := pyBind("rebuild", []string{"new_parts"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t98_bound
				v_new_parts := t98_bound[0]
				_ = v_new_parts
				return pyRunFunc(func() {
					if pyTruthy(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyArg(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")), pyStarArg(v_new_parts)), nil)}, nil)})
					}
					panic(pyReturnSignal{value: pyCond(pyTruthy(v_new_parts), func() any {
						return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyStarArg(v_new_parts)), nil)}, nil)
					}, func() any { return "." })})
				})
			}}
			if pyTruthy(pyContains(&pyTuple{items: []any{"has_same_name", "is_path_ancestor"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_other_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)
				v_other_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_other_normalized, "other_normalized")}, nil)
				if pyTruthy(pyEq(v_name, "has_same_name")) {
					panic(pyReturnSignal{value: pyEq(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "name"), pyAttr(pyLoadLocal(v_other_path, "other_path"), "name"))})
				}
				if pyTruthy((!pyEq(pyCall(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "is_absolute"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_other_path, "other_path"), "is_absolute"), nil, nil)))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy((!pyEq(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor"), pyAttr(pyLoadLocal(v_other_path, "other_path"), "anchor")))) {
					panic(pyReturnSignal{value: false})
				}
				v_other_parts = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t99_iter := pyIterate(pyAttr(pyLoadLocal(v_other_path, "other_path"), "parts"))
					for {
						t100_item, t101_ok := t99_iter.next()
						if !t101_ok {
							break
						}
						v_part = t100_item
						if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyAttr(pyLoadLocal(v_other_path, "other_path"), "anchor")))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(pyLoadLocal(v_other_normalized, "other_normalized"), ".")) {
					v_other_parts = &pyList{items: []any{}}
				}
				panic(pyReturnSignal{value: pyAnd(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other_parts, "other_parts")}, nil)), func() any {
					return pyEq(pySubscript(pyLoadLocal(v_other_parts, "other_parts"), &pySlice{start: nil, stop: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), step: nil}), pyLoadLocal(v_parts, "parts"))
				})})
			}
			if pyTruthy(pyEq(v_name, "reverse_path_parts")) {
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_parts, "parts")}, nil)}, nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"drop_first_path_part", "drop_last_path_part"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには取り除ける部分がありません")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyCond(pyTruthy(pyEq(v_name, "drop_first_path_part")), func() any {
					return pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyInt(1), stop: nil, step: nil})
				}, func() any {
					return pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})
				})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "path_part")) {
				v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
					return pyCompareOp(">=", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
				})) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには取り出せる部分がありません")}, nil))
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置が範囲外です（0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(1)), 0, ""), " までです）")}, nil))
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_position, "position"))})
			}
			v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
			if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
				return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数が範囲外です（0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), 0, ""), " までです）")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)})
		})
	}}, "_file_expansion8": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t102_bound := pyBind("_file_expansion8", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t102_bound
		v_name := t102_bound[0]
		v_values := t102_bound[1]
		v_path := t102_bound[2]
		v_path_text := t102_bound[3]
		v_line := t102_bound[4]
		var v_entries any = pyUnbound
		var v_entry any = pyUnbound
		var v_error any = pyUnbound
		var v_extension any = pyUnbound
		var v_files any = pyUnbound
		var v_other any = pyUnbound
		var v_other_text any = pyUnbound
		var v_size any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		var v_totals any = pyUnbound
		_ = v_entries
		_ = v_entry
		_ = v_error
		_ = v_extension
		_ = v_files
		_ = v_line
		_ = v_name
		_ = v_other
		_ = v_other_text
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_size
		_ = v_target
		_ = v_target_text
		_ = v_totals
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_older_file", "is_smaller_file"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_other = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)
				t103_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{v_path, v_path_text}}, &pyTuple{items: []any{pyLoadLocal(v_other, "other"), pyLoadLocal(v_other_text, "other_text")}}}})
				for {
					t105_item, t106_ok := t103_iter.next()
					if !t106_ok {
						break
					}
					t107_unpack := pyUnpack(t105_item, 2)
					v_target = t107_unpack[0]
					v_target_text = t107_unpack[1]
					t108_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_dir"), nil, nil)) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルではありません（フォルダです）: ", pyFStrValue(pyLoadLocal(v_target_text, "target_text"), 0, ""))}, nil))
						}
						if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_file"), nil, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルが見つかりません: ", pyFStrValue(pyLoadLocal(v_target_text, "target_text"), 0, ""))}, nil))
						}
					})
					if t108_code == 1 {
						break
					}
				}
				func() {
					defer func() {
						t110_exc := recover()
						if t110_exc == nil {
							return
						}
						if pyExcMatches(t110_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t110_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t110_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
							return
						}
						panic(t110_exc)
					}()
					if pyTruthy(pyEq(v_name, "is_older_file")) {
						panic(pyReturnSignal{value: pyCompareOp("<", pyAttr(pyCall(pyAttr(v_path, "stat"), nil, nil), "st_mtime"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_other, "other"), "stat"), nil, nil), "st_mtime"))})
					}
					panic(pyReturnSignal{value: pyCompareOp("<", pyAttr(pyCall(pyAttr(v_path, "stat"), nil, nil), "st_size"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_other, "other"), "stat"), nil, nil), "st_size"))})
				}()
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t112_exc := recover()
					if t112_exc == nil {
						return
					}
					if pyExcMatches(t112_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t112_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t112_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t112_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t114_exc := recover()
					if t114_exc == nil {
						return
					}
					if pyExcMatches(t114_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t114_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t114_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t114_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t115_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t116_item, t117_ok := t115_iter.next()
						if !t117_ok {
							break
						}
						v_entry = t116_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			if pyTruthy(pyEq(v_name, "list_empty_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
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
								v_entry = t120_unpack[0]
								v_size = t120_unpack[1]
								if !(pyTruthy(pyEq(pyLoadLocal(v_size, "size"), pyInt(0)))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			if pyTruthy(pyEq(v_name, "count_empty_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__entry any = pyUnbound
					_ = v__entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t121_item, t122_ok := it0.next()
								if !t122_ok {
									it0 = nil
									return nil, false
								}
								t123_unpack := pyUnpack(t121_item, 2)
								v__entry = t123_unpack[0]
								v_size = t123_unpack[1]
								if !(pyTruthy(pyEq(pyLoadLocal(v_size, "size"), pyInt(0)))) {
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
			if pyTruthy(pyEq(v_name, "average_file_size")) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_files, "files")))) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				panic(pyReturnSignal{value: pyBinOp("/", pyCall(pyBuiltin("sum"), []any{func() any {
					var v__entry any = pyUnbound
					_ = v__entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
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
								t126_unpack := pyUnpack(t124_item, 2)
								v__entry = t126_unpack[0]
								v_size = t126_unpack[1]
								return pyLoadLocal(v_size, "size"), true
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
				}()}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_files, "files")}, nil))})
			}
			v_totals = pyDictLiteral()
			t127_iter := pyIterate(pyLoadLocal(v_files, "files"))
			for {
				t129_item, t130_ok := t127_iter.next()
				if !t130_ok {
					break
				}
				t131_unpack := pyUnpack(t129_item, 2)
				v_entry = t131_unpack[0]
				v_size = t131_unpack[1]
				t132_code := pyRunLoopBody(func() {
					v_extension = pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_entry, "entry")}, nil), "removeprefix"), []any{"."}, nil)
					pySetItem(pyLoadLocal(v_totals, "totals"), pyLoadLocal(v_extension, "extension"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_totals, "totals"), "get"), []any{pyLoadLocal(v_extension, "extension"), pyInt(0)}, nil), pyLoadLocal(v_size, "size")))
				})
				if t132_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				result := pyNewDict()
				t133_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_totals, "totals")}, nil))
				for {
					t134_item, t135_ok := t133_iter.next()
					if !t135_ok {
						break
					}
					v_key = t134_item
					pyDictSet(result, pyLoadLocal(v_key, "key"), pySubscript(pyLoadLocal(v_totals, "totals"), pyLoadLocal(v_key, "key")))
				}
				return result
			}()})
		})
	}}, "_path_expansion9": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t136_bound := pyBind("_path_expansion9", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t136_bound
		v_name := t136_bound[0]
		v_values := t136_bound[1]
		v_line := t136_bound[2]
		var v_count any = pyUnbound
		var v_end any = pyUnbound
		var v_moved any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_other_normalized any = pyUnbound
		var v_other_parts any = pyUnbound
		var v_other_path any = pyUnbound
		var v_other_text any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		var v_position any = pyUnbound
		var v_positions any = pyUnbound
		var v_rebuild any = pyUnbound
		var v_start any = pyUnbound
		var v_stem_of any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_count
		_ = v_end
		_ = v_line
		_ = v_moved
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_other_normalized
		_ = v_other_parts
		_ = v_other_path
		_ = v_other_text
		_ = v_part
		_ = v_parts
		_ = v_position
		_ = v_positions
		_ = v_rebuild
		_ = v_self
		_ = v_start
		_ = v_stem_of
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t137_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t138_item, t139_ok := t137_iter.next()
					if !t139_ok {
						break
					}
					v_part = t138_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			v_rebuild = &pyFunc{name: "rebuild", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t140_bound := pyBind("rebuild", []string{"new_parts"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t140_bound
				v_new_parts := t140_bound[0]
				_ = v_new_parts
				return pyRunFunc(func() {
					if pyTruthy(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyArg(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")), pyStarArg(v_new_parts)), nil)}, nil)})
					}
					panic(pyReturnSignal{value: pyCond(pyTruthy(v_new_parts), func() any {
						return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyStarArg(v_new_parts)), nil)}, nil)
					}, func() any { return "." })})
				})
			}}
			if pyTruthy(pyContains(&pyTuple{items: []any{"has_same_stem", "is_path_descendant"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_other_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)
				v_other_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_other_normalized, "other_normalized")}, nil)
				if pyTruthy(pyEq(v_name, "has_same_stem")) {
					v_stem_of = &pyFunc{name: "stem_of", fn: func(args []any, kwargs map[string]any) any {
						defer pyEnter()()
						t141_bound := pyBind("stem_of", []string{"path"}, []any{}, []string{}, []any{}, args, kwargs)
						_ = t141_bound
						v_path := t141_bound[0]
						_ = v_path
						return pyRunFunc(func() {
							if pyTruthy((!pyTruthy(pyAttr(v_path, "name")))) {
								panic(pyReturnSignal{value: ""})
							}
							if pyTruthy(pyAnd((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{v_path}, nil))), func() any {
								return pyAnd(pyCall(pyAttr(pyAttr(v_path, "name"), "endswith"), []any{"."}, nil), func() any { return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(v_path, "name"))) })
							})) {
								panic(pyReturnSignal{value: pySubscript(pyAttr(v_path, "name"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})})
							}
							panic(pyReturnSignal{value: pyAttr(v_path, "stem")})
						})
					}}
					panic(pyReturnSignal{value: pyEq(pyCall(pyLoadLocal(v_stem_of, "stem_of"), []any{pyLoadLocal(v_normalized_path, "normalized_path")}, nil), pyCall(pyLoadLocal(v_stem_of, "stem_of"), []any{pyLoadLocal(v_other_path, "other_path")}, nil))})
				}
				if pyTruthy((!pyEq(pyCall(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "is_absolute"), nil, nil), pyCall(pyAttr(pyLoadLocal(v_other_path, "other_path"), "is_absolute"), nil, nil)))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy((!pyEq(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor"), pyAttr(pyLoadLocal(v_other_path, "other_path"), "anchor")))) {
					panic(pyReturnSignal{value: false})
				}
				v_other_parts = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t142_iter := pyIterate(pyAttr(pyLoadLocal(v_other_path, "other_path"), "parts"))
					for {
						t143_item, t144_ok := t142_iter.next()
						if !t144_ok {
							break
						}
						v_part = t143_item
						if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyAttr(pyLoadLocal(v_other_path, "other_path"), "anchor")))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(pyLoadLocal(v_other_normalized, "other_normalized"), ".")) {
					v_other_parts = &pyList{items: []any{}}
				}
				panic(pyReturnSignal{value: pyAnd(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other_parts, "other_parts")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil)), func() any {
					return pyEq(pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other_parts, "other_parts")}, nil), step: nil}), pyLoadLocal(v_other_parts, "other_parts"))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"take_last_path_parts", "drop_path_parts", "drop_last_path_parts"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数が範囲外です（0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), 0, ""), " までです）")}, nil))
				}
				if pyTruthy(pyEq(v_name, "take_last_path_parts")) {
					panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyLoadLocal(v_count, "count")), stop: nil, step: nil})}, nil)})
				}
				if pyTruthy(pyEq(v_name, "drop_path_parts")) {
					panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_count, "count"), stop: nil, step: nil})}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyLoadLocal(v_count, "count")), step: nil})}, nil)})
			}
			if pyTruthy(pyEq(v_name, "slice_path_parts")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0)), func() any {
					return pyOr(pyCompareOp("<", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start")), func() any {
						return pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置が範囲外です（0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), 0, ""), " までで、開始位置は終了位置以下です）")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil)})
			}
			v_positions = &pyList{items: []any{pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil), pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "位置"}, nil)}}
			t145_iter := pyIterate(pyLoadLocal(v_positions, "positions"))
			for {
				t147_item, t148_ok := t145_iter.next()
				if !t148_ok {
					break
				}
				v_position = t147_item
				t149_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
						return pyCompareOp(">=", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
					})) {
						if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには取り出せる部分がありません")}, nil))
						}
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置が範囲外です（0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(1)), 0, ""), " までです）")}, nil))
					}
				})
				if t149_code == 1 {
					break
				}
			}
			v_moved = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_parts, "parts")}, nil)
			if pyTruthy(pyEq(v_name, "move_path_part")) {
				v_part = pyCall(pyAttr(pyLoadLocal(v_moved, "moved"), "pop"), []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(0))}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_moved, "moved"), "insert"), []any{pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(1)), pyLoadLocal(v_part, "part")}, nil)
			} else {
				t150_unpack := pyUnpack(&pyTuple{items: []any{pySubscript(pyLoadLocal(v_moved, "moved"), pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(1))), pySubscript(pyLoadLocal(v_moved, "moved"), pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(0)))}}, 2)
				pySetItem(pyLoadLocal(v_moved, "moved"), pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(0)), t150_unpack[0])
				pySetItem(pyLoadLocal(v_moved, "moved"), pySubscript(pyLoadLocal(v_positions, "positions"), pyInt(1)), t150_unpack[1])
			}
			panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyLoadLocal(v_moved, "moved")}, nil)})
		})
	}}, "_file_expansion9": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t151_bound := pyBind("_file_expansion9", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t151_bound
		v_name := t151_bound[0]
		v_values := t151_bound[1]
		v_path := t151_bound[2]
		v_path_text := t151_bound[3]
		v_line := t151_bound[4]
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_files any = pyUnbound
		var v_middle any = pyUnbound
		var v_other any = pyUnbound
		var v_other_text any = pyUnbound
		var v_sizes any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_entries
		_ = v_error
		_ = v_files
		_ = v_line
		_ = v_middle
		_ = v_name
		_ = v_other
		_ = v_other_text
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_sizes
		_ = v_target
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_same_size_file", "is_same_age_file"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_other = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)
				t152_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{v_path, v_path_text}}, &pyTuple{items: []any{pyLoadLocal(v_other, "other"), pyLoadLocal(v_other_text, "other_text")}}}})
				for {
					t154_item, t155_ok := t152_iter.next()
					if !t155_ok {
						break
					}
					t156_unpack := pyUnpack(t154_item, 2)
					v_target = t156_unpack[0]
					v_target_text = t156_unpack[1]
					t157_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_dir"), nil, nil)) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルではありません（フォルダです）: ", pyFStrValue(pyLoadLocal(v_target_text, "target_text"), 0, ""))}, nil))
						}
						if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_file"), nil, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルが見つかりません: ", pyFStrValue(pyLoadLocal(v_target_text, "target_text"), 0, ""))}, nil))
						}
					})
					if t157_code == 1 {
						break
					}
				}
				func() {
					defer func() {
						t159_exc := recover()
						if t159_exc == nil {
							return
						}
						if pyExcMatches(t159_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t159_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t159_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
							return
						}
						panic(t159_exc)
					}()
					if pyTruthy(pyEq(v_name, "is_same_size_file")) {
						panic(pyReturnSignal{value: pyEq(pyAttr(pyCall(pyAttr(v_path, "stat"), nil, nil), "st_size"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_other, "other"), "stat"), nil, nil), "st_size"))})
					}
					panic(pyReturnSignal{value: pyEq(pyAttr(pyCall(pyAttr(v_path, "stat"), nil, nil), "st_mtime"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_other, "other"), "stat"), nil, nil), "st_mtime"))})
				}()
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t161_exc := recover()
					if t161_exc == nil {
						return
					}
					if pyExcMatches(t161_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t161_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t161_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t161_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t163_exc := recover()
					if t163_exc == nil {
						return
					}
					if pyExcMatches(t163_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t163_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t163_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t163_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t164_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t165_item, t166_ok := t164_iter.next()
						if !t166_ok {
							break
						}
						v_entry = t165_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			if pyTruthy(pyEq(v_name, "list_nonempty_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t167_item, t168_ok := it0.next()
								if !t168_ok {
									it0 = nil
									return nil, false
								}
								t169_unpack := pyUnpack(t167_item, 2)
								v_entry = t169_unpack[0]
								v_size = t169_unpack[1]
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_size, "size"), pyInt(0)))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			if pyTruthy(pyEq(v_name, "count_nonempty_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__entry any = pyUnbound
					_ = v__entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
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
								t172_unpack := pyUnpack(t170_item, 2)
								v__entry = t172_unpack[0]
								v_size = t172_unpack[1]
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_size, "size"), pyInt(0)))) {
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
			if pyTruthy((!pyTruthy(pyLoadLocal(v_files, "files")))) {
				panic(pyReturnSignal{value: pyInt(0)})
			}
			v_sizes = pyCall(pyBuiltin("sorted"), []any{func() any {
				var v__entry any = pyUnbound
				_ = v__entry
				var v_size any = pyUnbound
				_ = v_size
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_files, "files"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t173_item, t174_ok := it0.next()
							if !t174_ok {
								it0 = nil
								return nil, false
							}
							t175_unpack := pyUnpack(t173_item, 2)
							v__entry = t175_unpack[0]
							v_size = t175_unpack[1]
							return pyLoadLocal(v_size, "size"), true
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
			v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_sizes, "sizes")}, nil), pyInt(2))
			if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_sizes, "sizes")}, nil), pyInt(2))) {
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_middle, "middle"))})
			}
			panic(pyReturnSignal{value: pyBinOp("/", pyBinOp("+", pySubscript(pyLoadLocal(v_sizes, "sizes"), pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1))), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_middle, "middle"))), pyInt(2))})
		})
	}}, "_path_expansion10": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t176_bound := pyBind("_path_expansion10", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t176_bound
		v_name := t176_bound[0]
		v_values := t176_bound[1]
		v_line := t176_bound[2]
		var v_anchor any = pyUnbound
		var v_duplicated any = pyUnbound
		var v_middle any = pyUnbound
		var v_offset any = pyUnbound
		var v_other_anchor any = pyUnbound
		var v_other_parts any = pyUnbound
		var v_other_text any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		var v_position any = pyUnbound
		var v_rebuild any = pyUnbound
		var v_seen any = pyUnbound
		var v_shift any = pyUnbound
		var v_split_parts any = pyUnbound
		var v_target_text any = pyUnbound
		var v_unique any = pyUnbound
		_ = v_anchor
		_ = v_duplicated
		_ = v_line
		_ = v_middle
		_ = v_name
		_ = v_offset
		_ = v_other_anchor
		_ = v_other_parts
		_ = v_other_text
		_ = v_part
		_ = v_parts
		_ = v_position
		_ = v_rebuild
		_ = v_seen
		_ = v_self
		_ = v_shift
		_ = v_split_parts
		_ = v_target_text
		_ = v_unique
		_ = v_values
		return pyRunFunc(func() {
			v_split_parts = &pyFunc{name: "split_parts", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t177_bound := pyBind("split_parts", []string{"text"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t177_bound
				v_text := t177_bound[0]
				var v_normalized any = pyUnbound
				var v_normalized_path any = pyUnbound
				var v_parts any = pyUnbound
				_ = v_normalized
				_ = v_normalized_path
				_ = v_parts
				_ = v_text
				return pyRunFunc(func() {
					v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{v_text}, nil)
					v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
					v_parts = func() any {
						var v_part any = pyUnbound
						_ = v_part
						var items []any
						t178_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
						for {
							t179_item, t180_ok := t178_iter.next()
							if !t180_ok {
								break
							}
							v_part = t179_item
							if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")))) {
								items = append(items, pyLoadLocal(v_part, "part"))
							}
						}
						return &pyList{items: items}
					}()
					if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
						v_parts = &pyList{items: []any{}}
					}
					panic(pyReturnSignal{value: &pyTuple{items: []any{pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor"), pyLoadLocal(v_parts, "parts")}}})
				})
			}}
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			t181_unpack := pyUnpack(pyCall(pyLoadLocal(v_split_parts, "split_parts"), []any{pyLoadLocal(v_target_text, "target_text")}, nil), 2)
			v_anchor = t181_unpack[0]
			v_parts = t181_unpack[1]
			v_rebuild = &pyFunc{name: "rebuild", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t182_bound := pyBind("rebuild", []string{"new_parts"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t182_bound
				v_new_parts := t182_bound[0]
				_ = v_new_parts
				return pyRunFunc(func() {
					if pyTruthy(pyLoadLocal(v_anchor, "anchor")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyArg(pyLoadLocal(v_anchor, "anchor")), pyStarArg(v_new_parts)), nil)}, nil)})
					}
					panic(pyReturnSignal{value: pyCond(pyTruthy(v_new_parts), func() any {
						return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyStarArg(v_new_parts)), nil)}, nil)
					}, func() any { return "." })})
				})
			}}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_path_child", "is_path_parent", "is_same_path_depth"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				t183_unpack := pyUnpack(pyCall(pyLoadLocal(v_split_parts, "split_parts"), []any{pyLoadLocal(v_other_text, "other_text")}, nil), 2)
				v_other_anchor = t183_unpack[0]
				v_other_parts = t183_unpack[1]
				if pyTruthy(pyEq(v_name, "is_same_path_depth")) {
					panic(pyReturnSignal{value: pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other_parts, "other_parts")}, nil))})
				}
				if pyTruthy((!pyEq(pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_anchor, "anchor")}, nil), pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_other_anchor, "other_anchor")}, nil)))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy((!pyEq(pyLoadLocal(v_anchor, "anchor"), pyLoadLocal(v_other_anchor, "other_anchor")))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(v_name, "is_path_child")) {
					panic(pyReturnSignal{value: pyAnd(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other_parts, "other_parts")}, nil), pyInt(1))), func() any {
						return pyEq(pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}), pyLoadLocal(v_other_parts, "other_parts"))
					})})
				}
				panic(pyReturnSignal{value: pyAnd(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_other_parts, "other_parts")}, nil), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(1))), func() any {
					return pyEq(pySubscript(pyLoadLocal(v_other_parts, "other_parts"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}), pyLoadLocal(v_parts, "parts"))
				})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_path_part", "last_path_part", "center_path_parts"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには取り出せる部分がありません")}, nil))
				}
				if pyTruthy(pyEq(v_name, "first_path_part")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), pyInt(0))})
				}
				if pyTruthy(pyEq(v_name, "last_path_part")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), pyUnary("-", pyInt(1)))})
				}
				v_middle = pyBinOp("//", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(2))
				if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(2))) {
					panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_middle, "middle"))}}})
				}
				panic(pyReturnSignal{value: &pyList{items: []any{pySubscript(pyLoadLocal(v_parts, "parts"), pyBinOp("-", pyLoadLocal(v_middle, "middle"), pyInt(1))), pySubscript(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_middle, "middle"))}}})
			}
			if pyTruthy(pyEq(v_name, "duplicate_path_part")) {
				v_position = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "位置"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
					return pyCompareOp(">=", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
				})) {
					if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには取り出せる部分がありません")}, nil))
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の位置が範囲外です（0 から ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(1)), 0, ""), " までです）")}, nil))
				}
				v_duplicated = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_parts, "parts")}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_duplicated, "duplicated"), "insert"), []any{pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), pySubscript(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_position, "position"))}, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyLoadLocal(v_duplicated, "duplicated")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "rotate_path_parts")) {
				v_shift = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "ずらす数"}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
					panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyLoadLocal(v_parts, "parts")}, nil)})
				}
				v_offset = pyBinOp("%", pyLoadLocal(v_shift, "shift"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil}))}, nil)})
			}
			if pyTruthy(pyEq(v_name, "sort_path_parts")) {
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_parts, "parts")}, nil)}, nil)})
			}
			v_seen = pyCall(pyBuiltin("set"), nil, nil)
			v_unique = &pyList{items: []any{}}
			t184_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
			for {
				t186_item, t187_ok := t184_iter.next()
				if !t187_ok {
					break
				}
				v_part = t186_item
				t188_code := pyRunLoopBody(func() {
					if pyTruthy((!pyContains(pyLoadLocal(v_seen, "seen"), pyLoadLocal(v_part, "part")))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_seen, "seen"), "add"), []any{pyLoadLocal(v_part, "part")}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_unique, "unique"), "append"), []any{pyLoadLocal(v_part, "part")}, nil)
					}
				})
				if t188_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyLoadLocal(v_unique, "unique")}, nil)})
		})
	}}, "_file_expansion10": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t189_bound := pyBind("_file_expansion10", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t189_bound
		v_name := t189_bound[0]
		v_values := t189_bound[1]
		v_path := t189_bound[2]
		v_path_text := t189_bound[3]
		v_line := t189_bound[4]
		var v_counts any = pyUnbound
		var v_entries any = pyUnbound
		var v_entry any = pyUnbound
		var v_error any = pyUnbound
		var v_extension any = pyUnbound
		var v_files any = pyUnbound
		var v_size any = pyUnbound
		var v_threshold any = pyUnbound
		var v_totals any = pyUnbound
		_ = v_counts
		_ = v_entries
		_ = v_entry
		_ = v_error
		_ = v_extension
		_ = v_files
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_size
		_ = v_threshold
		_ = v_totals
		_ = v_values
		return pyRunFunc(func() {
			v_threshold = pyInt(0)
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_larger_files", "count_larger_files"}}, v_name)) {
				v_threshold = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
				if pyTruthy(pyCompareOp("<", pyLoadLocal(v_threshold, "threshold"), pyInt(0))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の大きさが範囲外です（0 以上です）")}, nil))
				}
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t191_exc := recover()
					if t191_exc == nil {
						return
					}
					if pyExcMatches(t191_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t191_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t191_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t191_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t193_exc := recover()
					if t193_exc == nil {
						return
					}
					if pyExcMatches(t193_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t193_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t193_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t193_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t194_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t195_item, t196_ok := t194_iter.next()
						if !t196_ok {
							break
						}
						v_entry = t195_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			if pyTruthy(pyEq(v_name, "list_larger_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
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
								t199_unpack := pyUnpack(t197_item, 2)
								v_entry = t199_unpack[0]
								v_size = t199_unpack[1]
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_size, "size"), pyLoadLocal(v_threshold, "threshold")))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			if pyTruthy(pyEq(v_name, "count_larger_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v__entry any = pyUnbound
					_ = v__entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t200_item, t201_ok := it0.next()
								if !t201_ok {
									it0 = nil
									return nil, false
								}
								t202_unpack := pyUnpack(t200_item, 2)
								v__entry = t202_unpack[0]
								v_size = t202_unpack[1]
								if !(pyTruthy(pyCompareOp(">", pyLoadLocal(v_size, "size"), pyLoadLocal(v_threshold, "threshold")))) {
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
			v_totals = pyDictLiteral()
			v_counts = pyDictLiteral()
			t203_iter := pyIterate(pyLoadLocal(v_files, "files"))
			for {
				t205_item, t206_ok := t203_iter.next()
				if !t206_ok {
					break
				}
				t207_unpack := pyUnpack(t205_item, 2)
				v_entry = t207_unpack[0]
				v_size = t207_unpack[1]
				t208_code := pyRunLoopBody(func() {
					v_extension = pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_entry, "entry")}, nil), "removeprefix"), []any{"."}, nil)
					pySetItem(pyLoadLocal(v_totals, "totals"), pyLoadLocal(v_extension, "extension"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_totals, "totals"), "get"), []any{pyLoadLocal(v_extension, "extension"), pyInt(0)}, nil), pyLoadLocal(v_size, "size")))
					pySetItem(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_extension, "extension"), pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_counts, "counts"), "get"), []any{pyLoadLocal(v_extension, "extension"), pyInt(0)}, nil), pyInt(1)))
				})
				if t208_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: func() any {
				var v_key any = pyUnbound
				_ = v_key
				result := pyNewDict()
				t209_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_totals, "totals")}, nil))
				for {
					t210_item, t211_ok := t209_iter.next()
					if !t211_ok {
						break
					}
					v_key = t210_item
					pyDictSet(result, pyLoadLocal(v_key, "key"), pyBinOp("/", pySubscript(pyLoadLocal(v_totals, "totals"), pyLoadLocal(v_key, "key")), pySubscript(pyLoadLocal(v_counts, "counts"), pyLoadLocal(v_key, "key"))))
				}
				return result
			}()})
		})
	}}, "_path_expansion11": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t212_bound := pyBind("_path_expansion11", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t212_bound
		v_name := t212_bound[0]
		v_values := t212_bound[1]
		v_line := t212_bound[2]
		var v_anchor any = pyUnbound
		var v_changed any = pyUnbound
		var v_end any = pyUnbound
		var v_lengths any = pyUnbound
		var v_lower any = pyUnbound
		var v_matched any = pyUnbound
		var v_middle any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_offset any = pyUnbound
		var v_parts any = pyUnbound
		var v_rebuild any = pyUnbound
		var v_removed any = pyUnbound
		var v_segment any = pyUnbound
		var v_shift any = pyUnbound
		var v_start any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		var v_upper any = pyUnbound
		_ = v_anchor
		_ = v_changed
		_ = v_end
		_ = v_lengths
		_ = v_line
		_ = v_lower
		_ = v_matched
		_ = v_middle
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_offset
		_ = v_parts
		_ = v_rebuild
		_ = v_removed
		_ = v_segment
		_ = v_self
		_ = v_shift
		_ = v_start
		_ = v_target
		_ = v_target_text
		_ = v_upper
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			v_anchor = pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t213_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t214_item, t215_ok := t213_iter.next()
					if !t215_ok {
						break
					}
					v_part = t214_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyLoadLocal(v_anchor, "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			v_rebuild = &pyFunc{name: "rebuild", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t216_bound := pyBind("rebuild", []string{"new_parts"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t216_bound
				v_new_parts := t216_bound[0]
				_ = v_new_parts
				return pyRunFunc(func() {
					if pyTruthy(pyLoadLocal(v_anchor, "anchor")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyArg(pyLoadLocal(v_anchor, "anchor")), pyStarArg(v_new_parts)), nil)}, nil)})
					}
					panic(pyReturnSignal{value: pyCond(pyTruthy(v_new_parts), func() any {
						return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyStarArg(v_new_parts)), nil)}, nil)
					}, func() any { return "." })})
				})
			}}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_half_path_parts", "second_half_path_parts"}}, v_name)) {
				v_middle = pyBinOp("//", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(1)), pyInt(2))
				if pyTruthy(pyEq(v_name, "first_half_path_parts")) {
					panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: nil, stop: pyLoadLocal(v_middle, "middle"), step: nil})})
				}
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_middle, "middle"), stop: nil, step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"even_index_path_parts", "odd_index_path_parts"}}, v_name)) {
				v_start = pyCond(pyTruthy(pyEq(v_name, "even_index_path_parts")), func() any { return pyInt(0) }, func() any { return pyInt(1) })
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: nil, step: pyInt(2)})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"remove_shortest_path_part", "remove_longest_path_part"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには取り除ける部分がありません")}, nil))
				}
				v_lengths = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t217_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t218_item, t219_ok := t217_iter.next()
						if !t219_ok {
							break
						}
						v_part = t218_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil))
					}
					return &pyList{items: items}
				}()
				v_target = pyCond(pyTruthy(pyEq(v_name, "remove_shortest_path_part")), func() any { return pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lengths, "lengths")}, nil) }, func() any { return pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lengths, "lengths")}, nil) })
				v_removed = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_parts, "parts")}, nil)
				pyDelItem(pyLoadLocal(v_removed, "removed"), pyCall(pyAttr(pyLoadLocal(v_lengths, "lengths"), "index"), []any{pyLoadLocal(v_target, "target")}, nil))
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyLoadLocal(v_removed, "removed")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sort_range_path_parts", "rotate_range_path_parts"}}, v_name)) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0)), func() any {
					return pyOr(pyCompareOp("<", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start")), func() any {
						return pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が範囲外です（0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), 0, ""), " までで、開始位置は終了位置以下です）")}, nil))
				}
				v_changed = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_parts, "parts")}, nil)
				if pyTruthy(pyEq(v_name, "sort_range_path_parts")) {
					pySetItem(pyLoadLocal(v_changed, "changed"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil}, pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, nil))
				} else {
					v_shift = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name, "ずらす数"}, nil)
					v_segment = pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})
					if pyTruthy(pyLoadLocal(v_segment, "segment")) {
						v_offset = pyBinOp("%", pyLoadLocal(v_shift, "shift"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_segment, "segment")}, nil))
						pySetItem(pyLoadLocal(v_changed, "changed"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil}, pyBinOp("+", pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: pyLoadLocal(v_offset, "offset"), stop: nil, step: nil}), pySubscript(pyLoadLocal(v_segment, "segment"), &pySlice{start: nil, stop: pyLoadLocal(v_offset, "offset"), step: nil})))
					}
				}
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyLoadLocal(v_changed, "changed")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"path_parts_between_lengths", "count_path_parts_between"}}, v_name)) {
				v_lower = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "下限"}, nil)
				v_upper = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "上限"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_lower, "lower"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_upper, "upper"), pyLoadLocal(v_lower, "lower")) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の長さの範囲が範囲外です（下限・上限は 0 以上で、下限は上限以下です）")}, nil))
				}
				v_matched = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t220_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t221_item, t222_ok := t220_iter.next()
						if !t222_ok {
							break
						}
						v_part = t221_item
						if pyTruthy(func() bool {
							t223_cmp := pyLoadLocal(v_lower, "lower")
							t224_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil)
							if !pyCompareOp("<=", t223_cmp, t224_cmp) {
								return false
							}
							t225_cmp := pyLoadLocal(v_upper, "upper")
							if !pyCompareOp("<=", t224_cmp, t225_cmp) {
								return false
							}
							return true
						}()) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "path_parts_between_lengths")) {
					panic(pyReturnSignal{value: pyLoadLocal(v_matched, "matched")})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyCall(pyBuiltin("set"), []any{pyLoadLocal(v_parts, "parts")}, nil)}, nil)})
		})
	}}, "_file_expansion11": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t226_bound := pyBind("_file_expansion11", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t226_bound
		v_name := t226_bound[0]
		v_values := t226_bound[1]
		v_path := t226_bound[2]
		v_path_text := t226_bound[3]
		v_line := t226_bound[4]
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_files any = pyUnbound
		var v_threshold any = pyUnbound
		_ = v_entries
		_ = v_error
		_ = v_files
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_threshold
		_ = v_values
		return pyRunFunc(func() {
			v_threshold = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "大きさ"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_threshold, "threshold"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の大きさが範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t228_exc := recover()
					if t228_exc == nil {
						return
					}
					if pyExcMatches(t228_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t228_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t228_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t228_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t230_exc := recover()
					if t230_exc == nil {
						return
					}
					if pyExcMatches(t230_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t230_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t230_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t230_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t231_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t232_item, t233_ok := t231_iter.next()
						if !t233_ok {
							break
						}
						v_entry = t232_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			if pyTruthy(pyEq(v_name, "list_smaller_files")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var v_size any = pyUnbound
					_ = v_size
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_files, "files"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t234_item, t235_ok := it0.next()
								if !t235_ok {
									it0 = nil
									return nil, false
								}
								t236_unpack := pyUnpack(t234_item, 2)
								v_entry = t236_unpack[0]
								v_size = t236_unpack[1]
								if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyLoadLocal(v_threshold, "threshold")))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
				var v__entry any = pyUnbound
				_ = v__entry
				var v_size any = pyUnbound
				_ = v_size
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_files, "files"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t237_item, t238_ok := it0.next()
							if !t238_ok {
								it0 = nil
								return nil, false
							}
							t239_unpack := pyUnpack(t237_item, 2)
							v__entry = t239_unpack[0]
							v_size = t239_unpack[1]
							if !(pyTruthy(pyCompareOp("<", pyLoadLocal(v_size, "size"), pyLoadLocal(v_threshold, "threshold")))) {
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
		})
	}}, "_path_expansion12": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t240_bound := pyBind("_path_expansion12", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t240_bound
		v_name := t240_bound[0]
		v_values := t240_bound[1]
		v_line := t240_bound[2]
		var v_anchor any = pyUnbound
		var v_base any = pyUnbound
		var v_bound any = pyUnbound
		var v_changed any = pyUnbound
		var v_chunks any = pyUnbound
		var v_count any = pyUnbound
		var v_end any = pyUnbound
		var v_extra any = pyUnbound
		var v_index any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_order any = pyUnbound
		var v_parts any = pyUnbound
		var v_rebuild any = pyUnbound
		var v_removed any = pyUnbound
		var v_shortest any = pyUnbound
		var v_size any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_anchor
		_ = v_base
		_ = v_bound
		_ = v_changed
		_ = v_chunks
		_ = v_count
		_ = v_end
		_ = v_extra
		_ = v_index
		_ = v_line
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_order
		_ = v_parts
		_ = v_rebuild
		_ = v_removed
		_ = v_self
		_ = v_shortest
		_ = v_size
		_ = v_sizes
		_ = v_start
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			v_anchor = pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t241_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t242_item, t243_ok := t241_iter.next()
					if !t243_ok {
						break
					}
					v_part = t242_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyLoadLocal(v_anchor, "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			v_rebuild = &pyFunc{name: "rebuild", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t244_bound := pyBind("rebuild", []string{"new_parts"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t244_bound
				v_new_parts := t244_bound[0]
				_ = v_new_parts
				return pyRunFunc(func() {
					if pyTruthy(pyLoadLocal(v_anchor, "anchor")) {
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyArg(pyLoadLocal(v_anchor, "anchor")), pyStarArg(v_new_parts)), nil)}, nil)})
					}
					panic(pyReturnSignal{value: pyCond(pyTruthy(v_new_parts), func() any {
						return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), pyArgList(pyStarArg(v_new_parts)), nil)}, nil)
					}, func() any { return "." })})
				})
			}}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third_path_parts", "middle_third_path_parts", "last_third_path_parts"}}, v_name)) {
				t245_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(3)}, nil), 2)
				v_base = t245_unpack[0]
				v_extra = t245_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t246_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(3)}, nil))
					for {
						t247_item, t248_ok := t246_iter.next()
						if !t248_ok {
							break
						}
						v_index = t247_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_chunks = &pyList{items: []any{}}
				v_start = pyInt(0)
				t249_iter := pyIterate(pyLoadLocal(v_sizes, "sizes"))
				for {
					t251_item, t252_ok := t249_iter.next()
					if !t252_ok {
						break
					}
					v_size = t251_item
					t253_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_chunks, "chunks"), "append"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size")), step: nil})}, nil)
						v_start = pyAugAssign("+", pyLoadLocal(v_start, "start"), pyLoadLocal(v_size, "size"))
					})
					if t253_code == 1 {
						break
					}
				}
				v_index = pyCond(pyTruthy(pyEq(v_name, "first_third_path_parts")), func() any { return pyInt(0) }, func() any {
					return pyCond(pyTruthy(pyEq(v_name, "middle_third_path_parts")), func() any { return pyInt(1) }, func() any { return pyInt(2) })
				})
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_chunks, "chunks"), pyLoadLocal(v_index, "index"))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"drop_shortest_path_parts", "drop_longest_path_parts", "keep_shortest_path_parts", "keep_longest_path_parts"}}, v_name)) {
				v_count = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "個数"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_count, "count"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の個数は 0 から部分の個数（", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), 0, ""), " 個）までで書いてください")}, nil))
				}
				v_shortest = pyContains(&pyTuple{items: []any{"drop_shortest_path_parts", "keep_shortest_path_parts"}}, v_name)
				v_order = pyCall(pyBuiltin("sorted"), []any{pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil)}, nil)}, pyKwargs("key", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t254_bound := pyBind("<lambda>", []string{"i"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t254_bound
					v_i := t254_bound[0]
					_ = v_i
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: &pyTuple{items: []any{pyCond(pyTruthy(pyLoadLocal(v_shortest, "shortest")), func() any {
							return pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), v_i)}, nil)
						}, func() any {
							return pyUnary("-", pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), v_i)}, nil))
						}), v_i}}})
					})
				}}))
				if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"keep_"}, nil)) {
					panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{func() any {
						var v_i any = pyUnbound
						_ = v_i
						var items []any
						t255_iter := pyIterate(pySubscript(pyLoadLocal(v_order, "order"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil}))
						for {
							t256_item, t257_ok := t255_iter.next()
							if !t257_ok {
								break
							}
							v_i = t256_item
							items = append(items, pySubscript(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_i, "i")))
						}
						return &pyList{items: items}
					}()}, nil)})
				}
				v_removed = pyCall(pyBuiltin("set"), []any{pySubscript(pyLoadLocal(v_order, "order"), &pySlice{start: nil, stop: pyLoadLocal(v_count, "count"), step: nil})}, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{func() any {
					var v_i any = pyUnbound
					_ = v_i
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t258_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_parts, "parts")}, nil))
					for {
						t259_item, t260_ok := t258_iter.next()
						if !t260_ok {
							break
						}
						t261_unpack := pyUnpack(t259_item, 2)
						v_i = t261_unpack[0]
						v_part = t261_unpack[1]
						if pyTruthy((!pyContains(pyLoadLocal(v_removed, "removed"), pyLoadLocal(v_i, "i")))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()}, nil)})
			}
			if pyTruthy(pyEq(v_name, "adjacent_path_part_length_differences")) {
				panic(pyReturnSignal{value: func() any {
					var v_i any = pyUnbound
					_ = v_i
					var items []any
					t262_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(1))}, nil))
					for {
						t263_item, t264_ok := t262_iter.next()
						if !t264_ok {
							break
						}
						v_i = t263_item
						items = append(items, pyCall(pyBuiltin("abs"), []any{pyBinOp("-", pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), pyBinOp("+", pyLoadLocal(v_i, "i"), pyInt(1)))}, nil), pyCall(pyBuiltin("len"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), pyLoadLocal(v_i, "i"))}, nil))}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "reverse_sort_range_path_parts")) {
				v_start = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "開始位置"}, nil)
				v_end = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "終了位置"}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_start, "start"), pyInt(0)), func() any {
					return pyOr(pyCompareOp("<", pyLoadLocal(v_end, "end"), pyLoadLocal(v_start, "start")), func() any {
						return pyCompareOp(">", pyLoadLocal(v_end, "end"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil))
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の範囲が範囲外です（0 から ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), 0, ""), " までで、開始位置は終了位置以下です）")}, nil))
				}
				v_changed = pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_parts, "parts")}, nil)
				pySetItem(pyLoadLocal(v_changed, "changed"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil}, pyCall(pyBuiltin("sorted"), []any{pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyLoadLocal(v_end, "end"), step: nil})}, pyKwargs("reverse", true)))
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_rebuild, "rebuild"), []any{pyLoadLocal(v_changed, "changed")}, nil)})
			}
			v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "境界"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界が範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy(pyEq(v_name, "count_path_parts_longer_than")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_part any = pyUnbound
					_ = v_part
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_parts, "parts"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t265_item, t266_ok := it0.next()
								if !t266_ok {
									it0 = nil
									return nil, false
								}
								v_part = t265_item
								if !(pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
				var v_part any = pyUnbound
				_ = v_part
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_parts, "parts"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t267_item, t268_ok := it0.next()
							if !t268_ok {
								it0 = nil
								return nil, false
							}
							v_part = t267_item
							if !(pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
		})
	}}, "_file_expansion12": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t269_bound := pyBind("_file_expansion12", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t269_bound
		v_name := t269_bound[0]
		v_values := t269_bound[1]
		v_path := t269_bound[2]
		v_path_text := t269_bound[3]
		v_line := t269_bound[4]
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_files any = pyUnbound
		var v_lower any = pyUnbound
		var v_matched any = pyUnbound
		var v_upper any = pyUnbound
		_ = v_entries
		_ = v_error
		_ = v_files
		_ = v_line
		_ = v_lower
		_ = v_matched
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_upper
		_ = v_values
		return pyRunFunc(func() {
			v_lower = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "下限"}, nil)
			v_upper = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name, "上限"}, nil)
			if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_lower, "lower"), pyInt(0)), func() any { return pyCompareOp("<", pyLoadLocal(v_upper, "upper"), pyLoadLocal(v_lower, "lower")) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の大きさの範囲が範囲外です（下限・上限は 0 以上で、下限は上限以下です）")}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t271_exc := recover()
					if t271_exc == nil {
						return
					}
					if pyExcMatches(t271_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t271_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t271_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t271_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t273_exc := recover()
					if t273_exc == nil {
						return
					}
					if pyExcMatches(t273_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t273_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t273_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t273_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t274_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t275_item, t276_ok := t274_iter.next()
						if !t276_ok {
							break
						}
						v_entry = t275_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			v_matched = func() any {
				var v_entry any = pyUnbound
				_ = v_entry
				var v_size any = pyUnbound
				_ = v_size
				var items []any
				t277_iter := pyIterate(pyLoadLocal(v_files, "files"))
				for {
					t278_item, t279_ok := t277_iter.next()
					if !t279_ok {
						break
					}
					t280_unpack := pyUnpack(t278_item, 2)
					v_entry = t280_unpack[0]
					v_size = t280_unpack[1]
					if pyTruthy(func() bool {
						t281_cmp := pyLoadLocal(v_lower, "lower")
						t282_cmp := pyLoadLocal(v_size, "size")
						if !pyCompareOp("<=", t281_cmp, t282_cmp) {
							return false
						}
						t283_cmp := pyLoadLocal(v_upper, "upper")
						if !pyCompareOp("<=", t282_cmp, t283_cmp) {
							return false
						}
						return true
					}()) {
						items = append(items, pyAttr(pyLoadLocal(v_entry, "entry"), "name"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(v_name, "list_files_between_sizes")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
		})
	}}, "_path_expansion13": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t284_bound := pyBind("_path_expansion13", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t284_bound
		v_name := t284_bound[0]
		v_values := t284_bound[1]
		v_line := t284_bound[2]
		var v_anchor any = pyUnbound
		var v_base any = pyUnbound
		var v_bound any = pyUnbound
		var v_extra any = pyUnbound
		var v_index any = pyUnbound
		var v_lengths any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_pairs any = pyUnbound
		var v_parts any = pyUnbound
		var v_size any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_anchor
		_ = v_base
		_ = v_bound
		_ = v_extra
		_ = v_index
		_ = v_lengths
		_ = v_line
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_pairs
		_ = v_parts
		_ = v_self
		_ = v_size
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			v_anchor = pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t285_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t286_item, t287_ok := t285_iter.next()
					if !t287_ok {
						break
					}
					v_part = t286_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyLoadLocal(v_anchor, "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_quarter_path_parts", "second_quarter_path_parts", "third_quarter_path_parts", "fourth_quarter_path_parts"}}, v_name)) {
				t288_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(4)}, nil), 2)
				v_base = t288_unpack[0]
				v_extra = t288_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t289_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(4)}, nil))
					for {
						t290_item, t291_ok := t289_iter.next()
						if !t291_ok {
							break
						}
						v_index = t290_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t292_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t294_item, t295_ok := t292_iter.next()
					if !t295_ok {
						break
					}
					v_size = t294_item
					t296_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t296_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(&pyTuple{items: []any{"first_quarter_path_parts", "second_quarter_path_parts", "third_quarter_path_parts", "fourth_quarter_path_parts"}}, "index"), []any{v_name}, nil)
				v_start = pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index"))
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"adjacent_path_part_length_maxima", "adjacent_path_part_length_minima", "adjacent_path_part_length_averages"}}, v_name)) {
				v_lengths = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t297_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t298_item, t299_ok := t297_iter.next()
						if !t299_ok {
							break
						}
						v_part = t298_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil))
					}
					return &pyList{items: items}
				}()
				v_pairs = pyCall(pyBuiltin("list"), []any{pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_lengths, "lengths"), pySubscript(pyLoadLocal(v_lengths, "lengths"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false))}, nil)
				if pyTruthy(pyEq(v_name, "adjacent_path_part_length_maxima")) {
					panic(pyReturnSignal{value: func() any {
						var v_left any = pyUnbound
						_ = v_left
						var v_right any = pyUnbound
						_ = v_right
						var items []any
						t300_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
						for {
							t301_item, t302_ok := t300_iter.next()
							if !t302_ok {
								break
							}
							t303_unpack := pyUnpack(t301_item, 2)
							v_left = t303_unpack[0]
							v_right = t303_unpack[1]
							items = append(items, pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				if pyTruthy(pyEq(v_name, "adjacent_path_part_length_minima")) {
					panic(pyReturnSignal{value: func() any {
						var v_left any = pyUnbound
						_ = v_left
						var v_right any = pyUnbound
						_ = v_right
						var items []any
						t304_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
						for {
							t305_item, t306_ok := t304_iter.next()
							if !t306_ok {
								break
							}
							t307_unpack := pyUnpack(t305_item, 2)
							v_left = t307_unpack[0]
							v_right = t307_unpack[1]
							items = append(items, pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}, nil))
						}
						return &pyList{items: items}
					}()})
				}
				panic(pyReturnSignal{value: func() any {
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var items []any
					t308_iter := pyIterate(pyLoadLocal(v_pairs, "pairs"))
					for {
						t309_item, t310_ok := t308_iter.next()
						if !t310_ok {
							break
						}
						t311_unpack := pyUnpack(t309_item, 2)
						v_left = t311_unpack[0]
						v_right = t311_unpack[1]
						items = append(items, pyBinOp("/", pyCall(pyAttr(v_self, "_sum_statistic"), []any{&pyList{items: []any{pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")}}}, nil), pyInt(2)))
					}
					return &pyList{items: items}
				}()})
			}
			v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "境界"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界が範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy(pyEq(v_name, "count_path_parts_at_least_length")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_part any = pyUnbound
					_ = v_part
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_parts, "parts"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t312_item, t313_ok := it0.next()
								if !t313_ok {
									it0 = nil
									return nil, false
								}
								v_part = t312_item
								if !(pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
			if pyTruthy(pyEq(v_name, "count_path_parts_at_most_length")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
					var v_part any = pyUnbound
					_ = v_part
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_parts, "parts"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t314_item, t315_ok := it0.next()
								if !t315_ok {
									it0 = nil
									return nil, false
								}
								v_part = t314_item
								if !(pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
			if pyTruthy(pyEq(v_name, "path_parts_longer_than")) {
				panic(pyReturnSignal{value: func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t316_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t317_item, t318_ok := t316_iter.next()
						if !t318_ok {
							break
						}
						v_part = t317_item
						if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			panic(pyReturnSignal{value: func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t319_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
				for {
					t320_item, t321_ok := t319_iter.next()
					if !t321_ok {
						break
					}
					v_part = t320_item
					if pyTruthy(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound"))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()})
		})
	}}, "_file_expansion13": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t322_bound := pyBind("_file_expansion13", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t322_bound
		v_name := t322_bound[0]
		v_values := t322_bound[1]
		v_path := t322_bound[2]
		v_path_text := t322_bound[3]
		v_line := t322_bound[4]
		var v_bound any = pyUnbound
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_files any = pyUnbound
		var v_matched any = pyUnbound
		_ = v_bound
		_ = v_entries
		_ = v_error
		_ = v_files
		_ = v_line
		_ = v_matched
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_values
		return pyRunFunc(func() {
			v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "境界"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界が範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t324_exc := recover()
					if t324_exc == nil {
						return
					}
					if pyExcMatches(t324_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t324_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t324_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t324_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t326_exc := recover()
					if t326_exc == nil {
						return
					}
					if pyExcMatches(t326_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t326_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t326_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t326_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t327_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t328_item, t329_ok := t327_iter.next()
						if !t329_ok {
							break
						}
						v_entry = t328_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			v_matched = func() any {
				var v_entry any = pyUnbound
				_ = v_entry
				var v_size any = pyUnbound
				_ = v_size
				var items []any
				t330_iter := pyIterate(pyLoadLocal(v_files, "files"))
				for {
					t331_item, t332_ok := t330_iter.next()
					if !t332_ok {
						break
					}
					t333_unpack := pyUnpack(t331_item, 2)
					v_entry = t333_unpack[0]
					v_size = t333_unpack[1]
					if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_size, "size"), pyLoadLocal(v_bound, "bound"))) {
						items = append(items, pyAttr(pyLoadLocal(v_entry, "entry"), "name"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(v_name, "list_files_at_least_size")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
		})
	}}, "_path_expansion14": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t334_bound := pyBind("_path_expansion14", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t334_bound
		v_name := t334_bound[0]
		v_values := t334_bound[1]
		v_line := t334_bound[2]
		var v_anchor any = pyUnbound
		var v_base any = pyUnbound
		var v_bound any = pyUnbound
		var v_extra any = pyUnbound
		var v_fifths any = pyUnbound
		var v_index any = pyUnbound
		var v_lengths any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_parts any = pyUnbound
		var v_size any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_anchor
		_ = v_base
		_ = v_bound
		_ = v_extra
		_ = v_fifths
		_ = v_index
		_ = v_lengths
		_ = v_line
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_parts
		_ = v_self
		_ = v_size
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			v_anchor = pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t335_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t336_item, t337_ok := t335_iter.next()
					if !t337_ok {
						break
					}
					v_part = t336_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyLoadLocal(v_anchor, "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			v_fifths = &pyTuple{items: []any{"first_fifth_path_parts", "second_fifth_path_parts", "third_fifth_path_parts", "fourth_fifth_path_parts", "fifth_fifth_path_parts"}}
			if pyTruthy(pyContains(pyLoadLocal(v_fifths, "fifths"), v_name)) {
				t338_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(5)}, nil), 2)
				v_base = t338_unpack[0]
				v_extra = t338_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t339_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(5)}, nil))
					for {
						t340_item, t341_ok := t339_iter.next()
						if !t341_ok {
							break
						}
						v_index = t340_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t342_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t344_item, t345_ok := t342_iter.next()
					if !t345_ok {
						break
					}
					v_size = t344_item
					t346_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t346_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(pyLoadLocal(v_fifths, "fifths"), "index"), []any{v_name}, nil)
				v_start = pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index"))
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyEq(v_name, "adjacent_path_part_length_sums")) {
				v_lengths = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t347_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t348_item, t349_ok := t347_iter.next()
						if !t349_ok {
							break
						}
						v_part = t348_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil))
					}
					return &pyList{items: items}
				}()
				panic(pyReturnSignal{value: func() any {
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var items []any
					t350_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_lengths, "lengths"), pySubscript(pyLoadLocal(v_lengths, "lengths"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
					for {
						t351_item, t352_ok := t350_iter.next()
						if !t352_ok {
							break
						}
						t353_unpack := pyUnpack(t351_item, 2)
						v_left = t353_unpack[0]
						v_right = t353_unpack[1]
						items = append(items, pyBinOp("+", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")))
					}
					return &pyList{items: items}
				}()})
			}
			v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "境界"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界が範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy(pyEq(v_name, "path_parts_at_least_length")) {
				panic(pyReturnSignal{value: func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t354_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t355_item, t356_ok := t354_iter.next()
						if !t356_ok {
							break
						}
						v_part = t355_item
						if pyTruthy(pyCompareOp(">=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "path_parts_at_most_length")) {
				panic(pyReturnSignal{value: func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t357_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t358_item, t359_ok := t357_iter.next()
						if !t359_ok {
							break
						}
						v_part = t358_item
						if pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "path_parts_exactly_length")) {
				panic(pyReturnSignal{value: func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t360_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t361_item, t362_ok := t360_iter.next()
						if !t362_ok {
							break
						}
						v_part = t361_item
						if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
				var v_part any = pyUnbound
				_ = v_part
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_parts, "parts"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t363_item, t364_ok := it0.next()
							if !t364_ok {
								it0 = nil
								return nil, false
							}
							v_part = t363_item
							if !(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound")))) {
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
		})
	}}, "_file_expansion14": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t365_bound := pyBind("_file_expansion14", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t365_bound
		v_name := t365_bound[0]
		v_values := t365_bound[1]
		v_path := t365_bound[2]
		v_path_text := t365_bound[3]
		v_line := t365_bound[4]
		var v_bound any = pyUnbound
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_files any = pyUnbound
		var v_matched any = pyUnbound
		_ = v_bound
		_ = v_entries
		_ = v_error
		_ = v_files
		_ = v_line
		_ = v_matched
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_values
		return pyRunFunc(func() {
			v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "境界"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界が範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t367_exc := recover()
					if t367_exc == nil {
						return
					}
					if pyExcMatches(t367_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t367_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t367_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t367_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t369_exc := recover()
					if t369_exc == nil {
						return
					}
					if pyExcMatches(t369_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t369_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t369_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t369_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t370_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t371_item, t372_ok := t370_iter.next()
						if !t372_ok {
							break
						}
						v_entry = t371_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_files_at_most_size", "count_files_at_most_size"}}, v_name)) {
				v_matched = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var v_size any = pyUnbound
					_ = v_size
					var items []any
					t373_iter := pyIterate(pyLoadLocal(v_files, "files"))
					for {
						t374_item, t375_ok := t373_iter.next()
						if !t375_ok {
							break
						}
						t376_unpack := pyUnpack(t374_item, 2)
						v_entry = t376_unpack[0]
						v_size = t376_unpack[1]
						if pyTruthy(pyCompareOp("<=", pyLoadLocal(v_size, "size"), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyAttr(pyLoadLocal(v_entry, "entry"), "name"))
						}
					}
					return &pyList{items: items}
				}()
			} else {
				v_matched = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var v_size any = pyUnbound
					_ = v_size
					var items []any
					t377_iter := pyIterate(pyLoadLocal(v_files, "files"))
					for {
						t378_item, t379_ok := t377_iter.next()
						if !t379_ok {
							break
						}
						t380_unpack := pyUnpack(t378_item, 2)
						v_entry = t380_unpack[0]
						v_size = t380_unpack[1]
						if pyTruthy(pyEq(pyLoadLocal(v_size, "size"), pyLoadLocal(v_bound, "bound"))) {
							items = append(items, pyAttr(pyLoadLocal(v_entry, "entry"), "name"))
						}
					}
					return &pyList{items: items}
				}()
			}
			if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"list_"}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
		})
	}}, "_path_expansion15": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t381_bound := pyBind("_path_expansion15", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t381_bound
		v_name := t381_bound[0]
		v_values := t381_bound[1]
		v_line := t381_bound[2]
		var v_anchor any = pyUnbound
		var v_base any = pyUnbound
		var v_bound any = pyUnbound
		var v_extra any = pyUnbound
		var v_index any = pyUnbound
		var v_lengths any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_parts any = pyUnbound
		var v_sixths any = pyUnbound
		var v_size any = pyUnbound
		var v_sizes any = pyUnbound
		var v_start any = pyUnbound
		var v_starts any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_anchor
		_ = v_base
		_ = v_bound
		_ = v_extra
		_ = v_index
		_ = v_lengths
		_ = v_line
		_ = v_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_parts
		_ = v_self
		_ = v_sixths
		_ = v_size
		_ = v_sizes
		_ = v_start
		_ = v_starts
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			v_anchor = pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")
			v_parts = func() any {
				var v_part any = pyUnbound
				_ = v_part
				var items []any
				t382_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
				for {
					t383_item, t384_ok := t382_iter.next()
					if !t384_ok {
						break
					}
					v_part = t383_item
					if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyLoadLocal(v_anchor, "anchor")))) {
						items = append(items, pyLoadLocal(v_part, "part"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
				v_parts = &pyList{items: []any{}}
			}
			v_sixths = &pyTuple{items: []any{"first_sixth_path_parts", "second_sixth_path_parts", "third_sixth_path_parts", "fourth_sixth_path_parts", "fifth_sixth_path_parts", "sixth_sixth_path_parts"}}
			if pyTruthy(pyContains(pyLoadLocal(v_sixths, "sixths"), v_name)) {
				t385_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_parts, "parts")}, nil), pyInt(6)}, nil), 2)
				v_base = t385_unpack[0]
				v_extra = t385_unpack[1]
				v_sizes = func() any {
					var v_index any = pyUnbound
					_ = v_index
					var items []any
					t386_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(6)}, nil))
					for {
						t387_item, t388_ok := t386_iter.next()
						if !t388_ok {
							break
						}
						v_index = t387_item
						items = append(items, pyBinOp("+", pyLoadLocal(v_base, "base"), pyCond(pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyLoadLocal(v_extra, "extra"))), func() any { return pyInt(1) }, func() any { return pyInt(0) })))
					}
					return &pyList{items: items}
				}()
				v_starts = &pyList{items: []any{pyInt(0)}}
				t389_iter := pyIterate(pySubscript(pyLoadLocal(v_sizes, "sizes"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}))
				for {
					t391_item, t392_ok := t389_iter.next()
					if !t392_ok {
						break
					}
					v_size = t391_item
					t393_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_starts, "starts"), "append"), []any{pyBinOp("+", pySubscript(pyLoadLocal(v_starts, "starts"), pyUnary("-", pyInt(1))), pyLoadLocal(v_size, "size"))}, nil)
					})
					if t393_code == 1 {
						break
					}
				}
				v_index = pyCall(pyAttr(pyLoadLocal(v_sixths, "sixths"), "index"), []any{v_name}, nil)
				v_start = pySubscript(pyLoadLocal(v_starts, "starts"), pyLoadLocal(v_index, "index"))
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pySubscript(pyLoadLocal(v_sizes, "sizes"), pyLoadLocal(v_index, "index"))), step: nil})})
			}
			if pyTruthy(pyEq(v_name, "adjacent_path_part_length_products")) {
				v_lengths = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t394_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t395_item, t396_ok := t394_iter.next()
						if !t396_ok {
							break
						}
						v_part = t395_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil))
					}
					return &pyList{items: items}
				}()
				panic(pyReturnSignal{value: func() any {
					var v_left any = pyUnbound
					_ = v_left
					var v_right any = pyUnbound
					_ = v_right
					var items []any
					t397_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyLoadLocal(v_lengths, "lengths"), pySubscript(pyLoadLocal(v_lengths, "lengths"), &pySlice{start: pyInt(1), stop: nil, step: nil})}, pyKwargs("strict", false)))
					for {
						t398_item, t399_ok := t397_iter.next()
						if !t399_ok {
							break
						}
						t400_unpack := pyUnpack(t398_item, 2)
						v_left = t400_unpack[0]
						v_right = t400_unpack[1]
						items = append(items, pyBinOp("*", pyLoadLocal(v_left, "left"), pyLoadLocal(v_right, "right")))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"shortest_path_part_length", "longest_path_part_length"}}, v_name)) {
				if pyTruthy((!pyTruthy(pyLoadLocal(v_parts, "parts")))) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				v_lengths = func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t401_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t402_item, t403_ok := t401_iter.next()
						if !t403_ok {
							break
						}
						v_part = t402_item
						items = append(items, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil))
					}
					return &pyList{items: items}
				}()
				if pyTruthy(pyEq(v_name, "shortest_path_part_length")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{pyLoadLocal(v_lengths, "lengths")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_lengths, "lengths")}, nil)})
			}
			v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "境界"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界が範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy(pyEq(v_name, "path_parts_not_exactly_length")) {
				panic(pyReturnSignal{value: func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t404_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
					for {
						t405_item, t406_ok := t404_iter.next()
						if !t406_ok {
							break
						}
						v_part = t405_item
						if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound")))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("sum"), []any{func() any {
				var v_part any = pyUnbound
				_ = v_part
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_parts, "parts"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t407_item, t408_ok := it0.next()
							if !t408_ok {
								it0 = nil
								return nil, false
							}
							v_part = t407_item
							if !(pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_part, "part")}, nil), pyLoadLocal(v_bound, "bound"))))) {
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
		})
	}}, "_file_expansion15": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t409_bound := pyBind("_file_expansion15", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t409_bound
		v_name := t409_bound[0]
		v_values := t409_bound[1]
		v_path := t409_bound[2]
		v_path_text := t409_bound[3]
		v_line := t409_bound[4]
		var v_bound any = pyUnbound
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_files any = pyUnbound
		var v_matched any = pyUnbound
		_ = v_bound
		_ = v_entries
		_ = v_error
		_ = v_files
		_ = v_line
		_ = v_matched
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_values
		return pyRunFunc(func() {
			v_bound = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "境界"}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_bound, "bound"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の境界が範囲外です（0 以上です）")}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t411_exc := recover()
					if t411_exc == nil {
						return
					}
					if pyExcMatches(t411_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t411_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t411_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t411_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			func() {
				defer func() {
					t413_exc := recover()
					if t413_exc == nil {
						return
					}
					if pyExcMatches(t413_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t413_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t413_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t413_exc)
				}()
				v_files = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t414_iter := pyIterate(pyLoadLocal(v_entries, "entries"))
					for {
						t415_item, t416_ok := t414_iter.next()
						if !t416_ok {
							break
						}
						v_entry = t415_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, &pyTuple{items: []any{pyLoadLocal(v_entry, "entry"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size")}})
						}
					}
					return &pyList{items: items}
				}()
			}()
			v_matched = func() any {
				var v_entry any = pyUnbound
				_ = v_entry
				var v_size any = pyUnbound
				_ = v_size
				var items []any
				t417_iter := pyIterate(pyLoadLocal(v_files, "files"))
				for {
					t418_item, t419_ok := t417_iter.next()
					if !t419_ok {
						break
					}
					t420_unpack := pyUnpack(t418_item, 2)
					v_entry = t420_unpack[0]
					v_size = t420_unpack[1]
					if pyTruthy((!pyEq(pyLoadLocal(v_size, "size"), pyLoadLocal(v_bound, "bound")))) {
						items = append(items, pyAttr(pyLoadLocal(v_entry, "entry"), "name"))
					}
				}
				return &pyList{items: items}
			}()
			if pyTruthy(pyCall(pyAttr(v_name, "startswith"), []any{"list_"}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_matched, "matched")}, nil)})
		})
	}}, "_move_or_copy": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t421_bound := pyBind("_move_or_copy", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t421_bound
		v_name := t421_bound[0]
		v_values := t421_bound[1]
		v_path := t421_bound[2]
		v_path_text := t421_bound[3]
		v_line := t421_bound[4]
		var v_action any = pyUnbound
		var v_chunk any = pyUnbound
		var v_dest any = pyUnbound
		var v_dest_text any = pyUnbound
		var v_error any = pyUnbound
		var v_source any = pyUnbound
		var v_target any = pyUnbound
		_ = v_action
		_ = v_chunk
		_ = v_dest
		_ = v_dest_text
		_ = v_error
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_source
		_ = v_target
		_ = v_values
		return pyRunFunc(func() {
			v_action = pyCond(pyTruthy(pyEq(v_name, "rename_file")), func() any { return "名前を変更できません" }, func() any { return "複写できません" })
			v_dest_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			v_dest = pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{pyLoadLocal(v_dest_text, "dest_text")}, nil)
			_ = pyCall(pyAttr(v_self, "_require_file"), []any{v_path, v_path_text, v_line, pyLoadLocal(v_action, "action")}, pyKwargs("follow_symlink", pyEq(v_name, "copy_file")))
			if pyTruthy(pyOr(pyCall(pyAttr(pyLoadLocal(v_dest, "dest"), "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_dest, "dest"), "exists"), nil, nil) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイル", pyFStrValue(pyLoadLocal(v_action, "action"), 0, ""), "（移動先にすでにあります）: ", pyFStrValue(pyLoadLocal(v_dest_text, "dest_text"), 0, ""))}, nil))
			}
			func() {
				defer func() {
					t423_exc := recover()
					if t423_exc == nil {
						return
					}
					if pyExcMatches(t423_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t423_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t423_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{pyLoadLocal(v_action, "action"), pyLoadLocal(v_dest_text, "dest_text"), pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
						return
					}
					panic(t423_exc)
				}()
				if pyTruthy(pyEq(v_name, "rename_file")) {
					_ = pyCall(pyAttr(v_self, "_rename_no_overwrite"), []any{v_path, pyLoadLocal(v_dest, "dest")}, nil)
				} else {
					func() {
						defer func() {
							t425_exc := recover()
							if t425_exc == nil {
								return
							}
							if pyExcMatches(t425_exc, pyBuiltin("OSError")) {
								pyCurrentExc = append(pyCurrentExc, t425_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyAttr(pyLoadLocal(v_dest, "dest"), "unlink"), nil, pyKwargs("missing_ok", true))
								pyReraise()
								return
							}
							panic(t425_exc)
						}()
						t426_mgr := pyCall(pyAttr(v_path, "open"), []any{"rb"}, nil)
						t427_entered := pyWithEnter(t426_mgr)
						_ = t427_entered
						v_source = t427_entered
						func() {
							defer func() {
								t428_exc := recover()
								if t428_exc == nil {
									pyWithExit(t426_mgr, nil)
									return
								}
								if pyIsExc(t428_exc) && pyWithExit(t426_mgr, t428_exc) {
									return
								}
								if !pyIsExc(t428_exc) {
									pyWithExit(t426_mgr, nil)
								}
								panic(t428_exc)
							}()
							t429_mgr := pyCall(pyAttr(pyLoadLocal(v_dest, "dest"), "open"), []any{"xb"}, nil)
							t430_entered := pyWithEnter(t429_mgr)
							_ = t430_entered
							v_target = t430_entered
							func() {
								defer func() {
									t431_exc := recover()
									if t431_exc == nil {
										pyWithExit(t429_mgr, nil)
										return
									}
									if pyIsExc(t431_exc) && pyWithExit(t429_mgr, t431_exc) {
										return
									}
									if !pyIsExc(t431_exc) {
										pyWithExit(t429_mgr, nil)
									}
									panic(t431_exc)
								}()
								for pyTruthy(func() any {
									t433_walrus := pyCall(pyAttr(pyLoadLocal(v_source, "source"), "read"), []any{pyBinOp("*", pyInt(1024), pyInt(1024))}, nil)
									v_chunk = t433_walrus
									return t433_walrus
								}()) {
									t434_code := pyRunLoopBody(func() {
										_ = pyCall(pyAttr(pyLoadLocal(v_target, "target"), "write"), []any{pyLoadLocal(v_chunk, "chunk")}, nil)
									})
									if t434_code == 1 {
										break
									}
								}
							}()
						}()
					}()
				}
			}()
			panic(pyReturnSignal{value: pyLoadLocal(v_dest_text, "dest_text")})
		})
	}}, "_rename_no_overwrite": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t435_bound := pyBind("_rename_no_overwrite", []string{"path", "dest"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t435_bound
		v_path := t435_bound[0]
		v_dest := t435_bound[1]
		_ = v_dest
		_ = v_path
		return pyRunFunc(func() {
			func() {
				defer func() {
					t437_exc := recover()
					if t437_exc == nil {
						return
					}
					if pyExcMatches(t437_exc, pyBuiltin("FileExistsError")) {
						pyCurrentExc = append(pyCurrentExc, t437_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyReraise()
						return
					}
					if pyExcMatches(t437_exc, &pyTuple{items: []any{pyBuiltin("OSError"), pyBuiltin("NotImplementedError")}}) {
						pyCurrentExc = append(pyCurrentExc, t437_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						t438_mgr := pyCall(pyAttr(v_dest, "open"), []any{"xb"}, nil)
						t439_entered := pyWithEnter(t438_mgr)
						_ = t439_entered
						func() {
							defer func() {
								t440_exc := recover()
								if t440_exc == nil {
									pyWithExit(t438_mgr, nil)
									return
								}
								if pyIsExc(t440_exc) && pyWithExit(t438_mgr, t440_exc) {
									return
								}
								if !pyIsExc(t440_exc) {
									pyWithExit(t438_mgr, nil)
								}
								panic(t440_exc)
							}()
							_ = 0
						}()
						func() {
							defer func() {
								t442_exc := recover()
								if t442_exc == nil {
									return
								}
								if pyExcMatches(t442_exc, pyBuiltin("OSError")) {
									pyCurrentExc = append(pyCurrentExc, t442_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									_ = pyCall(pyAttr(v_dest, "unlink"), nil, pyKwargs("missing_ok", true))
									pyReraise()
									return
								}
								panic(t442_exc)
							}()
							_ = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "replace"), []any{v_path, v_dest}, nil)
						}()
						panic(pyReturnSignal{value: nil})
					}
					panic(t437_exc)
				}()
				_ = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_expansion_os, "os"), "link"), []any{v_path, v_dest}, pyKwargs("follow_symlinks", false))
			}()
			func() {
				defer func() {
					t444_exc := recover()
					if t444_exc == nil {
						return
					}
					if pyExcMatches(t444_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t444_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						_ = pyCall(pyAttr(v_dest, "unlink"), nil, pyKwargs("missing_ok", true))
						pyReraise()
						return
					}
					panic(t444_exc)
				}()
				_ = pyCall(pyAttr(v_path, "unlink"), nil, nil)
			}()
		})
	}}, "_require_file": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t445_bound := pyBind("_require_file", []string{"path", "path_text", "line", "action"}, []any{}, []string{"follow_symlink"}, []any{false}, args, kwargs)
		_ = t445_bound
		v_path := t445_bound[0]
		v_path_text := t445_bound[1]
		v_line := t445_bound[2]
		v_action := t445_bound[3]
		v_follow_symlink := t445_bound[4]
		_ = v_action
		_ = v_follow_symlink
		_ = v_line
		_ = v_path
		_ = v_path_text
		return pyRunFunc(func() {
			if pyTruthy(v_follow_symlink) {
				if pyTruthy(pyCall(pyAttr(v_path, "is_file"), nil, nil)) {
					panic(pyReturnSignal{value: nil})
				}
			} else {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "is_file"), nil, nil) })) {
					panic(pyReturnSignal{value: nil})
				}
			}
			if pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイル", pyFStrValue(v_action, 0, ""), "（フォルダです）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			if pyTruthy(pyCall(pyAttr(v_path, "exists"), nil, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイル", pyFStrValue(v_action, 0, ""), "（ファイルではありません）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
		})
	}}, "_folder_error": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t446_bound := pyBind("_folder_error", []string{"path_text", "error"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t446_bound
		v_path_text := t446_bound[0]
		v_error := t446_bound[1]
		_ = v_error
		_ = v_path_text
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("FileNotFoundError")}, nil)) {
				panic(pyReturnSignal{value: pyFStr("フォルダを作れません（親フォルダがありません）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("NotADirectoryError")}, nil), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_parent any = pyUnbound
					_ = v_parent
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{v_path_text}, nil), "parents"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t447_item, t448_ok := it0.next()
								if !t448_ok {
									it0 = nil
									return nil, false
								}
								v_parent = t447_item
								return pyCall(pyAttr(pyLoadLocal(v_parent, "parent"), "is_file"), nil, nil), true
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
				panic(pyReturnSignal{value: pyFStr("フォルダを作れません（途中のフォルダがありません）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("PermissionError")}, nil)) {
				panic(pyReturnSignal{value: pyFStr("フォルダを作れません（権限がありません）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("FileExistsError")}, nil)) {
				panic(pyReturnSignal{value: pyFStr("フォルダを作れません（すでにあります）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			panic(pyReturnSignal{value: pyFStr("フォルダを作れません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(v_error, 0, ""), ")")})
		})
	}}, "_require_path": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t449_bound := pyBind("_require_path", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t449_bound
		v_value := t449_bound[0]
		v_line := t449_bound[1]
		v_name := t449_bound[2]
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスは文字列で書いてください")}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_value, "strip"), nil, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスは空にできません")}, nil))
			}
			if pyTruthy(pyContains(v_value, "\x00")) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスに使えない文字が含まれています")}, nil))
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_file_error": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t450_bound := pyBind("_file_error", []string{"action", "path_text", "error"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t450_bound
		v_action := t450_bound[0]
		v_path_text := t450_bound[1]
		v_error := t450_bound[2]
		_ = v_action
		_ = v_error
		_ = v_path_text
		return pyRunFunc(func() {
			if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("IsADirectoryError")}, nil), func() any {
				return pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{v_path_text}, nil), "is_dir"), nil, nil)
			})) {
				panic(pyReturnSignal{value: pyFStr("ファイル", pyFStrValue(v_action, 0, ""), "（ディレクトリです）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("NotADirectoryError")}, nil), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_parent any = pyUnbound
					_ = v_parent
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_expansion_Path, "Path"), []any{v_path_text}, nil), "parents"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t451_item, t452_ok := it0.next()
								if !t452_ok {
									it0 = nil
									return nil, false
								}
								v_parent = t451_item
								return pyCall(pyAttr(pyLoadLocal(v_parent, "parent"), "is_file"), nil, nil), true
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
				panic(pyReturnSignal{value: pyFStr("ファイル", pyFStrValue(v_action, 0, ""), "（途中のフォルダがありません）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("FileNotFoundError")}, nil)) {
				panic(pyReturnSignal{value: pyFStr("ファイルが見つかりません: ", pyFStrValue(v_path_text, 0, ""))})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("PermissionError")}, nil)) {
				panic(pyReturnSignal{value: pyFStr("ファイル", pyFStrValue(v_action, 0, ""), "（権限がありません）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_error, pyBuiltin("FileExistsError")}, nil)) {
				panic(pyReturnSignal{value: pyFStr("ファイル", pyFStrValue(v_action, 0, ""), "（移動先にすでにあります）: ", pyFStrValue(v_path_text, 0, ""))})
			}
			panic(pyReturnSignal{value: pyFStr("ファイル", pyFStrValue(v_action, 0, ""), ": ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(v_error, 0, ""), ")")})
		})
	}}}, t1_classVars)
	asl__evaluator_file_expansion__FileExpansionMixin = t453_class
}
