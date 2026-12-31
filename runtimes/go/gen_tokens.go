// 📌 生成コード: src/asl/tokens.py から gen.py で変換（手編集しない）
package main

var asl_tokens_Enum any = pyUnbound
var asl_tokens_Token any = pyUnbound
var asl_tokens_TokenType any = pyUnbound
var asl_tokens_auto any = pyUnbound
var asl_tokens_dataclass any = pyUnbound

func aslInit_tokens() {
	__name__ := "asl.tokens"
	_ = __name__
	asl_tokens_dataclass = nil
	asl_tokens_Enum = nil
	asl_tokens_auto = nil
	t1_classVars := map[string]any{}
	t2_class := pyMakeClass("TokenType", []any{pyLoadGlobal(asl_tokens_Enum, "Enum")}, map[string]*pyMethod{}, t1_classVars)
	pyMakeEnum(t2_class, []string{"SAY", "ADD", "IF", "ELSE", "REPEAT", "RECIPE", "SERVE", "ASK", "TRY", "RESCUE", "WHILE", "BREAK", "CONTINUE", "IMPORT", "TRUE", "FALSE", "STRING", "NUMBER", "IDENT", "PLUS", "MINUS", "STAR", "SLASH", "PERCENT", "ASSIGN", "EQ", "NEQ", "LT", "LTE", "GT", "GTE", "LPAREN", "RPAREN", "LBRACE", "RBRACE", "LBRACKET", "RBRACKET", "COMMA", "COLON", "SEMICOLON", "EOF"})
	asl_tokens_TokenType = t2_class
	t3_classVars := map[string]any{}
	t4_class := pyMakeClass("Token", []any{}, map[string]*pyMethod{}, t3_classVars)
	pyMakeDataclass(t4_class, []string{"type", "lexeme", "line"}, map[string]any{}, true)
	asl_tokens_Token = t4_class
}
