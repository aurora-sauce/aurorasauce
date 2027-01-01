// 📌 生成コード: src/asl/cli.py から gen.py で変換（手編集しない）
package main

var asl_cli_Callable any = pyUnbound
var asl_cli_Evaluator any = pyUnbound
var asl_cli_IfStatement any = pyUnbound
var asl_cli_InputEndedError any = pyUnbound
var asl_cli_Lexer any = pyUnbound
var asl_cli_Parser any = pyUnbound
var asl_cli_Path any = pyUnbound
var asl_cli_TokenType any = pyUnbound
var asl_cli__CONTINUATION_TAILS any = pyUnbound
var asl_cli___version__ any = pyUnbound
var asl_cli__check_files any = pyUnbound
var asl_cli__configure_streams any = pyUnbound
var asl_cli__fail any = pyUnbound
var asl_cli__format_files any = pyUnbound
var asl_cli__is_incomplete any = pyUnbound
var asl_cli__load_source_file any = pyUnbound
var asl_cli__program_arguments any = pyUnbound
var asl_cli__read_source any = pyUnbound
var asl_cli_argparse any = pyUnbound
var asl_cli_check_source_file any = pyUnbound
var asl_cli_format_source any = pyUnbound
var asl_cli_main any = pyUnbound
var asl_cli_os any = pyUnbound
var asl_cli_run_repl any = pyUnbound
var asl_cli_run_source_file any = pyUnbound
var asl_cli_sys any = pyUnbound

