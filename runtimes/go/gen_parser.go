// 📌 生成コード: src/asl/parser.py から gen.py で変換（手編集しない）
package main

var asl_parser_AddStatement any = pyUnbound
var asl_parser_AskExpr any = pyUnbound
var asl_parser_AssignStatement any = pyUnbound
var asl_parser_BinaryExpr any = pyUnbound
var asl_parser_BoolLiteral any = pyUnbound
var asl_parser_BreakStatement any = pyUnbound
var asl_parser_CallExpr any = pyUnbound
var asl_parser_CallStatement any = pyUnbound
var asl_parser_ContinueStatement any = pyUnbound
var asl_parser_DictLiteral any = pyUnbound
var asl_parser_ExprStatement any = pyUnbound
var asl_parser_Identifier any = pyUnbound
var asl_parser_IfStatement any = pyUnbound
var asl_parser_ImportStatement any = pyUnbound
var asl_parser_IndexAssignStatement any = pyUnbound
var asl_parser_IndexExpr any = pyUnbound
var asl_parser_KEYWORDS any = pyUnbound
var asl_parser_ListLiteral any = pyUnbound
var asl_parser_NumberLiteral any = pyUnbound
var asl_parser_Parser any = pyUnbound
var asl_parser_RecipeDef any = pyUnbound
var asl_parser_RepeatStatement any = pyUnbound
var asl_parser_SayStatement any = pyUnbound
var asl_parser_ServeStatement any = pyUnbound
var asl_parser_StringLiteral any = pyUnbound
var asl_parser_Token any = pyUnbound
var asl_parser_TokenType any = pyUnbound
var asl_parser_TryStatement any = pyUnbound
var asl_parser_WhileStatement any = pyUnbound
var asl_parser__COMPARISON_TYPES any = pyUnbound
var asl_parser_math any = pyUnbound
var asl_parser_suggestion any = pyUnbound

