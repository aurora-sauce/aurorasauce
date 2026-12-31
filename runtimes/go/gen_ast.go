// 📌 生成コード: src/asl/ast.py から gen.py で変換（手編集しない）
package main

var asl_ast_AddStatement any = pyUnbound
var asl_ast_AskExpr any = pyUnbound
var asl_ast_AssignStatement any = pyUnbound
var asl_ast_BinaryExpr any = pyUnbound
var asl_ast_BoolLiteral any = pyUnbound
var asl_ast_BreakStatement any = pyUnbound
var asl_ast_CallExpr any = pyUnbound
var asl_ast_CallStatement any = pyUnbound
var asl_ast_ContinueStatement any = pyUnbound
var asl_ast_DictLiteral any = pyUnbound
var asl_ast_ExprStatement any = pyUnbound
var asl_ast_Identifier any = pyUnbound
var asl_ast_IfStatement any = pyUnbound
var asl_ast_ImportStatement any = pyUnbound
var asl_ast_IndexAssignStatement any = pyUnbound
var asl_ast_IndexExpr any = pyUnbound
var asl_ast_ListLiteral any = pyUnbound
var asl_ast_NumberLiteral any = pyUnbound
var asl_ast_RecipeDef any = pyUnbound
var asl_ast_RepeatStatement any = pyUnbound
var asl_ast_SayStatement any = pyUnbound
var asl_ast_ServeStatement any = pyUnbound
var asl_ast_StringLiteral any = pyUnbound
var asl_ast_TryStatement any = pyUnbound
var asl_ast_WhileStatement any = pyUnbound
var asl_ast_dataclass any = pyUnbound

