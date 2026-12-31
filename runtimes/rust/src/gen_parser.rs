// 📌 生成コード: src/asl/parser.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, non_snake_case, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init_parser() {
    g_set("parser.math", py_module_of("math"));
    g_set("parser.AddStatement", py_load_global(&g_get("ast.AddStatement"), "AddStatement"));
    g_set("parser.AskExpr", py_load_global(&g_get("ast.AskExpr"), "AskExpr"));
    g_set("parser.AssignStatement", py_load_global(&g_get("ast.AssignStatement"), "AssignStatement"));
    g_set("parser.BinaryExpr", py_load_global(&g_get("ast.BinaryExpr"), "BinaryExpr"));
    g_set("parser.BoolLiteral", py_load_global(&g_get("ast.BoolLiteral"), "BoolLiteral"));
    g_set("parser.BreakStatement", py_load_global(&g_get("ast.BreakStatement"), "BreakStatement"));
    g_set("parser.CallExpr", py_load_global(&g_get("ast.CallExpr"), "CallExpr"));
    g_set("parser.CallStatement", py_load_global(&g_get("ast.CallStatement"), "CallStatement"));
    g_set("parser.ContinueStatement", py_load_global(&g_get("ast.ContinueStatement"), "ContinueStatement"));
    g_set("parser.DictLiteral", py_load_global(&g_get("ast.DictLiteral"), "DictLiteral"));
    g_set("parser.ExprStatement", py_load_global(&g_get("ast.ExprStatement"), "ExprStatement"));
    g_set("parser.Identifier", py_load_global(&g_get("ast.Identifier"), "Identifier"));
    g_set("parser.IfStatement", py_load_global(&g_get("ast.IfStatement"), "IfStatement"));
    g_set("parser.ImportStatement", py_load_global(&g_get("ast.ImportStatement"), "ImportStatement"));
    g_set("parser.IndexAssignStatement", py_load_global(&g_get("ast.IndexAssignStatement"), "IndexAssignStatement"));
    g_set("parser.IndexExpr", py_load_global(&g_get("ast.IndexExpr"), "IndexExpr"));
    g_set("parser.ListLiteral", py_load_global(&g_get("ast.ListLiteral"), "ListLiteral"));
    g_set("parser.NumberLiteral", py_load_global(&g_get("ast.NumberLiteral"), "NumberLiteral"));
    g_set("parser.RecipeDef", py_load_global(&g_get("ast.RecipeDef"), "RecipeDef"));
    g_set("parser.RepeatStatement", py_load_global(&g_get("ast.RepeatStatement"), "RepeatStatement"));
    g_set("parser.SayStatement", py_load_global(&g_get("ast.SayStatement"), "SayStatement"));
    g_set("parser.ServeStatement", py_load_global(&g_get("ast.ServeStatement"), "ServeStatement"));
    g_set("parser.StringLiteral", py_load_global(&g_get("ast.StringLiteral"), "StringLiteral"));
    g_set("parser.TryStatement", py_load_global(&g_get("ast.TryStatement"), "TryStatement"));
    g_set("parser.WhileStatement", py_load_global(&g_get("ast.WhileStatement"), "WhileStatement"));
    g_set("parser.KEYWORDS", py_load_global(&g_get("suggestions.KEYWORDS"), "KEYWORDS"));
    g_set("parser.suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    g_set("parser.Token", py_load_global(&g_get("tokens.Token"), "Token"));
    g_set("parser.TokenType", py_load_global(&g_get("tokens.TokenType"), "TokenType"));
    g_set("parser._COMPARISON_TYPES", py_call_no_kw(&py_builtin("frozenset"), &[py_set_literal(vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EQ"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "NEQ"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LT"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LTE"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "GT"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "GTE")])]));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t71_class = py_make_class("Parser", vec![], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("__init__", &["tokens"], vec![], &["expression_statements"], vec![v_bool(false)], args, kwargs);
let v_tokens = cell(t2_bound[0].clone());
let v_expression_statements = cell(t2_bound[1].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
py_set_attr(&cell_load(&v_self, "self"), "tokens", cell_load(&v_tokens, "tokens"));
py_set_attr(&cell_load(&v_self, "self"), "index", v_int(0));
py_set_attr(&cell_load(&v_self, "self"), "expression_statements", cell_load(&v_expression_statements, "expression_statements"));
py_set_attr(&cell_load(&v_self, "self"), "block_depth", v_int(0));
py_set_attr(&cell_load(&v_self, "self"), "in_recipe", v_bool(false));
py_set_attr(&cell_load(&v_self, "self"), "loop_depth", v_int(0));
v_none()
})), ("parse", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t3_bound = py_bind("parse", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_program = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_program, v_list(vec![]));
while py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")])))) {
    let _ = py_call_method_no_kw(&cell_load(&v_program, "program"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_statement", &[])]);
}
return cell_load(&v_program, "program");
})), ("_statement", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t5_bound = py_bind("_statement", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SAY")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_say", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ADD")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_add", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT")])) {
    if py_truthy(&py_and(&v_bool(py_is(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_peek_type", &[]), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET"))), { let v_self = v_self.clone(); move || py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_self, "self"), "expression_statements"))), { let v_self = v_self.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_index_assignment", &[]) }) })) {
        return py_call_method_no_kw(&cell_load(&v_self, "self"), "_index_assign", &[]);
    }
    if py_truthy(&py_and(&py_attr(&cell_load(&v_self, "self"), "expression_statements"), { let v_self = v_self.clone(); move || v_bool(!py_is(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_peek_type", &[]), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"))) })) {
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
        return py_call_no_kw(&py_load_global(&g_get("parser.ExprStatement"), "ExprStatement"), &[cell_load(&v_value, "value")]);
    }
    if py_truthy(&v_bool(py_is(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_peek_type", &[]), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN")))) {
        return py_call_method_no_kw(&cell_load(&v_self, "self"), "_call_statement", &[]);
    }
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_assign", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IF")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_if", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "REPEAT")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_repeat", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RECIPE")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_recipe", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SERVE")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_serve", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "TRY")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_try", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "WHILE")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_while", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "BREAK")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_break", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "CONTINUE")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_continue", &[]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IMPORT")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_import", &[]);
}
if py_truthy(&py_attr(&cell_load(&v_self, "self"), "expression_statements")) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
    return py_call_no_kw(&py_load_global(&g_get("parser.ExprStatement"), "ExprStatement"), &[cell_load(&v_value, "value")]);
}
cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 文は say / add / 代入 / 呼び出し / if / repeat / recipe / serve / try / while / break / continue / import から始めてください"]))]));
})), ("_say", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t6_bound = py_bind("_say", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SAY"), v_str("say の後に式が必要です")]);
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.SayStatement"), "SayStatement"), &[cell_load(&v_value, "value")]);
})), ("_add", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("_add", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let v_name = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ADD"), v_str("add の後に変数名が必要です")]));
cell_store(&v_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("add の後に変数名が必要です")]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"), v_str("変数名の後に '=' が必要です")]);
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.AddStatement"), "AddStatement"), &[py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_value, "value"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_assign", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("_assign", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_hint = cell(v_unbound());
let v_name = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("代入には変数名が必要です")]));
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN")])))) {
    cell_store(&v_hint, py_call_no_kw(&py_load_global(&g_get("parser.suggestion"), "suggestion"), &[py_attr(&cell_load(&v_name, "name"), "lexeme"), py_load_global(&g_get("parser.KEYWORDS"), "KEYWORDS")]));
    if py_truthy(&cell_load(&v_hint, "hint")) {
        py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_name, "name"), "line"), 0, ""), ": '", &py_fstr_value(&py_attr(&cell_load(&v_name, "name"), "lexeme"), 0, ""), "' から始まる文はありません", &py_fstr_value(&cell_load(&v_hint, "hint"), 0, "")]))]));
    }
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"), v_str("変数名の後に '=' が必要です")]);
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.AssignStatement"), "AssignStatement"), &[py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_value, "value"), py_attr(&cell_load(&v_name, "name"), "line")]);
})), ("_is_index_assignment", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("_is_index_assignment", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_depth = cell(v_unbound());
let v_index = cell(v_unbound());
let v_token_type = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_index, py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "index"), &v_int(1)));
while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_self, "self"), "tokens")]))), { let v_self = v_self.clone(); let v_index = v_index.clone(); move || v_bool(py_is(&py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_index, "index")), "type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET"))) })) {
    cell_store(&v_depth, v_int(0));
    let mut t11_broke = false;
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_self, "self"), "tokens")])))) {
        cell_store(&v_token_type, py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_index, "index")), "type"));
        cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
        if py_truthy(&v_bool(py_is(&cell_load(&v_token_type, "token_type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")))) {
            cell_store(&v_depth, py_aug_assign("+", &cell_load(&v_depth, "depth"), &v_int(1)));
        } else {
            if py_truthy(&v_bool(py_is(&cell_load(&v_token_type, "token_type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET")))) {
                cell_store(&v_depth, py_aug_assign("-", &cell_load(&v_depth, "depth"), &v_int(1)));
                if py_truthy(&v_bool(py_eq(&cell_load(&v_depth, "depth"), &v_int(0)))) {
                    t11_broke = true;
                    break;
                }
            } else {
                if py_truthy(&v_bool(py_is(&cell_load(&v_token_type, "token_type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")))) {
                    return v_bool(false);
                }
            }
        }
    }
    if !t11_broke {
        return v_bool(false);
    }
}
return py_and(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_self, "self"), "tokens")]))), { let v_self = v_self.clone(); let v_index = v_index.clone(); move || v_bool(py_is(&py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_index, "index")), "type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"))) });
})), ("_index_assign", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t12_bound = py_bind("_index_assign", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_bracket = cell(v_unbound());
let v_index = cell(v_unbound());
let v_name = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("代入には変数名が必要です")]));
cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("parser.Identifier"), "Identifier"), &[py_attr(&cell_load(&v_name, "name"), "lexeme"), py_attr(&cell_load(&v_name, "name"), "line")]));
while py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")])) {
    cell_store(&v_bracket, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), v_str("']' が必要です")]);
    cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("parser.IndexExpr"), "IndexExpr"), &[cell_load(&v_target, "target"), cell_load(&v_index, "index"), py_attr(&cell_load(&v_bracket, "bracket"), "line")]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"), v_str("要素の書き換えには '=' が必要です")]);
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), py_load_global(&g_get("parser.IndexExpr"), "IndexExpr")])), &v_none());
return py_call_no_kw(&py_load_global(&g_get("parser.IndexAssignStatement"), "IndexAssignStatement"), &[py_attr(&cell_load(&v_target, "target"), "target"), py_attr(&cell_load(&v_target, "target"), "index"), cell_load(&v_value, "value"), py_attr(&cell_load(&v_target, "target"), "line")]);
})), ("_if", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t14_bound = py_bind("_if", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_condition = cell(v_unbound());
let v_else_branch = cell(v_unbound());
let v_keyword = cell(v_unbound());
let v_then_branch = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IF"), v_str("if の後に条件が必要です")]));
cell_store(&v_condition, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("条件の後に '{' が必要です")]);
cell_store(&v_then_branch, py_call_method_no_kw(&cell_load(&v_self, "self"), "_block", &[]));
cell_store(&v_else_branch, v_none());
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ELSE")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("else の後に '{' が必要です")]);
    cell_store(&v_else_branch, py_call_method_no_kw(&cell_load(&v_self, "self"), "_block", &[]));
}
return py_call_no_kw(&py_load_global(&g_get("parser.IfStatement"), "IfStatement"), &[cell_load(&v_condition, "condition"), cell_load(&v_then_branch, "then_branch"), cell_load(&v_else_branch, "else_branch"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_repeat", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t15_bound = py_bind("_repeat", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_count = cell(v_unbound());
let v_keyword = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "REPEAT"), v_str("repeat の後に回数が必要です")]));
cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("回数の後に '{' が必要です")]);
cell_store(&v_body, py_call_method_no_kw(&cell_load(&v_self, "self"), "_loop_block", &[]));
return py_call_no_kw(&py_load_global(&g_get("parser.RepeatStatement"), "RepeatStatement"), &[cell_load(&v_count, "count"), cell_load(&v_body, "body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_while", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t16_bound = py_bind("_while", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_condition = cell(v_unbound());
let v_keyword = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "WHILE"), v_str("while の後に条件が必要です")]));
cell_store(&v_condition, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("条件の後に '{' が必要です")]);
cell_store(&v_body, py_call_method_no_kw(&cell_load(&v_self, "self"), "_loop_block", &[]));
return py_call_no_kw(&py_load_global(&g_get("parser.WhileStatement"), "WhileStatement"), &[cell_load(&v_condition, "condition"), cell_load(&v_body, "body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_loop_block", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t17_bound = py_bind("_loop_block", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); move || {
    let t18_obj = cell_load(&v_self, "self");
    py_set_attr(&t18_obj, "loop_depth", py_aug_assign("+", &py_attr(&t18_obj, "loop_depth"), &v_int(1)));
    let t22_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); move || {
    let t20_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); move || {
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_block", &[]));
} }));
    match t20_result {
        Ok(()) => {}
        Err(t21_exc) => {
            std::panic::resume_unwind(t21_exc);
        }
    }
} }));
    let t23_obj = cell_load(&v_self, "self");
    py_set_attr(&t23_obj, "loop_depth", py_aug_assign("-", &py_attr(&t23_obj, "loop_depth"), &v_int(1)));
    if let Err(payload) = t22_result {
        std::panic::resume_unwind(payload);
    }
} })
})), ("_break", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t24_bound = py_bind("_break", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "BREAK"), v_str("break の後に ';' が必要です")]));
if py_truthy(&v_bool(py_eq(&py_attr(&cell_load(&v_self, "self"), "loop_depth"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": break は繰り返し（repeat / while）の中で使ってください"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.BreakStatement"), "BreakStatement"), &[py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_continue", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("_continue", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "CONTINUE"), v_str("continue の後に ';' が必要です")]));
if py_truthy(&v_bool(py_eq(&py_attr(&cell_load(&v_self, "self"), "loop_depth"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": continue は繰り返し（repeat / while）の中で使ってください"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.ContinueStatement"), "ContinueStatement"), &[py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_recipe", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t26_bound = py_bind("_recipe", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_keyword = cell(v_unbound());
let v_name = cell(v_unbound());
let v_outer_loop_depth = cell(v_unbound());
let v_parameters = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RECIPE"), v_str("recipe の後に名前が必要です")]));
if py_truthy(&v_bool(py_compare_op(">", &py_attr(&cell_load(&v_self, "self"), "block_depth"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": recipe はプログラムの一番外側で定義してください"]))]));
}
cell_store(&v_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("recipe の後に名前が必要です")]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN"), v_str("レシピ名の後に '(' が必要です")]);
cell_store(&v_parameters, py_call_method_no_kw(&cell_load(&v_self, "self"), "_parameters", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), v_str("')' が必要です")]);
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("引数の後に '{' が必要です")]);
py_set_attr(&cell_load(&v_self, "self"), "in_recipe", v_bool(true));
cell_store(&v_outer_loop_depth, py_attr(&cell_load(&v_self, "self"), "loop_depth"));
py_set_attr(&cell_load(&v_self, "self"), "loop_depth", v_int(0));
let t30_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_body = v_body.clone(); let v_self = v_self.clone(); move || {
    let t28_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_body = v_body.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_body, py_call_method_no_kw(&cell_load(&v_self, "self"), "_block", &[]));
} }));
    match t28_result {
        Ok(()) => {}
        Err(t29_exc) => {
            std::panic::resume_unwind(t29_exc);
        }
    }
} }));
py_set_attr(&cell_load(&v_self, "self"), "in_recipe", v_bool(false));
py_set_attr(&cell_load(&v_self, "self"), "loop_depth", cell_load(&v_outer_loop_depth, "outer_loop_depth"));
if let Err(payload) = t30_result {
    std::panic::resume_unwind(payload);
}
return py_call_no_kw(&py_load_global(&g_get("parser.RecipeDef"), "RecipeDef"), &[py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_parameters, "parameters"), cell_load(&v_body, "body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_parameters", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t31_bound = py_bind("_parameters", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_parameter = cell(v_unbound());
let v_parameters = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_parameters, v_list(vec![]));
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN")])) {
    return cell_load(&v_parameters, "parameters");
}
while py_truthy(&v_bool(true)) {
    cell_store(&v_parameter, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("引数には名前が必要です")]));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_parameters, "parameters"), &py_attr(&cell_load(&v_parameter, "parameter"), "lexeme")))) {
        py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_parameter, "parameter"), "line"), 0, ""), ": 引数 '", &py_fstr_value(&py_attr(&cell_load(&v_parameter, "parameter"), "lexeme"), 0, ""), "' が重なっています"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_parameters, "parameters"), "append", &[py_attr(&cell_load(&v_parameter, "parameter"), "lexeme")]);
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")])))) {
        return cell_load(&v_parameters, "parameters");
    }
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
}
v_none()
})), ("_serve", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t33_bound = py_bind("_serve", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SERVE"), v_str("serve の後に式が必要です")]));
if py_truthy(&v_bool(!py_truthy(&py_attr(&cell_load(&v_self, "self"), "in_recipe")))) {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": serve はレシピの中で使ってください"]))]));
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.ServeStatement"), "ServeStatement"), &[cell_load(&v_value, "value"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_try", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t34_bound = py_bind("_try", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_error_name = cell(v_unbound());
let v_keyword = cell(v_unbound());
let v_rescue_body = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "TRY"), v_str("try の後に '{' が必要です")]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("try の後に '{' が必要です")]);
cell_store(&v_body, py_call_method_no_kw(&cell_load(&v_self, "self"), "_block", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RESCUE"), v_str("try のブロックの後に rescue が必要です")]);
cell_store(&v_error_name, v_none());
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT")])) {
    cell_store(&v_error_name, py_attr(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]), "lexeme"));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("rescue の後に '{' が必要です")]);