func aslInit_parser() {
	__name__ := "asl.parser"
	_ = __name__
	asl_parser_math = pyModuleOf("math")
	asl_parser_AddStatement = pyLoadGlobal(asl_ast_AddStatement, "AddStatement")
	asl_parser_AskExpr = pyLoadGlobal(asl_ast_AskExpr, "AskExpr")
	asl_parser_AssignStatement = pyLoadGlobal(asl_ast_AssignStatement, "AssignStatement")
	asl_parser_BinaryExpr = pyLoadGlobal(asl_ast_BinaryExpr, "BinaryExpr")
	asl_parser_BoolLiteral = pyLoadGlobal(asl_ast_BoolLiteral, "BoolLiteral")
	asl_parser_BreakStatement = pyLoadGlobal(asl_ast_BreakStatement, "BreakStatement")
	asl_parser_CallExpr = pyLoadGlobal(asl_ast_CallExpr, "CallExpr")
	asl_parser_CallStatement = pyLoadGlobal(asl_ast_CallStatement, "CallStatement")
	asl_parser_ContinueStatement = pyLoadGlobal(asl_ast_ContinueStatement, "ContinueStatement")
	asl_parser_DictLiteral = pyLoadGlobal(asl_ast_DictLiteral, "DictLiteral")
	asl_parser_ExprStatement = pyLoadGlobal(asl_ast_ExprStatement, "ExprStatement")
	asl_parser_Identifier = pyLoadGlobal(asl_ast_Identifier, "Identifier")
	asl_parser_IfStatement = pyLoadGlobal(asl_ast_IfStatement, "IfStatement")
	asl_parser_ImportStatement = pyLoadGlobal(asl_ast_ImportStatement, "ImportStatement")
	asl_parser_IndexAssignStatement = pyLoadGlobal(asl_ast_IndexAssignStatement, "IndexAssignStatement")
	asl_parser_IndexExpr = pyLoadGlobal(asl_ast_IndexExpr, "IndexExpr")
	asl_parser_ListLiteral = pyLoadGlobal(asl_ast_ListLiteral, "ListLiteral")
	asl_parser_NumberLiteral = pyLoadGlobal(asl_ast_NumberLiteral, "NumberLiteral")
	asl_parser_RecipeDef = pyLoadGlobal(asl_ast_RecipeDef, "RecipeDef")
	asl_parser_RepeatStatement = pyLoadGlobal(asl_ast_RepeatStatement, "RepeatStatement")
	asl_parser_SayStatement = pyLoadGlobal(asl_ast_SayStatement, "SayStatement")
	asl_parser_ServeStatement = pyLoadGlobal(asl_ast_ServeStatement, "ServeStatement")
	asl_parser_StringLiteral = pyLoadGlobal(asl_ast_StringLiteral, "StringLiteral")
	asl_parser_TryStatement = pyLoadGlobal(asl_ast_TryStatement, "TryStatement")
	asl_parser_WhileStatement = pyLoadGlobal(asl_ast_WhileStatement, "WhileStatement")
	asl_parser_KEYWORDS = pyLoadGlobal(asl_suggestions_KEYWORDS, "KEYWORDS")
	asl_parser_suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	asl_parser_Token = pyLoadGlobal(asl_tokens_Token, "Token")
	asl_parser_TokenType = pyLoadGlobal(asl_tokens_TokenType, "TokenType")
	asl_parser__COMPARISON_TYPES = pyCall(pyBuiltin("frozenset"), []any{pySetLiteral(pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "EQ"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "NEQ"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LT"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LTE"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "GT"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "GTE"))}, nil)
	t1_classVars := map[string]any{}
	t72_class := pyMakeClass("Parser", []any{}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("__init__", []string{"tokens"}, []any{}, []string{"expression_statements"}, []any{false}, args, kwargs)
		_ = t2_bound
		v_tokens := t2_bound[0]
		v_expression_statements := t2_bound[1]
		_ = v_expression_statements
		_ = v_self
		_ = v_tokens
		return pyRunFunc(func() {
			pySetAttr(v_self, "tokens", v_tokens)
			pySetAttr(v_self, "index", pyInt(0))
			pySetAttr(v_self, "expression_statements", v_expression_statements)
			pySetAttr(v_self, "block_depth", pyInt(0))
			pySetAttr(v_self, "in_recipe", false)
			pySetAttr(v_self, "loop_depth", pyInt(0))
		})
	}}, "parse": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t3_bound := pyBind("parse", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t3_bound
		var v_program any = pyUnbound
		_ = v_program
		_ = v_self
		return pyRunFunc(func() {
			v_program = &pyList{items: []any{}}
			for pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "EOF")}, nil)))) {
				t5_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(pyLoadLocal(v_program, "program"), "append"), []any{pyCall(pyAttr(v_self, "_statement"), nil, nil)}, nil)
				})
				if t5_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_program, "program")})
		})
	}}, "_statement": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t6_bound := pyBind("_statement", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t6_bound
		var v_token any = pyUnbound
		var v_value any = pyUnbound
		_ = v_self
		_ = v_token
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "SAY")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_say"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ADD")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_add"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT")}, nil)) {
				if pyTruthy(pyAnd(pyIs(pyCall(pyAttr(v_self, "_peek_type"), nil, nil), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACKET")), func() any {
					return pyOr((!pyTruthy(pyAttr(v_self, "expression_statements"))), func() any { return pyCall(pyAttr(v_self, "_is_index_assignment"), nil, nil) })
				})) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_index_assign"), nil, nil)})
				}
				if pyTruthy(pyAnd(pyAttr(v_self, "expression_statements"), func() any {
					return (!pyIs(pyCall(pyAttr(v_self, "_peek_type"), nil, nil), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ASSIGN")))
				})) {
					v_value = pyCall(pyAttr(v_self, "_expression"), nil, nil)
					_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
					panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_ExprStatement, "ExprStatement"), []any{pyLoadLocal(v_value, "value")}, nil)})
				}
				if pyTruthy(pyIs(pyCall(pyAttr(v_self, "_peek_type"), nil, nil), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LPAREN"))) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_call_statement"), nil, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_assign"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IF")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_if"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "REPEAT")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_repeat"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RECIPE")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_recipe"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "SERVE")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_serve"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "TRY")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_try"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "WHILE")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_while"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "BREAK")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_break"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "CONTINUE")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_continue"), nil, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IMPORT")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_import"), nil, nil)})
			}
			if pyTruthy(pyAttr(v_self, "expression_statements")) {
				v_value = pyCall(pyAttr(v_self, "_expression"), nil, nil)
				_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_ExprStatement, "ExprStatement"), []any{pyLoadLocal(v_value, "value")}, nil)})
			}
			v_token = pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index"))
			pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_token, "token"), "line"), 0, ""), ": 文は say / add / 代入 / 呼び出し / if / repeat / recipe / serve / try / while / break / continue / import から始めてください")}, nil))
		})
	}}, "_say": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t7_bound := pyBind("_say", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t7_bound
		var v_value any = pyUnbound
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "SAY"), "say の後に式が必要です"}, nil)
			v_value = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_SayStatement, "SayStatement"), []any{pyLoadLocal(v_value, "value")}, nil)})
		})
	}}, "_add": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t8_bound := pyBind("_add", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t8_bound
		var v_keyword any = pyUnbound
		var v_name any = pyUnbound
		var v_value any = pyUnbound
		_ = v_keyword
		_ = v_name
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ADD"), "add の後に変数名が必要です"}, nil)
			v_name = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT"), "add の後に変数名が必要です"}, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ASSIGN"), "変数名の後に '=' が必要です"}, nil)
			v_value = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_AddStatement, "AddStatement"), []any{pyAttr(pyLoadLocal(v_name, "name"), "lexeme"), pyLoadLocal(v_value, "value"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_assign": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t9_bound := pyBind("_assign", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t9_bound
		var v_hint any = pyUnbound
		var v_name any = pyUnbound
		var v_value any = pyUnbound
		_ = v_hint
		_ = v_name
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_name = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT"), "代入には変数名が必要です"}, nil)
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ASSIGN")}, nil)))) {
				v_hint = pyCall(pyLoadGlobal(asl_parser_suggestion, "suggestion"), []any{pyAttr(pyLoadLocal(v_name, "name"), "lexeme"), pyLoadGlobal(asl_parser_KEYWORDS, "KEYWORDS")}, nil)
				if pyTruthy(pyLoadLocal(v_hint, "hint")) {
					pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_name, "name"), "line"), 0, ""), ": '", pyFStrValue(pyAttr(pyLoadLocal(v_name, "name"), "lexeme"), 0, ""), "' から始まる文はありません", pyFStrValue(pyLoadLocal(v_hint, "hint"), 0, ""))}, nil))
				}
			}
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ASSIGN"), "変数名の後に '=' が必要です"}, nil)
			v_value = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_AssignStatement, "AssignStatement"), []any{pyAttr(pyLoadLocal(v_name, "name"), "lexeme"), pyLoadLocal(v_value, "value"), pyAttr(pyLoadLocal(v_name, "name"), "line")}, nil)})
		})
	}}, "_is_index_assignment": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t10_bound := pyBind("_is_index_assignment", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t10_bound
		var v_depth any = pyUnbound
		var v_index any = pyUnbound
		var v_token_type any = pyUnbound
		_ = v_depth
		_ = v_index
		_ = v_self
		_ = v_token_type
		return pyRunFunc(func() {
			v_index = pyBinOp("+", pyAttr(v_self, "index"), pyInt(1))
			for pyTruthy(pyAnd(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "tokens")}, nil)), func() any {
				return pyIs(pyAttr(pySubscript(pyAttr(v_self, "tokens"), pyLoadLocal(v_index, "index")), "type"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACKET"))
			})) {
				t12_code := pyRunLoopBody(func() {
					v_depth = pyInt(0)
					t13_broke := false
					for pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "tokens")}, nil))) {
						t14_code := pyRunLoopBody(func() {
							v_token_type = pyAttr(pySubscript(pyAttr(v_self, "tokens"), pyLoadLocal(v_index, "index")), "type")
							v_index = pyAugAssign("+", pyLoadLocal(v_index, "index"), pyInt(1))
							if pyTruthy(pyIs(pyLoadLocal(v_token_type, "token_type"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACKET"))) {
								v_depth = pyAugAssign("+", pyLoadLocal(v_depth, "depth"), pyInt(1))
							} else {
								if pyTruthy(pyIs(pyLoadLocal(v_token_type, "token_type"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACKET"))) {
									v_depth = pyAugAssign("-", pyLoadLocal(v_depth, "depth"), pyInt(1))
									if pyTruthy(pyEq(pyLoadLocal(v_depth, "depth"), pyInt(0))) {
										panic(pyBreakSignal{})
									}
								} else {
									if pyTruthy(pyIs(pyLoadLocal(v_token_type, "token_type"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "EOF"))) {
										panic(pyReturnSignal{value: false})
									}
								}
							}
						})
						if t14_code == 1 {
							t13_broke = true
							break
						}
					}
					if !t13_broke {
						panic(pyReturnSignal{value: false})
					}
				})
				if t12_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyAnd(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "tokens")}, nil)), func() any {
				return pyIs(pyAttr(pySubscript(pyAttr(v_self, "tokens"), pyLoadLocal(v_index, "index")), "type"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ASSIGN"))
			})})
		})
	}}, "_index_assign": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t15_bound := pyBind("_index_assign", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t15_bound
		var v_bracket any = pyUnbound
		var v_index any = pyUnbound
		var v_name any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_bracket
		_ = v_index
		_ = v_name
		_ = v_self
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			v_name = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT"), "代入には変数名が必要です"}, nil)
			v_target = pyCall(pyLoadGlobal(asl_parser_Identifier, "Identifier"), []any{pyAttr(pyLoadLocal(v_name, "name"), "lexeme"), pyAttr(pyLoadLocal(v_name, "name"), "line")}, nil)
			for pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACKET")}, nil)) {
				t17_code := pyRunLoopBody(func() {
					v_bracket = pyCall(pyAttr(v_self, "_take"), nil, nil)
					v_index = pyCall(pyAttr(v_self, "_expression"), nil, nil)
					_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACKET"), "']' が必要です"}, nil)
					v_target = pyCall(pyLoadGlobal(asl_parser_IndexExpr, "IndexExpr"), []any{pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index"), pyAttr(pyLoadLocal(v_bracket, "bracket"), "line")}, nil)
				})
				if t17_code == 1 {
					break
				}
			}
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ASSIGN"), "要素の書き換えには '=' が必要です"}, nil)
			v_value = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_target, "target"), pyLoadGlobal(asl_parser_IndexExpr, "IndexExpr")}, nil)), nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_IndexAssignStatement, "IndexAssignStatement"), []any{pyAttr(pyLoadLocal(v_target, "target"), "target"), pyAttr(pyLoadLocal(v_target, "target"), "index"), pyLoadLocal(v_value, "value"), pyAttr(pyLoadLocal(v_target, "target"), "line")}, nil)})
		})
	}}, "_if": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t18_bound := pyBind("_if", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t18_bound
		var v_condition any = pyUnbound
		var v_else_branch any = pyUnbound
		var v_keyword any = pyUnbound
		var v_then_branch any = pyUnbound
		_ = v_condition
		_ = v_else_branch
		_ = v_keyword
		_ = v_self
		_ = v_then_branch
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IF"), "if の後に条件が必要です"}, nil)
			v_condition = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE"), "条件の後に '{' が必要です"}, nil)
			v_then_branch = pyCall(pyAttr(v_self, "_block"), nil, nil)
			v_else_branch = nil
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ELSE")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
				_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE"), "else の後に '{' が必要です"}, nil)
				v_else_branch = pyCall(pyAttr(v_self, "_block"), nil, nil)
			}
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_IfStatement, "IfStatement"), []any{pyLoadLocal(v_condition, "condition"), pyLoadLocal(v_then_branch, "then_branch"), pyLoadLocal(v_else_branch, "else_branch"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_repeat": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t19_bound := pyBind("_repeat", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t19_bound
		var v_body any = pyUnbound
		var v_count any = pyUnbound
		var v_keyword any = pyUnbound
		_ = v_body
		_ = v_count
		_ = v_keyword
		_ = v_self
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "REPEAT"), "repeat の後に回数が必要です"}, nil)
			v_count = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE"), "回数の後に '{' が必要です"}, nil)
			v_body = pyCall(pyAttr(v_self, "_loop_block"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_RepeatStatement, "RepeatStatement"), []any{pyLoadLocal(v_count, "count"), pyLoadLocal(v_body, "body"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_while": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t20_bound := pyBind("_while", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t20_bound
		var v_body any = pyUnbound
		var v_condition any = pyUnbound
		var v_keyword any = pyUnbound
		_ = v_body
		_ = v_condition
		_ = v_keyword
		_ = v_self
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "WHILE"), "while の後に条件が必要です"}, nil)
			v_condition = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE"), "条件の後に '{' が必要です"}, nil)
			v_body = pyCall(pyAttr(v_self, "_loop_block"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_WhileStatement, "WhileStatement"), []any{pyLoadLocal(v_condition, "condition"), pyLoadLocal(v_body, "body"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_loop_block": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t21_bound := pyBind("_loop_block", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t21_bound
		_ = v_self
		return pyRunFunc(func() {
			t22_obj := v_self
			pySetAttr(t22_obj, "loop_depth", pyAugAssign("+", pyAttr(t22_obj, "loop_depth"), pyInt(1)))
			func() {
				defer func() {
					t24_obj := v_self
					pySetAttr(t24_obj, "loop_depth", pyAugAssign("-", pyAttr(t24_obj, "loop_depth"), pyInt(1)))
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_block"), nil, nil)})
			}()
		})
	}}, "_break": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t25_bound := pyBind("_break", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t25_bound
		var v_keyword any = pyUnbound
		_ = v_keyword
		_ = v_self
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "BREAK"), "break の後に ';' が必要です"}, nil)
			if pyTruthy(pyEq(pyAttr(v_self, "loop_depth"), pyInt(0))) {
				pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_keyword, "keyword"), "line"), 0, ""), ": break は繰り返し（repeat / while）の中で使ってください")}, nil))
			}
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_BreakStatement, "BreakStatement"), []any{pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_continue": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t26_bound := pyBind("_continue", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t26_bound
		var v_keyword any = pyUnbound
		_ = v_keyword
		_ = v_self
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "CONTINUE"), "continue の後に ';' が必要です"}, nil)
			if pyTruthy(pyEq(pyAttr(v_self, "loop_depth"), pyInt(0))) {
				pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_keyword, "keyword"), "line"), 0, ""), ": continue は繰り返し（repeat / while）の中で使ってください")}, nil))
			}
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_ContinueStatement, "ContinueStatement"), []any{pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_recipe": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t27_bound := pyBind("_recipe", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t27_bound
		var v_body any = pyUnbound
		var v_keyword any = pyUnbound
		var v_name any = pyUnbound
		var v_outer_loop_depth any = pyUnbound
		var v_parameters any = pyUnbound
		_ = v_body
		_ = v_keyword
		_ = v_name
		_ = v_outer_loop_depth
		_ = v_parameters
		_ = v_self
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RECIPE"), "recipe の後に名前が必要です"}, nil)
			if pyTruthy(pyCompareOp(">", pyAttr(v_self, "block_depth"), pyInt(0))) {
				pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_keyword, "keyword"), "line"), 0, ""), ": recipe はプログラムの一番外側で定義してください")}, nil))
			}
			v_name = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT"), "recipe の後に名前が必要です"}, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LPAREN"), "レシピ名の後に '(' が必要です"}, nil)
			v_parameters = pyCall(pyAttr(v_self, "_parameters"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RPAREN"), "')' が必要です"}, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE"), "引数の後に '{' が必要です"}, nil)
			pySetAttr(v_self, "in_recipe", true)
			v_outer_loop_depth = pyAttr(v_self, "loop_depth")
			pySetAttr(v_self, "loop_depth", pyInt(0))
			func() {
				defer func() {
					pySetAttr(v_self, "in_recipe", false)
					pySetAttr(v_self, "loop_depth", pyLoadLocal(v_outer_loop_depth, "outer_loop_depth"))
				}()
				v_body = pyCall(pyAttr(v_self, "_block"), nil, nil)
			}()
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_RecipeDef, "RecipeDef"), []any{pyAttr(pyLoadLocal(v_name, "name"), "lexeme"), pyLoadLocal(v_parameters, "parameters"), pyLoadLocal(v_body, "body"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_parameters": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t29_bound := pyBind("_parameters", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t29_bound
		var v_parameter any = pyUnbound
		var v_parameters any = pyUnbound
		_ = v_parameter
		_ = v_parameters
		_ = v_self
		return pyRunFunc(func() {
			v_parameters = &pyList{items: []any{}}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RPAREN")}, nil)) {
				panic(pyReturnSignal{value: pyLoadLocal(v_parameters, "parameters")})
			}
			for pyTruthy(true) {
				t31_code := pyRunLoopBody(func() {
					v_parameter = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT"), "引数には名前が必要です"}, nil)
					if pyTruthy(pyContains(pyLoadLocal(v_parameters, "parameters"), pyAttr(pyLoadLocal(v_parameter, "parameter"), "lexeme"))) {
						pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_parameter, "parameter"), "line"), 0, ""), ": 引数 '", pyFStrValue(pyAttr(pyLoadLocal(v_parameter, "parameter"), "lexeme"), 0, ""), "' が重なっています")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_parameters, "parameters"), "append"), []any{pyAttr(pyLoadLocal(v_parameter, "parameter"), "lexeme")}, nil)
					if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "COMMA")}, nil)))) {
						panic(pyReturnSignal{value: pyLoadLocal(v_parameters, "parameters")})
					}
					_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
				})
				if t31_code == 1 {
					break
				}
			}
		})
	}}, "_serve": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t32_bound := pyBind("_serve", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t32_bound
		var v_keyword any = pyUnbound
		var v_value any = pyUnbound
		_ = v_keyword
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "SERVE"), "serve の後に式が必要です"}, nil)
			if pyTruthy((!pyTruthy(pyAttr(v_self, "in_recipe")))) {
				pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_keyword, "keyword"), "line"), 0, ""), ": serve はレシピの中で使ってください")}, nil))
			}
			v_value = pyCall(pyAttr(v_self, "_expression"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_ServeStatement, "ServeStatement"), []any{pyLoadLocal(v_value, "value"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_try": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t33_bound := pyBind("_try", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t33_bound
		var v_body any = pyUnbound
		var v_error_name any = pyUnbound
		var v_keyword any = pyUnbound
		var v_rescue_body any = pyUnbound
		_ = v_body
		_ = v_error_name
		_ = v_keyword
		_ = v_rescue_body
		_ = v_self
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "TRY"), "try の後に '{' が必要です"}, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE"), "try の後に '{' が必要です"}, nil)
			v_body = pyCall(pyAttr(v_self, "_block"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RESCUE"), "try のブロックの後に rescue が必要です"}, nil)
			v_error_name = nil
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT")}, nil)) {
				v_error_name = pyAttr(pyCall(pyAttr(v_self, "_take"), nil, nil), "lexeme")
			}
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE"), "rescue の後に '{' が必要です"}, nil)
			v_rescue_body = pyCall(pyAttr(v_self, "_block"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_TryStatement, "TryStatement"), []any{pyLoadLocal(v_body, "body"), pyLoadLocal(v_error_name, "error_name"), pyLoadLocal(v_rescue_body, "rescue_body"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_import": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t34_bound := pyBind("_import", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t34_bound
		var v_keyword any = pyUnbound
		var v_path any = pyUnbound
		_ = v_keyword
		_ = v_path
		_ = v_self
		return pyRunFunc(func() {
			v_keyword = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IMPORT"), "import の後にファイル名が必要です"}, nil)
			if pyTruthy(pyCompareOp(">", pyAttr(v_self, "block_depth"), pyInt(0))) {
				pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_keyword, "keyword"), "line"), 0, ""), ": import はプログラムの一番外側で書いてください")}, nil))
			}
			v_path = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "STRING"), "import の後にファイル名を文字列で書いてください（例: import \"recipes.asl\";）"}, nil)
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_ImportStatement, "ImportStatement"), []any{pyAttr(pyLoadLocal(v_path, "path"), "lexeme"), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
		})
	}}, "_call_statement": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t35_bound := pyBind("_call_statement", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t35_bound
		var v_call any = pyUnbound
		_ = v_call
		_ = v_self
		return pyRunFunc(func() {
			v_call = pyCall(pyAttr(v_self, "_call"), nil, nil)
			_ = pyCall(pyAttr(v_self, "_semicolon"), nil, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_CallStatement, "CallStatement"), []any{pyLoadLocal(v_call, "call")}, nil)})
		})
	}}, "_call": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t36_bound := pyBind("_call", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t36_bound
		var v_arguments any = pyUnbound
		var v_name any = pyUnbound
		_ = v_arguments
		_ = v_name
		_ = v_self
		return pyRunFunc(func() {
			v_name = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT"), "呼び出しにはレシピ名が必要です"}, nil)
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LPAREN"), "レシピ名の後に '(' が必要です"}, nil)
			v_arguments = &pyList{items: []any{}}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RPAREN")}, nil)))) {
				for pyTruthy(true) {
					t38_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_arguments, "arguments"), "append"), []any{pyCall(pyAttr(v_self, "_expression"), nil, nil)}, nil)
						if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "COMMA")}, nil)))) {
							panic(pyBreakSignal{})
						}
						_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
					})
					if t38_code == 1 {
						break
					}
				}
			}
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RPAREN"), "')' が必要です"}, nil)
			panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_CallExpr, "CallExpr"), []any{pyAttr(pyLoadLocal(v_name, "name"), "lexeme"), pyLoadLocal(v_arguments, "arguments"), pyAttr(pyLoadLocal(v_name, "name"), "line")}, nil)})
		})
	}}, "_block": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t39_bound := pyBind("_block", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t39_bound
		var v_statements any = pyUnbound
		var v_token any = pyUnbound
		_ = v_self
		_ = v_statements
		_ = v_token
		return pyRunFunc(func() {
			v_statements = &pyList{items: []any{}}
			t40_obj := v_self
			pySetAttr(t40_obj, "block_depth", pyAugAssign("+", pyAttr(t40_obj, "block_depth"), pyInt(1)))
			func() {
				defer func() {
					t42_obj := v_self
					pySetAttr(t42_obj, "block_depth", pyAugAssign("-", pyAttr(t42_obj, "block_depth"), pyInt(1)))
				}()
				for pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACE")}, nil)))) {
					t44_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "EOF")}, nil)) {
							v_token = pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index"))
							pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_token, "token"), "line"), 0, ""), ": '}' が必要です")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_statements, "statements"), "append"), []any{pyCall(pyAttr(v_self, "_statement"), nil, nil)}, nil)
					})
					if t44_code == 1 {
						break
					}
				}
			}()
			_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACE"), "'}' が必要です"}, nil)
			panic(pyReturnSignal{value: pyLoadLocal(v_statements, "statements")})
		})
	}}, "_expression": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t45_bound := pyBind("_expression", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t45_bound
		_ = v_self
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_comparison"), nil, nil)})
		})
	}}, "_comparison": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t46_bound := pyBind("_comparison", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t46_bound
		var v_node any = pyUnbound
		var v_operator any = pyUnbound
		var v_right any = pyUnbound
		_ = v_node
		_ = v_operator
		_ = v_right
		_ = v_self
		return pyRunFunc(func() {
			v_node = pyCall(pyAttr(v_self, "_additive"), nil, nil)
			for pyTruthy(pyContains(pyLoadGlobal(asl_parser__COMPARISON_TYPES, "_COMPARISON_TYPES"), pyAttr(pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index")), "type"))) {
				t48_code := pyRunLoopBody(func() {
					v_operator = pyCall(pyAttr(v_self, "_take"), nil, nil)
					v_right = pyCall(pyAttr(v_self, "_additive"), nil, nil)
					v_node = pyCall(pyLoadGlobal(asl_parser_BinaryExpr, "BinaryExpr"), []any{pyLoadLocal(v_node, "node"), pyAttr(pyLoadLocal(v_operator, "operator"), "lexeme"), pyLoadLocal(v_right, "right"), pyAttr(pyLoadLocal(v_operator, "operator"), "line")}, nil)
				})
				if t48_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_node, "node")})
		})
	}}, "_additive": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t49_bound := pyBind("_additive", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t49_bound
		var v_node any = pyUnbound
		var v_operator any = pyUnbound
		var v_right any = pyUnbound
		_ = v_node
		_ = v_operator
		_ = v_right
		_ = v_self
		return pyRunFunc(func() {
			v_node = pyCall(pyAttr(v_self, "_multiplicative"), nil, nil)
			for pyTruthy(pyOr(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "PLUS")}, nil), func() any {
				return pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "MINUS")}, nil)
			})) {
				t51_code := pyRunLoopBody(func() {
					v_operator = pyCall(pyAttr(v_self, "_take"), nil, nil)
					v_right = pyCall(pyAttr(v_self, "_multiplicative"), nil, nil)
					v_node = pyCall(pyLoadGlobal(asl_parser_BinaryExpr, "BinaryExpr"), []any{pyLoadLocal(v_node, "node"), pyAttr(pyLoadLocal(v_operator, "operator"), "lexeme"), pyLoadLocal(v_right, "right"), pyAttr(pyLoadLocal(v_operator, "operator"), "line")}, nil)
				})
				if t51_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_node, "node")})
		})
	}}, "_multiplicative": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t52_bound := pyBind("_multiplicative", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t52_bound
		var v_node any = pyUnbound
		var v_operator any = pyUnbound
		var v_right any = pyUnbound
		_ = v_node
		_ = v_operator
		_ = v_right
		_ = v_self
		return pyRunFunc(func() {
			v_node = pyCall(pyAttr(v_self, "_factor"), nil, nil)
			for pyTruthy(pyOr(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "STAR")}, nil), func() any {
				return pyOr(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "SLASH")}, nil), func() any {
					return pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "PERCENT")}, nil)
				})
			})) {
				t54_code := pyRunLoopBody(func() {
					v_operator = pyCall(pyAttr(v_self, "_take"), nil, nil)
					v_right = pyCall(pyAttr(v_self, "_factor"), nil, nil)
					v_node = pyCall(pyLoadGlobal(asl_parser_BinaryExpr, "BinaryExpr"), []any{pyLoadLocal(v_node, "node"), pyAttr(pyLoadLocal(v_operator, "operator"), "lexeme"), pyLoadLocal(v_right, "right"), pyAttr(pyLoadLocal(v_operator, "operator"), "line")}, nil)
				})
				if t54_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_node, "node")})
		})
	}}, "_factor": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t55_bound := pyBind("_factor", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t55_bound
		var v_bracket any = pyUnbound
		var v_index any = pyUnbound
		var v_node any = pyUnbound
		_ = v_bracket
		_ = v_index
		_ = v_node
		_ = v_self
		return pyRunFunc(func() {
			v_node = pyCall(pyAttr(v_self, "_primary"), nil, nil)
			for pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACKET")}, nil)) {
				t57_code := pyRunLoopBody(func() {
					v_bracket = pyCall(pyAttr(v_self, "_take"), nil, nil)
					v_index = pyCall(pyAttr(v_self, "_expression"), nil, nil)
					_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACKET"), "']' が必要です"}, nil)
					v_node = pyCall(pyLoadGlobal(asl_parser_IndexExpr, "IndexExpr"), []any{pyLoadLocal(v_node, "node"), pyLoadLocal(v_index, "index"), pyAttr(pyLoadLocal(v_bracket, "bracket"), "line")}, nil)
				})
				if t57_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_node, "node")})
		})
	}}, "_primary": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t58_bound := pyBind("_primary", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t58_bound
		var v_brace any = pyUnbound
		var v_bracket any = pyUnbound
		var v_elements any = pyUnbound
		var v_entries any = pyUnbound
		var v_inner any = pyUnbound
		var v_key any = pyUnbound
		var v_keyword any = pyUnbound
		var v_operand any = pyUnbound
		var v_operator any = pyUnbound
		var v_token any = pyUnbound
		_ = v_brace
		_ = v_bracket
		_ = v_elements
		_ = v_entries
		_ = v_inner
		_ = v_key
		_ = v_keyword
		_ = v_operand
		_ = v_operator
		_ = v_self
		_ = v_token
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "ASK")}, nil)) {
				v_keyword = pyCall(pyAttr(v_self, "_take"), nil, nil)
				if pyTruthy(pyContains(&pyTuple{items: []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "SEMICOLON"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RPAREN"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACE"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACKET"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "COMMA"), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "EOF")}}, pyAttr(pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index")), "type"))) {
					pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_keyword, "keyword"), "line"), 0, ""), ": ask の後に質問が必要です")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_AskExpr, "AskExpr"), []any{pyCall(pyAttr(v_self, "_factor"), nil, nil), pyAttr(pyLoadLocal(v_keyword, "keyword"), "line")}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "MINUS")}, nil)) {
				v_operator = pyCall(pyAttr(v_self, "_take"), nil, nil)
				v_operand = pyCall(pyAttr(v_self, "_factor"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_BinaryExpr, "BinaryExpr"), []any{pyCall(pyLoadGlobal(asl_parser_NumberLiteral, "NumberLiteral"), []any{pyInt(0)}, nil), "-", pyLoadLocal(v_operand, "operand"), pyAttr(pyLoadLocal(v_operator, "operator"), "line")}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "NUMBER")}, nil)) {
				v_token = pyCall(pyAttr(v_self, "_take"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_NumberLiteral, "NumberLiteral"), []any{pyCall(pyAttr(v_self, "_number_value"), []any{pyLoadLocal(v_token, "token")}, nil)}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "STRING")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_StringLiteral, "StringLiteral"), []any{pyAttr(pyCall(pyAttr(v_self, "_take"), nil, nil), "lexeme")}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "TRUE")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_BoolLiteral, "BoolLiteral"), []any{true}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "FALSE")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_BoolLiteral, "BoolLiteral"), []any{false}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "IDENT")}, nil)) {
				if pyTruthy(pyIs(pyCall(pyAttr(v_self, "_peek_type"), nil, nil), pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LPAREN"))) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_call"), nil, nil)})
				}
				v_token = pyCall(pyAttr(v_self, "_take"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_Identifier, "Identifier"), []any{pyAttr(pyLoadLocal(v_token, "token"), "lexeme"), pyAttr(pyLoadLocal(v_token, "token"), "line")}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACE")}, nil)) {
				v_brace = pyCall(pyAttr(v_self, "_take"), nil, nil)
				v_entries = &pyList{items: []any{}}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACE")}, nil)))) {
					for pyTruthy(true) {
						t60_code := pyRunLoopBody(func() {
							v_key = pyCall(pyAttr(v_self, "_expression"), nil, nil)
							_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "COLON"), "キーの後に ':' が必要です"}, nil)
							_ = pyCall(pyAttr(pyLoadLocal(v_entries, "entries"), "append"), []any{&pyTuple{items: []any{pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_expression"), nil, nil)}}}, nil)
							if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "COMMA")}, nil)))) {
								panic(pyBreakSignal{})
							}
							_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
							if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACE")}, nil)) {
								panic(pyBreakSignal{})
							}
						})
						if t60_code == 1 {
							break
						}
					}
				}
				_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACE"), "'}' が必要です"}, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_DictLiteral, "DictLiteral"), []any{pyLoadLocal(v_entries, "entries"), pyAttr(pyLoadLocal(v_brace, "brace"), "line")}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LBRACKET")}, nil)) {
				v_bracket = pyCall(pyAttr(v_self, "_take"), nil, nil)
				v_elements = &pyList{items: []any{}}
				if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACKET")}, nil)))) {
					for pyTruthy(true) {
						t62_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_elements, "elements"), "append"), []any{pyCall(pyAttr(v_self, "_expression"), nil, nil)}, nil)
							if pyTruthy((!pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "COMMA")}, nil)))) {
								panic(pyBreakSignal{})
							}
							_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
							if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACKET")}, nil)) {
								panic(pyBreakSignal{})
							}
						})
						if t62_code == 1 {
							break
						}
					}
				}
				_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RBRACKET"), "']' が必要です"}, nil)
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_parser_ListLiteral, "ListLiteral"), []any{pyLoadLocal(v_elements, "elements"), pyAttr(pyLoadLocal(v_bracket, "bracket"), "line")}, nil)})
			}
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "LPAREN")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
				v_inner = pyCall(pyAttr(v_self, "_expression"), nil, nil)
				_ = pyCall(pyAttr(v_self, "_expect"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "RPAREN"), "')' が必要です"}, nil)
				panic(pyReturnSignal{value: pyLoadLocal(v_inner, "inner")})
			}
			v_token = pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index"))
			pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_token, "token"), "line"), 0, ""), ": 式が必要です")}, nil))
		})
	}}, "_number_value": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t63_bound := pyBind("_number_value", []string{"token"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t63_bound
		v_token := t63_bound[0]
		var v_value any = pyUnbound
		_ = v_token
		_ = v_value
		return pyRunFunc(func() {
			func() {
				defer func() {
					t65_exc := recover()
					if t65_exc == nil {
						return
					}
					if pyExcMatches(t65_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t65_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_token, "line"), 0, ""), ": 数値が大きすぎます")}, nil))
						return
					}
					panic(t65_exc)
				}()
				v_value = pyCond(pyTruthy(pyContains(pyAttr(v_token, "lexeme"), ".")), func() any { return pyCall(pyBuiltin("float"), []any{pyAttr(v_token, "lexeme")}, nil) }, func() any { return pyCall(pyBuiltin("int"), []any{pyAttr(v_token, "lexeme")}, nil) })
			}()
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_value, "value"), pyBuiltin("float")}, nil), func() any {
				return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl_parser_math, "math"), "isfinite"), []any{pyLoadLocal(v_value, "value")}, nil)))
			})) {
				pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_token, "line"), 0, ""), ": 数値が大きすぎます")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
		})
	}}, "_semicolon": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t66_bound := pyBind("_semicolon", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t66_bound
		var v_token any = pyUnbound
		_ = v_self
		_ = v_token
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "SEMICOLON")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_take"), nil, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyAnd(pyAttr(v_self, "expression_statements"), func() any {
				return pyCall(pyAttr(v_self, "_at"), []any{pyAttr(pyLoadGlobal(asl_parser_TokenType, "TokenType"), "EOF")}, nil)
			})) {
				panic(pyReturnSignal{value: nil})
			}
			v_token = pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index"))
			pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_token, "token"), "line"), 0, ""), ": ';' が必要です")}, nil))
		})
	}}, "_expect": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t67_bound := pyBind("_expect", []string{"token_type", "message"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t67_bound
		v_token_type := t67_bound[0]
		v_message := t67_bound[1]
		var v_token any = pyUnbound
		_ = v_message
		_ = v_self
		_ = v_token
		_ = v_token_type
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_self, "_at"), []any{v_token_type}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_take"), nil, nil)})
			}
			v_token = pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index"))
			pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_token, "token"), "line"), 0, ""), ": ", pyFStrValue(v_message, 0, ""))}, nil))
		})
	}}, "_take": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t68_bound := pyBind("_take", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t68_bound
		var v_token any = pyUnbound
		_ = v_self
		_ = v_token
		return pyRunFunc(func() {
			v_token = pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index"))
			t69_obj := v_self
			pySetAttr(t69_obj, "index", pyAugAssign("+", pyAttr(t69_obj, "index"), pyInt(1)))
			panic(pyReturnSignal{value: pyLoadLocal(v_token, "token")})
		})
	}}, "_at": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t70_bound := pyBind("_at", []string{"token_type"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t70_bound
		v_token_type := t70_bound[0]
		_ = v_self
		_ = v_token_type
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyIs(pyAttr(pySubscript(pyAttr(v_self, "tokens"), pyAttr(v_self, "index")), "type"), v_token_type)})
		})
	}}, "_peek_type": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t71_bound := pyBind("_peek_type", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t71_bound
		var v_following any = pyUnbound
		_ = v_following
		_ = v_self
		return pyRunFunc(func() {
			v_following = pyCall(pyBuiltin("min"), []any{pyBinOp("+", pyAttr(v_self, "index"), pyInt(1)), pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyAttr(v_self, "tokens")}, nil), pyInt(1))}, nil)
			panic(pyReturnSignal{value: pyAttr(pySubscript(pyAttr(v_self, "tokens"), pyLoadLocal(v_following, "following")), "type")})
		})
	}}}, t1_classVars)
	asl_parser_Parser = t72_class
}
