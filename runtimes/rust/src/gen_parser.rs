// 📌 生成コード: src/asl/parser.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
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
    g_set("parser._COMPARISON_TYPES", py_call(&py_builtin("frozenset"), &vec![py_set_literal(vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EQ"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "NEQ"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LT"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LTE"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "GT"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "GTE")])], &Vec::new()));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t84_class = py_make_class("Parser", vec![], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("__init__", &["tokens"], vec![], &["expression_statements"], vec![v_bool(false)], args, kwargs);
let v_tokens = cell(t2_bound[0].clone());
let v_expression_statements = cell(t2_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_expression_statements = v_expression_statements.clone(); let v_self = v_self.clone(); let v_tokens = v_tokens.clone(); move || {
    py_set_attr(&cell_load(&v_self, "self"), "tokens", cell_load(&v_tokens, "tokens"));
    py_set_attr(&cell_load(&v_self, "self"), "index", v_int(0));
    py_set_attr(&cell_load(&v_self, "self"), "expression_statements", cell_load(&v_expression_statements, "expression_statements"));
    py_set_attr(&cell_load(&v_self, "self"), "block_depth", v_int(0));
    py_set_attr(&cell_load(&v_self, "self"), "in_recipe", v_bool(false));
    py_set_attr(&cell_load(&v_self, "self"), "loop_depth", v_int(0));
} })
})), ("parse", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t3_bound = py_bind("parse", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_program = cell(v_unbound());
py_run_func({ let v_program = v_program.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_program, v_list(vec![]));
    while py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")], &Vec::new())))) {
        let t5_code = py_run_loop_body({ let v_program = v_program.clone(); let v_self = v_self.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_program, "program"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_statement"), &Vec::new(), &Vec::new())], &Vec::new());
} });
        if t5_code == 1 { break; }
    }
    signal_return(cell_load(&v_program, "program"));
} })
})), ("_statement", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t6_bound = py_bind("_statement", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_token = v_token.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SAY")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_say"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ADD")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_add"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT")], &Vec::new())) {
        if py_truthy(&py_and(&v_bool(py_is(&py_call(&py_attr(&cell_load(&v_self, "self"), "_peek_type"), &Vec::new(), &Vec::new()), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET"))), { let v_self = v_self.clone(); move || py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_self, "self"), "expression_statements"))), { let v_self = v_self.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_is_index_assignment"), &Vec::new(), &Vec::new()) }) })) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_index_assign"), &Vec::new(), &Vec::new()));
        }
        if py_truthy(&py_and(&py_attr(&cell_load(&v_self, "self"), "expression_statements"), { let v_self = v_self.clone(); move || v_bool((!py_is(&py_call(&py_attr(&cell_load(&v_self, "self"), "_peek_type"), &Vec::new(), &Vec::new()), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN")))) })) {
            cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
            signal_return(py_call(&py_load_global(&g_get("parser.ExprStatement"), "ExprStatement"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_is(&py_call(&py_attr(&cell_load(&v_self, "self"), "_peek_type"), &Vec::new(), &Vec::new()), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_call_statement"), &Vec::new(), &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_assign"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IF")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_if"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "REPEAT")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_repeat"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RECIPE")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_recipe"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SERVE")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_serve"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "TRY")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_try"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "WHILE")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_while"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "BREAK")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_break"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "CONTINUE")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_continue"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IMPORT")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_import"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&py_attr(&cell_load(&v_self, "self"), "expression_statements")) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
        signal_return(py_call(&py_load_global(&g_get("parser.ExprStatement"), "ExprStatement"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 文は say / add / 代入 / 呼び出し / if / repeat / recipe / serve / try / while / break / continue / import から始めてください"]))], &Vec::new()));
} })
})), ("_say", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("_say", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_value = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SAY"), v_str("say の後に式が必要です")], &Vec::new());
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.SayStatement"), "SayStatement"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} })
})), ("_add", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("_add", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let v_name = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_keyword = v_keyword.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ADD"), v_str("add の後に変数名が必要です")], &Vec::new()));
    cell_store(&v_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("add の後に変数名が必要です")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"), v_str("変数名の後に '=' が必要です")], &Vec::new());
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.AddStatement"), "AddStatement"), &vec![py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_value, "value"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_assign", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("_assign", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_hint = cell(v_unbound());
let v_name = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_hint = v_hint.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("代入には変数名が必要です")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN")], &Vec::new())))) {
        cell_store(&v_hint, py_call(&py_load_global(&g_get("parser.suggestion"), "suggestion"), &vec![py_attr(&cell_load(&v_name, "name"), "lexeme"), py_load_global(&g_get("parser.KEYWORDS"), "KEYWORDS")], &Vec::new()));
        if py_truthy(&cell_load(&v_hint, "hint")) {
            py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_name, "name"), "line"), 0, ""), ": '", &py_fstr_value(&py_attr(&cell_load(&v_name, "name"), "lexeme"), 0, ""), "' から始まる文はありません", &py_fstr_value(&cell_load(&v_hint, "hint"), 0, "")]))], &Vec::new()));
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"), v_str("変数名の後に '=' が必要です")], &Vec::new());
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.AssignStatement"), "AssignStatement"), &vec![py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_value, "value"), py_attr(&cell_load(&v_name, "name"), "line")], &Vec::new()));
} })
})), ("_is_index_assignment", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t10_bound = py_bind("_is_index_assignment", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_depth = cell(v_unbound());
let v_index = cell(v_unbound());
let v_token_type = cell(v_unbound());
py_run_func({ let v_depth = v_depth.clone(); let v_index = v_index.clone(); let v_self = v_self.clone(); let v_token_type = v_token_type.clone(); move || {
    cell_store(&v_index, py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "index"), &v_int(1)));
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "tokens")], &Vec::new()))), { let v_self = v_self.clone(); let v_index = v_index.clone(); move || v_bool(py_is(&py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_index, "index")), "type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET"))) })) {
        let t12_code = py_run_loop_body({ let v_depth = v_depth.clone(); let v_index = v_index.clone(); let v_self = v_self.clone(); let v_token_type = v_token_type.clone(); move || {
    cell_store(&v_depth, v_int(0));
    let mut t13_broke = false;
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "tokens")], &Vec::new())))) {
        let t14_code = py_run_loop_body({ let v_token_type = v_token_type.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_depth = v_depth.clone(); move || {
    cell_store(&v_token_type, py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_index, "index")), "type"));
    cell_store(&v_index, py_aug_assign("+", &cell_load(&v_index, "index"), &v_int(1)));
    if py_truthy(&v_bool(py_is(&cell_load(&v_token_type, "token_type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")))) {
        cell_store(&v_depth, py_aug_assign("+", &cell_load(&v_depth, "depth"), &v_int(1)));
    } else {
        if py_truthy(&v_bool(py_is(&cell_load(&v_token_type, "token_type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET")))) {
            cell_store(&v_depth, py_aug_assign("-", &cell_load(&v_depth, "depth"), &v_int(1)));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_depth, "depth"), &v_int(0)))) {
                signal_break();
            }
        } else {
            if py_truthy(&v_bool(py_is(&cell_load(&v_token_type, "token_type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")))) {
                signal_return(v_bool(false));
            }
        }
    }
} });
        if t14_code == 1 { t13_broke = true; break; }
    }
    if !t13_broke {
        signal_return(v_bool(false));
    }
} });
        if t12_code == 1 { break; }
    }
    signal_return(py_and(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "tokens")], &Vec::new()))), { let v_self = v_self.clone(); let v_index = v_index.clone(); move || v_bool(py_is(&py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_index, "index")), "type"), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"))) }));
} })
})), ("_index_assign", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t15_bound = py_bind("_index_assign", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_bracket = cell(v_unbound());
let v_index = cell(v_unbound());
let v_name = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_bracket = v_bracket.clone(); let v_index = v_index.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("代入には変数名が必要です")], &Vec::new()));
    cell_store(&v_target, py_call(&py_load_global(&g_get("parser.Identifier"), "Identifier"), &vec![py_attr(&cell_load(&v_name, "name"), "lexeme"), py_attr(&cell_load(&v_name, "name"), "line")], &Vec::new()));
    while py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")], &Vec::new())) {
        let t17_code = py_run_loop_body({ let v_bracket = v_bracket.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_bracket, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
    cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), v_str("']' が必要です")], &Vec::new());
    cell_store(&v_target, py_call(&py_load_global(&g_get("parser.IndexExpr"), "IndexExpr"), &vec![cell_load(&v_target, "target"), cell_load(&v_index, "index"), py_attr(&cell_load(&v_bracket, "bracket"), "line")], &Vec::new()));
} });
        if t17_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASSIGN"), v_str("要素の書き換えには '=' が必要です")], &Vec::new());
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), py_load_global(&g_get("parser.IndexExpr"), "IndexExpr")], &Vec::new())), &v_none());
    signal_return(py_call(&py_load_global(&g_get("parser.IndexAssignStatement"), "IndexAssignStatement"), &vec![py_attr(&cell_load(&v_target, "target"), "target"), py_attr(&cell_load(&v_target, "target"), "index"), cell_load(&v_value, "value"), py_attr(&cell_load(&v_target, "target"), "line")], &Vec::new()));
} })
})), ("_if", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t18_bound = py_bind("_if", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_condition = cell(v_unbound());
let v_else_branch = cell(v_unbound());
let v_keyword = cell(v_unbound());
let v_then_branch = cell(v_unbound());
py_run_func({ let v_condition = v_condition.clone(); let v_else_branch = v_else_branch.clone(); let v_keyword = v_keyword.clone(); let v_self = v_self.clone(); let v_then_branch = v_then_branch.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IF"), v_str("if の後に条件が必要です")], &Vec::new()));
    cell_store(&v_condition, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("条件の後に '{' が必要です")], &Vec::new());
    cell_store(&v_then_branch, py_call(&py_attr(&cell_load(&v_self, "self"), "_block"), &Vec::new(), &Vec::new()));
    cell_store(&v_else_branch, v_none());
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ELSE")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("else の後に '{' が必要です")], &Vec::new());
        cell_store(&v_else_branch, py_call(&py_attr(&cell_load(&v_self, "self"), "_block"), &Vec::new(), &Vec::new()));
    }
    signal_return(py_call(&py_load_global(&g_get("parser.IfStatement"), "IfStatement"), &vec![cell_load(&v_condition, "condition"), cell_load(&v_then_branch, "then_branch"), cell_load(&v_else_branch, "else_branch"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_repeat", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("_repeat", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_count = cell(v_unbound());
let v_keyword = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_count = v_count.clone(); let v_keyword = v_keyword.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "REPEAT"), v_str("repeat の後に回数が必要です")], &Vec::new()));
    cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("回数の後に '{' が必要です")], &Vec::new());
    cell_store(&v_body, py_call(&py_attr(&cell_load(&v_self, "self"), "_loop_block"), &Vec::new(), &Vec::new()));
    signal_return(py_call(&py_load_global(&g_get("parser.RepeatStatement"), "RepeatStatement"), &vec![cell_load(&v_count, "count"), cell_load(&v_body, "body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_while", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t20_bound = py_bind("_while", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_condition = cell(v_unbound());
let v_keyword = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_condition = v_condition.clone(); let v_keyword = v_keyword.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "WHILE"), v_str("while の後に条件が必要です")], &Vec::new()));
    cell_store(&v_condition, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("条件の後に '{' が必要です")], &Vec::new());
    cell_store(&v_body, py_call(&py_attr(&cell_load(&v_self, "self"), "_loop_block"), &Vec::new(), &Vec::new()));
    signal_return(py_call(&py_load_global(&g_get("parser.WhileStatement"), "WhileStatement"), &vec![cell_load(&v_condition, "condition"), cell_load(&v_body, "body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_loop_block", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t21_bound = py_bind("_loop_block", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); move || {
    let t22_obj = cell_load(&v_self, "self");
    py_set_attr(&t22_obj, "loop_depth", py_aug_assign("+", &py_attr(&t22_obj, "loop_depth"), &v_int(1)));
    let t26_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); move || {
    let t24_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_block"), &Vec::new(), &Vec::new()));
} }));
    match t24_result {
        Ok(()) => {}
        Err(t25_exc) => {
            std::panic::resume_unwind(t25_exc);
        }
    }
} }));
    let t27_obj = cell_load(&v_self, "self");
    py_set_attr(&t27_obj, "loop_depth", py_aug_assign("-", &py_attr(&t27_obj, "loop_depth"), &v_int(1)));
    if let Err(payload) = t26_result {
        std::panic::resume_unwind(payload);
    }
} })
})), ("_break", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t28_bound = py_bind("_break", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
py_run_func({ let v_keyword = v_keyword.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "BREAK"), v_str("break の後に ';' が必要です")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&py_attr(&cell_load(&v_self, "self"), "loop_depth"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": break は繰り返し（repeat / while）の中で使ってください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.BreakStatement"), "BreakStatement"), &vec![py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_continue", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t29_bound = py_bind("_continue", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
py_run_func({ let v_keyword = v_keyword.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "CONTINUE"), v_str("continue の後に ';' が必要です")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&py_attr(&cell_load(&v_self, "self"), "loop_depth"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": continue は繰り返し（repeat / while）の中で使ってください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.ContinueStatement"), "ContinueStatement"), &vec![py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_recipe", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t30_bound = py_bind("_recipe", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_keyword = cell(v_unbound());
let v_name = cell(v_unbound());
let v_outer_loop_depth = cell(v_unbound());
let v_parameters = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_keyword = v_keyword.clone(); let v_name = v_name.clone(); let v_outer_loop_depth = v_outer_loop_depth.clone(); let v_parameters = v_parameters.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RECIPE"), v_str("recipe の後に名前が必要です")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op(">", &py_attr(&cell_load(&v_self, "self"), "block_depth"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": recipe はプログラムの一番外側で定義してください"]))], &Vec::new()));
    }
    cell_store(&v_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("recipe の後に名前が必要です")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN"), v_str("レシピ名の後に '(' が必要です")], &Vec::new());
    cell_store(&v_parameters, py_call(&py_attr(&cell_load(&v_self, "self"), "_parameters"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), v_str("')' が必要です")], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("引数の後に '{' が必要です")], &Vec::new());
    py_set_attr(&cell_load(&v_self, "self"), "in_recipe", v_bool(true));
    cell_store(&v_outer_loop_depth, py_attr(&cell_load(&v_self, "self"), "loop_depth"));
    py_set_attr(&cell_load(&v_self, "self"), "loop_depth", v_int(0));
    let t34_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_body = v_body.clone(); let v_self = v_self.clone(); move || {
    let t32_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_body = v_body.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_body, py_call(&py_attr(&cell_load(&v_self, "self"), "_block"), &Vec::new(), &Vec::new()));
} }));
    match t32_result {
        Ok(()) => {}
        Err(t33_exc) => {
            std::panic::resume_unwind(t33_exc);
        }
    }
} }));
    py_set_attr(&cell_load(&v_self, "self"), "in_recipe", v_bool(false));
    py_set_attr(&cell_load(&v_self, "self"), "loop_depth", cell_load(&v_outer_loop_depth, "outer_loop_depth"));
    if let Err(payload) = t34_result {
        std::panic::resume_unwind(payload);
    }
    signal_return(py_call(&py_load_global(&g_get("parser.RecipeDef"), "RecipeDef"), &vec![py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_parameters, "parameters"), cell_load(&v_body, "body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_parameters", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t35_bound = py_bind("_parameters", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_parameter = cell(v_unbound());
let v_parameters = cell(v_unbound());
py_run_func({ let v_parameter = v_parameter.clone(); let v_parameters = v_parameters.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_parameters, v_list(vec![]));
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN")], &Vec::new())) {
        signal_return(cell_load(&v_parameters, "parameters"));
    }
    while py_truthy(&v_bool(true)) {
        let t37_code = py_run_loop_body({ let v_parameter = v_parameter.clone(); let v_self = v_self.clone(); let v_parameters = v_parameters.clone(); move || {
    cell_store(&v_parameter, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("引数には名前が必要です")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_parameters, "parameters"), &py_attr(&cell_load(&v_parameter, "parameter"), "lexeme")))) {
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_parameter, "parameter"), "line"), 0, ""), ": 引数 '", &py_fstr_value(&py_attr(&cell_load(&v_parameter, "parameter"), "lexeme"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_parameters, "parameters"), "append"), &vec![py_attr(&cell_load(&v_parameter, "parameter"), "lexeme")], &Vec::new());
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")], &Vec::new())))) {
        signal_return(cell_load(&v_parameters, "parameters"));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
} });
        if t37_code == 1 { break; }
    }
} })
})), ("_serve", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t38_bound = py_bind("_serve", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_keyword = v_keyword.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SERVE"), v_str("serve の後に式が必要です")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_attr(&cell_load(&v_self, "self"), "in_recipe")))) {
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": serve はレシピの中で使ってください"]))], &Vec::new()));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.ServeStatement"), "ServeStatement"), &vec![cell_load(&v_value, "value"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_try", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t39_bound = py_bind("_try", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_error_name = cell(v_unbound());
let v_keyword = cell(v_unbound());
let v_rescue_body = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_error_name = v_error_name.clone(); let v_keyword = v_keyword.clone(); let v_rescue_body = v_rescue_body.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "TRY"), v_str("try の後に '{' が必要です")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("try の後に '{' が必要です")], &Vec::new());
    cell_store(&v_body, py_call(&py_attr(&cell_load(&v_self, "self"), "_block"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RESCUE"), v_str("try のブロックの後に rescue が必要です")], &Vec::new());
    cell_store(&v_error_name, v_none());
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT")], &Vec::new())) {
        cell_store(&v_error_name, py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()), "lexeme"));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE"), v_str("rescue の後に '{' が必要です")], &Vec::new());
    cell_store(&v_rescue_body, py_call(&py_attr(&cell_load(&v_self, "self"), "_block"), &Vec::new(), &Vec::new()));
    signal_return(py_call(&py_load_global(&g_get("parser.TryStatement"), "TryStatement"), &vec![cell_load(&v_body, "body"), cell_load(&v_error_name, "error_name"), cell_load(&v_rescue_body, "rescue_body"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_import", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t40_bound = py_bind("_import", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_keyword = cell(v_unbound());
let v_path = cell(v_unbound());
py_run_func({ let v_keyword = v_keyword.clone(); let v_path = v_path.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IMPORT"), v_str("import の後にファイル名が必要です")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op(">", &py_attr(&cell_load(&v_self, "self"), "block_depth"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": import はプログラムの一番外側で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_path, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "STRING"), v_str("import の後にファイル名を文字列で書いてください（例: import \"recipes.asl\";）")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.ImportStatement"), "ImportStatement"), &vec![py_attr(&cell_load(&v_path, "path"), "lexeme"), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
} })
})), ("_call_statement", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t41_bound = py_bind("_call_statement", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_call = cell(v_unbound());
py_run_func({ let v_call = v_call.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_call, py_call(&py_attr(&cell_load(&v_self, "self"), "_call"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_semicolon"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.CallStatement"), "CallStatement"), &vec![cell_load(&v_call, "call")], &Vec::new()));
} })
})), ("_call", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t42_bound = py_bind("_call", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_arguments = cell(v_unbound());
let v_name = cell(v_unbound());
py_run_func({ let v_arguments = v_arguments.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT"), v_str("呼び出しにはレシピ名が必要です")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN"), v_str("レシピ名の後に '(' が必要です")], &Vec::new());
    cell_store(&v_arguments, v_list(vec![]));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN")], &Vec::new())))) {
        while py_truthy(&v_bool(true)) {
            let t44_code = py_run_loop_body({ let v_arguments = v_arguments.clone(); let v_self = v_self.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_arguments, "arguments"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new())], &Vec::new());
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")], &Vec::new())))) {
        signal_break();
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
} });
            if t44_code == 1 { break; }
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), v_str("')' が必要です")], &Vec::new());
    signal_return(py_call(&py_load_global(&g_get("parser.CallExpr"), "CallExpr"), &vec![py_attr(&cell_load(&v_name, "name"), "lexeme"), cell_load(&v_arguments, "arguments"), py_attr(&cell_load(&v_name, "name"), "line")], &Vec::new()));
} })
})), ("_block", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t45_bound = py_bind("_block", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_statements = cell(v_unbound());
let v_token = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_statements = v_statements.clone(); let v_token = v_token.clone(); move || {
    cell_store(&v_statements, v_list(vec![]));
    let t46_obj = cell_load(&v_self, "self");
    py_set_attr(&t46_obj, "block_depth", py_aug_assign("+", &py_attr(&t46_obj, "block_depth"), &v_int(1)));
    let t52_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_token = v_token.clone(); let v_statements = v_statements.clone(); move || {
    let t48_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_token = v_token.clone(); let v_statements = v_statements.clone(); move || {
    while py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE")], &Vec::new())))) {
        let t51_code = py_run_loop_body({ let v_self = v_self.clone(); let v_token = v_token.clone(); let v_statements = v_statements.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")], &Vec::new())) {
        cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": '}' が必要です"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_statements, "statements"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_statement"), &Vec::new(), &Vec::new())], &Vec::new());
} });
        if t51_code == 1 { break; }
    }
} }));
    match t48_result {
        Ok(()) => {}
        Err(t49_exc) => {
            std::panic::resume_unwind(t49_exc);
        }
    }
} }));
    let t53_obj = cell_load(&v_self, "self");
    py_set_attr(&t53_obj, "block_depth", py_aug_assign("-", &py_attr(&t53_obj, "block_depth"), &v_int(1)));
    if let Err(payload) = t52_result {
        std::panic::resume_unwind(payload);
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE"), v_str("'}' が必要です")], &Vec::new());
    signal_return(cell_load(&v_statements, "statements"));
} })
})), ("_expression", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t54_bound = py_bind("_expression", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_comparison"), &Vec::new(), &Vec::new()));
} })
})), ("_comparison", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t55_bound = py_bind("_comparison", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_node = cell(v_unbound());
let v_operator = cell(v_unbound());
let v_right = cell(v_unbound());
py_run_func({ let v_node = v_node.clone(); let v_operator = v_operator.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_node, py_call(&py_attr(&cell_load(&v_self, "self"), "_additive"), &Vec::new(), &Vec::new()));
    while py_truthy(&v_bool(py_contains(&py_load_global(&g_get("parser._COMPARISON_TYPES"), "_COMPARISON_TYPES"), &py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")), "type")))) {
        let t57_code = py_run_loop_body({ let v_operator = v_operator.clone(); let v_self = v_self.clone(); let v_right = v_right.clone(); let v_node = v_node.clone(); move || {
    cell_store(&v_operator, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
    cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_additive"), &Vec::new(), &Vec::new()));
    cell_store(&v_node, py_call(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &vec![cell_load(&v_node, "node"), py_attr(&cell_load(&v_operator, "operator"), "lexeme"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_operator, "operator"), "line")], &Vec::new()));
} });
        if t57_code == 1 { break; }
    }
    signal_return(cell_load(&v_node, "node"));
} })
})), ("_additive", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t58_bound = py_bind("_additive", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_node = cell(v_unbound());
let v_operator = cell(v_unbound());
let v_right = cell(v_unbound());
py_run_func({ let v_node = v_node.clone(); let v_operator = v_operator.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_node, py_call(&py_attr(&cell_load(&v_self, "self"), "_multiplicative"), &Vec::new(), &Vec::new()));
    while py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "PLUS")], &Vec::new()), { let v_self = v_self.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "MINUS")], &Vec::new()) })) {
        let t60_code = py_run_loop_body({ let v_operator = v_operator.clone(); let v_self = v_self.clone(); let v_right = v_right.clone(); let v_node = v_node.clone(); move || {
    cell_store(&v_operator, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
    cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_multiplicative"), &Vec::new(), &Vec::new()));
    cell_store(&v_node, py_call(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &vec![cell_load(&v_node, "node"), py_attr(&cell_load(&v_operator, "operator"), "lexeme"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_operator, "operator"), "line")], &Vec::new()));
} });
        if t60_code == 1 { break; }
    }
    signal_return(cell_load(&v_node, "node"));
} })
})), ("_multiplicative", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t61_bound = py_bind("_multiplicative", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_node = cell(v_unbound());
let v_operator = cell(v_unbound());
let v_right = cell(v_unbound());
py_run_func({ let v_node = v_node.clone(); let v_operator = v_operator.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_node, py_call(&py_attr(&cell_load(&v_self, "self"), "_factor"), &Vec::new(), &Vec::new()));
    while py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "STAR")], &Vec::new()), { let v_self = v_self.clone(); move || py_or(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SLASH")], &Vec::new()), { let v_self = v_self.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "PERCENT")], &Vec::new()) }) })) {
        let t63_code = py_run_loop_body({ let v_operator = v_operator.clone(); let v_self = v_self.clone(); let v_right = v_right.clone(); let v_node = v_node.clone(); move || {
    cell_store(&v_operator, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
    cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_factor"), &Vec::new(), &Vec::new()));
    cell_store(&v_node, py_call(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &vec![cell_load(&v_node, "node"), py_attr(&cell_load(&v_operator, "operator"), "lexeme"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_operator, "operator"), "line")], &Vec::new()));
} });
        if t63_code == 1 { break; }
    }
    signal_return(cell_load(&v_node, "node"));
} })
})), ("_factor", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t64_bound = py_bind("_factor", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_bracket = cell(v_unbound());
let v_index = cell(v_unbound());
let v_node = cell(v_unbound());
py_run_func({ let v_bracket = v_bracket.clone(); let v_index = v_index.clone(); let v_node = v_node.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_node, py_call(&py_attr(&cell_load(&v_self, "self"), "_primary"), &Vec::new(), &Vec::new()));
    while py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")], &Vec::new())) {
        let t66_code = py_run_loop_body({ let v_bracket = v_bracket.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_node = v_node.clone(); move || {
    cell_store(&v_bracket, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
    cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), v_str("']' が必要です")], &Vec::new());
    cell_store(&v_node, py_call(&py_load_global(&g_get("parser.IndexExpr"), "IndexExpr"), &vec![cell_load(&v_node, "node"), cell_load(&v_index, "index"), py_attr(&cell_load(&v_bracket, "bracket"), "line")], &Vec::new()));
} });
        if t66_code == 1 { break; }
    }
    signal_return(cell_load(&v_node, "node"));
} })
})), ("_primary", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t67_bound = py_bind("_primary", &[], vec![], &[], vec![], args, kwargs);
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
py_run_func({ let v_brace = v_brace.clone(); let v_bracket = v_bracket.clone(); let v_elements = v_elements.clone(); let v_entries = v_entries.clone(); let v_inner = v_inner.clone(); let v_key = v_key.clone(); let v_keyword = v_keyword.clone(); let v_operand = v_operand.clone(); let v_operator = v_operator.clone(); let v_self = v_self.clone(); let v_token = v_token.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "ASK")], &Vec::new())) {
        cell_store(&v_keyword, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SEMICOLON"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA"), py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")]), &py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")), "type")))) {
            py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_keyword, "keyword"), "line"), 0, ""), ": ask の後に質問が必要です"]))], &Vec::new()));
        }
        signal_return(py_call(&py_load_global(&g_get("parser.AskExpr"), "AskExpr"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_factor"), &Vec::new(), &Vec::new()), py_attr(&cell_load(&v_keyword, "keyword"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "MINUS")], &Vec::new())) {
        cell_store(&v_operator, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
        cell_store(&v_operand, py_call(&py_attr(&cell_load(&v_self, "self"), "_factor"), &Vec::new(), &Vec::new()));
        signal_return(py_call(&py_load_global(&g_get("parser.BinaryExpr"), "BinaryExpr"), &vec![py_call(&py_load_global(&g_get("parser.NumberLiteral"), "NumberLiteral"), &vec![v_int(0)], &Vec::new()), v_str("-"), cell_load(&v_operand, "operand"), py_attr(&cell_load(&v_operator, "operator"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "NUMBER")], &Vec::new())) {
        cell_store(&v_token, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
        signal_return(py_call(&py_load_global(&g_get("parser.NumberLiteral"), "NumberLiteral"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_number_value"), &vec![cell_load(&v_token, "token")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "STRING")], &Vec::new())) {
        signal_return(py_call(&py_load_global(&g_get("parser.StringLiteral"), "StringLiteral"), &vec![py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()), "lexeme")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "TRUE")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
        signal_return(py_call(&py_load_global(&g_get("parser.BoolLiteral"), "BoolLiteral"), &vec![v_bool(true)], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "FALSE")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
        signal_return(py_call(&py_load_global(&g_get("parser.BoolLiteral"), "BoolLiteral"), &vec![v_bool(false)], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "IDENT")], &Vec::new())) {
        if py_truthy(&v_bool(py_is(&py_call(&py_attr(&cell_load(&v_self, "self"), "_peek_type"), &Vec::new(), &Vec::new()), &py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_call"), &Vec::new(), &Vec::new()));
        }
        cell_store(&v_token, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
        signal_return(py_call(&py_load_global(&g_get("parser.Identifier"), "Identifier"), &vec![py_attr(&cell_load(&v_token, "token"), "lexeme"), py_attr(&cell_load(&v_token, "token"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACE")], &Vec::new())) {
        cell_store(&v_brace, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
        cell_store(&v_entries, v_list(vec![]));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE")], &Vec::new())))) {
            while py_truthy(&v_bool(true)) {
                let t69_code = py_run_loop_body({ let v_key = v_key.clone(); let v_self = v_self.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COLON"), v_str("キーの後に ':' が必要です")], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_entries, "entries"), "append"), &vec![v_tuple(vec![cell_load(&v_key, "key"), py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new())])], &Vec::new());
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")], &Vec::new())))) {
        signal_break();
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE")], &Vec::new())) {
        signal_break();
    }
} });
                if t69_code == 1 { break; }
            }
        }
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACE"), v_str("'}' が必要です")], &Vec::new());
        signal_return(py_call(&py_load_global(&g_get("parser.DictLiteral"), "DictLiteral"), &vec![cell_load(&v_entries, "entries"), py_attr(&cell_load(&v_brace, "brace"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LBRACKET")], &Vec::new())) {
        cell_store(&v_bracket, py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
        cell_store(&v_elements, v_list(vec![]));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET")], &Vec::new())))) {
            while py_truthy(&v_bool(true)) {
                let t71_code = py_run_loop_body({ let v_elements = v_elements.clone(); let v_self = v_self.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_elements, "elements"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new())], &Vec::new());
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "COMMA")], &Vec::new())))) {
        signal_break();
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET")], &Vec::new())) {
        signal_break();
    }
} });
                if t71_code == 1 { break; }
            }
        }
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RBRACKET"), v_str("']' が必要です")], &Vec::new());
        signal_return(py_call(&py_load_global(&g_get("parser.ListLiteral"), "ListLiteral"), &vec![cell_load(&v_elements, "elements"), py_attr(&cell_load(&v_bracket, "bracket"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "LPAREN")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
        cell_store(&v_inner, py_call(&py_attr(&cell_load(&v_self, "self"), "_expression"), &Vec::new(), &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_expect"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "RPAREN"), v_str("')' が必要です")], &Vec::new());
        signal_return(cell_load(&v_inner, "inner"));
    }
    cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 式が必要です"]))], &Vec::new()));
} })
})), ("_number_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t72_bound = py_bind("_number_value", &["token"], vec![], &[], vec![], args, kwargs);
let v_token = cell(t72_bound[0].clone());
let v_value = cell(v_unbound());
py_run_func({ let v_token = v_token.clone(); let v_value = v_value.clone(); move || {
    let t74_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_token = v_token.clone(); move || {
    cell_store(&v_value, py_cond(py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_token, "token"), "lexeme"), &v_str(".")))), { let v_token = v_token.clone(); move || py_call(&py_builtin("float"), &vec![py_attr(&cell_load(&v_token, "token"), "lexeme")], &Vec::new()) }, { let v_token = v_token.clone(); move || py_call(&py_builtin("int"), &vec![py_attr(&cell_load(&v_token, "token"), "lexeme")], &Vec::new()) }));
} }));
    match t74_result {
        Ok(()) => {}
        Err(t75_exc) => {
            let t75_exc = match t75_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t76_matched = false;
            if !t76_matched && py_exc_matches(&t75_exc, &py_builtin("ValueError")) {
                t76_matched = true;
                py_current_exc_push(t75_exc.clone());
                let t77_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_token = v_token.clone(); move || {
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t77_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t76_matched {
                py_raise_value(t75_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("parser.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_semicolon", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t78_bound = py_bind("_semicolon", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_token = v_token.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "SEMICOLON")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_and(&py_attr(&cell_load(&v_self, "self"), "expression_statements"), { let v_self = v_self.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![py_attr(&py_load_global(&g_get("parser.TokenType"), "TokenType"), "EOF")], &Vec::new()) })) {
        signal_return(v_none());
    }
    cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": ';' が必要です"]))], &Vec::new()));
} })
})), ("_expect", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t79_bound = py_bind("_expect", &["token_type", "message"], vec![], &[], vec![], args, kwargs);
let v_token_type = cell(t79_bound[0].clone());
let v_message = cell(t79_bound[1].clone());
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
py_run_func({ let v_message = v_message.clone(); let v_self = v_self.clone(); let v_token = v_token.clone(); let v_token_type = v_token_type.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_at"), &vec![cell_load(&v_token_type, "token_type")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_take"), &Vec::new(), &Vec::new()));
    }
    cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_token, "token"), "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_message, "message"), 0, "")]))], &Vec::new()));
} })
})), ("_take", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t80_bound = py_bind("_take", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_token = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_token = v_token.clone(); move || {
    cell_store(&v_token, py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")));
    let t81_obj = cell_load(&v_self, "self");
    py_set_attr(&t81_obj, "index", py_aug_assign("+", &py_attr(&t81_obj, "index"), &v_int(1)));
    signal_return(cell_load(&v_token, "token"));
} })
})), ("_at", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t82_bound = py_bind("_at", &["token_type"], vec![], &[], vec![], args, kwargs);
let v_token_type = cell(t82_bound[0].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); let v_token_type = v_token_type.clone(); move || {
    signal_return(v_bool(py_is(&py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &py_attr(&cell_load(&v_self, "self"), "index")), "type"), &cell_load(&v_token_type, "token_type"))));
} })
})), ("_peek_type", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t83_bound = py_bind("_peek_type", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_following = cell(v_unbound());
py_run_func({ let v_following = v_following.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_following, py_call(&py_builtin("min"), &vec![py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "index"), &v_int(1)), py_bin_op("-", &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "tokens")], &Vec::new()), &v_int(1))], &Vec::new()));
    signal_return(py_attr(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "tokens"), &cell_load(&v_following, "following")), "type"));
} })
}))], t1_class_vars.clone());
    g_set("parser.Parser", t84_class);
}