func aslInit_ast() {
	__name__ := "asl.ast"
	_ = __name__
	asl_ast_dataclass = nil
	t1_classVars := map[string]any{}
	t2_class := pyMakeClass("StringLiteral", []any{}, map[string]*pyMethod{}, t1_classVars)
	pyMakeDataclass(t2_class, []string{"value"}, map[string]any{}, true)
	asl_ast_StringLiteral = t2_class
	t3_classVars := map[string]any{}
	t4_class := pyMakeClass("NumberLiteral", []any{}, map[string]*pyMethod{}, t3_classVars)
	pyMakeDataclass(t4_class, []string{"value"}, map[string]any{}, true)
	asl_ast_NumberLiteral = t4_class
	t5_classVars := map[string]any{}
	t6_class := pyMakeClass("BoolLiteral", []any{}, map[string]*pyMethod{}, t5_classVars)
	pyMakeDataclass(t6_class, []string{"value"}, map[string]any{}, true)
	asl_ast_BoolLiteral = t6_class
	t7_classVars := map[string]any{}
	t8_class := pyMakeClass("Identifier", []any{}, map[string]*pyMethod{}, t7_classVars)
	pyMakeDataclass(t8_class, []string{"name", "line"}, map[string]any{}, true)
	asl_ast_Identifier = t8_class
	t9_classVars := map[string]any{}
	t10_class := pyMakeClass("ListLiteral", []any{}, map[string]*pyMethod{}, t9_classVars)
	pyMakeDataclass(t10_class, []string{"elements", "line"}, map[string]any{}, true)
	asl_ast_ListLiteral = t10_class
	t11_classVars := map[string]any{}
	t12_class := pyMakeClass("DictLiteral", []any{}, map[string]*pyMethod{}, t11_classVars)
	pyMakeDataclass(t12_class, []string{"entries", "line"}, map[string]any{}, true)
	asl_ast_DictLiteral = t12_class
	t13_classVars := map[string]any{}
	t14_class := pyMakeClass("IndexExpr", []any{}, map[string]*pyMethod{}, t13_classVars)
	pyMakeDataclass(t14_class, []string{"target", "index", "line"}, map[string]any{}, true)
	asl_ast_IndexExpr = t14_class
	t15_classVars := map[string]any{}
	t16_class := pyMakeClass("BinaryExpr", []any{}, map[string]*pyMethod{}, t15_classVars)
	pyMakeDataclass(t16_class, []string{"left", "operator", "right", "line"}, map[string]any{}, true)
	asl_ast_BinaryExpr = t16_class
	t17_classVars := map[string]any{}
	t18_class := pyMakeClass("SayStatement", []any{}, map[string]*pyMethod{}, t17_classVars)
	pyMakeDataclass(t18_class, []string{"expression"}, map[string]any{}, true)
	asl_ast_SayStatement = t18_class
	t19_classVars := map[string]any{}
	t20_class := pyMakeClass("AddStatement", []any{}, map[string]*pyMethod{}, t19_classVars)
	pyMakeDataclass(t20_class, []string{"name", "expression", "line"}, map[string]any{}, true)
	asl_ast_AddStatement = t20_class
	t21_classVars := map[string]any{}
	t22_class := pyMakeClass("AssignStatement", []any{}, map[string]*pyMethod{}, t21_classVars)
	pyMakeDataclass(t22_class, []string{"name", "expression", "line"}, map[string]any{}, true)
	asl_ast_AssignStatement = t22_class
	t23_classVars := map[string]any{}
	t24_class := pyMakeClass("IndexAssignStatement", []any{}, map[string]*pyMethod{}, t23_classVars)
	pyMakeDataclass(t24_class, []string{"target", "index", "expression", "line"}, map[string]any{}, true)
	asl_ast_IndexAssignStatement = t24_class
	t25_classVars := map[string]any{}
	t26_class := pyMakeClass("IfStatement", []any{}, map[string]*pyMethod{}, t25_classVars)
	pyMakeDataclass(t26_class, []string{"condition", "then_branch", "else_branch", "line"}, map[string]any{}, true)
	asl_ast_IfStatement = t26_class
	t27_classVars := map[string]any{}
	t28_class := pyMakeClass("RepeatStatement", []any{}, map[string]*pyMethod{}, t27_classVars)
	pyMakeDataclass(t28_class, []string{"count", "body", "line"}, map[string]any{}, true)
	asl_ast_RepeatStatement = t28_class
	t29_classVars := map[string]any{}
	t30_class := pyMakeClass("CallExpr", []any{}, map[string]*pyMethod{}, t29_classVars)
	pyMakeDataclass(t30_class, []string{"name", "arguments", "line"}, map[string]any{}, true)
	asl_ast_CallExpr = t30_class
	t31_classVars := map[string]any{}
	t32_class := pyMakeClass("CallStatement", []any{}, map[string]*pyMethod{}, t31_classVars)
	pyMakeDataclass(t32_class, []string{"call"}, map[string]any{}, true)
	asl_ast_CallStatement = t32_class
	t33_classVars := map[string]any{}
	t34_class := pyMakeClass("RecipeDef", []any{}, map[string]*pyMethod{}, t33_classVars)
	pyMakeDataclass(t34_class, []string{"name", "parameters", "body", "line"}, map[string]any{}, true)
	asl_ast_RecipeDef = t34_class
	t35_classVars := map[string]any{}
	t36_class := pyMakeClass("AskExpr", []any{}, map[string]*pyMethod{}, t35_classVars)
	pyMakeDataclass(t36_class, []string{"prompt", "line"}, map[string]any{}, true)
	asl_ast_AskExpr = t36_class
	t37_classVars := map[string]any{}
	t38_class := pyMakeClass("ExprStatement", []any{}, map[string]*pyMethod{}, t37_classVars)
	pyMakeDataclass(t38_class, []string{"expression"}, map[string]any{}, true)
	asl_ast_ExprStatement = t38_class
	t39_classVars := map[string]any{}
	t40_class := pyMakeClass("ImportStatement", []any{}, map[string]*pyMethod{}, t39_classVars)
	pyMakeDataclass(t40_class, []string{"path", "line"}, map[string]any{}, true)
	asl_ast_ImportStatement = t40_class
	t41_classVars := map[string]any{}
	t42_class := pyMakeClass("ServeStatement", []any{}, map[string]*pyMethod{}, t41_classVars)
	pyMakeDataclass(t42_class, []string{"expression", "line"}, map[string]any{}, true)
	asl_ast_ServeStatement = t42_class
	t43_classVars := map[string]any{}
	t44_class := pyMakeClass("WhileStatement", []any{}, map[string]*pyMethod{}, t43_classVars)
	pyMakeDataclass(t44_class, []string{"condition", "body", "line"}, map[string]any{}, true)
	asl_ast_WhileStatement = t44_class
	t45_classVars := map[string]any{}
	t46_class := pyMakeClass("BreakStatement", []any{}, map[string]*pyMethod{}, t45_classVars)
	pyMakeDataclass(t46_class, []string{"line"}, map[string]any{}, true)
	asl_ast_BreakStatement = t46_class
	t47_classVars := map[string]any{}
	t48_class := pyMakeClass("ContinueStatement", []any{}, map[string]*pyMethod{}, t47_classVars)
	pyMakeDataclass(t48_class, []string{"line"}, map[string]any{}, true)
	asl_ast_ContinueStatement = t48_class
	t49_classVars := map[string]any{}
	t50_class := pyMakeClass("TryStatement", []any{}, map[string]*pyMethod{}, t49_classVars)
	pyMakeDataclass(t50_class, []string{"body", "error_name", "rescue_body", "line"}, map[string]any{}, true)
	asl_ast_TryStatement = t50_class
}