cell_store(&v_rescue_body, py_call_method_no_kw(&cell_load(&v_self, "self"), "_block", &[]));
return py_call_no_kw(&py_load_global(&g_get("parser.TryStatement"), "TryStatement"), &[cell_load(&v_body, "body"), cell_load(&v_error_name, "error_name"), cell_load(&v_rescue_body, "rescue_body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_import", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t35_bound = py_bind("_import", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let v_path = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IMPORT"), v_str("import の後にファイル名が必要です")]));
if py_truthy(&v_bool(py_compare_op(">", &py_attr(&cell_load(&v_self, "self"), "block_depth"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": import はプログラムの一番外側で書いてください"]))]));
}
cell_store(&v_path, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "STRING"), v_str("import の後にファイル名を文字列で書いてください（例: import \"recipes.asl\";）")]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.ImportStatement"), "ImportStatement"), &[py_attr(&cell_load(&v_path, "path"), "lexeme"), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
})), ("_call_statement", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t36_bound = py_bind("_call_statement", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_call = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_call, py_call_method_no_kw(&cell_load(&v_self, "self"), "_call", &[]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_semicolon", &[]);
return py_call_no_kw(&py_load_global(&g_get("parser.CallStatement"), "CallStatement"), &[cell_load(&v_call, "call")]);
})), ("_call", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t37_bound = py_bind("_call", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_arguments = cell(v_unbound());
let v_name = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("呼び出しにはレシピ名が必要です")]));
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN"), v_str("レシピ名の後に '(' が必要です")]);
cell_store(&v_arguments, v_list(vec![]));
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN")])))) {
    while py_truthy(&v_bool(true)) {
        let _ = py_call_method_no_kw(&cell_load(&v_arguments, "arguments"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[])]);
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")])))) {
            break;
        }
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
    }
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), v_str("')' が必要です")]);
return py_call_no_kw(&py_load_global(&g_get("parser.CallExpr"), "CallExpr"), &[py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_arguments, "arguments"), py_attr(&cell_load(&v_name, "name"), "line")]);
})), ("_block", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t39_bound = py_bind("_block", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_statements = cell(v_unbound());
let v_token = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_statements, v_list(vec![]));
let t40_obj = cell_load(&v_self, "self");
py_set_attr(&t40_obj, "block_depth", py_aug_assign("+", &py_attr(&t40_obj, "block_depth"), &v_int(1)));
let t45_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_token = v_token.clone(); let v_statements = v_statements.clone(); move || {
    let t42_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_token = v_token.clone(); let v_statements = v_statements.clone(); move || {
    while py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE")])))) {
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")])) {
            cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
            py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": '}' が必要です"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_statements, "statements"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_statement", &[])]);
    }
} }));
    match t42_result {
        Ok(()) => {}
        Err(t43_exc) => {
            std::panic::resume_unwind(t43_exc);
        }
    }
} }));
let t46_obj = cell_load(&v_self, "self");
py_set_attr(&t46_obj, "block_depth", py_aug_assign("-", &py_attr(&t46_obj, "block_depth"), &v_int(1)));
if let Err(payload) = t45_result {
    std::panic::resume_unwind(payload);
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE"), v_str("'}' が必要です")]);
return cell_load(&v_statements, "statements");
})), ("_expression", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t47_bound = py_bind("_expression", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_comparison", &[]);
})), ("_comparison", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t48_bound = py_bind("_comparison", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_node = cell(v_unbound());
let v_operator = cell(v_unbound());
let v_right = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_node, py_call_method_no_kw(&cell_load(&v_self, "self"), "_additive", &[]));
while py_truthy(&v_bool(py_contains(&py_load_global(&g_get("parser._COMPARISON_TYPES"), "_COMPARISON_TYPES"), &py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")), "type")))) {
    cell_store(&v_operator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_additive", &[]));
    cell_store(&v_node, py_call_no_kw(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &[cell_load(&v_node, "node"), py_attr(&cell_load(&v_operator, "operator"), "lexeme"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_operator, "operator"), "line")]));
}
return cell_load(&v_node, "node");
})), ("_additive", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t50_bound = py_bind("_additive", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_node = cell(v_unbound());
let v_operator = cell(v_unbound());
let v_right = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_node, py_call_method_no_kw(&cell_load(&v_self, "self"), "_multiplicative", &[]));
while py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "PLUS")]), { let v_self = v_self.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "MINUS")]) })) {
    cell_store(&v_operator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_multiplicative", &[]));
    cell_store(&v_node, py_call_no_kw(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &[cell_load(&v_node, "node"), py_attr(&cell_load(&v_operator, "operator"), "lexeme"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_operator, "operator"), "line")]));
}
return cell_load(&v_node, "node");
})), ("_multiplicative", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t52_bound = py_bind("_multiplicative", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_node = cell(v_unbound());
let v_operator = cell(v_unbound());
let v_right = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_node, py_call_method_no_kw(&cell_load(&v_self, "self"), "_factor", &[]));
while py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "STAR")]), { let v_self = v_self.clone(); move || py_or(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SLASH")]), { let v_self = v_self.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "PERCENT")]) }) })) {
    cell_store(&v_operator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_factor", &[]));
    cell_store(&v_node, py_call_no_kw(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &[cell_load(&v_node, "node"), py_attr(&cell_load(&v_operator, "operator"), "lexeme"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_operator, "operator"), "line")]));
}
return cell_load(&v_node, "node");
})), ("_factor", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t54_bound = py_bind("_factor", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_bracket = cell(v_unbound());
let v_index = cell(v_unbound());
let v_node = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_node, py_call_method_no_kw(&cell_load(&v_self, "self"), "_primary", &[]));
while py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")])) {
    cell_store(&v_bracket, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), v_str("']' が必要です")]);
    cell_store(&v_node, py_call_no_kw(&py_load_global(&g_get("parser.IndexExpr"), "IndexExpr"), &[cell_load(&v_node, "node"), cell_load(&v_index, "index"), py_attr(&cell_load(&v_bracket, "bracket"), "line")]));
}
return cell_load(&v_node, "node");
})), ("_primary", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t56_bound = py_bind("_primary", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_brace = cell(v_unbound());
let v_bracket = cell(v_unbound());
let v_elements = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_inner = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keyword = cell(v_unbound());
let v_operand = cell(v_unbound());
let v_operator = cell(v_unbound());
let v_token = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASK")])) {
    cell_store(&v_keyword, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SEMICOLON"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")]), &py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")), "type")))) {
        py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": ask の後に質問が必要です"]))]));
    }
    return py_call_no_kw(&py_load_global(&g_get("parser.AskExpr"), "AskExpr"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_factor", &[]), py_attr(&cell_load(&v_keyword, "keyword"), "line")]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "MINUS")])) {
    cell_store(&v_operator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_operand, py_call_method_no_kw(&cell_load(&v_self, "self"), "_factor", &[]));
    return py_call_no_kw(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &[py_call_no_kw(&py_load_global(&g_get("parser.NumberLiteral"), "NumberLiteral"), &[v_int(0)]), v_str("-"), cell_load(&v_operand, "operand"), py_attr(&cell_load(&v_operator, "operator"), "line")]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "NUMBER")])) {
    cell_store(&v_token, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    return py_call_no_kw(&py_load_global(&g_get("parser.NumberLiteral"), "NumberLiteral"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_number_value", &[cell_load(&v_token, "token")])]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "STRING")])) {
    return py_call_no_kw(&py_load_global(&g_get("parser.StringLiteral"), "StringLiteral"), &[py_attr(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]), "lexeme")]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "TRUE")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
    return py_call_no_kw(&py_load_global(&g_get("parser.BoolLiteral"), "BoolLiteral"), &[v_bool(true)]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "FALSE")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
    return py_call_no_kw(&py_load_global(&g_get("parser.BoolLiteral"), "BoolLiteral"), &[v_bool(false)]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT")])) {
    if py_truthy(&v_bool(py_is(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_peek_type", &[]), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN")))) {
        return py_call_method_no_kw(&cell_load(&v_self, "self"), "_call", &[]);
    }
    cell_store(&v_token, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    return py_call_no_kw(&py_load_global(&g_get("parser.Identifier"), "Identifier"), &[py_attr(&cell_load(&v_token, "token"), "lexeme"), py_attr(&cell_load(&v_token, "token"), "line")]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE")])) {
    cell_store(&v_brace, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_entries, v_list(vec![]));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE")])))) {
        while py_truthy(&v_bool(true)) {
            cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COLON"), v_str("キーの後に ':' が必要です")]);
            let _ = py_call_method_no_kw(&cell_load(&v_entries, "entries"), "append", &[v_tuple(vec![cell_load(&v_key, "key"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[])])]);
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")])))) {
                break;
            }
            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE")])) {
                break;
            }
        }
    }
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE"), v_str("'}' が必要です")]);
    return py_call_no_kw(&py_load_global(&g_get("parser.DictLiteral"), "DictLiteral"), &[cell_load(&v_entries, "entries"), py_attr(&cell_load(&v_brace, "brace"), "line")]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")])) {
    cell_store(&v_bracket, py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]));
    cell_store(&v_elements, v_list(vec![]));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET")])))) {
        while py_truthy(&v_bool(true)) {
            let _ = py_call_method_no_kw(&cell_load(&v_elements, "elements"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[])]);
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")])))) {
                break;
            }
            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET")])) {
                break;
            }
        }
    }
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), v_str("']' が必要です")]);
    return py_call_no_kw(&py_load_global(&g_get("parser.ListLiteral"), "ListLiteral"), &[cell_load(&v_elements, "elements"), py_attr(&cell_load(&v_bracket, "bracket"), "line")]);
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
    cell_store(&v_inner, py_call_method_no_kw(&cell_load(&v_self, "self"), "_expression", &[]));
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_expect", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), v_str("')' が必要です")]);
    return cell_load(&v_inner, "inner");
}
cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 式が必要です"]))]));
})), ("_number_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t59_bound = py_bind("_number_value", &["token"], vec![], &[], vec![], args, kwargs);
let v_token = cell(t59_bound[0].clone());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t61_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_token = v_token.clone(); move || {
    cell_store(&v_value, py_cond(py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_token, "token"), "lexeme"), &v_str(".")))), { let v_token = v_token.clone(); move || py_call_no_kw(&py_builtin("float"), &[py_attr(&cell_load(&v_token, "token"), "lexeme")]) }, { let v_token = v_token.clone(); move || py_call_no_kw(&py_builtin("int"), &[py_attr(&cell_load(&v_token, "token"), "lexeme")]) }));
} }));
match t61_result {
    Ok(()) => {}
    Err(t62_exc) => {
        let t62_exc = match t62_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t63_matched = false;
        if !t63_matched && py_exc_matches(&t62_exc, &py_builtin("ValueError")) {
            t63_matched = true;
            py_current_exc_push(t62_exc.clone());
            let t64_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_token = v_token.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 数値が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t64_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t63_matched {
            py_raise_value(t62_exc);
        }
    }
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("parser.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 数値が大きすぎます"]))]));
}
return cell_load(&v_value, "value");
})), ("_semicolon", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t65_bound = py_bind("_semicolon", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SEMICOLON")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
    return v_none();
}
if py_truthy(&py_and(&py_attr(&cell_load(&v_self, "self"), "expression_statements"), { let v_self = v_self.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")]) })) {
    return v_none();
}
cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": ';' が必要です"]))]));
})), ("_expect", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t66_bound = py_bind("_expect", &["token_type", "message"], vec![], &[], vec![], args, kwargs);
let v_token_type = cell(t66_bound[0].clone());
let v_message = cell(t66_bound[1].clone());
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_at", &[cell_load(&v_token_type, "token_type")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_take", &[]);
}
cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_message, "message"), 0, "")]))]));
})), ("_take", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t67_bound = py_bind("_take", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
let t68_obj = cell_load(&v_self, "self");
py_set_attr(&t68_obj, "index", py_aug_assign("+", &py_attr(&t68_obj, "index"), &v_int(1)));
return cell_load(&v_token, "token");
})), ("_at", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t69_bound = py_bind("_at", &["token_type"], vec![], &[], vec![], args, kwargs);
let v_token_type = cell(t69_bound[0].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
return v_bool(py_is(&py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")), "type"), &cell_load(&v_token_type, "token_type")));
})), ("_peek_type", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t70_bound = py_bind("_peek_type", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_following = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_following, py_call_no_kw(&py_builtin("min"), &[py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "index"), &v_int(1)), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_self, "self"), "tokens")]), &v_int(1))]));
return py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_following, "following")), "type");
}))], t1_class_vars.clone());
    g_set("parser.Parser", t71_class);
}
