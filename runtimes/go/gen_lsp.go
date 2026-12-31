// 📌 生成コード: src/asl/lsp.py から gen.py で変換（手編集しない）
package main

var asl_lsp_BinaryIO any = pyUnbound
var asl_lsp_KEYWORDS any = pyUnbound
var asl_lsp_LanguageServer any = pyUnbound
var asl_lsp_Lexer any = pyUnbound
var asl_lsp_Parser any = pyUnbound
var asl_lsp__KEYWORD_DOCS any = pyUnbound
var asl_lsp__NAME any = pyUnbound
var asl_lsp_completions any = pyUnbound
var asl_lsp_defined_names any = pyUnbound
var asl_lsp_diagnostics any = pyUnbound
var asl_lsp_format_source any = pyUnbound
var asl_lsp_hover any = pyUnbound
var asl_lsp_json any = pyUnbound
var asl_lsp_main any = pyUnbound
var asl_lsp_re any = pyUnbound
var asl_lsp_symbols any = pyUnbound
var asl_lsp_sys any = pyUnbound

func aslInit_lsp() {
	__name__ := "asl.lsp"
	_ = __name__
	asl_lsp_json = pyModuleOf("json")
	asl_lsp_re = pyModuleOf("re")
	asl_lsp_sys = pyModuleOf("sys")
	asl_lsp_BinaryIO = nil
	asl_lsp_format_source = pyLoadGlobal(asl_formatter_format_source, "format_source")
	asl_lsp_Lexer = pyLoadGlobal(asl_lexer_Lexer, "Lexer")
	asl_lsp_Parser = pyLoadGlobal(asl_parser_Parser, "Parser")
	asl_lsp_KEYWORDS = pyLoadGlobal(asl_suggestions_KEYWORDS, "KEYWORDS")
	asl_lsp__KEYWORD_DOCS = pyDictLiteral("say", "式の値を表示します", "add", "変数を定義します", "if", "条件で分岐します", "else", "条件が成り立たないときの分岐です", "repeat", "回数を指定して繰り返します", "while", "条件が成り立つ間繰り返します", "recipe", "レシピ（関数）を定義します", "serve", "レシピから値を返します", "ask", "入力を文字列で受け取ります", "try", "エラーを rescue で受け止めます", "rescue", "try のエラーを受け止めます", "break", "繰り返しを抜けます", "continue", "繰り返しの次へ進みます", "import", "別の ASL ファイルを取り込みます", "true", "真を表します", "false", "偽を表します")
	asl_lsp__NAME = pyCall(pyAttr(pyLoadGlobal(asl_lsp_re, "re"), "compile"), []any{"[A-Za-z_][A-Za-z0-9_]*"}, nil)
	asl_lsp_diagnostics = &pyFunc{name: "diagnostics", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t1_bound := pyBind("diagnostics", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t1_bound
		v_source := t1_bound[0]
		var v_error any = pyUnbound
		var v_line any = pyUnbound
		var v_match any = pyUnbound
		var v_message any = pyUnbound
		_ = v_error
		_ = v_line
		_ = v_match
		_ = v_message
		_ = v_source
		return pyRunFunc(func() {
			func() {
				defer func() {
					t3_exc := recover()
					if t3_exc == nil {
						return
					}
					if pyExcMatches(t3_exc, pyBuiltin("SyntaxError")) {
						pyCurrentExc = append(pyCurrentExc, t3_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t3_exc
						defer func() {
							v_error = pyUnbound
						}()
						v_match = pyCall(pyAttr(pyLoadGlobal(asl_lsp_re, "re"), "match"), []any{"line (\\d+):\\s*(.*)", pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil), pyAttr(pyLoadGlobal(asl_lsp_re, "re"), "S")}, nil)
						v_line = pyCond(pyTruthy(pyLoadLocal(v_match, "match")), func() any {
							return pyBinOp("-", pyCall(pyBuiltin("int"), []any{pyCall(pyAttr(pyLoadLocal(v_match, "match"), "group"), []any{pyInt(1)}, nil)}, nil), pyInt(1))
						}, func() any { return pyInt(0) })
						v_message = pyCond(pyTruthy(pyLoadLocal(v_match, "match")), func() any { return pyCall(pyAttr(pyLoadLocal(v_match, "match"), "group"), []any{pyInt(2)}, nil) }, func() any { return pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil) })
						panic(pyReturnSignal{value: &pyList{items: []any{pyDictLiteral("range", pyDictLiteral("start", pyDictLiteral("line", pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_line, "line"), pyInt(0)}, nil), "character", pyInt(0)), "end", pyDictLiteral("line", pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_line, "line"), pyInt(0)}, nil), "character", pyInt(1))), "severity", pyInt(1), "source", "asl", "message", pyLoadLocal(v_message, "message"))}}})
					}
					panic(t3_exc)
				}()
				_ = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_lsp_Parser, "Parser"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl_lsp_Lexer, "Lexer"), []any{v_source}, nil), "tokenize"), nil, nil)}, nil), "parse"), nil, nil)
			}()
			panic(pyReturnSignal{value: &pyList{items: []any{}}})
		})
	}}
	asl_lsp_defined_names = &pyFunc{name: "defined_names", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t4_bound := pyBind("defined_names", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t4_bound
		v_source := t4_bound[0]
		var v_found any = pyUnbound
		var v_kind any = pyUnbound
		var v_line any = pyUnbound
		var v_match any = pyUnbound
		var v_number any = pyUnbound
		var v_pattern any = pyUnbound
		_ = v_found
		_ = v_kind
		_ = v_line
		_ = v_match
		_ = v_number
		_ = v_pattern
		_ = v_source
		return pyRunFunc(func() {
			v_found = &pyList{items: []any{}}
			t5_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyAttr(v_source, "splitlines"), nil, nil)}, nil))
			for {
				t7_item, t8_ok := t5_iter.next()
				if !t8_ok {
					break
				}
				t9_unpack := pyUnpack(t7_item, 2)
				v_number = t9_unpack[0]
				v_line = t9_unpack[1]
				t10_code := pyRunLoopBody(func() {
					t11_iter := pyIterate(&pyTuple{items: []any{&pyTuple{items: []any{"\\brecipe\\s+([A-Za-z_]\\w*)", "recipe"}}, &pyTuple{items: []any{"\\badd\\s+([A-Za-z_]\\w*)", "variable"}}}})
					for {
						t13_item, t14_ok := t11_iter.next()
						if !t14_ok {
							break
						}
						t15_unpack := pyUnpack(t13_item, 2)
						v_pattern = t15_unpack[0]
						v_kind = t15_unpack[1]
						t16_code := pyRunLoopBody(func() {
							t17_iter := pyIterate(pyCall(pyAttr(pyLoadGlobal(asl_lsp_re, "re"), "finditer"), []any{pyLoadLocal(v_pattern, "pattern"), pyLoadLocal(v_line, "line")}, nil))
							for {
								t19_item, t20_ok := t17_iter.next()
								if !t20_ok {
									break
								}
								v_match = t19_item
								t21_code := pyRunLoopBody(func() {
									_ = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "append"), []any{&pyTuple{items: []any{pyCall(pyAttr(pyLoadLocal(v_match, "match"), "group"), []any{pyInt(1)}, nil), pyLoadLocal(v_number, "number"), pyLoadLocal(v_kind, "kind")}}}, nil)
								})
								if t21_code == 1 {
									break
								}
							}
						})
						if t16_code == 1 {
							break
						}
					}
				})
				if t10_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_found, "found")})
		})
	}}
	asl_lsp_completions = &pyFunc{name: "completions", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t22_bound := pyBind("completions", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t22_bound
		v_source := t22_bound[0]
		var v__ any = pyUnbound
		var v__BUILTIN_ARITY any = pyUnbound
		var v_items any = pyUnbound
		var v_kind any = pyUnbound
		var v_name any = pyUnbound
		var v_seen any = pyUnbound
		_ = v__
		_ = v__BUILTIN_ARITY
		_ = v_items
		_ = v_kind
		_ = v_name
		_ = v_seen
		_ = v_source
		return pyRunFunc(func() {
			v_items = func() any {
				var v_word any = pyUnbound
				_ = v_word
				var items []any
				t23_iter := pyIterate(pyLoadGlobal(asl_lsp_KEYWORDS, "KEYWORDS"))
				for {
					t24_item, t25_ok := t23_iter.next()
					if !t25_ok {
						break
					}
					v_word = t24_item
					items = append(items, pyDictLiteral("label", pyLoadLocal(v_word, "word"), "kind", pyInt(14), "detail", pySubscript(pyLoadGlobal(asl_lsp__KEYWORD_DOCS, "_KEYWORD_DOCS"), pyLoadLocal(v_word, "word"))))
				}
				return &pyList{items: items}
			}()
			v_seen = pyCall(pyBuiltin("set"), []any{pyLoadGlobal(asl_lsp_KEYWORDS, "KEYWORDS")}, nil)
			t26_iter := pyIterate(pyCall(pyLoadGlobal(asl_lsp_defined_names, "defined_names"), []any{v_source}, nil))
			for {
				t28_item, t29_ok := t26_iter.next()
				if !t29_ok {
					break
				}
				t30_unpack := pyUnpack(t28_item, 3)
				v_name = t30_unpack[0]
				v__ = t30_unpack[1]
				v_kind = t30_unpack[2]
				t31_code := pyRunLoopBody(func() {
					if pyTruthy((!pyContains(pyLoadLocal(v_seen, "seen"), pyLoadLocal(v_name, "name")))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_seen, "seen"), "add"), []any{pyLoadLocal(v_name, "name")}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_items, "items"), "append"), []any{pyDictLiteral("label", pyLoadLocal(v_name, "name"), "kind", pyCond(pyTruthy(pyEq(pyLoadLocal(v_kind, "kind"), "recipe")), func() any { return pyInt(3) }, func() any { return pyInt(6) }), "detail", pyCond(pyTruthy(pyEq(pyLoadLocal(v_kind, "kind"), "recipe")), func() any { return "レシピ" }, func() any { return "変数" }))}, nil)
					}
				})
				if t31_code == 1 {
					break
				}
			}
			v__BUILTIN_ARITY = pyLoadGlobal(asl_evaluator__BUILTIN_ARITY, "_BUILTIN_ARITY")
			t32_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v__BUILTIN_ARITY, "_BUILTIN_ARITY")}, nil))
			for {
				t34_item, t35_ok := t32_iter.next()
				if !t35_ok {
					break
				}
				v_name = t34_item
				t36_code := pyRunLoopBody(func() {
					if pyTruthy((!pyContains(pyLoadLocal(v_seen, "seen"), pyLoadLocal(v_name, "name")))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_items, "items"), "append"), []any{pyDictLiteral("label", pyLoadLocal(v_name, "name"), "kind", pyInt(3), "detail", "組み込み")}, nil)
					}
				})
				if t36_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_items, "items")})
		})
	}}
	asl_lsp_hover = &pyFunc{name: "hover", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t37_bound := pyBind("hover", []string{"source", "line", "character"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t37_bound
		v_source := t37_bound[0]
		v_line := t37_bound[1]
		v_character := t37_bound[2]
		var v_kinds any = pyUnbound
		var v_lines any = pyUnbound
		var v_match any = pyUnbound
		var v_text any = pyUnbound
		var v_word any = pyUnbound
		_ = v_character
		_ = v_kinds
		_ = v_line
		_ = v_lines
		_ = v_match
		_ = v_source
		_ = v_text
		_ = v_word
		return pyRunFunc(func() {
			v_lines = pyCall(pyAttr(v_source, "splitlines"), nil, nil)
			if pyTruthy(pyCompareOp(">=", v_line, pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lines, "lines")}, nil))) {
				panic(pyReturnSignal{value: nil})
			}
			t38_iter := pyIterate(pyCall(pyAttr(pyLoadGlobal(asl_lsp__NAME, "_NAME"), "finditer"), []any{pySubscript(pyLoadLocal(v_lines, "lines"), v_line)}, nil))
			for {
				t40_item, t41_ok := t38_iter.next()
				if !t41_ok {
					break
				}
				v_match = t40_item
				t42_code := pyRunLoopBody(func() {
					if pyTruthy(func() bool {
						t43_cmp := pyCall(pyAttr(pyLoadLocal(v_match, "match"), "start"), nil, nil)
						t44_cmp := v_character
						if !pyCompareOp("<=", t43_cmp, t44_cmp) {
							return false
						}
						t45_cmp := pyCall(pyAttr(pyLoadLocal(v_match, "match"), "end"), nil, nil)
						if !pyCompareOp("<=", t44_cmp, t45_cmp) {
							return false
						}
						return true
					}()) {
						v_word = pyCall(pyAttr(pyLoadLocal(v_match, "match"), "group"), []any{pyInt(0)}, nil)
						if pyTruthy(pyContains(pyLoadGlobal(asl_lsp__KEYWORD_DOCS, "_KEYWORD_DOCS"), pyLoadLocal(v_word, "word"))) {
							v_text = pyFStr("**", pyFStrValue(pyLoadLocal(v_word, "word"), 0, ""), "** — ", pyFStrValue(pySubscript(pyLoadGlobal(asl_lsp__KEYWORD_DOCS, "_KEYWORD_DOCS"), pyLoadLocal(v_word, "word")), 0, ""))
						} else {
							v_kinds = func() any {
								var v__ any = pyUnbound
								_ = v__
								var v_k any = pyUnbound
								_ = v_k
								var v_n any = pyUnbound
								_ = v_n
								result := pyNewDict()
								t46_iter := pyIterate(pyCall(pyLoadGlobal(asl_lsp_defined_names, "defined_names"), []any{v_source}, nil))
								for {
									t47_item, t48_ok := t46_iter.next()
									if !t48_ok {
										break
									}
									t49_unpack := pyUnpack(t47_item, 3)
									v_n = t49_unpack[0]
									v__ = t49_unpack[1]
									v_k = t49_unpack[2]
									pyDictSet(result, pyLoadLocal(v_n, "n"), pyLoadLocal(v_k, "k"))
								}
								return result
							}()
							if pyTruthy((!pyContains(pyLoadLocal(v_kinds, "kinds"), pyLoadLocal(v_word, "word")))) {
								panic(pyReturnSignal{value: nil})
							}
							v_text = pyBinOp("+", pyFStr("**", pyFStrValue(pyLoadLocal(v_word, "word"), 0, ""), "** — "), pyCond(pyTruthy(pyEq(pySubscript(pyLoadLocal(v_kinds, "kinds"), pyLoadLocal(v_word, "word")), "recipe")), func() any { return "レシピ" }, func() any { return "変数" }))
						}
						panic(pyReturnSignal{value: pyDictLiteral("contents", pyDictLiteral("kind", "markdown", "value", pyLoadLocal(v_text, "text")))})
					}
				})
				if t42_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: nil})
		})
	}}
	asl_lsp_symbols = &pyFunc{name: "symbols", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t50_bound := pyBind("symbols", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t50_bound
		v_source := t50_bound[0]
		var v_kind any = pyUnbound
		var v_line any = pyUnbound
		var v_name any = pyUnbound
		var v_result any = pyUnbound
		var v_rng any = pyUnbound
		_ = v_kind
		_ = v_line
		_ = v_name
		_ = v_result
		_ = v_rng
		_ = v_source
		return pyRunFunc(func() {
			v_result = &pyList{items: []any{}}
			t51_iter := pyIterate(pyCall(pyLoadGlobal(asl_lsp_defined_names, "defined_names"), []any{v_source}, nil))
			for {
				t53_item, t54_ok := t51_iter.next()
				if !t54_ok {
					break
				}
				t55_unpack := pyUnpack(t53_item, 3)
				v_name = t55_unpack[0]
				v_line = t55_unpack[1]
				v_kind = t55_unpack[2]
				t56_code := pyRunLoopBody(func() {
					v_rng = pyDictLiteral("start", pyDictLiteral("line", pyLoadLocal(v_line, "line"), "character", pyInt(0)), "end", pyDictLiteral("line", pyLoadLocal(v_line, "line"), "character", pyInt(1)))
					_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyDictLiteral("name", pyLoadLocal(v_name, "name"), "kind", pyCond(pyTruthy(pyEq(pyLoadLocal(v_kind, "kind"), "recipe")), func() any { return pyInt(12) }, func() any { return pyInt(13) }), "range", pyLoadLocal(v_rng, "rng"), "selectionRange", pyLoadLocal(v_rng, "rng"))}, nil)
				})
				if t56_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}
	t57_classVars := map[string]any{}
	t68_class := pyMakeClass("LanguageServer", []any{}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t58_bound := pyBind("__init__", []string{"reader", "writer"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t58_bound
		v_reader := t58_bound[0]
		v_writer := t58_bound[1]
		_ = v_reader
		_ = v_self
		_ = v_writer
		return pyRunFunc(func() {
			pySetAttr(v_self, "reader", v_reader)
			pySetAttr(v_self, "writer", v_writer)
			pySetAttr(v_self, "documents", pyDictLiteral())
		})
	}}, "_send": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t59_bound := pyBind("_send", []string{"payload"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t59_bound
		v_payload := t59_bound[0]
		var v_body any = pyUnbound
		_ = v_body
		_ = v_payload
		_ = v_self
		return pyRunFunc(func() {
			v_body = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl_lsp_json, "json"), "dumps"), []any{v_payload}, pyKwargs("ensure_ascii", false)), "encode"), []any{"utf-8"}, nil)
			_ = pyCall(pyAttr(pyAttr(v_self, "writer"), "write"), []any{pyBinOp("+", pyCall(pyAttr(pyFStr("Content-Length: ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_body, "body")}, nil), 0, ""), "\r\n\r\n"), "encode"), []any{"ascii"}, nil), pyLoadLocal(v_body, "body"))}, nil)
			_ = pyCall(pyAttr(pyAttr(v_self, "writer"), "flush"), nil, nil)
		})
	}}, "_read": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t60_bound := pyBind("_read", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t60_bound
		var v_length any = pyUnbound
		var v_line any = pyUnbound
		_ = v_length
		_ = v_line
		_ = v_self
		return pyRunFunc(func() {
			v_length = nil
			for pyTruthy(true) {
				t62_code := pyRunLoopBody(func() {
					v_line = pyCall(pyAttr(pyAttr(v_self, "reader"), "readline"), nil, nil)
					if pyTruthy((!pyTruthy(pyLoadLocal(v_line, "line")))) {
						panic(pyReturnSignal{value: nil})
					}
					if pyTruthy(pyContains(&pyTuple{items: []any{[]byte("\r\n"), []byte("\n")}}, pyLoadLocal(v_line, "line"))) {
						panic(pyBreakSignal{})
					}
					if pyTruthy(pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_line, "line"), "lower"), nil, nil), "startswith"), []any{[]byte("content-length:")}, nil)) {
						v_length = pyCall(pyBuiltin("int"), []any{pySubscript(pyCall(pyAttr(pyLoadLocal(v_line, "line"), "split"), []any{[]byte(":"), pyInt(1)}, nil), pyInt(1))}, nil)
					}
				})
				if t62_code == 1 {
					break
				}
			}
			if pyTruthy(pyIs(pyLoadLocal(v_length, "length"), nil)) {
				panic(pyReturnSignal{value: nil})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl_lsp_json, "json"), "loads"), []any{pyCall(pyAttr(pyCall(pyAttr(pyAttr(v_self, "reader"), "read"), []any{pyLoadLocal(v_length, "length")}, nil), "decode"), []any{"utf-8"}, nil)}, nil)})
		})
	}}, "_publish": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t63_bound := pyBind("_publish", []string{"uri"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t63_bound
		v_uri := t63_bound[0]
		_ = v_self
		_ = v_uri
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(v_self, "_send"), []any{pyDictLiteral("jsonrpc", "2.0", "method", "textDocument/publishDiagnostics", "params", pyDictLiteral("uri", v_uri, "diagnostics", pyCall(pyLoadGlobal(asl_lsp_diagnostics, "diagnostics"), []any{pyCall(pyAttr(pyAttr(v_self, "documents"), "get"), []any{v_uri, ""}, nil)}, nil)))}, nil)
		})
	}}, "handle": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t64_bound := pyBind("handle", []string{"message"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t64_bound
		v_message := t64_bound[0]
		var v_changes any = pyUnbound
		var v_doc any = pyUnbound
		var v_formatted any = pyUnbound
		var v_lines any = pyUnbound
		var v_method any = pyUnbound
		var v_params any = pyUnbound
		var v_position any = pyUnbound
		var v_request_id any = pyUnbound
		var v_result any = pyUnbound
		var v_source any = pyUnbound
		var v_uri any = pyUnbound
		_ = v_changes
		_ = v_doc
		_ = v_formatted
		_ = v_lines
		_ = v_message
		_ = v_method
		_ = v_params
		_ = v_position
		_ = v_request_id
		_ = v_result
		_ = v_self
		_ = v_source
		_ = v_uri
		return pyRunFunc(func() {
			v_method = pyCall(pyAttr(v_message, "get"), []any{"method", ""}, nil)
			v_params = pyOr(pyCall(pyAttr(v_message, "get"), []any{"params"}, nil), func() any { return pyDictLiteral() })
			v_request_id = pyCall(pyAttr(v_message, "get"), []any{"id"}, nil)
			if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "exit")) {
				panic(pyReturnSignal{value: false})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "initialize")) {
				v_result = pyDictLiteral("capabilities", pyDictLiteral("textDocumentSync", pyInt(1), "completionProvider", pyDictLiteral(), "hoverProvider", true, "documentFormattingProvider", true, "documentSymbolProvider", true))
			} else {
				if pyTruthy(pyContains(&pyTuple{items: []any{"textDocument/didOpen", "textDocument/didChange"}}, pyLoadLocal(v_method, "method"))) {
					v_doc = pyOr(pyCall(pyAttr(pyLoadLocal(v_params, "params"), "get"), []any{"textDocument"}, nil), func() any { return pyDictLiteral() })
					v_uri = pyCall(pyAttr(pyLoadLocal(v_doc, "doc"), "get"), []any{"uri", ""}, nil)
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_method, "method"), "endswith"), []any{"didOpen"}, nil)) {
						pySetItem(pyAttr(v_self, "documents"), pyLoadLocal(v_uri, "uri"), pyCall(pyAttr(pyLoadLocal(v_doc, "doc"), "get"), []any{"text", ""}, nil))
					} else {
						v_changes = pyOr(pyCall(pyAttr(pyLoadLocal(v_params, "params"), "get"), []any{"contentChanges"}, nil), func() any { return &pyList{items: []any{pyDictLiteral()}} })
						pySetItem(pyAttr(v_self, "documents"), pyLoadLocal(v_uri, "uri"), pyCall(pyAttr(pySubscript(pyLoadLocal(v_changes, "changes"), pyUnary("-", pyInt(1))), "get"), []any{"text", ""}, nil))
					}
					_ = pyCall(pyAttr(v_self, "_publish"), []any{pyLoadLocal(v_uri, "uri")}, nil)
					panic(pyReturnSignal{value: true})
				} else {
					if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "textDocument/didClose")) {
						v_uri = pyCall(pyAttr(pyOr(pyCall(pyAttr(pyLoadLocal(v_params, "params"), "get"), []any{"textDocument"}, nil), func() any { return pyDictLiteral() }), "get"), []any{"uri", ""}, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "documents"), "pop"), []any{pyLoadLocal(v_uri, "uri"), nil}, nil)
						_ = pyCall(pyAttr(v_self, "_send"), []any{pyDictLiteral("jsonrpc", "2.0", "method", "textDocument/publishDiagnostics", "params", pyDictLiteral("uri", pyLoadLocal(v_uri, "uri"), "diagnostics", &pyList{items: []any{}}))}, nil)
						panic(pyReturnSignal{value: true})
					} else {
						if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "shutdown")) {
							v_result = nil
						} else {
							v_uri = pyCall(pyAttr(pyOr(pyCall(pyAttr(pyLoadLocal(v_params, "params"), "get"), []any{"textDocument"}, nil), func() any { return pyDictLiteral() }), "get"), []any{"uri", ""}, nil)
							v_source = pyCall(pyAttr(pyAttr(v_self, "documents"), "get"), []any{pyLoadLocal(v_uri, "uri"), ""}, nil)
							v_position = pyOr(pyCall(pyAttr(pyLoadLocal(v_params, "params"), "get"), []any{"position"}, nil), func() any { return pyDictLiteral() })
							if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "textDocument/completion")) {
								v_result = pyCall(pyLoadGlobal(asl_lsp_completions, "completions"), []any{pyLoadLocal(v_source, "source")}, nil)
							} else {
								if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "textDocument/hover")) {
									v_result = pyCall(pyLoadGlobal(asl_lsp_hover, "hover"), []any{pyLoadLocal(v_source, "source"), pyCall(pyAttr(pyLoadLocal(v_position, "position"), "get"), []any{"line", pyInt(0)}, nil), pyCall(pyAttr(pyLoadLocal(v_position, "position"), "get"), []any{"character", pyInt(0)}, nil)}, nil)
								} else {
									if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "textDocument/documentSymbol")) {
										v_result = pyCall(pyLoadGlobal(asl_lsp_symbols, "symbols"), []any{pyLoadLocal(v_source, "source")}, nil)
									} else {
										if pyTruthy(pyEq(pyLoadLocal(v_method, "method"), "textDocument/formatting")) {
											v_formatted = pyCall(pyLoadGlobal(asl_lsp_format_source, "format_source"), []any{pyLoadLocal(v_source, "source")}, nil)
											v_lines = pyCall(pyAttr(pyLoadLocal(v_source, "source"), "splitlines"), nil, nil)
											v_result = pyCond(pyTruthy((!pyEq(pyLoadLocal(v_formatted, "formatted"), pyLoadLocal(v_source, "source")))), func() any {
												return &pyList{items: []any{pyDictLiteral("range", pyDictLiteral("start", pyDictLiteral("line", pyInt(0), "character", pyInt(0)), "end", pyDictLiteral("line", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_lines, "lines")}, nil), "character", pyInt(0))), "newText", pyLoadLocal(v_formatted, "formatted"))}}
											}, func() any { return &pyList{items: []any{}} })
										} else {
											v_result = nil
										}
									}
								}
							}
						}
					}
				}
			}
			if pyTruthy((!pyIs(pyLoadLocal(v_request_id, "request_id"), nil))) {
				_ = pyCall(pyAttr(v_self, "_send"), []any{pyDictLiteral("jsonrpc", "2.0", "id", pyLoadLocal(v_request_id, "request_id"), "result", pyLoadLocal(v_result, "result"))}, nil)
			}
			panic(pyReturnSignal{value: true})
		})
	}}, "serve": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t65_bound := pyBind("serve", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t65_bound
		var v_message any = pyUnbound
		_ = v_message
		_ = v_self
		return pyRunFunc(func() {
			for pyTruthy(true) {
				t67_code := pyRunLoopBody(func() {
					v_message = pyCall(pyAttr(v_self, "_read"), nil, nil)
					if pyTruthy(pyOr(pyIs(pyLoadLocal(v_message, "message"), nil), func() any {
						return (!pyTruthy(pyCall(pyAttr(v_self, "handle"), []any{pyLoadLocal(v_message, "message")}, nil)))
					})) {
						panic(pyReturnSignal{value: pyInt(0)})
					}
				})
				if t67_code == 1 {
					break
				}
			}
		})
	}}}, t57_classVars)
	asl_lsp_LanguageServer = t68_class
	asl_lsp_main = &pyFunc{name: "main", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t69_bound := pyBind("main", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t69_bound
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyLoadGlobal(asl_lsp_LanguageServer, "LanguageServer"), []any{pyAttr(pyAttr(pyLoadGlobal(asl_lsp_sys, "sys"), "stdin"), "buffer"), pyAttr(pyAttr(pyLoadGlobal(asl_lsp_sys, "sys"), "stdout"), "buffer")}, nil), "serve"), nil, nil)})
		})
	}}
}
