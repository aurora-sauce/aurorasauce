// 📌 生成コード: src/asl/lexer.py から gen.py で変換（手編集しない）
package main

var asl_lexer_Lexer any = pyUnbound
var asl_lexer_Token any = pyUnbound
var asl_lexer_TokenType any = pyUnbound
var asl_lexer__ASCII_DIGITS any = pyUnbound
var asl_lexer__DOUBLE any = pyUnbound
var asl_lexer__KEYWORDS any = pyUnbound
var asl_lexer__SINGLE any = pyUnbound

func aslInit_lexer() {
	__name__ := "asl.lexer"
	_ = __name__
	asl_lexer_Token = pyLoadGlobal(asl_tokens_Token, "Token")
	asl_lexer_TokenType = pyLoadGlobal(asl_tokens_TokenType, "TokenType")
	asl_lexer__ASCII_DIGITS = pyCall(pyBuiltin("frozenset"), []any{"0123456789"}, nil)
	asl_lexer__SINGLE = pyDictLiteral(";", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "SEMICOLON"), "+", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "PLUS"), "-", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "MINUS"), "*", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "STAR"), "/", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "SLASH"), "%", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "PERCENT"), "=", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "ASSIGN"), "<", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "LT"), ">", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "GT"), "(", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "LPAREN"), ")", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "RPAREN"), "{", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "LBRACE"), "}", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "RBRACE"), "[", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "LBRACKET"), "]", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "RBRACKET"), ",", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "COMMA"), ":", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "COLON"))
	asl_lexer__DOUBLE = pyDictLiteral("==", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "EQ"), "!=", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "NEQ"), "<=", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "LTE"), ">=", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "GTE"))
	asl_lexer__KEYWORDS = pyDictLiteral("say", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "SAY"), "add", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "ADD"), "if", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "IF"), "else", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "ELSE"), "repeat", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "REPEAT"), "recipe", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "RECIPE"), "serve", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "SERVE"), "ask", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "ASK"), "try", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "TRY"), "rescue", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "RESCUE"), "while", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "WHILE"), "break", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "BREAK"), "continue", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "CONTINUE"), "import", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "IMPORT"), "true", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "TRUE"), "false", pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "FALSE"))
	t1_classVars := map[string]any{}
	t34_class := pyMakeClass("Lexer", []any{}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("__init__", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_source := t2_bound[0]
		_ = v_self
		_ = v_source
		return pyRunFunc(func() {
			pySetAttr(v_self, "source", pyCall(pyAttr(v_source, "removeprefix"), []any{"\ufeff"}, nil))
			pySetAttr(v_self, "pos", pyInt(0))
			pySetAttr(v_self, "line", pyInt(1))
		})
	}}, "tokenize": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t3_bound := pyBind("tokenize", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t3_bound
		var v_char any = pyUnbound
		var v_pair any = pyUnbound
		var v_tokens any = pyUnbound
		var v_word any = pyUnbound
		_ = v_char
		_ = v_pair
		_ = v_self
		_ = v_tokens
		_ = v_word
		return pyRunFunc(func() {
			v_tokens = &pyList{items: []any{}}
			for pyTruthy(pyCompareOp("<", pyAttr(v_self, "pos"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "source")}, nil))) {
				t5_code := pyRunLoopBody(func() {
					v_char = pySubscript(pyAttr(v_self, "source"), pyAttr(v_self, "pos"))
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isspace"), nil, nil)) {
						if pyTruthy(pyContains("\n  ", pyLoadLocal(v_char, "char"))) {
							t6_obj := v_self
							pySetAttr(t6_obj, "line", pyAugAssign("+", pyAttr(t6_obj, "line"), pyInt(1)))
						}
						t7_obj := v_self
						pySetAttr(t7_obj, "pos", pyAugAssign("+", pyAttr(t7_obj, "pos"), pyInt(1)))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "#")) {
						_ = pyCall(pyAttr(v_self, "_skip_to_line_end"), nil, nil)
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyContains("<>=!", pyLoadLocal(v_char, "char"))) {
						v_pair = pySubscript(pyAttr(v_self, "source"), &pySlice{start: pyAttr(v_self, "pos"), stop: pyBinOp("+", pyAttr(v_self, "pos"), pyInt(2)), step: nil})
						if pyTruthy(pyContains(pyLoadGlobal(asl_lexer__DOUBLE, "_DOUBLE"), pyLoadLocal(v_pair, "pair"))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_tokens, "tokens"), "append"), []any{pyCall(pyLoadGlobal(asl_lexer_Token, "Token"), []any{pySubscript(pyLoadGlobal(asl_lexer__DOUBLE, "_DOUBLE"), pyLoadLocal(v_pair, "pair")), pyLoadLocal(v_pair, "pair"), pyAttr(v_self, "line")}, nil)}, nil)
							t8_obj := v_self
							pySetAttr(t8_obj, "pos", pyAugAssign("+", pyAttr(t8_obj, "pos"), pyInt(2)))
							panic(pyContinueSignal{})
						}
						if pyTruthy(pyContains(pyLoadGlobal(asl_lexer__SINGLE, "_SINGLE"), pyLoadLocal(v_char, "char"))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_tokens, "tokens"), "append"), []any{pyCall(pyLoadGlobal(asl_lexer_Token, "Token"), []any{pySubscript(pyLoadGlobal(asl_lexer__SINGLE, "_SINGLE"), pyLoadLocal(v_char, "char")), pyLoadLocal(v_char, "char"), pyAttr(v_self, "line")}, nil)}, nil)
							t9_obj := v_self
							pySetAttr(t9_obj, "pos", pyAugAssign("+", pyAttr(t9_obj, "pos"), pyInt(1)))
							panic(pyContinueSignal{})
						}
						pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_self, "line"), 0, ""), ": 使えない文字 '", pyFStrValue(pyLoadLocal(v_char, "char"), 0, ""), "' があります")}, nil))
					}
					if pyTruthy(pyContains(pyLoadGlobal(asl_lexer__SINGLE, "_SINGLE"), pyLoadLocal(v_char, "char"))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_tokens, "tokens"), "append"), []any{pyCall(pyLoadGlobal(asl_lexer_Token, "Token"), []any{pySubscript(pyLoadGlobal(asl_lexer__SINGLE, "_SINGLE"), pyLoadLocal(v_char, "char")), pyLoadLocal(v_char, "char"), pyAttr(v_self, "line")}, nil)}, nil)
						t10_obj := v_self
						pySetAttr(t10_obj, "pos", pyAugAssign("+", pyAttr(t10_obj, "pos"), pyInt(1)))
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "\"")) {
						_ = pyCall(pyAttr(pyLoadLocal(v_tokens, "tokens"), "append"), []any{pyCall(pyAttr(v_self, "_read_string"), nil, nil)}, nil)
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyContains(pyLoadGlobal(asl_lexer__ASCII_DIGITS, "_ASCII_DIGITS"), pyLoadLocal(v_char, "char"))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_tokens, "tokens"), "append"), []any{pyCall(pyAttr(v_self, "_read_number"), nil, nil)}, nil)
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyOr(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isalpha"), nil, nil), func() any { return pyEq(pyLoadLocal(v_char, "char"), "_") })) {
						v_word = pyCall(pyAttr(v_self, "_read_word"), nil, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_tokens, "tokens"), "append"), []any{pyCall(pyLoadGlobal(asl_lexer_Token, "Token"), []any{pyCall(pyAttr(pyLoadGlobal(asl_lexer__KEYWORDS, "_KEYWORDS"), "get"), []any{pyLoadLocal(v_word, "word"), pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "IDENT")}, nil), pyLoadLocal(v_word, "word"), pyAttr(v_self, "line")}, nil)}, nil)
						panic(pyContinueSignal{})
					}
					pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_self, "line"), 0, ""), ": 使えない文字 '", pyFStrValue(pyLoadLocal(v_char, "char"), 0, ""), "' があります")}, nil))
				})
				if t5_code == 1 {
					break
				}
			}
			_ = pyCall(pyAttr(pyLoadLocal(v_tokens, "tokens"), "append"), []any{pyCall(pyLoadGlobal(asl_lexer_Token, "Token"), []any{pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "EOF"), "", pyAttr(v_self, "line")}, nil)}, nil)
			panic(pyReturnSignal{value: pyLoadLocal(v_tokens, "tokens")})
		})
	}}, "_skip_to_line_end": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t11_bound := pyBind("_skip_to_line_end", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t11_bound
		_ = v_self
		return pyRunFunc(func() {
			for pyTruthy(pyAnd(pyCompareOp("<", pyAttr(v_self, "pos"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "source")}, nil)), func() any {
				return (!pyContains("\n  ", pySubscript(pyAttr(v_self, "source"), pyAttr(v_self, "pos"))))
			})) {
				t13_code := pyRunLoopBody(func() {
					t14_obj := v_self
					pySetAttr(t14_obj, "pos", pyAugAssign("+", pyAttr(t14_obj, "pos"), pyInt(1)))
				})
				if t13_code == 1 {
					break
				}
			}
		})
	}}, "_read_word": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t15_bound := pyBind("_read_word", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t15_bound
		var v_char any = pyUnbound
		var v_start any = pyUnbound
		_ = v_char
		_ = v_self
		_ = v_start
		return pyRunFunc(func() {
			v_start = pyAttr(v_self, "pos")
			for pyTruthy(pyCompareOp("<", pyAttr(v_self, "pos"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "source")}, nil))) {
				t17_code := pyRunLoopBody(func() {
					v_char = pySubscript(pyAttr(v_self, "source"), pyAttr(v_self, "pos"))
					if pyTruthy((!pyTruthy(pyOr(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isalnum"), nil, nil), func() any { return pyEq(pyLoadLocal(v_char, "char"), "_") })))) {
						panic(pyBreakSignal{})
					}
					t18_obj := v_self
					pySetAttr(t18_obj, "pos", pyAugAssign("+", pyAttr(t18_obj, "pos"), pyInt(1)))
				})
				if t17_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pySubscript(pyAttr(v_self, "source"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyAttr(v_self, "pos"), step: nil})})
		})
	}}, "_read_number": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t19_bound := pyBind("_read_number", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t19_bound
		var v_start any = pyUnbound
		_ = v_self
		_ = v_start
		return pyRunFunc(func() {
			v_start = pyAttr(v_self, "pos")
			for pyTruthy(pyAnd(pyCompareOp("<", pyAttr(v_self, "pos"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "source")}, nil)), func() any {
				return pyContains(pyLoadGlobal(asl_lexer__ASCII_DIGITS, "_ASCII_DIGITS"), pySubscript(pyAttr(v_self, "source"), pyAttr(v_self, "pos")))
			})) {
				t21_code := pyRunLoopBody(func() {
					t22_obj := v_self
					pySetAttr(t22_obj, "pos", pyAugAssign("+", pyAttr(t22_obj, "pos"), pyInt(1)))
				})
				if t21_code == 1 {
					break
				}
			}
			if pyTruthy(pyAnd(pyCompareOp("<", pyBinOp("+", pyAttr(v_self, "pos"), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "source")}, nil)), func() any {
				return pyAnd(pyEq(pySubscript(pyAttr(v_self, "source"), pyAttr(v_self, "pos")), "."), func() any {
					return pyContains(pyLoadGlobal(asl_lexer__ASCII_DIGITS, "_ASCII_DIGITS"), pySubscript(pyAttr(v_self, "source"), pyBinOp("+", pyAttr(v_self, "pos"), pyInt(1))))
				})
			})) {
				t23_obj := v_self
				pySetAttr(t23_obj, "pos", pyAugAssign("+", pyAttr(t23_obj, "pos"), pyInt(1)))
				for pyTruthy(pyAnd(pyCompareOp("<", pyAttr(v_self, "pos"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "source")}, nil)), func() any {
					return pyContains(pyLoadGlobal(asl_lexer__ASCII_DIGITS, "_ASCII_DIGITS"), pySubscript(pyAttr(v_self, "source"), pyAttr(v_self, "pos")))
				})) {
					t25_code := pyRunLoopBody(func() {
						t26_obj := v_self
						pySetAttr(t26_obj, "pos", pyAugAssign("+", pyAttr(t26_obj, "pos"), pyInt(1)))
					})
					if t25_code == 1 {
						break
					}
				}
			}
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_lexer_Token, "Token"), []any{pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "NUMBER"), pySubscript(pyAttr(v_self, "source"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyAttr(v_self, "pos"), step: nil}), pyAttr(v_self, "line")}, nil)})
		})
	}}, "_read_string": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t27_bound := pyBind("_read_string", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t27_bound
		var v_char any = pyUnbound
		var v_start any = pyUnbound
		var v_start_line any = pyUnbound
		var v_text any = pyUnbound
		_ = v_char
		_ = v_self
		_ = v_start
		_ = v_start_line
		_ = v_text
		return pyRunFunc(func() {
			v_start_line = pyAttr(v_self, "line")
			t28_obj := v_self
			pySetAttr(t28_obj, "pos", pyAugAssign("+", pyAttr(t28_obj, "pos"), pyInt(1)))
			v_start = pyAttr(v_self, "pos")
			for pyTruthy(pyCompareOp("<", pyAttr(v_self, "pos"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "source")}, nil))) {
				t30_code := pyRunLoopBody(func() {
					v_char = pySubscript(pyAttr(v_self, "source"), pyAttr(v_self, "pos"))
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "\"")) {
						v_text = pySubscript(pyAttr(v_self, "source"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyAttr(v_self, "pos"), step: nil})
						t31_obj := v_self
						pySetAttr(t31_obj, "pos", pyAugAssign("+", pyAttr(t31_obj, "pos"), pyInt(1)))
						panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_lexer_Token, "Token"), []any{pyAttr(pyLoadGlobal(asl_lexer_TokenType, "TokenType"), "STRING"), pyLoadLocal(v_text, "text"), pyLoadLocal(v_start_line, "start_line")}, nil)})
					}
					if pyTruthy(pyContains("\n  ", pyLoadLocal(v_char, "char"))) {
						t32_obj := v_self
						pySetAttr(t32_obj, "line", pyAugAssign("+", pyAttr(t32_obj, "line"), pyInt(1)))
					}
					t33_obj := v_self
					pySetAttr(t33_obj, "pos", pyAugAssign("+", pyAttr(t33_obj, "pos"), pyInt(1)))
				})
				if t30_code == 1 {
					break
				}
			}
			pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_start_line, "start_line"), 0, ""), ": unterminated string")}, nil))
		})
	}}}, t1_classVars)
	asl_lexer_Lexer = t34_class
}