func aslInit_cli() {
	__name__ := "asl.cli"
	_ = __name__
	asl_cli_argparse = pyModuleOf("argparse")
	asl_cli_os = pyModuleOf("os")
	asl_cli_sys = pyModuleOf("sys")
	asl_cli_Callable = nil
	asl_cli_Path = pyAttr(pyModuleOf("pathlib"), "Path")
	asl_cli___version__ = pyLoadGlobal(asl_init___version__, "__version__")
	asl_cli_IfStatement = pyLoadGlobal(asl_ast_IfStatement, "IfStatement")
	asl_cli_Evaluator = pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator")
	asl_cli_InputEndedError = pyLoadGlobal(asl_evaluator_InputEndedError, "InputEndedError")
	asl_cli_format_source = pyLoadGlobal(asl_formatter_format_source, "format_source")
	asl_cli_Lexer = pyLoadGlobal(asl_lexer_Lexer, "Lexer")
	asl_cli_Parser = pyLoadGlobal(asl_parser_Parser, "Parser")
	asl_cli_TokenType = pyLoadGlobal(asl_tokens_TokenType, "TokenType")
	asl_cli__read_source = &pyFunc{name: "_read_source", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t1_bound := pyBind("_read_source", []string{"path"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t1_bound
		v_path := t1_bound[0]
		var v_stream any = pyUnbound
		_ = v_path
		_ = v_stream
		return pyRunFunc(func() {
			t2_mgr := pyCall(pyBuiltin("open"), []any{v_path}, pyKwargs("encoding", "utf-8-sig"))
			t3_entered := pyWithEnter(t2_mgr)
			_ = t3_entered
			v_stream = t3_entered
			func() {
				defer func() {
					t4_exc := recover()
					if t4_exc == nil {
						pyWithExit(t2_mgr, nil)
						return
					}
					if pyIsExc(t4_exc) && pyWithExit(t2_mgr, t4_exc) {
						return
					}
					if !pyIsExc(t4_exc) {
						pyWithExit(t2_mgr, nil)
					}
					panic(t4_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_stream, "stream"), "read"), nil, nil)})
			}()
		})
	}}
	asl_cli_run_source_file = &pyFunc{name: "run_source_file", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t5_bound := pyBind("run_source_file", []string{"path", "arguments"}, []any{nil}, []string{}, []any{}, args, kwargs)
		_ = t5_bound
		v_path := t5_bound[0]
		v_arguments := t5_bound[1]
		var v_program any = pyUnbound
		_ = v_arguments
		_ = v_path
		_ = v_program
		return pyRunFunc(func() {
			v_program = pyCall(pyLoadGlobal(asl_cli__load_source_file, "_load_source_file"), []any{v_path}, nil)
			_ = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Evaluator, "Evaluator"), nil, pyKwargs("source_path", v_path, "arguments", v_arguments)), "evaluate"), []any{pyLoadLocal(v_program, "program")}, nil)
		})
	}}
	asl_cli__load_source_file = &pyFunc{name: "_load_source_file", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t6_bound := pyBind("_load_source_file", []string{"path"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t6_bound
		v_path := t6_bound[0]
		_ = v_path
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Parser, "Parser"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Lexer, "Lexer"), []any{pyCall(pyLoadGlobal(asl_cli__read_source, "_read_source"), []any{v_path}, nil)}, nil), "tokenize"), nil, nil)}, nil), "parse"), nil, nil)})
		})
	}}
	asl_cli_check_source_file = &pyFunc{name: "check_source_file", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t7_bound := pyBind("check_source_file", []string{"path"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t7_bound
		v_path := t7_bound[0]
		_ = v_path
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Parser, "Parser"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Lexer, "Lexer"), []any{pyCall(pyLoadGlobal(asl_cli__read_source, "_read_source"), []any{v_path}, nil)}, nil), "tokenize"), nil, nil)}, nil), "parse"), nil, nil)
		})
	}}
	asl_cli__check_files = &pyFunc{name: "_check_files", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t8_bound := pyBind("_check_files", []string{"paths"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t8_bound
		v_paths := t8_bound[0]
		var v_error any = pyUnbound
		var v_failed any = pyUnbound
		var v_path any = pyUnbound
		_ = v_error
		_ = v_failed
		_ = v_path
		_ = v_paths
		return pyRunFunc(func() {
			v_failed = false
			t9_iter := pyIterate(v_paths)
			for {
				t11_item, t12_ok := t9_iter.next()
				if !t12_ok {
					break
				}
				v_path = t11_item
				t13_code := pyRunLoopBody(func() {
					t14_handled := false
					func() {
						defer func() {
							t15_exc := recover()
							if t15_exc == nil {
								return
							}
							if pyExcMatches(t15_exc, pyBuiltin("FileNotFoundError")) {
								t14_handled = true
								pyCurrentExc = append(pyCurrentExc, t15_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ファイルが見つかりません: ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								v_failed = true
								return
							}
							if pyExcMatches(t15_exc, pyBuiltin("IsADirectoryError")) {
								t14_handled = true
								pyCurrentExc = append(pyCurrentExc, t15_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ファイルを開けません（ディレクトリです）: ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								v_failed = true
								return
							}
							if pyExcMatches(t15_exc, pyBuiltin("UnicodeDecodeError")) {
								t14_handled = true
								pyCurrentExc = append(pyCurrentExc, t15_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ファイルの文字コードが UTF-8 ではありません: ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								v_failed = true
								return
							}
							if pyExcMatches(t15_exc, pyBuiltin("OSError")) {
								t14_handled = true
								pyCurrentExc = append(pyCurrentExc, t15_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t15_exc
								defer func() {
									v_error = pyUnbound
								}()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ファイルを開けません: ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								v_failed = true
								return
							}
							if pyExcMatches(t15_exc, pyBuiltin("SyntaxError")) {
								t14_handled = true
								pyCurrentExc = append(pyCurrentExc, t15_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t15_exc
								defer func() {
									v_error = pyUnbound
								}()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""), ": 構文エラー: ", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								v_failed = true
								return
							}
							if pyExcMatches(t15_exc, pyBuiltin("RecursionError")) {
								t14_handled = true
								pyCurrentExc = append(pyCurrentExc, t15_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""), ": 入れ子が深すぎます")}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								v_failed = true
								return
							}
							panic(t15_exc)
						}()
						_ = pyCall(pyLoadGlobal(asl_cli_check_source_file, "check_source_file"), []any{pyLoadLocal(v_path, "path")}, nil)
					}()
					if !t14_handled {
						_ = pyCall(pyBuiltin("print"), []any{pyFStr("✅ ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""))}, nil)
					}
				})
				if t13_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_failed, "failed")), func() any { return pyInt(1) }, func() any { return pyInt(0) })})
		})
	}}
	asl_cli__format_files = &pyFunc{name: "_format_files", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t16_bound := pyBind("_format_files", []string{"paths"}, []any{}, []string{"check", "write"}, []any{pyNoDefault, pyNoDefault}, args, kwargs)
		_ = t16_bound
		v_paths := t16_bound[0]
		v_check := t16_bound[1]
		v_write := t16_bound[2]
		var v_error any = pyUnbound
		var v_failed any = pyUnbound
		var v_formatted any = pyUnbound
		var v_path any = pyUnbound
		var v_source any = pyUnbound
		_ = v_check
		_ = v_error
		_ = v_failed
		_ = v_formatted
		_ = v_path
		_ = v_paths
		_ = v_source
		_ = v_write
		return pyRunFunc(func() {
			v_failed = false
			t17_iter := pyIterate(v_paths)
			for {
				t19_item, t20_ok := t17_iter.next()
				if !t20_ok {
					break
				}
				v_path = t19_item
				t21_code := pyRunLoopBody(func() {
					func() {
						defer func() {
							t23_exc := recover()
							if t23_exc == nil {
								return
							}
							if pyExcMatches(t23_exc, pyBuiltin("OSError")) {
								pyCurrentExc = append(pyCurrentExc, t23_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t23_exc
								defer func() {
									v_error = pyUnbound
								}()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ファイルを開けません: ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								v_failed = true
								panic(pyContinueSignal{})
							}
							panic(t23_exc)
						}()
						v_source = pyCall(pyLoadGlobal(asl_cli__read_source, "_read_source"), []any{pyLoadLocal(v_path, "path")}, nil)
					}()
					v_formatted = pyCall(pyLoadGlobal(asl_cli_format_source, "format_source"), []any{pyLoadLocal(v_source, "source")}, nil)
					if pyTruthy(v_check) {
						if pyTruthy((!pyEq(pyLoadLocal(v_formatted, "formatted"), pyLoadLocal(v_source, "source")))) {
							_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ 整形が必要です: ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
							v_failed = true
						} else {
							_ = pyCall(pyBuiltin("print"), []any{pyFStr("✅ ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""))}, nil)
						}
					} else {
						if pyTruthy(v_write) {
							if pyTruthy((!pyEq(pyLoadLocal(v_formatted, "formatted"), pyLoadLocal(v_source, "source")))) {
								_ = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Path, "Path"), []any{pyLoadLocal(v_path, "path")}, nil), "write_text"), []any{pyLoadLocal(v_formatted, "formatted")}, pyKwargs("encoding", "utf-8"))
							}
							_ = pyCall(pyBuiltin("print"), []any{pyFStr("✅ ", pyFStrValue(pyLoadLocal(v_path, "path"), 0, ""))}, nil)
						} else {
							_ = pyCall(pyBuiltin("print"), []any{pyLoadLocal(v_formatted, "formatted")}, pyKwargs("end", ""))
						}
					}
				})
				if t21_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyLoadLocal(v_failed, "failed")), func() any { return pyInt(1) }, func() any { return pyInt(0) })})
		})
	}}
	asl_cli__program_arguments = &pyFunc{name: "_program_arguments", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t24_bound := pyBind("_program_arguments", []string{"raw"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t24_bound
		v_raw := t24_bound[0]
		_ = v_raw
		return pyRunFunc(func() {
			if pyTruthy(pyAnd(v_raw, func() any { return pyEq(pySubscript(v_raw, pyInt(0)), "--") })) {
				panic(pyReturnSignal{value: pySubscript(v_raw, &pySlice{start: pyInt(1), stop: nil, step: nil})})
			}
			panic(pyReturnSignal{value: v_raw})
		})
	}}
	asl_cli__fail = &pyFunc{name: "_fail", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t25_bound := pyBind("_fail", []string{"message"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t25_bound
		v_message := t25_bound[0]
		_ = v_message
		return pyRunFunc(func() {
			_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ ", pyFStrValue(v_message, 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
			panic(pyReturnSignal{value: pyInt(1)})
		})
	}}
	asl_cli__CONTINUATION_TAILS = pyCall(pyBuiltin("frozenset"), []any{pySetLiteral(pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "ELSE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "PLUS"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "MINUS"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "STAR"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "SLASH"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "PERCENT"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "ASSIGN"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "EQ"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "NEQ"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "LT"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "LTE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "GT"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "GTE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "COMMA"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "COLON"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "SAY"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "ADD"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "IF"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "REPEAT"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "RECIPE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "SERVE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "ASK"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "TRY"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "RESCUE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "WHILE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "IMPORT"))}, nil)
	asl_cli__is_incomplete = &pyFunc{name: "_is_incomplete", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t26_bound := pyBind("_is_incomplete", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t26_bound
		v_source := t26_bound[0]
		var v_depth any = pyUnbound
		var v_error any = pyUnbound
		var v_meaningful any = pyUnbound
		var v_program any = pyUnbound
		var v_token any = pyUnbound
		var v_tokens any = pyUnbound
		_ = v_depth
		_ = v_error
		_ = v_meaningful
		_ = v_program
		_ = v_source
		_ = v_token
		_ = v_tokens
		return pyRunFunc(func() {
			func() {
				defer func() {
					t28_exc := recover()
					if t28_exc == nil {
						return
					}
					if pyExcMatches(t28_exc, pyBuiltin("SyntaxError")) {
						pyCurrentExc = append(pyCurrentExc, t28_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t28_exc
						defer func() {
							v_error = pyUnbound
						}()
						panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil), "endswith"), []any{"unterminated string"}, nil)})
					}
					panic(t28_exc)
				}()
				v_tokens = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Lexer, "Lexer"), []any{v_source}, nil), "tokenize"), nil, nil)
			}()
			if pyTruthy(pyAnd(pyCall(pyBuiltin("any"), []any{func() any {
				var v_token any = pyUnbound
				_ = v_token
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_tokens, "tokens"))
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
							v_token = t31_item
							return pyIs(pyAttr(pyLoadLocal(v_token, "token"), "type"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "TRY")), true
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
				return (!pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
					var v_token any = pyUnbound
					_ = v_token
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_tokens, "tokens"))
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
								v_token = t29_item
								return pyIs(pyAttr(pyLoadLocal(v_token, "token"), "type"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "RESCUE")), true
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
			})) {
				panic(pyReturnSignal{value: true})
			}
			v_depth = pyInt(0)
			t33_iter := pyIterate(pyLoadLocal(v_tokens, "tokens"))
			for {
				t35_item, t36_ok := t33_iter.next()
				if !t36_ok {
					break
				}
				v_token = t35_item
				t37_code := pyRunLoopBody(func() {
					if pyTruthy(pyContains(&pyTuple{items: []any{pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "LBRACE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "LPAREN"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "LBRACKET")}}, pyAttr(pyLoadLocal(v_token, "token"), "type"))) {
						v_depth = pyAugAssign("+", pyLoadLocal(v_depth, "depth"), pyInt(1))
					} else {
						if pyTruthy(pyContains(&pyTuple{items: []any{pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "RBRACE"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "RPAREN"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "RBRACKET")}}, pyAttr(pyLoadLocal(v_token, "token"), "type"))) {
							v_depth = pyAugAssign("-", pyLoadLocal(v_depth, "depth"), pyInt(1))
						}
					}
				})
				if t37_code == 1 {
					break
				}
			}
			if pyTruthy(pyCompareOp(">", pyLoadLocal(v_depth, "depth"), pyInt(0))) {
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_source, "endswith"), []any{"\n"}, nil)))) {
				func() {
					defer func() {
						t39_exc := recover()
						if t39_exc == nil {
							return
						}
						if pyExcMatches(t39_exc, pyBuiltin("SyntaxError")) {
							pyCurrentExc = append(pyCurrentExc, t39_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_program = &pyList{items: []any{}}
							return
						}
						panic(t39_exc)
					}()
					v_program = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Parser, "Parser"), []any{pyLoadLocal(v_tokens, "tokens")}, pyKwargs("expression_statements", true)), "parse"), nil, nil)
				}()
				if pyTruthy(pyAnd(pyLoadLocal(v_program, "program"), func() any {
					return pyAnd(pyCall(pyBuiltin("isinstance"), []any{pySubscript(pyLoadLocal(v_program, "program"), pyUnary("-", pyInt(1))), pyLoadGlobal(asl_cli_IfStatement, "IfStatement")}, nil), func() any {
						return pyIs(pyAttr(pySubscript(pyLoadLocal(v_program, "program"), pyUnary("-", pyInt(1))), "else_branch"), nil)
					})
				})) {
					panic(pyReturnSignal{value: true})
				}
			}
			v_meaningful = func() any {
				var v_token any = pyUnbound
				_ = v_token
				var items []any
				t40_iter := pyIterate(pyLoadLocal(v_tokens, "tokens"))
				for {
					t41_item, t42_ok := t40_iter.next()
					if !t42_ok {
						break
					}
					v_token = t41_item
					if pyTruthy((!pyIs(pyAttr(pyLoadLocal(v_token, "token"), "type"), pyAttr(pyLoadGlobal(asl_cli_TokenType, "TokenType"), "EOF")))) {
						items = append(items, pyLoadLocal(v_token, "token"))
					}
				}
				return &pyList{items: items}
			}()
			panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("bool"), []any{pyLoadLocal(v_meaningful, "meaningful")}, nil), func() any {
				return pyContains(pyLoadGlobal(asl_cli__CONTINUATION_TAILS, "_CONTINUATION_TAILS"), pyAttr(pySubscript(pyLoadLocal(v_meaningful, "meaningful"), pyUnary("-", pyInt(1))), "type"))
			})})
		})
	}}
	asl_cli_run_repl = &pyFunc{name: "run_repl", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t43_bound := pyBind("run_repl", []string{"input_fn", "arguments"}, []any{nil, nil}, []string{}, []any{}, args, kwargs)
		_ = t43_bound
		v_input_fn := t43_bound[0]
		v_arguments := t43_bound[1]
		var v_buffer any = pyUnbound
		var v_command any = pyUnbound
		var v_evaluator any = pyUnbound
		var v_execute any = pyUnbound
		var v_line any = pyUnbound
		var v_prompt any = pyUnbound
		var v_read_line any = pyUnbound
		var v_result any = pyUnbound
		var v_source any = pyUnbound
		_ = v_arguments
		_ = v_buffer
		_ = v_command
		_ = v_evaluator
		_ = v_execute
		_ = v_input_fn
		_ = v_line
		_ = v_prompt
		_ = v_read_line
		_ = v_result
		_ = v_source
		return pyRunFunc(func() {
			v_read_line = pyCond(pyTruthy(pyIs(v_input_fn, nil)), func() any { return pyBuiltin("input") }, func() any { return v_input_fn })
			v_evaluator = pyCall(pyLoadGlobal(asl_cli_Evaluator, "Evaluator"), nil, pyKwargs("input_fn", pyLoadLocal(v_read_line, "read_line"), "arguments", v_arguments))
			_ = pyCall(pyBuiltin("print"), []any{pyFStr("🍅 Aurora Sauce Language ", pyFStrValue(pyLoadGlobal(asl_cli___version__, "__version__"), 0, ""), " 対話モード")}, nil)
			_ = pyCall(pyBuiltin("print"), []any{"文を入力してください。:quit で終了、:help で使い方を表示します。"}, nil)
			v_execute = &pyFunc{name: "execute", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t44_bound := pyBind("execute", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t44_bound
				v_source := t44_bound[0]
				var v_error any = pyUnbound
				var v_program any = pyUnbound
				_ = v_error
				_ = v_program
				_ = v_source
				return pyRunFunc(func() {
					func() {
						defer func() {
							t46_exc := recover()
							if t46_exc == nil {
								return
							}
							if pyExcMatches(t46_exc, pyLoadGlobal(asl_cli_InputEndedError, "InputEndedError")) {
								pyCurrentExc = append(pyCurrentExc, t46_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t46_exc
								defer func() {
									v_error = pyUnbound
								}()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ 実行エラー: ", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								panic(pyReturnSignal{value: pyInt(0)})
							}
							if pyExcMatches(t46_exc, pyBuiltin("SyntaxError")) {
								pyCurrentExc = append(pyCurrentExc, t46_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t46_exc
								defer func() {
									v_error = pyUnbound
								}()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ 構文エラー: ", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								return
							}
							if pyExcMatches(t46_exc, pyBuiltin("RecursionError")) {
								pyCurrentExc = append(pyCurrentExc, t46_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{"❌ 入れ子が深すぎます"}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								return
							}
							if pyExcMatches(t46_exc, pyBuiltin("KeyboardInterrupt")) {
								pyCurrentExc = append(pyCurrentExc, t46_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{"\n❌ 中断しました"}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								return
							}
							if pyExcMatches(t46_exc, pyBuiltin("BrokenPipeError")) {
								pyCurrentExc = append(pyCurrentExc, t46_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								panic(pyReturnSignal{value: pyInt(1)})
							}
							if pyExcMatches(t46_exc, pyBuiltin("UnicodeDecodeError")) {
								pyCurrentExc = append(pyCurrentExc, t46_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{"❌ 入力の文字コードが UTF-8 ではありません"}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								panic(pyReturnSignal{value: pyInt(1)})
							}
							if pyExcMatches(t46_exc, pyBuiltin("RuntimeError")) {
								pyCurrentExc = append(pyCurrentExc, t46_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								v_error = t46_exc
								defer func() {
									v_error = pyUnbound
								}()
								_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ 実行エラー: ", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""))}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								return
							}
							panic(t46_exc)
						}()
						v_program = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Parser, "Parser"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Lexer, "Lexer"), []any{v_source}, nil), "tokenize"), nil, nil)}, pyKwargs("expression_statements", true)), "parse"), nil, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_evaluator, "evaluator"), "evaluate"), []any{pyLoadLocal(v_program, "program")}, nil)
					}()
					panic(pyReturnSignal{value: nil})
				})
			}}
			v_buffer = &pyList{items: []any{}}
			for pyTruthy(true) {
				t48_code := pyRunLoopBody(func() {
					v_prompt = pyCond(pyTruthy(pyLoadLocal(v_buffer, "buffer")), func() any { return "...> " }, func() any { return "asl> " })
					func() {
						defer func() {
							t50_exc := recover()
							if t50_exc == nil {
								return
							}
							if pyExcMatches(t50_exc, pyBuiltin("EOFError")) {
								pyCurrentExc = append(pyCurrentExc, t50_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), nil, nil)
								if pyTruthy(pyAnd(pyLoadLocal(v_buffer, "buffer"), func() any {
									return (!pyTruthy(pyCall(pyLoadGlobal(asl_cli__is_incomplete, "_is_incomplete"), []any{pyBinOp("+", pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_buffer, "buffer")}, nil), "\n")}, nil)))
								})) {
									v_result = pyCall(pyLoadLocal(v_execute, "execute"), []any{pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_buffer, "buffer")}, nil)}, nil)
									panic(pyReturnSignal{value: pyCond(pyTruthy(pyIs(pyLoadLocal(v_result, "result"), nil)), func() any { return pyInt(0) }, func() any { return pyLoadLocal(v_result, "result") })})
								}
								if pyTruthy(pyLoadLocal(v_buffer, "buffer")) {
									_ = pyCall(pyBuiltin("print"), []any{"❌ 入力が途中で終わりました（括弧や rescue / else が閉じていません）"}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
									panic(pyReturnSignal{value: pyInt(1)})
								}
								panic(pyReturnSignal{value: pyInt(0)})
							}
							if pyExcMatches(t50_exc, pyBuiltin("UnicodeDecodeError")) {
								pyCurrentExc = append(pyCurrentExc, t50_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), []any{"❌ 入力の文字コードが UTF-8 ではありません"}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
								panic(pyReturnSignal{value: pyInt(1)})
							}
							if pyExcMatches(t50_exc, pyBuiltin("BrokenPipeError")) {
								pyCurrentExc = append(pyCurrentExc, t50_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								panic(pyReturnSignal{value: pyInt(1)})
							}
							if pyExcMatches(t50_exc, pyBuiltin("KeyboardInterrupt")) {
								pyCurrentExc = append(pyCurrentExc, t50_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = pyCall(pyBuiltin("print"), nil, nil)
								if pyTruthy(pyLoadLocal(v_buffer, "buffer")) {
									v_buffer = &pyList{items: []any{}}
									panic(pyContinueSignal{})
								}
								panic(pyReturnSignal{value: pyInt(0)})
							}
							panic(t50_exc)
						}()
						v_line = pyCall(pyLoadLocal(v_read_line, "read_line"), []any{pyLoadLocal(v_prompt, "prompt")}, nil)
					}()
					if pyTruthy((!pyTruthy(pyLoadLocal(v_buffer, "buffer")))) {
						v_command = pyCall(pyAttr(pyLoadLocal(v_line, "line"), "strip"), nil, nil)
						if pyTruthy(pyEq(pyLoadLocal(v_command, "command"), ":quit")) {
							panic(pyReturnSignal{value: pyInt(0)})
						}
						if pyTruthy(pyEq(pyLoadLocal(v_command, "command"), ":help")) {
							_ = pyCall(pyBuiltin("print"), []any{"say \"こんにちは\"; のように文を入力すると実行されます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"式だけ（例: 1 + 2）でも値を表示します。';' は省略できます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"if / repeat / recipe / try / while は複数行で入力できます。else の無い if は空行で確定します。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"import \"recipes.asl\"; で別ファイルを取り込めます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"args() で起動時の引数をリストとして受け取れます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"env(\"名前\") で環境変数を文字列として読み取れます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"wait(秒数) で指定した秒数だけ待てます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"type_of(値) で型名、is_number(値) などで型を確かめられます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"push(リスト, 値) / pop(リスト) で末尾の追加と取り出し、even_index_entries / rotate_range_entries / count_values_between で辞書の組の抽出・回転・集計ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"floor / ceil / asin / acos / atan / atan2 / hypot / degrees / radians / log10 で数値の計算ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"today() / now() で今日と現在日時、add_days / add_hours / add_minutes / add_seconds / seconds_between / format_date で日時の加減と整形ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"read_file / write_file / append_file でファイルの読み書き、file_exists / folder_exists で存在確認、pattern_full_matches で正規表現の全体一致、symmetric_difference でリストの対称差、has_env で環境変数の有無が確かめられます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_text / is_boolean / is_list / is_dict / is_integer / is_decimal で型を確かめられます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"format(\"卵は{}個\", 3) のように文字列へ値を埋め込めます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"sort(list, \"desc\") で降順、sort_by(list, \"キー\") で辞書をキー順に並び替えられます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"unique(list) で重複を取り除き、union / intersection / difference でリスト同士を比べられます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"tally(list) で値ごとの件数、group_by(list, \"キー\") でキーごとのまとめ、count_by(list, \"キー\") でキーごとの件数を数えられます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pi() / e() で定数、sin(角度) / cos(角度) / tan(角度) で三角関数（角度はラジアン）、exp(数値) / log(数値) で指数・対数を計算できます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"repeat_text(\"-\", 3) で文字列の繰り返し、pad_left(\"7\", 3, \"0\") / pad_right / pad_center で埋め、split_lines(文字列) で行への分割ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"list_files(フォルダ) で一覧、make_folder(パス) でフォルダ作成、delete_file / rename_file / copy_file / file_size でファイル操作ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"read_lines(パス) / write_lines(パス, 行のリスト) で行単位の読み書き、append_line / append_lines で行の追記、join_path(フォルダ, 名前) / path_name / path_folder / path_extension / path_stem / is_absolute_path でパス操作ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"path_exists / path_kind で存在と種類、touch_file / ensure_folder / delete_folder で用意と削除、list_files_recursive / folder_size / file_modified で入れ子と大きさと更新日時、replace_extension / path_parts / normalize_path / relative_path でパスの付け替えと整えができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"path_ancestors / path_depth で親フォルダと深さ、path_extensions / strip_extensions で拡張子の分解と取り除き、is_relative_path / is_hidden_path / has_extension で判定、is_same_path / is_path_inside / common_path で比較、with_path_name / add_path_suffix で名前の整理ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"absolute_path / split_path / is_path_root でパスの絶対化と分解、with_path_folder / add_path_prefix で置き場所と名前の付け替え、list_folders / list_regular_files で種類別の一覧、is_empty_folder / is_empty_file / is_symlink_path / read_link で空とリンクの確認、newest_file / largest_file で新しい・大きいファイルの選択ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_valid_file_name / is_readable_path / is_writable_path で名前と読み書きの判定、ensure_extension / remove_extension / with_path_stem / expand_home_path で名前とパスの変換、current_folder / home_folder でフォルダの取得、list_files_with_extension / count_entries で拡張子別の一覧と件数、oldest_file / smallest_file で古い・小さいファイルの選択ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_executable_path / is_broken_symlink / is_same_entry で実行可否とリンクと同一実体の判定、sanitize_file_name / contract_home_path / lower_path_extension / upper_path_extension / unique_path で名前とパスの変換、list_hidden_entries / list_symlinks で隠しものとリンクの一覧、count_files / count_folders / extension_counts で種類別・拡張子別の件数が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_regular_file / is_regular_folder で通常のファイル・フォルダか、is_newer_file / is_larger_file で新しい・大きいファイルかの判定、has_same_extension / has_same_folder で拡張子と置き場所の一致、parent_path / insert_path_part / remove_path_part / replace_path_part で親フォルダと部分の編集、count_hidden_entries / count_symlinks / total_file_size で隠しものとリンクの件数と直下のファイルの大きさの合計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_older_file / is_smaller_file で古い・小さいファイルか、has_same_name / is_path_ancestor で名前の一致と祖先関係の判定、path_part / drop_first_path_part / drop_last_path_part / reverse_path_parts / take_path_parts で部分の取り出しと編集、list_empty_files / count_empty_files / average_file_size / extension_total_sizes で空ファイルと直下の大きさの集計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"has_same_stem / is_path_descendant で名前の芯の一致と子孫関係の判定、is_same_size_file / is_same_age_file で大きさと更新日時の一致の判定、take_last_path_parts / drop_path_parts / drop_last_path_parts / slice_path_parts で部分の抽出と取り除き、move_path_part / swap_path_parts で部分の移動と入れ替え、list_nonempty_files / count_nonempty_files / median_file_size で空でないファイルと直下の大きさの中央値が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_path_child / is_path_parent / is_same_path_depth で直下の子・直接の親・深さの一致の判定、first_path_part / last_path_part / center_path_parts で部分の抽出、duplicate_path_part / rotate_path_parts / sort_path_parts / unique_path_parts で部分の編集、list_larger_files / count_larger_files / extension_average_sizes で直下の大きさの集計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_half_path_parts / second_half_path_parts / even_index_path_parts / odd_index_path_parts で部分の抽出、remove_shortest_path_part / remove_longest_path_part / sort_range_path_parts / rotate_range_path_parts で部分の編集、path_parts_between_lengths / count_path_parts_between / count_distinct_path_parts / list_smaller_files / count_smaller_files で部分と直下の大きさの集計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_third_path_parts / middle_third_path_parts / last_third_path_parts で部分の抽出、drop_shortest_path_parts / drop_longest_path_parts / keep_shortest_path_parts / keep_longest_path_parts / reverse_sort_range_path_parts で部分の編集、adjacent_path_part_length_differences / count_path_parts_longer_than / count_path_parts_shorter_than / list_files_between_sizes / count_files_between_sizes で部分と直下の大きさの集計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_quarter_path_parts / second_quarter_path_parts / third_quarter_path_parts / fourth_quarter_path_parts で部分の抽出、count_path_parts_at_least_length / count_path_parts_at_most_length / path_parts_longer_than / path_parts_shorter_than / adjacent_path_part_length_maxima / adjacent_path_part_length_minima / adjacent_path_part_length_averages / list_files_at_least_size / count_files_at_least_size で部分と直下の大きさの集計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_fifth_path_parts / second_fifth_path_parts / third_fifth_path_parts / fourth_fifth_path_parts / fifth_fifth_path_parts で部分の抽出、path_parts_at_least_length / path_parts_at_most_length / path_parts_exactly_length / count_path_parts_exactly_length / adjacent_path_part_length_sums / list_files_at_most_size / count_files_at_most_size / list_files_exactly_size / count_files_exactly_size で部分と直下の大きさの集計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_sixth_path_parts / second_sixth_path_parts / third_sixth_path_parts / fourth_sixth_path_parts / fifth_sixth_path_parts / sixth_sixth_path_parts で部分の抽出、path_parts_not_exactly_length / count_path_parts_not_exactly_length / shortest_path_part_length / longest_path_part_length / adjacent_path_part_length_products / list_files_not_exactly_size / count_files_not_exactly_size で部分と直下の大きさの集計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"parse_csv(文字列) / to_csv(行のリスト) と、見出し行を使う parse_csv_records / to_csv_records で CSV を読み書きできます。区切り文字は 2 番目の引数で指定でき（\";\" や\"tab\"）、is_valid_csv(文字列) で検証、csv_header(文字列) で見出しが分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_valid_json(文字列) で JSON の検証、format_json(文字列) / to_json_pretty(値) で字下げした整形（幅は 0 から 8、省略時 2）、minify_json(文字列) で空白の圧縮、parse_json_lines(文字列) / to_json_lines(リスト) で 1 行 1 件のJSON Lines を読み書きできます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_valid_json_lines(文字列) で JSON Lines の検証、sort_json(文字列) / to_json_sorted(値) でキーを並び替えた JSON、json_keys(文字列) で辞書の JSON のキー、csv_shape(文字列) で CSV の行数と列数、csv_to_json(文字列) / json_to_csv(文字列) で JSON と CSV の変換、parse_query_string / to_query_string でクエリ文字列、parse_key_values / to_key_values でキーと値の行、parse_markdown_table / to_markdown_table で Markdown 表を読み書きできます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_valid_query_string / is_valid_key_values / is_valid_markdown_table / is_valid_ini で検証、parse_ini / to_ini で INI の読み書き、json_lines_to_json / json_to_json_lines で JSON Lines と JSON の変換、csv_to_markdown_table / markdown_table_to_csv で CSV と Markdown 表の変換、format_csv で CSV の整形、sort_csv(文字列, 列) で見出しの列による並び替え、json_depth(値) で入れ子の深さが分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"parse_toml / to_toml で TOML の読み書き、is_valid_toml で検証、ini_to_json / json_to_ini で INI と JSON の変換、key_values_to_json / json_to_key_values でキーと値の行と JSON の変換、format_ini / sort_ini / sort_key_values / format_query_string で整形と並び替え、csv_column(文字列, 列) で CSV の列の取り出し、markdown_table_shape で Markdown 表の形が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"toml_to_json / json_to_toml で TOML と JSON、query_string_to_json / json_to_query_string でクエリ文字列と JSON、markdown_table_to_json / json_to_markdown_table で Markdown 表と JSON の変換、format_toml / sort_toml / format_markdown_table / sort_markdown_table で整形と並び替え、markdown_table_column で列の取り出し、transpose_csv で CSV の転置、reverse_csv_rows で行の逆順ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"ini_to_toml / toml_to_ini で INI と TOML、query_string_to_key_values / key_values_to_query_string でクエリ文字列とキーと値の行の変換、format_key_values / format_json_lines / sort_json_lines で整形と並び替え、transpose_markdown_table / reverse_markdown_table_rows / reverse_csv_columns で表の転置と逆順、count_csv_rows / count_markdown_table_rows / ini_sections で集計ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"csv_to_json_lines / json_lines_to_csv で CSV と JSON Lines、markdown_table_to_json_lines / json_lines_to_markdown_table で Markdown 表と JSON Lines、ini_to_csv / csv_to_ini で INI と CSV の変換、reverse_json_lines / reverse_key_values / reverse_query_string で順序の逆転、count_json_lines / count_ini_keys / ini_key_counts / toml_keys で集計ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"key_values_to_csv / csv_to_key_values でキーと値の行と CSV、query_string_to_csv / csv_to_query_string でクエリ文字列と CSV、ini_to_json_lines / json_lines_to_ini で INI と JSON Lines の変換、json_lines_keys / markdown_table_header でキーと見出しの取り出し、count_csv_columns / count_markdown_table_columns / count_ini_sections / count_toml_keys / toml_sections で集計ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"key_values_to_json_lines / json_lines_to_key_values でキーと値の行と JSON Lines、query_string_to_json_lines / json_lines_to_query_string でクエリ文字列と JSON Lines、toml_to_csv / csv_to_toml で TOML と CSV の変換、query_string_keys / key_values_keys / toml_section_keys / json_lines_values でキーと値の取り出し、count_query_string_pairs / count_key_values / count_toml_sections で集計ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"ini_to_markdown_table / markdown_table_to_ini で INI と Markdown 表、toml_to_markdown_table / markdown_table_to_toml で TOML と Markdown 表、key_values_to_markdown_table / markdown_table_to_key_values でキーと値の行と Markdown 表、query_string_to_markdown_table / markdown_table_to_query_string でクエリ文字列と Markdown 表、toml_to_json_lines / json_lines_to_toml で TOML と JSON Lines の変換、ini_section_keys でキーの取り出し、toml_key_counts / count_toml_entries で集計ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"key_values_to_toml / toml_to_key_values でキーと値の行と平らな TOML、query_string_to_toml / toml_to_query_string でクエリ文字列と平らな TOML の変換、ini_section_values / toml_section_values / query_string_values / key_values_values で値の取り出し、first_third_json_lines / middle_third_json_lines / last_third_json_lines で JSON Lines の 3 等分、reverse_sort_range_json_lines で範囲の中だけの降順、adjacent_json_line_length_differences で隣り合う件の長さの差が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_matches(文字列, パターン) で正規表現の一致確認、pattern_find / pattern_find_all / pattern_groups で取り出し、pattern_replace で置換、pattern_split で分割ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_count で一致の数、pattern_find_last / pattern_position / pattern_last_position で最後の一致と位置、pattern_groups_all / pattern_named_groups でグループの全件と名前付き、pattern_replace_first / pattern_replace_times / pattern_remove で回数を限った置換と取り除き、pattern_split_limit で件数を限った分割、pattern_escape で文字そのものの形への変換、is_valid_pattern(パターン) で検証ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_starts_with / pattern_ends_with で先頭・末尾の一致、pattern_matches_empty で空の文字列への一致、pattern_find_from で位置を指定した取り出し、pattern_positions / pattern_spans で位置と範囲、pattern_named_groups_all で名前付きグループの全件、pattern_group でグループ 1 件、pattern_lines_matching で一致する行、pattern_split_keep で区切りを残す分割、pattern_replace_last で最後の一致、pattern_replace_group でグループだけ、pattern_mask で伏せ字への置換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_matches_at で位置を指定した一致、pattern_any_line_matches / pattern_all_lines_match で行ごとの判定、pattern_group_count / pattern_group_names でグループの個数と名前、pattern_before / pattern_after で一致の前後、pattern_group_all でグループの全件、pattern_find_nth で n 番目の一致、pattern_replace_nth で n 番目の置換、pattern_remove_first / pattern_remove_last で最初・最後の取り除き、pattern_wrap_matches で一致を囲む置換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_longest_match / pattern_shortest_match で最長・最短の一致、pattern_unique_matches で重複を除いた一致、pattern_match_lengths / pattern_total_match_length / pattern_match_ratio で長さの集計と割合、pattern_lines_without_matching で一致しない行、pattern_join_matches で一致のつなぎ、pattern_remove_nth で n 番目の取り除き、pattern_find_all_from / pattern_count_from で位置からの全件と件数、pattern_group_span でグループの範囲、pattern_has_group でグループの有無が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_take_matches / pattern_drop_matches で件数を限った抽出、pattern_matches_between で範囲の抽出、pattern_remove_between / pattern_replace_between で範囲の取り除きと置換、pattern_match_frequencies / pattern_most_common_match / pattern_least_common_match で出現回数の集計、pattern_count_lines_matching / pattern_count_lines_without_matching で行の件数、pattern_first_line_matching / pattern_last_line_matching で最初・最後の行、pattern_group_spans_all でグループの範囲の全件が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_has_at_least / pattern_has_at_most / pattern_has_exactly で件数の判定、pattern_sort_matches / pattern_reverse_matches で一致の並び替えと逆順、pattern_matches_min_length / pattern_matches_max_length で長さでの抽出、pattern_gaps / pattern_gap_lengths で一致の間の部分とその長さ、pattern_before_last / pattern_after_last で最後の一致の前後、pattern_named_group_all で名前付きグループの全件、pattern_remove_lines_matching で一致する行の取り除きができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_matches_are_unique / pattern_all_matches_same で一致の重複と同一の判定、pattern_longest_matches / pattern_shortest_matches で最長・最短の全件、pattern_matches_of_length / pattern_matches_containing / pattern_matches_starting_with / pattern_matches_ending_with で長さ・部分・接頭辞・接尾辞での抽出、pattern_mask_first / pattern_mask_last で最初・最後の一致のマスク、pattern_remove_lines_without_matching で一致しない行の取り除き、pattern_line_numbers_matching で一致する行番号、pattern_average_match_length で一致の長さの平均が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_has_empty_match / pattern_has_nonempty_match で空の部分への一致と空でない一致の判定、pattern_matches_not_containing / pattern_matches_not_starting_with / pattern_matches_not_ending_with で合わない一致の抽出、pattern_count_unique_matches で種類数、pattern_median_match_length で長さの中央値、pattern_first_match_length / pattern_last_match_length で最初・最後の長さ、pattern_line_numbers_without_matching で一致しない行番号、pattern_mask_nth でn 番目の一致のマスク、pattern_wrap_first_match / pattern_wrap_last_match で最初・最後の一致の囲みができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_center_matches / pattern_every_nth_match / pattern_matches_length_between / pattern_nth_from_end_match で中央・n 個おき・長さの範囲・後ろからの抽出、pattern_reverse_each_match / pattern_sort_matches_by_length で一致ごとの反転と長さ順の並び替え、pattern_wrap_nth_match / pattern_mask_between で n 番目の囲みと範囲のマスク、pattern_count_empty_matches / pattern_count_nonempty_matches で空・空でない一致の件数、pattern_max_match_length / pattern_min_match_length で長さの最大・最小、pattern_total_gap_length で間の部分の長さの合計が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_first_half_matches / pattern_second_half_matches / pattern_even_index_matches / pattern_odd_index_matches / pattern_matches_longer_than / pattern_matches_shorter_than で前半・後半・偶数位置・奇数位置・長さより長い／短い一致の抽出、pattern_upper_each_match / pattern_lower_each_match で一致ごとの大文字化・小文字化、pattern_sort_matches_by_length_desc で長さの降順の並び替え、pattern_match_length_range で長さの幅、pattern_longest_gap_length / pattern_shortest_gap_length / pattern_average_gap_length で間の部分の長さの最大・最小・平均が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pattern_first_third_matches / pattern_middle_third_matches / pattern_last_third_matches で一致の 3 等分、pattern_drop_shortest_matches / pattern_drop_longest_matches / pattern_keep_shortest_matches / pattern_keep_longest_matches で短い・長い一致の取り除きと保持、pattern_adjacent_match_length_differences で隣り合う一致の長さの差、pattern_reverse_sort_range_matches で範囲の中だけの降順、pattern_count_matches_longer_than / pattern_count_matches_shorter_than で境界より長い・短い一致の件数、pattern_gap_length_range / pattern_median_gap_length で間の部分の長さの幅と中央値が分かります。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hash_sha256(文字列) / hash_sha512(文字列) でハッシュ、encode_base64 / decode_base64、encode_hex / decode_hex、encode_url / decode_url で符号化と復号ができます。hash_sha384、checksum_crc32 / checksum_adler32、is_valid_base64 / is_valid_hex / is_valid_url_encoded で検証、encode_base64_url / decode_base64_url、base64_to_hex / hex_to_base64、encode_html / decode_html で変換、hash_matches(文字列, ハッシュ値) で比較ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hash_sha224 / hash_sha3_256 / hash_sha3_512 で別の方式のハッシュ、is_valid_base64_url / is_valid_base32 で検証、encode_base32 / decode_base32、base64_to_base64_url / base64_url_to_base64 / hex_to_base64_url / base64_url_to_hex で形の変換、encode_url_plus / decode_url_plus で空白を + にする URL 符号化、checksum_matches(文字列, 数[, 種類]) でチェックサムの比較、hash_matches の 3 つ目の引数で方式の指定ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hash_sha3_224 / hash_sha3_384 / hash_blake2s / hash_blake2b で別の方式のハッシュ、encode_base85 / decode_base85 / is_valid_base85 で Base85、encode_base32_hex / decode_base32_hex / is_valid_base32_hex で Base32hex、base32_to_hex / hex_to_base32 で形の変換、is_valid_hash(ハッシュ値[, 方式]) でハッシュ値の形の検証ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hash_sha512_224 / hash_sha512_256 で切り詰めた SHA-512 のハッシュ、encode_ascii85 / decode_ascii85 / is_valid_ascii85 で Ascii85、base32_hex_to_hex / hex_to_base32_hex / base85_to_hex / hex_to_base85 で形の変換、encode_quoted_printable / decode_quoted_printable でメール向けの符号化、hmac_sha256(文字列, 鍵) / hmac_sha512(文字列, 鍵) で鍵付きのハッシュができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hmac_sha224 / hmac_sha384 / hmac_sha3_256 / hmac_sha3_512 で別の方式の鍵付きハッシュ、hmac_matches(文字列, 鍵, 値[, 方式]) で照合、ascii85_to_hex / hex_to_ascii85 / quoted_printable_to_hex / hex_to_quoted_printable で形の変換、is_valid_quoted_printable で検証、encode_punycode / decode_punycode / is_valid_punycode で Punycode との往復と検証ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hmac_sha3_224 / hmac_sha3_384 / hmac_sha512_224 / hmac_sha512_256 で別の方式の鍵付きハッシュ、encode_base58 / decode_base58 / is_valid_base58 で Base58、encode_z85 / decode_z85 / is_valid_z85 で Z85、base58_to_hex / hex_to_base58 / z85_to_hex / hex_to_z85 で形の変換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hash_shake128(文字列[, バイト数]) / hash_shake256(文字列[, バイト数]) で長さを指定できるハッシュ、hmac_blake2s / hmac_blake2b で BLAKE2 の鍵付きハッシュ、encode_base45 / decode_base45 / is_valid_base45 で Base45、encode_base62 / decode_base62 / is_valid_base62 で Base62、base45_to_hex / hex_to_base45 / base62_to_hex / hex_to_base62 で形の変換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"checksum_fnv1a_32 / checksum_fnv1a_64 / checksum_djb2 で別のチェックサム、encode_base32_crockford / decode_base32_crockford / is_valid_base32_crockford で Crockford Base32、encode_base36 / decode_base36 / is_valid_base36 で Base36、base32_crockford_to_hex / hex_to_base32_crockford / base36_to_hex / hex_to_base36 で形の変換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hash_md5 / hash_sha1 で古い方式のハッシュ（改ざん防止には使えない）、checksum_fnv1_32 / checksum_fnv1_64 / checksum_sdbm で別のチェックサム、encode_base91 / decode_base91 / is_valid_base91 で Base91、encode_uu / decode_uu / is_valid_uu で uuencode、base91_to_hex / hex_to_base91 で形の変換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"hmac_md5 / hmac_sha1 で古い方式の鍵付きハッシュ（改ざん防止には使えない）、checksum_jenkins_32 / checksum_bkdr / checksum_crc32c で別のチェックサム、encode_xx / decode_xx / is_valid_xx で xxencode、encode_utf7 / decode_utf7 / is_valid_utf7 で UTF-7、xx_to_hex / hex_to_xx で形の変換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"checksum_elf / checksum_ap / checksum_js で別のチェックサム、uu_to_hex / hex_to_uu で形の変換、encode_caesar / decode_caesar でシーザー暗号、encode_atbash / decode_atbash でアトバシュ暗号、encode_morse / decode_morse / is_valid_morse でモールス信号、checksum_luhn で数字の並びの確認ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"random_decimal() で 0 以上 1 未満の小数、random_decimal_between(下限, 上限) で範囲の小数、random_choice(list) で 1 つ選択、random_sample(list, 個数) で重複なしの抽出、random_shuffle(list) で並び替え、weighted_choice(list, 重み) で重み付きの抽選、random_choices(list, 個数) で復元抽出、random_chance(確率) で確率判定、random_normal(平均, 標準偏差) / random_triangular(下限, 上限[, 最頻値]) / random_exponential(平均) / random_poisson(平均) / random_binomial(回数, 確率) / random_geometric(確率) で分布、roll_dice(個数, 面数) でサイコロ、random_lottery(個数, 最大値) で宝くじ式の抽選、random_walk(歩数) でランダムウォーク、weighted_choices(list, 重み, 個数) で重み付きの復元抽出、weighted_sample(list, 重み, 個数) で重み付きの重複なし抽出、random_partition(list, グループ数) でグループ分け、random_derangement(list) で元の位置に残らない並び替え、random_order(個数) で位置の順列、random_lognormal(平均, 標準偏差) / random_beta(α, β) / random_gamma(形, 尺度) / random_weibull(形, 尺度) / random_cauchy(位置, 尺度) / random_laplace(位置, 尺度) / random_negative_binomial(成功回数, 確率) / random_hypergeometric(全体, 当たり, 引く個数) で分布ができます。random_student_t(自由度) / random_chi_squared(自由度) / random_f_distribution(自由度, 自由度) / random_pareto(形, 尺度) / random_rayleigh(尺度) / random_gumbel(位置, 尺度) / random_logistic(位置, 尺度) で分布、random_multinomial(回数, 確率) で候補ごとの回数、random_dirichlet(α) で合計が 1 の割合、weighted_order(list, 重み) で重み付きの順列、random_pairs(list) で 2 つずつの組、random_rotation(list) で開始位置の回転、random_interleave(list, list) で順序を保った混ぜ合わせができます。random_beta_prime(α, β) / random_burr(形, 指数) / random_frechet(形, 尺度) / random_gompertz(形, 尺度) / random_power(形) / random_von_mises(平均の角度, 集中度) / random_inverse_gaussian(平均, 形) で分布、random_bernoulli(確率) で成功 1・失敗 0、random_rademacher() で -1 / 1、random_subset(list[, 確率]) で各要素を残すか決めた部分集合、random_cut(list) で前後への切り分け、random_adjacent_swap(list) で隣り合う1 組の入れ替え、random_reverse_segment(list) で連続した部分の逆順ができます。random_half_normal(尺度) / random_half_cauchy(尺度) / random_maxwell(尺度) / random_nakagami(形, 尺度) / random_rice(ずれ, 尺度) / random_levy(位置, 尺度) で分布、random_log_series(確率) / random_zipf(指数) で 1 以上の整数、random_swap(list) で 2 か所の入れ替え、random_move(list) で 1 つの要素の移動、random_insert(list, 値) で差し込み、random_remove(list) で 1 つの取り除き、random_groups(list, グループ数) で個数のそろわないグループ分けができます。random_kumaraswamy(α, β) / random_arcsine(下限, 上限) / random_wigner_semicircle(半径) / random_truncated_normal(平均, 標準偏差, 下限, 上限) で分布、random_yule_simon(形) / random_borel(平均) で 1 以上の整数、random_beta_binomial(回数, α, β) / random_zero_inflated_poisson(確率, 平均) で回数、random_window(list, 大きさ) で連続した部分、random_chunks(list, 個数) で順序を保った切り分け、random_replace(list, 値) で1 つの置き換え、random_duplicate(list) で1 つの複製、random_shuffle_segment(list) で連続した部分の並び替えができます。random_erlang(形, 尺度) / random_inverse_gamma(形, 尺度) / random_lomax(形, 尺度) / random_hypsecant(位置, 尺度) / random_half_logistic(尺度) / random_reciprocal(下限, 上限) で分布、random_skellam(平均, 平均) で差の整数、random_sibuya(θ) で 1 以上の整数、random_prefix(list) / random_suffix(list) で先頭・末尾からの抽出、random_extract(list, 個数) で取り出した分と残りの組、random_remove_many(list, 個数) で取り除いた残り、random_rotate_segment(list) で連続した部分の回転ができます。random_chi(自由度) / random_log_logistic(形, 尺度) / random_birnbaum_saunders(形, 尺度) / random_raised_cosine(位置, 尺度) / random_continuous_bernoulli(確率) / random_irwin_hall(個数) / random_bates(個数) で分布、random_poisson_binomial(確率のリスト) で成功した回数、random_segment(list) で連続した部分、random_drop_segment(list) で連続した部分を取り除いた残り、random_stride(list) で間隔ごとの取り出し、random_reverse_prefix(list) / random_reverse_suffix(list) で先頭・末尾の逆順ができます。random_exponential_power(形, 尺度) / random_moyal(位置, 尺度) / random_asymmetric_laplace(位置, 尺度, 偏り) / random_hermite(平均, 平均) / random_polya_aeppli(平均, 確率) / random_neyman_type_a(平均, 内側の平均) / random_discrete_uniform(下限, 上限) / random_truncated_exponential(率, 下限, 上限) で分布、random_shuffle_prefix(list) / random_shuffle_suffix(list) で先頭・末尾の並び替え、random_rotate_prefix(list) / random_rotate_suffix(list) で先頭・末尾の回転、random_interleave_halves(list) で前半と後半の交互の混ぜ合わせができます。random_lindley(率) / random_pert(下限, 最頻値, 上限) / random_trapezoidal(下限, 左の最頻値, 右の最頻値, 上限) / random_benford() / random_discrete_weibull(残る割合, 形) / random_discrete_laplace(確率) / random_folded_normal(平均, 標準偏差) / random_truncated_laplace(位置, 尺度, 下限, 上限) で分布、random_shuffle_even(list) / random_shuffle_odd(list) で偶数・奇数位置の並び替え、random_shuffle_pairs(list) で組ごとの入れ替え、random_permute_blocks(list, 大きさ) で塊同士の並び替え、random_tournament(list) で勝ち残りが選べます。seed(42) や seed(\"言葉\") で種を固定できます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"random_circular_uniform() で円周上の角度、random_beta_geometric(α, β) / random_exponential_logarithmic(確率, 率) / random_galton_watson(平均, 世代数) / random_compound_poisson(平均, 金額の平均) / random_rounded_normal(平均, 標準偏差) / random_delaporte(ポアソン平均, 成功回数, 確率) / random_zero_inflated_negative_binomial(0 の確率, 成功回数, 確率) で分布、random_shuffle_blocks / random_reverse_blocks / random_rotate_blocks(list, 大きさ) で塊の中だけの並び替え、random_shuffle_triples(list) で 3 つずつの組の中だけの並び替え、random_knockout(list) で勝ち抜きの優勝が選べます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"merge_dicts(a, b) で辞書の結合、get_or(dict, \"キー\", 既定値) で既定値付きの取り出し、pick / omit でキーの絞り込み、entries / from_entries で組のリストとの変換ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first(list) / last(list) で先頭と末尾、take / drop で切り取り、flatten(list) で1 段の平ら化、chunk(list, 大きさ) で分割、zip_lists(a, b) で対応付け、pluck(list, \"キー\") で辞書リストから値を集められます。元の値は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"add_weeks / add_months / add_years(日付, 数) で週・月・年の加減、months_between / years_between(開始, 終了) で月・年の差、weekday_number / is_weekend / is_leap_year / days_in_month / start_of_month / end_of_monthで暦の確認ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"weekday_short / is_weekday / date_text(日付) で曜日の短縮・平日・日本語表記、day_of_year / week_of_year / quarter(日付) で年内の位置、start_of_week / end_of_week / start_of_year / end_of_year(日付) で週・年の初めと終わり、minutes_between / hours_between / weeks_between(開始, 終了) で期間の長さ、duration_text(秒数) で期間の日本語表記、add_business_days(日付, 数) / business_days_between(開始, 終了) で土日を除く営業日の加減ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"starts_with / ends_with(文字列, 部分) で先頭・末尾の確認、count_text / find_text(文字列, 部分) で出現回数と位置、take_text / drop_text(文字列, 文字数) で先頭からの切り取り、split_words(文字列) で単語への分割、wrap_text(文字列, 幅) で折り返しができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"median(list) で中央値、mode / modes(list) で最頻値、variance / standard_deviation(list) で分散と標準偏差（sample_ の付く方は標本）、quartiles(list) で四分位数、percentile(list, 百分位) で百分位数、minimum / maximum(list) で最小と最大が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"value_range / interquartile_range(list) で範囲と四分位範囲、mean_absolute_deviation / median_absolute_deviation(list) で絶対偏差、coefficient_of_variation(list) で変動係数、geometric_mean / harmonic_mean / root_mean_square(list) で幾何・調和・二乗平均、trimmed_mean(list, 割合) で刈り込み平均、deciles(list) で十分位数、covariance / sample_covariance / correlation(list, list) で共分散と相関が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"skewness / excess_kurtosis(list) で歪度と超過尖度、midrange / midhinge / trimean(list) で中点系の代表値、quintiles(list) で五分位数、ranks(list) で順位、percentile_rank(list, 値) で百分位順位、z_scores(list) で標準化、winsorized_mean(list, 割合) でウィンザー化平均、weighted_mean(list, 重み) で重み付き平均、histogram_counts(list, 区間数) で区間ごとの個数、iqr_outliers(list) で四分位範囲による外れ値が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"moving_average(list, 窓の大きさ) で移動平均、exponential_moving_average(list, 重み) で指数移動平均、linear_slope / linear_intercept(list, list) で回帰直線の傾きと切片、r_squared(list, list) で当てはまりの割合、spearman_correlation(list, list) で順位相関、gini_coefficient(list) で分布の偏り、shannon_entropy(list) で散らばり、standard_error(list) で標準誤差、pooled_standard_deviation(list, list) でまとめた標準偏差、cohens_d(list, list) で平均の差の効果量、dense_ranks / competition_ranks(list) で同点の順位が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"cumulative_average(list) で累積平均、five_number_summary(list) で五数要約、quartile_deviation(list) で四分位偏差、bowley_skewness / median_skewness(list) で歪み、herfindahl_index / simpson_diversity(list) で集中度と多様さ、top_share(list, 個数) で上位の割合、kendall_tau(list, list) で順位相関、mann_whitney_u / cliffs_delta(list, list) で2 つの集まりの大小、hedges_g(list, list) で補正した効果量、linear_predict(list, list, 値) で回帰直線による予測が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"cumulative_product / cumulative_maximum / cumulative_minimum(list) で累積の積・最大・最小、successive_differences(list) で隣り合う値の差、bottom_share(list, 個数) で下位の割合、relative_frequencies(list) で値ごとの割合、dot_product(list, list) で内積、euclidean_distance / manhattan_distance(list, list) で距離、cosine_similarity(list, list) で向きの近さ、weighted_variance / weighted_standard_deviation(list, 重み) で重み付き分散と標準偏差、glass_delta(list, list) で対照群の標準偏差で割る効果量が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"rolling_sum / rolling_minimum / rolling_maximum / rolling_median(list, 窓の大きさ) で移動集計、quantiles(list, 分ける数) で等分する境目、min_max_normalize(list) で最小 0・最大 1 の正規化、robust_z_scores(list) で外れ値に強い標準化、quartile_coefficient_of_dispersion(list) で四分位数の散らばり、mean_difference(list) で組ごとの差の平均、weighted_median(list, 重み) で重み付き中央値、chebyshev_distance / minkowski_distance(list, list[, 指数]) で距離、theil_sen_slope(list, list) で外れ値に強い傾き、gamma_correlation(list, list) で同点を数えない順位相関が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"power_mean(list, 指数) でべき平均、contraharmonic_mean(list) で二乗和を合計で割る平均、interquartile_mean / olympic_mean(list) で両端を取り除いた平均、octiles(list) で八分位数、interdecile_range(list) で中央 80% の幅、kelly_skewness / moors_kurtosis(list) で百分位数の歪みと尖り、cumulative_frequencies(list) で値ごとの累積割合、lorenz_curve(list) で偏りの曲線、kolmogorov_smirnov_statistic / wasserstein_distance(list, list) で分布の距離、common_language_effect_size(list, list) で大小の割合が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"frequency_table(list) で値ごとの個数、mode_count(list) で最頻値の個数、percentage_below / percentage_above(list, 境界) で境界より小さい・大きい割合、percentage_between(list, 下限, 上限) で範囲に入る割合、trimmed_values / winsorized_values(list, 割合) で両端を取り除いた・寄せた値、rolling_variance / rolling_standard_deviation / rolling_range(list, 窓の大きさ) で移動するばらつき、cumulative_variance / cumulative_standard_deviation(list) で累積のばらつき、hoover_index(list) で均等にするために移す割合が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"atkinson_index(list, 不平等回避度) / theil_index(list) / palma_ratio(list) で不平等、percentile_ratio(list, 高い側, 低い側) で百分位数の比、relative_mean_deviation / index_of_dispersion(list) で相対的なばらつき、pearson_mode_skewness(list) で平均と最頻値の差による歪み、hodges_lehmann_estimator / shorth_mean(list) で外れ値に強い代表値、autocorrelation(list, ずらす数) / durbin_watson_statistic(list) で並びの関係、weighted_moving_average(list, 窓の大きさ) で新しい値ほど重い移動平均、cumulative_median(list) で累積中央値が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"interpercentile_range(list, 高い側, 低い側) で百分位数の差、decile_ratio / quartile_ratio(list) で十分位数・四分位数の比、coefficient_of_quartile_variation / coefficient_of_range_variation(list) で相対的な散らばり、trimmed_variance / winsorized_variance / trimmed_standard_deviation(list, 割合) で両端を除いた・寄せたばらつき、qn_scale_estimator / sn_scale_estimator(list) で外れ値に強い尺度、normalized_entropy(list) / renyi_entropy(list, 次数) / effective_number_of_species(list) で割合の散らばりが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"winsorized_standard_deviation / trimmed_sample_variance / trimmed_sample_standard_deviation / winsorized_sample_variance / winsorized_sample_standard_deviation(list, 割合) で両端を除いた・寄せた標本のばらつき、normalized_median_absolute_deviation / shamos_scale_estimator / biweight_location / biweight_midvariance(list) で外れ値に強い尺度と代表値、tsallis_entropy / hill_number(list, 次数) / inverse_simpson_index / berger_parker_index(list) で割合の散らばりが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"divide_trunc(a, b) で 0 の側へ切り捨てる除算、sign(数値) で符号、clamp(値, 下限, 上限) で範囲への収め、between(値, 下限, 上限) で範囲の確認、lerp(開始, 終了, 割合) で線形補間、inverse_lerp / map_range で割合と範囲の変換、gcd / lcm(a, b) で最大公約数と最小公倍数、is_even / is_odd(整数) で偶奇、round_to(数値, 桁数) で桁数を指定した丸めができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"factorial(整数) で階乗、is_prime(整数) で素数判定、divisors(整数) で約数、prime_factors(整数) で素因数、digit_sum / digit_count(整数) で各桁の和と桁数、is_multiple_of(a, b) で倍数判定、is_coprime(a, b) で互いに素かの判定、percent_of(全体, 部分) で割合、percent_change(もと, あと) で変化率、increase_by_percent / decrease_by_percent(値, 割合) で割合だけ増減ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_perfect_square / is_perfect_cube(整数) で平方数・立方数の判定、integer_sqrt(整数) で平方根の切り捨て、next_prime / prev_prime(整数) で次・前の素数、prime_count(整数) で素数の個数、to_base(整数, 進数) / from_base(文字列, 進数) で進数の変換、digits_of(整数[, 進数]) / from_digits(list[, 進数]) で桁のリストとの往復、simplify_fraction(分子, 分母) で分数の約分、percent_to_fraction(割合) で割合から分数への変換、compound_percent(値, 割合, 回数) で割合の増減を繰り返した値が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_triangular_number / triangular_number(整数) で三角数の判定と計算、combinations / permutations(全体, 選ぶ個数) で組み合わせと順列、totient(整数) で互いに素な数の個数、divisor_count / divisor_sum(整数) で約数の個数と合計、is_perfect_number(整数) で完全数の判定、digital_root / reverse_digits(整数) で桁の和の繰り返しと桁の逆転、is_palindrome_number(整数) で回文数の判定、fraction_to_percent(分子, 分母) で分数から割合への変換、percent_difference(a, b) で2 つの値の割合の差が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_abundant_number / is_deficient_number(整数) で過剰数・不足数の判定、aliquot_sum(整数) で自分を除く約数の合計、mobius_function / liouville_function(整数) で素因数の個数から決まる-1 / 0 / 1、integer_log2(整数) で 2 の何乗まで収まるか、bit_count / bit_length(整数) で 2 進数の1 の個数と桁数、trailing_zeros(整数) で末尾に並ぶ 0 の個数、one_bit_ratio(整数) で 1 の割合、percent_point_change(もと, あと) で割合のポイントの差、percent_to_ratio(割合) で割合から比への変換、remaining_percent(使った分, 全体) で残りの割合が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_fibonacci_number / is_harshad_number / is_armstrong_number / is_squarefree(整数) でフィボナッチ数・ハーシャッド数・アームストロング数・平方因子を持たない数の判定、fibonacci_number / catalan_number / double_factorial / primorial / partition_count(整数) で数列の値、ratio_to_percent(比) で比から割合への変換、percent_of_percent(割合, 割合) で割合の割合、add_fractions / multiply_fractions(分子, 分母, 分子, 分母) で分数の和と積が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_pentagonal_number / is_hexagonal_number / is_pronic_number(整数) で五角数・六角数・連続する 2 整数の積の判定、pentagonal_number / hexagonal_number / lucas_number / bell_number / derangement_count(整数) で数列の値、subtract_fractions / divide_fractions / compare_fractions(分子, 分母, 分子, 分母) で分数の差と商と比較、percent_to_per_mille(割合) / per_mille_to_percent(パーミル) で割合とパーミルの変換が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_heptagonal_number / is_octagonal_number / is_sphenic_number(整数) で七角数・八角数・異なる 3 つの素数の積の判定、heptagonal_number / octagonal_number / tetrahedral_number / lazy_caterer_number / cake_number(整数) で数列の値、percent_to_basis_points(割合) / basis_points_to_percent(ベーシスポイント) で割合とベーシスポイントの変換、ratio_to_per_mille(比) / per_mille_to_ratio(パーミル) で比とパーミルの変換、per_mille_to_fraction(パーミル) でパーミルを分数へ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_nonagonal_number / is_decagonal_number / is_semiprime_number(整数) で九角数・十角数・素数 2 つの積の判定、nonagonal_number / decagonal_number / square_pyramidal_number / jacobsthal_number / pell_number(整数) で数列の値、ratio_to_basis_points(比) / basis_points_to_ratio(ベーシスポイント) で比とベーシスポイントの変換、basis_points_to_fraction(ベーシスポイント) でベーシスポイントを分数へ、fraction_to_per_mille(分子, 分母) / fraction_to_basis_points(分子, 分母) で分数をパーミルやベーシスポイントへ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_hendecagonal_number / is_dodecagonal_number / is_practical_number(整数) で十一角数・十二角数・実用数の判定、hendecagonal_number / dodecagonal_number / pentagonal_pyramidal_number / jacobsthal_lucas_number / pell_lucas_number(整数) で数列の値、ratio_to_parts_per_million(比) / parts_per_million_to_ratio(ppm) で比とppm の変換、percent_to_parts_per_million(割合) / parts_per_million_to_percent(ppm) で割合とppm の変換、fraction_to_parts_per_million(分子, 分母) で分数を ppm へ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_tridecagonal_number / is_tetradecagonal_number / is_smith_number(整数) で十三角数・十四角数・スミス数の判定、tridecagonal_number / tetradecagonal_number / hexagonal_pyramidal_number / tribonacci_number / padovan_number(整数) で数列の値、ratio_to_parts_per_billion(比) / parts_per_billion_to_ratio(ppb) で比とppb の変換、percent_to_parts_per_billion(割合) / parts_per_billion_to_percent(ppb) で割合とppb の変換、fraction_to_parts_per_billion(分子, 分母) で分数を ppb へ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_pentadecagonal_number / is_hexadecagonal_number / is_happy_number(整数) で十五角数・十六角数・ハッピー数の判定、pentadecagonal_number / hexadecagonal_number / heptagonal_pyramidal_number / perrin_number / motzkin_number(整数) で数列の値、ratio_to_parts_per_trillion(比) / parts_per_trillion_to_ratio(ppt) で比とppt の変換、percent_to_parts_per_trillion(割合) / parts_per_trillion_to_percent(ppt) で割合とppt の変換、fraction_to_parts_per_trillion(分子, 分母) で分数を ppt へ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_heptadecagonal_number / is_octadecagonal_number / is_composite_number(整数) で十七角数・十八角数・合成数の判定、heptadecagonal_number / octadecagonal_number / octagonal_pyramidal_number / narayana_number / recaman_number(整数) で数列の値、ratio_to_parts_per_quadrillion(比) / parts_per_quadrillion_to_ratio(ppq) で比とppq の変換、percent_to_parts_per_quadrillion(割合) / parts_per_quadrillion_to_percent(ppq) で割合とppq の変換、fraction_to_parts_per_quadrillion(分子, 分母) で分数を ppq へ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_nonadecagonal_number / is_icosagonal_number / is_powerful_number(整数) で十九角数・二十角数・冪力数の判定、nonadecagonal_number / icosagonal_number / nonagonal_pyramidal_number / hofstadter_q_number / integer_partition_number(整数) で数列の値、ratio_to_parts_per_quintillion(比) / parts_per_quintillion_to_ratio(値) で比とparts per quintillion の変換、percent_to_parts_per_quintillion(割合) / parts_per_quintillion_to_percent(値) で割合とparts per quintillion の変換、fraction_to_parts_per_quintillion(分子, 分母) で分数を parts per quintillion へ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_henicosagonal_number / is_docosagonal_number / is_kaprekar_number(整数) で二十一角数・二十二角数・カプレカ数の判定、henicosagonal_number / docosagonal_number / decagonal_pyramidal_number / derangement_number / euler_up_down_number(整数) で数列の値、ratio_to_parts_per_sextillion(比) / parts_per_sextillion_to_ratio(値) で比とparts per sextillion の変換、percent_to_parts_per_sextillion(割合) / parts_per_sextillion_to_percent(値) で割合とparts per sextillion の変換、fraction_to_parts_per_sextillion(分子, 分母) で分数を parts per sextillion へ直すことが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"range_list(開始, 終了) で両端を含む整数のリスト、rotate(list, 個数) で回転、insert_at / remove_at / replace_at / swap_at で位置を指定した挿入・削除・置換・交換、remove_value / replace_value / count_value / last_index_of で値による操作、slice_list で部分リスト、repeat_value(値, 個数) で値の繰り返しができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"map_list(list, \"number\") で要素の変換、filter_list_type(list, \"数値\") で型による絞り込み、partition_value / split_at で分割、windows(list, 大きさ) で窓、concat_lists / interleave で結合、transpose / unzip_lists で転置と対応付けの逆向き、enumerate_list で番号付け、cumulative_sum / differences で累積和と隣との差ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"dedupe_adjacent(list) で隣り合う重複の圧縮、runs_of(list) で同じ値の連続の数え上げ、split_by_value(list, 値) で値での分割、indices_of(list, 値) で位置の検索、starts_with_list / ends_with_list(list, list) で先頭・末尾の一致、common_prefix / common_suffix(list) で共通部分、move_to_front / move_to_back(list, 位置) で要素の移動、insert_sorted(list, 値) で並んだリストへの挿入、is_sorted_list(list) で並びの確認、pair_up(list) で 2 個ずつの組分けができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"take_while_value / drop_while_value(list, 値) で先頭の同じ値の取り出しと落とし、every_nth(list, 間隔) で間隔を空けた抽出、pad_start_list / pad_end_list(list, 長さ, 値) で前後への埋め、remove_range(list, 開始, 終了) で範囲の削除、insert_list_at(list, 位置, list) でリストの挿入、arg_min / arg_max(list) で最小・最大の位置、longest_run(list) で最長の連続、all_equal(list) で全部同じかの判定、prefixes(list) で先頭からの部分リスト、flatten_deep(list) で深い平ら化ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"suffixes(list) で末尾からの部分リスト、take_last / drop_last(list, 個数) で末尾の取り出しと落とし、take_until_value / drop_until_value(list, 値) で値の手前とその場所からの抽出、repeat_list(list, 回数) でリストの繰り返し、replace_range(list, 開始, 終了, list) で範囲の置き換え、count_distinct(list) で種類数、mode_value / least_common_value(list) で最頻・最も少ない値、value_ratio(list, 値) で割合、is_palindrome_list(list) で回文の判定、contains_sublist(list, list) で連続した部分の包含判定ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"index_of_sublist / last_index_of_sublist(list, list) で連続した部分の最初・最後の位置、count_sublist(list, list) で重なりも含めた件数、replace_sublist(list, list, list) で置換、remove_sublist(list, list) で取り除き、duplicate_values / singleton_values(list) で重複する値・1 回だけの値、values_with_count(list, 個数) でその個数の値、has_duplicates / all_distinct(list) で重複の判定、adjacent_pairs(list) で隣り合う組、expand_runs(list) で [値, 個数] の組の展開、nth_from_end(list, 位置) で末尾からの取り出しができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"remove_last_value(list, 値) で最後の値の取り除き、replace_first_value / replace_last_value(list, 値, 新しい値) で最初・最後の値の置き換え、trim_start_value / trim_end_value(list, 値) で先頭・末尾に続く値の取り除き、group_consecutive(list) で連続した同じ値の組分け、split_into(list, 個数) で均等な切り分け、windows_with_step(list, 大きさ, 間隔) で間隔を空けた窓、run_lengths / run_values(list) で連続の長さと値、count_common(list, list) で共通する種類の件数、is_subset / is_disjoint(list, list) で包含と共通なしの判定ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"take_at_indices(list, 位置) で位置の並びでの抽出、drop_at_indices(list, 位置) で取り除き、replace_at_indices(list, 位置, 値) で置き換え、move_element(list, 位置, 位置) で要素の移動、remove_values / keep_values(list, 値) で値の並びでの取り除きと残し、count_runs(list) で連続の件数、longest_run_length / shortest_run_length(list) で連続の最長・最短、most_common_values / least_common_values(list) で最頻・最少の値、zip_longest_lists(list, list, 値) で長さの違うリストの対応付け、transpose_padded(list, 値) で埋めた転置ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"swap_elements(list, 位置, 位置) で要素の入れ替え、reverse_range(list, 開始, 終了) で範囲の逆順、center_elements(list) で中央の要素、count_inversions(list) で逆転の件数、longest_ascending_run / longest_descending_run(list) で単調な連続、split_ascending_runs / split_descending_runs(list) でその切り分け、count_ascending_pairs / count_descending_pairs / count_equal_pairs(list) で隣り合う組の件数、adjacent_sums / adjacent_products(list) で隣り合う数値の和・積ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_half / second_half(list) で前半・後半、even_index_elements / odd_index_elements(list) で偶数・奇数位置の要素、local_maxima / local_minima(list) で両隣より大きい・小さい要素、remove_min_element / remove_max_element(list) で最小・最大要素の取り除き、sort_range(list, 開始, 終了) で範囲の並び替え、rotate_range(list, 開始, 終了, ずらす数) で範囲の回転、adjacent_ratios(list) で隣り合う数値の比、count_sign_changes(list) で符号の変化、count_between(list, 下限, 上限) で範囲内の件数ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_third / middle_third / last_third(list) で 3 等分、drop_smallest / drop_largest(list, 個数) で小さい・大きい要素の取り除き、keep_smallest / keep_largest(list, 個数) でその保持、adjacent_absolute_differences(list) で隣り合う数値の絶対差、count_above_value / count_below_value(list, 境界) で境界より上・下の件数、indices_between / elements_between(list, 下限, 上限) で範囲内の位置と要素、reverse_sort_range(list, 開始, 終了) で範囲の降順の並び替えができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_quarter / second_quarter / third_quarter / fourth_quarter(list) で 4 等分、count_at_least_value / count_at_most_value(list, 境界) で境界以上・以下の件数、indices_above / indices_below(list, 境界) で境界より上・下の位置、elements_above / elements_below(list, 境界) で境界より上・下の要素、adjacent_maxima / adjacent_minima(list) で隣り合う要素の大きい方・小さい方、adjacent_averages(list) で隣り合う数値の平均ができます。元のリストは変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"map_values(dict, \"text\") で値の変換、filter_type / keep_value / drop_value で絞り込み、invert_dict(dict) でキーと値の反転、rename_keys / fill_defaults で改名と既定値埋め、get_path / get_path_or で入れ子の取り出し、has_value / keys_with_value で値の検索、zip_dict(キー, 値) で辞書の作成、sort_dict_by_key / sort_dict_by_value で並び替えができます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"sum_values / average_values(dict) で値の集計、min_entry / max_entry で最小・最大の組、type_counts で型別の件数、common_keys / diff_keys / changed_keys で辞書の比較、deep_merge で深い結合、flatten_dict で平ら化、prefix_keys / scale_values で接頭辞付けと倍率変換ができます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"map_keys(dict, 変換) でキーの変換、suffix_keys / strip_key_prefix で接尾辞付けと接頭辞外し、unflatten_dict で平ら化の逆向き、value_counts / median_values / product_values で値の集計、top_entries / bottom_entries(dict, 個数) で上位・下位の組、has_path / set_path / remove_path で入れ子のパス操作、dict_diff で辞書同士の差分ができます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"reverse_dict で並びの逆転、take_entries / drop_entries(dict, 個数) で先頭からの抽出、filter_key_prefix / filter_key_suffix でキーの絞り込み、strip_key_suffix で接尾辞外し、keys_by_value で値ごとのキー集め、add_dicts / subtract_dicts で数値辞書の加減、normalize_values で合計 1 の割合化、range_values / variance_values / stddev_values で値の集計ができます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"take_last_entries / drop_last_entries(dict, 個数) で末尾からの抽出、first_entry / last_entry / entry_at で組の取得、filter_key_contains でキーの部分一致、dict_from_keys(キー, 既定値) で辞書の作成、multiply_dicts で数値辞書の乗算、clamp_values / round_values / cumulative_values / rank_values で値の変換と集計、distinct_values で値の種類が取り出せます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"keys_with_type(dict, 型) で型の合うキー、entry_with_value / last_entry_with_value で値の合う最初・最後の組、count_entries_with_value で値の合う件数、has_duplicate_values で値の重複の判定、swap_keys / move_key / rotate_entries で値の入れ替えと並びの変更、sort_dict_by_key_length でキー長での並び替え、divide_dicts で数値辞書の除算、filter_value_range で値の範囲での絞り込み、geometric_mean_values / harmonic_mean_values で幾何平均と調和平均が求められます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"keys_starting_with / keys_ending_with / keys_containing(dict, 文字列) でキーの検索、rename_key / put_if_absent で 1 キーの改名と追加、replace_dict_value で値の置き換え、drop_type で型の除外、sort_dict_by_value_length で値の長さでの並び替え、key_length_counts / longest_key / shortest_key でキー長の集計、sum_squares_values / root_mean_square_values で二乗和と二乗平均平方根が求められます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"slice_entries(dict, 開始位置, 終了位置) で範囲の抽出、split_entries(dict, 位置) で2 つへの分割、chunk_entries(dict, 大きさ) で大きさずつの分割、keys_above_value / keys_below_value(dict, しきい値) で値がしきい値より大きい・小さいキー、remove_empty_values(dict) で空の値の取り除き、fill_missing_keys(dict, キー, 値) で不足キーの補充、group_keys_by_type(dict) で型ごとのキー集め、increment_values(dict, 足す数) で数値への加算、value_length_counts / total_value_length / longest_value_key / shortest_value_key(dict) で値の長さの集計ができます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"keys_at_least_value / keys_at_most_value(dict, しきい値) で値がしきい値以上・以下のキー、center_entries(dict) で中央の組、every_nth_entry(dict, 間隔) で間隔ごとの組、reverse_range_entries(dict, 開始, 終了) で範囲の逆順、wrap_values(dict, 前, 後ろ) で文字列値の囲み、negate_values / absolute_values / reciprocal_values(dict) で符号・絶対値・逆数への変換、count_positive_values / count_negative_values / count_zero_values(dict) で正・負・0 の件数、average_value_length(dict) で値の長さの平均ができます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_half_entries / second_half_entries(dict) で前半・後半の組、even_index_entries / odd_index_entries(dict) で偶数・奇数位置の組、remove_min_entry / remove_max_entry(dict) で最小・最大の組の取り除き、sort_range_entries(dict, 開始, 終了) で範囲の並び替え、rotate_range_entries(dict, 開始, 終了, ずらす数) で範囲の回転、keys_between_values(dict, 下限, 上限) で範囲内の値のキー、count_values_between(dict, 下限, 上限) でその件数、square_values / sqrt_values / sign_values(dict) で値の 2 乗・平方根・符号への変換ができます。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_third_entries / middle_third_entries / last_third_entries(dict) で 3 等分の組、drop_smallest_entries / drop_largest_entries(dict, 個数) で小さい・大きい組の取り除き、keep_smallest_entries / keep_largest_entries(dict, 個数) で保持、adjacent_value_differences(dict) で隣り合う値の絶対差、reverse_sort_range_entries(dict, 開始, 終了) で範囲の降順の並び替え、count_values_above / count_values_below(dict, 境界) で境界より大きい・小さい件数、entries_between_values / values_between_values(dict, 下限, 上限) で範囲内の組と値が分かります。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_quarter_entries / second_quarter_entries / third_quarter_entries / fourth_quarter_entries(dict) で 4 等分の組、count_values_at_least / count_values_at_most(dict, 境界) で境界以上・以下の件数、entries_above_values / entries_below_values(dict, 境界) で境界より上・下の組、values_above_values / values_below_values(dict, 境界) でその値、adjacent_value_maxima / adjacent_value_minima(dict) で隣り合う値の大きい方・小さい方、adjacent_value_averages(dict) でその平均が分かります。元の辞書は変わりません。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"count_lines / count_words(文字列) で行数・単語数、find_last_text(文字列, 部分) で最後の出現位置、replace_times(文字列, 探す, 置き換え, 回数) で回数を指定した置換、remove_prefix / remove_suffix で先頭・末尾の取り除き、trim_left / trim_right で片側の空白の除去、indent_lines / dedent_lines / number_lines で行の字下げ・字上げ・番号付け、join_lines(行のリスト) で行の結合ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_blank / is_digits / is_letters / is_palindrome(文字列) で判定、capitalize_text / title_case / swap_case / reverse_text で変換、collapse_spaces で空白の整形、truncate_text(文字列, 文字数) で切り詰め、ensure_prefix / ensure_suffix で先頭・末尾の保証ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"snake_case / camel_case / kebab_case(文字列) で識別子形式への変換、normalize_text で正規化、strip_accents でアクセントの除去、squeeze_chars で同じ文字の連続の圧縮、rotate_text(文字列, 文字数) で回転、split_chunks(文字列, 文字数) で塊への分割、split_sentences で文への分割、partition_text / rpartition_text で区切りでの3 分割、is_ascii / is_alphanumeric で判定ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"pascal_case / constant_case(文字列) で識別子形式への変換、sentence_case で文頭形式、initials(文字列[, 区切り]) で頭文字、first_word / last_word / longest_word / shortest_word で単語の抽出、char_counts / most_common_char で文字の集計、edit_distance(文字列, 文字列) で編集距離、contains_any / contains_all(文字列, 候補) で候補の包含判定ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"dot_case / train_case(文字列) で識別子形式への変換、reverse_words / sort_words で単語の並び替え、nth_word(文字列, 何番目か) で単語、first_line / last_line で行の抽出、word_counts / most_common_word / least_common_char / average_word_length で集計、is_anagram / hamming_distance(文字列, 文字列) で判定ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"starts_with_any / ends_with_any(文字列, 候補) で先頭・末尾の判定、first_unique_char / last_unique_char で 1 回だけ現れる文字、alternating_case で交互の大文字小文字、rot13_text / caesar_shift(文字列, ずらす数) でずらし、mask_text(文字列[, 残す文字数]) で伏せ字、remove_empty_lines / sort_lines / unique_lines で行の整理、is_pangram / is_isogram で判定ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"find_any / find_last_any / count_any(文字列, 候補) で候補の検索、replace_any(文字列, 候補, 置き換え) / remove_any / split_any で候補による置き換え・取り除き・分割、trim_chars / trim_left_chars / trim_right_chars(文字列, 文字) で指定した文字の取り除き、hiragana_to_katakana / katakana_to_hiragana でかなの変換、is_hiragana / is_katakana で判定ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"take_words / drop_words(文字列, 単語数) で単語の抽出、take_lines / drop_lines(文字列, 行数) で行の抽出、reverse_lines で行の逆順、sort_chars で文字の並び替え、unique_words / unique_chars で重複のない単語・文字、longest_line / shortest_line で最長・最短の行、line_lengths / word_lengths で行・単語の長さ、count_unique_words で単語の種類数が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"center_chars / center_words で中央の文字・単語、every_nth_word / every_nth_char(文字列, 間隔) で間隔ごとの単語・文字、words_at_least_length / words_at_most_length(文字列, 長さ) で長さでの単語の絞り込み、reverse_range_chars(文字列, 開始位置, 終了位置) で範囲の逆順、reverse_each_word で単語ごとの逆順、sort_words_by_length で長さ順の単語、wrap_words(文字列, 前, 後ろ) で単語の前後への文字列の追加、count_vowels / count_consonants で母音・子音の件数、is_all_same_char で同じ文字だけかの判定ができます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_half_chars / second_half_chars で前半・後半の文字、even_index_chars / odd_index_chars で偶数・奇数位置の文字、even_index_words / odd_index_words で偶数・奇数位置の単語、remove_shortest_word / remove_longest_word で最短・最長単語の取り除き、sort_range_chars(文字列, 開始位置, 終了位置) で範囲の並び替え、rotate_range_chars(文字列, 開始位置, 終了位置, ずらす数) で範囲の回転、words_between_lengths(文字列, 下限, 上限) で長さ範囲内の単語、count_words_betweenでその件数、count_distinct_chars で文字の種類数が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_third_chars / middle_third_chars / last_third_chars で 3 等分した文字、drop_shortest_words / drop_longest_words(文字列, 個数) で短い・長い単語の取り除き、keep_shortest_words / keep_longest_words で短い・長い単語の保持、adjacent_word_length_differences で隣り合う単語の長さの絶対差、reverse_sort_range_chars(文字列, 開始位置, 終了位置) で範囲の降順並び替え、count_words_longer_than / count_words_shorter_than(文字列, 境界) で境界より長い・短い単語の件数、chars_between(文字列, 下限, 上限) で文字コード範囲内の文字、count_chars_between でその件数が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_quarter_chars / second_quarter_chars / third_quarter_chars / fourth_quarter_chars で 4 等分した文字、count_words_at_least_length / count_words_at_most_length(文字列, 境界) で長さが境界以上・以下の単語の件数、words_longer_than / words_shorter_than で境界より長い・短い単語、adjacent_word_length_maxima / adjacent_word_length_minima / adjacent_word_length_averages で隣り合う単語の長さの大きい方・小さい方と平均、chars_above / chars_below(文字列, 境界) で境界より上・下の文字が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_fifth_chars / second_fifth_chars / third_fifth_chars / fourth_fifth_chars / fifth_fifth_chars で 5 等分した文字、count_lines_at_least_length / count_lines_at_most_length(文字列, 境界) で長さが境界以上・以下の行の件数、lines_longer_than / lines_shorter_than で境界より長い・短い行、adjacent_line_length_maxima / adjacent_line_length_minima / adjacent_line_length_averages で隣り合う行の長さの大きい方・小さい方と平均、chars_at_or_above / chars_at_or_below(文字列, 境界) で境界そのものを含む上・下の文字が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_sixth_chars / second_sixth_chars / third_sixth_chars / fourth_sixth_chars / fifth_sixth_chars / sixth_sixth_chars で 6 等分した文字、words_exactly_length / count_words_exactly_length(文字列, 境界) でちょうどの長さの単語とその件数、lines_exactly_length / count_lines_exactly_length でちょうどの長さの行とその件数、adjacent_word_length_sums / adjacent_line_length_sums で隣り合う単語・行の長さの和、adjacent_line_length_differences で隣り合う行の長さの差が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"first_seventh_chars / second_seventh_chars / third_seventh_chars / fourth_seventh_chars / fifth_seventh_chars / sixth_seventh_chars / seventh_seventh_chars で 7 等分した文字、words_not_exactly_length / count_words_not_exactly_length(文字列, 境界) でちょうどでない長さの単語とその件数、lines_not_exactly_length / count_lines_not_exactly_length でちょうどでない長さの行とその件数、adjacent_word_length_products / adjacent_line_length_products で隣り合う単語・行の長さの積が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_valid_date / is_valid_datetime(文字列) で日付・日時の形の判定、is_before / is_after / is_same_day で前後と同日の判定、is_between_dates / clamp_date で範囲の判定と寄せ、date_range で日付の並び、nth_weekday_of_month(年, 月, 曜日番号, 何番目か) で第何曜日、start_of_quarter / end_of_quarter で四半期の初めと終わり、age_on(誕生日, 対象日) で満年齢が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"month_calendar(年, 月) で月カレンダー、days_in_year / next_weekday / prev_weekday で年の日数と前後の曜日、fiscal_year / fiscal_quarter で年度、japanese_era / eto / zodiac_sign / season で元号・干支・星座・季節、relative_day_text(日付, 基準日) で相対的な日の言い方、overlap_days で期間の重なり、month_range で月の並びが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_valid_time(文字列) で時刻の形の判定、time_of_day / seconds_since_midnight で時刻の抽出、is_same_month / is_same_year で同月・同年の判定、half_year で半期、start_of_fiscal_year / end_of_fiscal_year で年度の初めと終わり、weekday_count_in_month / business_days_in_month で月の曜日と営業日の数、days_remaining_in_month / days_remaining_in_year で残り日数、iso_week_text で ISO 週表記が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_same_week / is_same_quarter / is_same_fiscal_year で同週・同四半期・同年度の判定、start_of_half_year / end_of_half_year で半期の初めと終わり、days_in_quarter / days_remaining_in_quarter / days_remaining_in_fiscal_year で四半期と年度の日数・残り日数、business_days_in_year / weekend_days_in_month / weekend_days_in_year で営業日と週末の日数、date_from_day_of_year(年, 通日) で日付、time_from_seconds(秒数) で時刻が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_same_half_year / is_same_fiscal_quarter で同半期・同年度の四半期の判定、is_first_day_of_month / is_last_day_of_month で月初め・月終わりの判定、add_quarters / quarters_between で四半期の加減と差、days_in_half_year / days_remaining_in_half_year / days_in_fiscal_year で半期・年度の日数と残り日数、business_days_in_quarter / weekend_days_in_quarter で四半期の営業日と週末の日数、weekday_count_in_year(年, 曜日番号) で年の曜日の数、date_from_iso_week(ISO の年, ISO 週, 曜日番号) で日付が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_first_day_of_year / is_last_day_of_year で年の初めと終わりの判定、is_same_time で同じ時刻の判定、add_half_years / half_years_between で半期の加減と差、days_remaining_in_week で週の残り日数、business_days_in_half_year / weekend_days_in_half_year / business_days_in_fiscal_year / weekend_days_in_fiscal_year で半期と年度の営業日と週末の日数、weekday_count_in_quarter(日付, 曜日番号) で四半期の曜日の数、start_of_fiscal_quarter / end_of_fiscal_quarter で年度の四半期の初めと終わりが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_first_day_of_quarter / is_last_day_of_quarter で四半期の初めと終わりの判定、is_leap_day でうるう日の判定、add_decades / decades_between で年代の加減と差、days_in_fiscal_quarter / days_remaining_in_fiscal_quarter で年度の四半期の日数と残り日数、business_days_in_fiscal_quarter / weekend_days_in_fiscal_quarter で営業日と週末の日数、weekday_count_in_half_year / weekday_count_in_fiscal_year(日付, 曜日番号) で半期と年度の曜日の数、start_of_fiscal_half_year / end_of_fiscal_half_year で年度の半期の初めと終わりが求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_first_day_of_fiscal_year / is_last_day_of_fiscal_year で年度の初めと終わりの判定、is_first_day_of_fiscal_half_year / is_last_day_of_fiscal_half_year で年度の半期の初めと終わりの判定、add_centuries / centuries_between で世紀の加減と差、days_in_fiscal_half_year / days_remaining_in_fiscal_half_year で年度の半期の日数と残り日数、business_days_in_fiscal_half_year / weekend_days_in_fiscal_half_year で営業日と週末の日数、weekday_count_in_fiscal_quarter / weekday_count_in_fiscal_half_year(日付, 曜日番号) で年度の四半期と半期の曜日の数、fiscal_half_year で年度の半期の番号が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_first_day_of_half_year / is_last_day_of_half_year で半期の初めと終わりの判定、is_first_day_of_week / is_last_day_of_week で週の初めと終わりの判定、add_millennia / millennia_between で千年紀の加減と差、start_of_decade / end_of_decade で年代の初めと終わり、days_in_decade / days_remaining_in_decade で年代の日数と残り日数、business_days_in_decade / weekend_days_in_decade で営業日と週末の日数、weekday_count_in_decade(日付, 曜日番号) で年代の曜日の数が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_first_day_of_decade / is_last_day_of_decade で年代の初めと終わりの判定、is_first_day_of_century / is_last_day_of_century で世紀の初めと終わりの判定、is_same_decade / is_same_century で同じ年代・世紀かの判定、start_of_century / end_of_century で世紀の初めと終わり、days_in_century / days_remaining_in_century で世紀の日数と残り日数、business_days_in_century / weekend_days_in_century で営業日と週末の日数、weekday_count_in_century(日付, 曜日番号) で世紀の曜日の数が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"is_first_day_of_millennium / is_last_day_of_millennium で千年紀の初めと終わりの判定、is_same_millennium で同じ千年紀かの判定、start_of_millennium / end_of_millennium で千年紀の初めと終わり、days_in_millennium / days_remaining_in_millennium で千年紀の日数と残り日数、business_days_in_millennium / weekend_days_in_millennium で営業日と週末の日数、weekday_count_in_millennium(日付, 曜日番号) で千年紀の曜日の数、decade_start_year / century_start_year / millennium_start_year で年代・世紀・千年紀の始まる年が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"decade_end_year / century_end_year / millennium_end_year で年代・世紀・千年紀の終わる年、year_in_decade / year_in_century / year_in_millennium で何年目か、years_elapsed_in_decade / years_elapsed_in_century / years_elapsed_in_millennium で過ぎた年数、years_remaining_in_decade / years_remaining_in_century / years_remaining_in_millennium で残り年数、leap_years_in_decade / leap_years_in_century / leap_years_in_millennium でうるう年の数が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"days_elapsed_in_decade / days_elapsed_in_century / days_elapsed_in_millennium で年代・世紀・千年紀で過ぎた日数、months_elapsed_in_decade / months_elapsed_in_century / months_elapsed_in_millennium で過ぎた月数、months_remaining_in_decade / months_remaining_in_century / months_remaining_in_millennium で残り月数、common_years_in_decade / common_years_in_century / common_years_in_millennium で平年の数、first_leap_year_in_decade / first_leap_year_in_century / first_leap_year_in_millennium で最初のうるう年が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{"months_in_decade / months_in_century / months_in_millennium で年代・世紀・千年紀の月数、weeks_elapsed_in_decade / weeks_elapsed_in_century / weeks_elapsed_in_millennium で過ぎた週数、weeks_remaining_in_decade / weeks_remaining_in_century / weeks_remaining_in_millennium で残り週数、business_days_elapsed_in_decade / business_days_elapsed_in_century / business_days_elapsed_in_millennium で過ぎた営業日、weekend_days_elapsed_in_decade / weekend_days_elapsed_in_century / weekend_days_elapsed_in_millennium で過ぎた週末の日数が求められます。"}, nil)
							_ = pyCall(pyBuiltin("print"), []any{":quit で終了します。"}, nil)
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_command, "command"), "startswith"), []any{":"}, nil)) {
							_ = pyCall(pyBuiltin("print"), []any{pyFStr("❌ 知らないコマンドです: ", pyFStrValue(pyLoadLocal(v_command, "command"), 0, ""), "（:quit / :help が使えます）")}, pyKwargs("file", pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")))
							panic(pyContinueSignal{})
						}
						if pyTruthy((!pyTruthy(pyLoadLocal(v_command, "command")))) {
							panic(pyContinueSignal{})
						}
					}
					if pyTruthy(pyAnd(pyLoadLocal(v_buffer, "buffer"), func() any {
						return pyAnd(pyEq(pyCall(pyAttr(pyLoadLocal(v_line, "line"), "strip"), nil, nil), ":quit"), func() any {
							return (!pyTruthy(pyCall(pyLoadGlobal(asl_cli__is_incomplete, "_is_incomplete"), []any{pyBinOp("+", pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_buffer, "buffer")}, nil), "\n")}, nil)))
						})
					})) {
						v_result = pyCall(pyLoadLocal(v_execute, "execute"), []any{pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_buffer, "buffer")}, nil)}, nil)
						panic(pyReturnSignal{value: pyCond(pyTruthy(pyIs(pyLoadLocal(v_result, "result"), nil)), func() any { return pyInt(0) }, func() any { return pyLoadLocal(v_result, "result") })})
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_buffer, "buffer"), "append"), []any{pyLoadLocal(v_line, "line")}, nil)
					v_source = pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_buffer, "buffer")}, nil)
					if pyTruthy(pyCall(pyLoadGlobal(asl_cli__is_incomplete, "_is_incomplete"), []any{pyLoadLocal(v_source, "source")}, nil)) {
						panic(pyContinueSignal{})
					}
					v_buffer = &pyList{items: []any{}}
					v_result = pyCall(pyLoadLocal(v_execute, "execute"), []any{pyLoadLocal(v_source, "source")}, nil)
					if pyTruthy((!pyIs(pyLoadLocal(v_result, "result"), nil))) {
						panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
					}
				})
				if t48_code == 1 {
					break
				}
			}
		})
	}}
	asl_cli__configure_streams = &pyFunc{name: "_configure_streams", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t51_bound := pyBind("_configure_streams", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t51_bound
		var v_stream any = pyUnbound
		_ = v_stream
		return pyRunFunc(func() {
			t52_iter := pyIterate(&pyTuple{items: []any{pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stdin"), pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stdout"), pyAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stderr")}})
			for {
				t54_item, t55_ok := t52_iter.next()
				if !t55_ok {
					break
				}
				v_stream = t54_item
				t56_code := pyRunLoopBody(func() {
					func() {
						defer func() {
							t58_exc := recover()
							if t58_exc == nil {
								return
							}
							if pyExcMatches(t58_exc, &pyTuple{items: []any{pyBuiltin("AttributeError"), pyBuiltin("ValueError"), pyBuiltin("OSError")}}) {
								pyCurrentExc = append(pyCurrentExc, t58_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								_ = 0
								return
							}
							panic(t58_exc)
						}()
						_ = pyCall(pyAttr(pyLoadLocal(v_stream, "stream"), "reconfigure"), nil, pyKwargs("encoding", "utf-8"))
					}()
				})
				if t56_code == 1 {
					break
				}
			}
		})
	}}
	asl_cli_main = &pyFunc{name: "main", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t59_bound := pyBind("main", []string{"argv"}, []any{nil}, []string{}, []any{}, args, kwargs)
		_ = t59_bound
		v_argv := t59_bound[0]
		var v_args any = pyUnbound
		var v_argument_parser any = pyUnbound
		var v_check_command any = pyUnbound
		var v_devnull any = pyUnbound
		var v_error any = pyUnbound
		var v_format_command any = pyUnbound
		var v_format_mode any = pyUnbound
		var v_lsp_main any = pyUnbound
		var v_program any = pyUnbound
		var v_repl_command any = pyUnbound
		var v_run_command any = pyUnbound
		var v_run_self_update any = pyUnbound
		var v_self_update_command any = pyUnbound
		var v_subcommands any = pyUnbound
		_ = v_args
		_ = v_argument_parser
		_ = v_argv
		_ = v_check_command
		_ = v_devnull
		_ = v_error
		_ = v_format_command
		_ = v_format_mode
		_ = v_lsp_main
		_ = v_program
		_ = v_repl_command
		_ = v_run_command
		_ = v_run_self_update
		_ = v_self_update_command
		_ = v_subcommands
		return pyRunFunc(func() {
			_ = pyCall(pyLoadGlobal(asl_cli__configure_streams, "_configure_streams"), nil, nil)
			v_argument_parser = pyCall(pyAttr(pyLoadGlobal(asl_cli_argparse, "argparse"), "ArgumentParser"), nil, pyKwargs("prog", "asl"))
			_ = pyCall(pyAttr(pyLoadLocal(v_argument_parser, "argument_parser"), "add_argument"), []any{"--version"}, pyKwargs("action", "version", "version", pyFStr("%(prog)s ", pyFStrValue(pyLoadGlobal(asl_cli___version__, "__version__"), 0, ""))))
			v_subcommands = pyCall(pyAttr(pyLoadLocal(v_argument_parser, "argument_parser"), "add_subparsers"), nil, pyKwargs("dest", "command", "required", true))
			v_run_command = pyCall(pyAttr(pyLoadLocal(v_subcommands, "subcommands"), "add_parser"), []any{"run"}, pyKwargs("help", "ASL ファイルを実行する", "epilog", "ファイル名の後ろに書いた引数は、プログラムから args() で文字列のリストとして受け取れます。例: asl run shopping.asl 卵 牛乳"))
			_ = pyCall(pyAttr(pyLoadLocal(v_run_command, "run_command"), "add_argument"), []any{"file"}, nil)
			_ = pyCall(pyAttr(pyLoadLocal(v_run_command, "run_command"), "add_argument"), []any{"arguments"}, pyKwargs("nargs", pyAttr(pyLoadGlobal(asl_cli_argparse, "argparse"), "REMAINDER"), "help", "プログラムへ渡す引数（args() で受け取る）"))
			v_repl_command = pyCall(pyAttr(pyLoadLocal(v_subcommands, "subcommands"), "add_parser"), []any{"repl"}, pyKwargs("help", "対話モードで 1 行ずつ実行する", "epilog", "repl の後ろに書いた引数は、対話モードから args() で文字列のリストとして受け取れます。例: asl repl 卵 牛乳"))
			_ = pyCall(pyAttr(pyLoadLocal(v_repl_command, "repl_command"), "add_argument"), []any{"arguments"}, pyKwargs("nargs", pyAttr(pyLoadGlobal(asl_cli_argparse, "argparse"), "REMAINDER"), "help", "対話モードへ渡す引数（args() で受け取る）"))
			v_check_command = pyCall(pyAttr(pyLoadLocal(v_subcommands, "subcommands"), "add_parser"), []any{"check"}, pyKwargs("help", "実行せずに構文だけを確かめる", "epilog", "字句解析と構文解析だけを行い、プログラムは実行しません。複数ファイルをまとめて確認でき、失敗したファイルはすべて報告します。例: asl check examples/hello.asl"))
			_ = pyCall(pyAttr(pyLoadLocal(v_check_command, "check_command"), "add_argument"), []any{"files"}, pyKwargs("nargs", "+", "help", "確認する ASL ファイル"))
			v_format_command = pyCall(pyAttr(pyLoadLocal(v_subcommands, "subcommands"), "add_parser"), []any{"format"}, pyKwargs("help", "字下げを整える（--check は確認だけ、--write は書き換え）"))
			_ = pyCall(pyAttr(pyLoadLocal(v_format_command, "format_command"), "add_argument"), []any{"files"}, pyKwargs("nargs", "+", "help", "整える ASL ファイル"))
			v_format_mode = pyCall(pyAttr(pyLoadLocal(v_format_command, "format_command"), "add_mutually_exclusive_group"), nil, nil)
			_ = pyCall(pyAttr(pyLoadLocal(v_format_mode, "format_mode"), "add_argument"), []any{"--check"}, pyKwargs("action", "store_true", "help", "整っているか確認する"))
			_ = pyCall(pyAttr(pyLoadLocal(v_format_mode, "format_mode"), "add_argument"), []any{"--write"}, pyKwargs("action", "store_true", "help", "その場で書き換える"))
			_ = pyCall(pyAttr(pyLoadLocal(v_subcommands, "subcommands"), "add_parser"), []any{"lsp"}, pyKwargs("help", "言語サーバーを標準入出力で起動する（エディタ用）"))
			v_self_update_command = pyCall(pyAttr(pyLoadLocal(v_subcommands, "subcommands"), "add_parser"), []any{"self-update"}, pyKwargs("help", "新しいバージョンを確認・更新する", "epilog", "単体バイナリ（asl-go / asl-rust）では GitHub Release から SHA-256 を検証して本体を差し替えます。Python 版では更新の有無と更新コマンドを案内します。"))
			_ = pyCall(pyAttr(pyLoadLocal(v_self_update_command, "self_update_command"), "add_argument"), []any{"--check"}, pyKwargs("action", "store_true", "help", "更新の有無だけ確認する"))
			_ = pyCall(pyAttr(pyLoadLocal(v_self_update_command, "self_update_command"), "add_argument"), []any{"--runtime"}, pyKwargs("choices", &pyTuple{items: []any{"go", "rust"}}, "help", "更新先の単体バイナリ種類を切り替える（go / rust）"))
			v_args = pyCall(pyAttr(pyLoadLocal(v_argument_parser, "argument_parser"), "parse_args"), []any{v_argv}, nil)
			if pyTruthy(pyEq(pyAttr(pyLoadLocal(v_args, "args"), "command"), "self-update")) {
				v_run_self_update = pyLoadGlobal(asl_self_update_run_self_update, "run_self_update")
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_run_self_update, "run_self_update"), nil, pyKwargs("check", pyAttr(pyLoadLocal(v_args, "args"), "check"), "runtime", pyAttr(pyLoadLocal(v_args, "args"), "runtime")))})
			}
			if pyTruthy(pyEq(pyAttr(pyLoadLocal(v_args, "args"), "command"), "lsp")) {
				v_lsp_main = pyLoadGlobal(asl_lsp_main, "main")
				panic(pyReturnSignal{value: pyCall(pyLoadLocal(v_lsp_main, "lsp_main"), nil, nil)})
			}
			if pyTruthy(pyEq(pyAttr(pyLoadLocal(v_args, "args"), "command"), "format")) {
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__format_files, "_format_files"), []any{pyAttr(pyLoadLocal(v_args, "args"), "files")}, pyKwargs("check", pyAttr(pyLoadLocal(v_args, "args"), "check"), "write", pyAttr(pyLoadLocal(v_args, "args"), "write")))})
			}
			if pyTruthy(pyEq(pyAttr(pyLoadLocal(v_args, "args"), "command"), "repl")) {
				func() {
					defer func() {
						t61_exc := recover()
						if t61_exc == nil {
							return
						}
						if pyExcMatches(t61_exc, pyBuiltin("BrokenPipeError")) {
							pyCurrentExc = append(pyCurrentExc, t61_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: pyInt(1)})
						}
						panic(t61_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli_run_repl, "run_repl"), nil, pyKwargs("arguments", pyCall(pyLoadGlobal(asl_cli__program_arguments, "_program_arguments"), []any{pyAttr(pyLoadLocal(v_args, "args"), "arguments")}, nil)))})
				}()
			}
			if pyTruthy(pyEq(pyAttr(pyLoadLocal(v_args, "args"), "command"), "check")) {
				func() {
					defer func() {
						t63_exc := recover()
						if t63_exc == nil {
							return
						}
						if pyExcMatches(t63_exc, pyBuiltin("BrokenPipeError")) {
							pyCurrentExc = append(pyCurrentExc, t63_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: pyInt(1)})
						}
						panic(t63_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__check_files, "_check_files"), []any{pyAttr(pyLoadLocal(v_args, "args"), "files")}, nil)})
				}()
			}
			func() {
				defer func() {
					t65_exc := recover()
					if t65_exc == nil {
						return
					}
					if pyExcMatches(t65_exc, pyBuiltin("FileNotFoundError")) {
						pyCurrentExc = append(pyCurrentExc, t65_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("ファイルが見つかりません: ", pyFStrValue(pyAttr(pyLoadLocal(v_args, "args"), "file"), 0, ""))}, nil)})
					}
					if pyExcMatches(t65_exc, pyBuiltin("IsADirectoryError")) {
						pyCurrentExc = append(pyCurrentExc, t65_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("ファイルを開けません（ディレクトリです）: ", pyFStrValue(pyAttr(pyLoadLocal(v_args, "args"), "file"), 0, ""))}, nil)})
					}
					if pyExcMatches(t65_exc, pyBuiltin("UnicodeDecodeError")) {
						pyCurrentExc = append(pyCurrentExc, t65_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("ファイルの文字コードが UTF-8 ではありません: ", pyFStrValue(pyAttr(pyLoadLocal(v_args, "args"), "file"), 0, ""))}, nil)})
					}
					if pyExcMatches(t65_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t65_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t65_exc
						defer func() {
							v_error = pyUnbound
						}()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("ファイルを開けません: ", pyFStrValue(pyAttr(pyLoadLocal(v_args, "args"), "file"), 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil)})
					}
					if pyExcMatches(t65_exc, pyBuiltin("SyntaxError")) {
						pyCurrentExc = append(pyCurrentExc, t65_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t65_exc
						defer func() {
							v_error = pyUnbound
						}()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("構文エラー: ", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""))}, nil)})
					}
					if pyExcMatches(t65_exc, pyBuiltin("RecursionError")) {
						pyCurrentExc = append(pyCurrentExc, t65_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{"入れ子が深すぎます"}, nil)})
					}
					panic(t65_exc)
				}()
				v_program = pyCall(pyLoadGlobal(asl_cli__load_source_file, "_load_source_file"), []any{pyAttr(pyLoadLocal(v_args, "args"), "file")}, nil)
			}()
			func() {
				defer func() {
					t67_exc := recover()
					if t67_exc == nil {
						return
					}
					if pyExcMatches(t67_exc, pyBuiltin("BrokenPipeError")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						func() {
							defer func() {
								t69_exc := recover()
								if t69_exc == nil {
									return
								}
								if pyExcMatches(t69_exc, pyBuiltin("OSError")) {
									pyCurrentExc = append(pyCurrentExc, t69_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									_ = 0
									return
								}
								panic(t69_exc)
							}()
							v_devnull = pyCall(pyBuiltin("open"), []any{pyAttr(pyLoadGlobal(asl_cli_os, "os"), "devnull"), "w"}, pyKwargs("encoding", "utf-8"))
							pySetAttr(pyLoadGlobal(asl_cli_sys, "sys"), "stdout", pyLoadLocal(v_devnull, "devnull"))
						}()
						panic(pyReturnSignal{value: pyInt(1)})
					}
					if pyExcMatches(t67_exc, pyBuiltin("UnicodeDecodeError")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{"入力の文字コードが UTF-8 ではありません"}, nil)})
					}
					if pyExcMatches(t67_exc, pyBuiltin("SyntaxError")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t67_exc
						defer func() {
							v_error = pyUnbound
						}()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("構文エラー: ", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""))}, nil)})
					}
					if pyExcMatches(t67_exc, pyBuiltin("RecursionError")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{"入れ子が深すぎます"}, nil)})
					}
					if pyExcMatches(t67_exc, pyBuiltin("KeyboardInterrupt")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{"中断しました"}, nil)})
					}
					if pyExcMatches(t67_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t67_exc
						defer func() {
							v_error = pyUnbound
						}()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("実行中に入出力エラーが起きました (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil)})
					}
					if pyExcMatches(t67_exc, pyBuiltin("RuntimeError")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t67_exc
						defer func() {
							v_error = pyUnbound
						}()
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_cli__fail, "_fail"), []any{pyFStr("実行エラー: ", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""))}, nil)})
					}
					panic(t67_exc)
				}()
				_ = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_cli_Evaluator, "Evaluator"), nil, pyKwargs("source_path", pyAttr(pyLoadLocal(v_args, "args"), "file"), "arguments", pyCall(pyLoadGlobal(asl_cli__program_arguments, "_program_arguments"), []any{pyAttr(pyLoadLocal(v_args, "args"), "arguments")}, nil))), "evaluate"), []any{pyLoadLocal(v_program, "program")}, nil)
			}()
			panic(pyReturnSignal{value: pyInt(0)})
		})
	}}
	if pyTruthy(pyEq(__name__, "__main__")) {
		pyRaise(pyCall(pyBuiltin("SystemExit"), []any{pyCall(pyLoadGlobal(asl_cli_main, "main"), nil, nil)}, nil))
	}
}
