// 📌 生成コード: src/asl/tokens.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, non_snake_case, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init_tokens() {
    g_set("tokens.dataclass", v_none());
    g_set("tokens.Enum", v_none());
    g_set("tokens.auto", v_none());
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t2_class = py_make_class("TokenType", vec![py_load_global(&g_get("tokens.Enum"), "Enum")], vec![], t1_class_vars.clone());
    py_make_enum(&t2_class, &["SAY", "ADD", "IF", "ELSE", "REPEAT", "RECIPE", "SERVE", "ASK", "TRY", "RESCUE", "WHILE", "BREAK", "CONTINUE", "IMPORT", "TRUE", "FALSE", "STRING", "NUMBER", "IDENT", "PLUS", "MINUS", "STAR", "SLASH", "PERCENT", "ASSIGN", "EQ", "NEQ", "LT", "LTE", "GT", "GTE", "LPAREN", "RPAREN", "LBRACE", "RBRACE", "LBRACKET", "RBRACKET", "COMMA", "COLON", "SEMICOLON", "EOF"]);
    g_set("tokens.TokenType", t2_class);
    let t3_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t4_class = py_make_class("Token", vec![], vec![], t3_class_vars.clone());
    py_make_dataclass(&t4_class, &["type", "lexeme", "line"], vec![], true);
    g_set("tokens.Token", t4_class);
}
