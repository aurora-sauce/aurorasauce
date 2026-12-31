// 📌 生成コード: src/asl/lexer.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init_lexer() {
    g_set("lexer.Token", py_load_global(&g_get("tokens.Token"), "Token"));
    g_set("lexer.TokenType", py_load_global(&g_get("tokens.TokenType"), "TokenType"));
    g_set("lexer._ASCII_DIGITS", py_call(&py_builtin("frozenset"), &vec![v_str("0123456789")], &Vec::new()));
    g_set("lexer._SINGLE", py_dict_literal(vec![(Some(v_str(";")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "SEMICOLON")), (Some(v_str("+")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "PLUS")), (Some(v_str("-")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "MINUS")), (Some(v_str("*")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "STAR")), (Some(v_str("/")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "SLASH")), (Some(v_str("%")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "PERCENT")), (Some(v_str("=")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "ASSIGN")), (Some(v_str("<")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "LT")), (Some(v_str(">")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "GT")), (Some(v_str("(")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "LPAREN")), (Some(v_str(")")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "RPAREN")), (Some(v_str("{")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "LBRACE")), (Some(v_str("}")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "RBRACE")), (Some(v_str("[")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "LBRACKET")), (Some(v_str("]")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "RBRACKET")), (Some(v_str(",")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "COMMA")), (Some(v_str(":")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "COLON"))]));
    g_set("lexer._DOUBLE", py_dict_literal(vec![(Some(v_str("==")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "EQ")), (Some(v_str("!=")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "NEQ")), (Some(v_str("<=")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "LTE")), (Some(v_str(">=")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "GTE"))]));
    g_set("lexer._KEYWORDS", py_dict_literal(vec![(Some(v_str("say")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "SAY")), (Some(v_str("add")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "ADD")), (Some(v_str("if")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "IF")), (Some(v_str("else")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "ELSE")), (Some(v_str("repeat")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "REPEAT")), (Some(v_str("recipe")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "RECIPE")), (Some(v_str("serve")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "SERVE")), (Some(v_str("ask")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "ASK")), (Some(v_str("try")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "TRY")), (Some(v_str("rescue")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "RESCUE")), (Some(v_str("while")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "WHILE")), (Some(v_str("break")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "BREAK")), (Some(v_str("continue")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "CONTINUE")), (Some(v_str("import")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "IMPORT")), (Some(v_str("true")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "TRUE")), (Some(v_str("false")), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "FALSE"))]));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t34_class = py_make_class("Lexer", vec![], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("__init__", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t2_bound[0].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); let v_source = v_source.clone(); move || {
    py_set_attr(&cell_load(&v_self, "self"), "source", py_call(&py_attr(&cell_load(&v_source, "source"), "removeprefix"), &vec![v_str("\u{feff}")], &Vec::new()));
    py_set_attr(&cell_load(&v_self, "self"), "pos", v_int(0));
    py_set_attr(&cell_load(&v_self, "self"), "line", v_int(1));
} })
})), ("tokenize", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t3_bound = py_bind("tokenize", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_pair = cell(v_unbound());
let v_tokens = cell(v_unbound());
let v_word = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_pair = v_pair.clone(); let v_self = v_self.clone(); let v_tokens = v_tokens.clone(); let v_word = v_word.clone(); move || {
    cell_store(&v_tokens, v_list(vec![]));
    while py_truthy(&v_bool(py_compare_op("<", &py_attr(&cell_load(&v_self, "self"), "pos"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "source")], &Vec::new())))) {
        let t5_code = py_run_loop_body({ let v_char = v_char.clone(); let v_self = v_self.clone(); let v_pair = v_pair.clone(); let v_tokens = v_tokens.clone(); let v_word = v_word.clone(); move || {
    cell_store(&v_char, py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_attr(&cell_load(&v_self, "self"), "pos")));
    if py_truthy(&py_call(&py_attr(&cell_load(&v_char, "char"), "isspace"), &Vec::new(), &Vec::new())) {
        if py_truthy(&v_bool(py_contains(&v_str("\n  "), &cell_load(&v_char, "char")))) {
            let t6_obj = cell_load(&v_self, "self");
            py_set_attr(&t6_obj, "line", py_aug_assign("+", &py_attr(&t6_obj, "line"), &v_int(1)));
        }
        let t7_obj = cell_load(&v_self, "self");
        py_set_attr(&t7_obj, "pos", py_aug_assign("+", &py_attr(&t7_obj, "pos"), &v_int(1)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("#")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_skip_to_line_end"), &Vec::new(), &Vec::new());
        signal_continue();
    }
    if py_truthy(&v_bool(py_contains(&v_str("<>=!"), &cell_load(&v_char, "char")))) {
        cell_store(&v_pair, py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_attr(&cell_load(&v_self, "self"), "pos"), stop: py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "pos"), &v_int(2)), step: v_none() }))));
        if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("lexer._DOUBLE"), "_DOUBLE"), &cell_load(&v_pair, "pair")))) {
            let _ = py_call(&py_attr(&cell_load(&v_tokens, "tokens"), "append"), &vec![py_call(&py_load_global(&g_get("lexer.Token"), "Token"), &vec![py_subscript(&py_load_global(&g_get("lexer._DOUBLE"), "_DOUBLE"), &cell_load(&v_pair, "pair")), cell_load(&v_pair, "pair"), py_attr(&cell_load(&v_self, "self"), "line")], &Vec::new())], &Vec::new());
            let t8_obj = cell_load(&v_self, "self");
            py_set_attr(&t8_obj, "pos", py_aug_assign("+", &py_attr(&t8_obj, "pos"), &v_int(2)));
            signal_continue();
        }
        if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("lexer._SINGLE"), "_SINGLE"), &cell_load(&v_char, "char")))) {
            let _ = py_call(&py_attr(&cell_load(&v_tokens, "tokens"), "append"), &vec![py_call(&py_load_global(&g_get("lexer.Token"), "Token"), &vec![py_subscript(&py_load_global(&g_get("lexer._SINGLE"), "_SINGLE"), &cell_load(&v_char, "char")), cell_load(&v_char, "char"), py_attr(&cell_load(&v_self, "self"), "line")], &Vec::new())], &Vec::new());
            let t9_obj = cell_load(&v_self, "self");
            py_set_attr(&t9_obj, "pos", py_aug_assign("+", &py_attr(&t9_obj, "pos"), &v_int(1)));
            signal_continue();
        }
        py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_self, "self"), "line"), 0, ""), ": 使えない文字 '", &py_fstr_value(&cell_load(&v_char, "char"), 0, ""), "' があります"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("lexer._SINGLE"), "_SINGLE"), &cell_load(&v_char, "char")))) {
        let _ = py_call(&py_attr(&cell_load(&v_tokens, "tokens"), "append"), &vec![py_call(&py_load_global(&g_get("lexer.Token"), "Token"), &vec![py_subscript(&py_load_global(&g_get("lexer._SINGLE"), "_SINGLE"), &cell_load(&v_char, "char")), cell_load(&v_char, "char"), py_attr(&cell_load(&v_self, "self"), "line")], &Vec::new())], &Vec::new());
        let t10_obj = cell_load(&v_self, "self");
        py_set_attr(&t10_obj, "pos", py_aug_assign("+", &py_attr(&t10_obj, "pos"), &v_int(1)));
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\"")))) {
        let _ = py_call(&py_attr(&cell_load(&v_tokens, "tokens"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_read_string"), &Vec::new(), &Vec::new())], &Vec::new());
        signal_continue();
    }
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("lexer._ASCII_DIGITS"), "_ASCII_DIGITS"), &cell_load(&v_char, "char")))) {
        let _ = py_call(&py_attr(&cell_load(&v_tokens, "tokens"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_read_number"), &Vec::new(), &Vec::new())], &Vec::new());
        signal_continue();
    }
    if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_char, "char"), "isalpha"), &Vec::new(), &Vec::new()), { let v_char = v_char.clone(); move || v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("_"))) })) {
        cell_store(&v_word, py_call(&py_attr(&cell_load(&v_self, "self"), "_read_word"), &Vec::new(), &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_tokens, "tokens"), "append"), &vec![py_call(&py_load_global(&g_get("lexer.Token"), "Token"), &vec![py_call(&py_attr(&py_load_global(&g_get("lexer._KEYWORDS"), "_KEYWORDS"), "get"), &vec![cell_load(&v_word, "word"), py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "IDENT")], &Vec::new()), cell_load(&v_word, "word"), py_attr(&cell_load(&v_self, "self"), "line")], &Vec::new())], &Vec::new());
        signal_continue();
    }
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_self, "self"), "line"), 0, ""), ": 使えない文字 '", &py_fstr_value(&cell_load(&v_char, "char"), 0, ""), "' があります"]))], &Vec::new()));
} });
        if t5_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_tokens, "tokens"), "append"), &vec![py_call(&py_load_global(&g_get("lexer.Token"), "Token"), &vec![py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "EOF"), v_str(""), py_attr(&cell_load(&v_self, "self"), "line")], &Vec::new())], &Vec::new());
    signal_return(cell_load(&v_tokens, "tokens"));
} })
})), ("_skip_to_line_end", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t11_bound = py_bind("_skip_to_line_end", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); move || {
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &py_attr(&cell_load(&v_self, "self"), "pos"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "source")], &Vec::new()))), { let v_self = v_self.clone(); move || v_bool((!py_contains(&v_str("\n  "), &py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_attr(&cell_load(&v_self, "self"), "pos"))))) })) {
        let t13_code = py_run_loop_body({ let v_self = v_self.clone(); move || {
    let t14_obj = cell_load(&v_self, "self");
    py_set_attr(&t14_obj, "pos", py_aug_assign("+", &py_attr(&t14_obj, "pos"), &v_int(1)));
} });
        if t13_code == 1 { break; }
    }
} })
})), ("_read_word", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t15_bound = py_bind("_read_word", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_start = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); move || {
    cell_store(&v_start, py_attr(&cell_load(&v_self, "self"), "pos"));
    while py_truthy(&v_bool(py_compare_op("<", &py_attr(&cell_load(&v_self, "self"), "pos"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "source")], &Vec::new())))) {
        let t17_code = py_run_loop_body({ let v_char = v_char.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_char, py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_attr(&cell_load(&v_self, "self"), "pos")));
    if py_truthy(&v_bool(!py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_char, "char"), "isalnum"), &Vec::new(), &Vec::new()), { let v_char = v_char.clone(); move || v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("_"))) })))) {
        signal_break();
    }
    let t18_obj = cell_load(&v_self, "self");
    py_set_attr(&t18_obj, "pos", py_aug_assign("+", &py_attr(&t18_obj, "pos"), &v_int(1)));
} });
        if t17_code == 1 { break; }
    }
    signal_return(py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_attr(&cell_load(&v_self, "self"), "pos"), step: v_none() }))));
} })
})), ("_read_number", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("_read_number", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_start = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_start = v_start.clone(); move || {
    cell_store(&v_start, py_attr(&cell_load(&v_self, "self"), "pos"));
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &py_attr(&cell_load(&v_self, "self"), "pos"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "source")], &Vec::new()))), { let v_self = v_self.clone(); move || v_bool(py_contains(&py_load_global(&g_get("lexer._ASCII_DIGITS"), "_ASCII_DIGITS"), &py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_attr(&cell_load(&v_self, "self"), "pos")))) })) {
        let t21_code = py_run_loop_body({ let v_self = v_self.clone(); move || {
    let t22_obj = cell_load(&v_self, "self");
    py_set_attr(&t22_obj, "pos", py_aug_assign("+", &py_attr(&t22_obj, "pos"), &v_int(1)));
} });
        if t21_code == 1 { break; }
    }
    if py_truthy(&py_and(&v_bool(py_compare_op("<", &py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "pos"), &v_int(1)), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "source")], &Vec::new()))), { let v_self = v_self.clone(); move || py_and(&v_bool(py_eq(&py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_attr(&cell_load(&v_self, "self"), "pos")), &v_str("."))), { let v_self = v_self.clone(); move || v_bool(py_contains(&py_load_global(&g_get("lexer._ASCII_DIGITS"), "_ASCII_DIGITS"), &py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "pos"), &v_int(1))))) }) })) {
        let t23_obj = cell_load(&v_self, "self");
        py_set_attr(&t23_obj, "pos", py_aug_assign("+", &py_attr(&t23_obj, "pos"), &v_int(1)));
        while py_truthy(&py_and(&v_bool(py_compare_op("<", &py_attr(&cell_load(&v_self, "self"), "pos"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "source")], &Vec::new()))), { let v_self = v_self.clone(); move || v_bool(py_contains(&py_load_global(&g_get("lexer._ASCII_DIGITS"), "_ASCII_DIGITS"), &py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_attr(&cell_load(&v_self, "self"), "pos")))) })) {
            let t25_code = py_run_loop_body({ let v_self = v_self.clone(); move || {
    let t26_obj = cell_load(&v_self, "self");
    py_set_attr(&t26_obj, "pos", py_aug_assign("+", &py_attr(&t26_obj, "pos"), &v_int(1)));
} });
            if t25_code == 1 { break; }
        }
    }
    signal_return(py_call(&py_load_global(&g_get("lexer.Token"), "Token"), &vec![py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "NUMBER"), py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_attr(&cell_load(&v_self, "self"), "pos"), step: v_none() }))), py_attr(&cell_load(&v_self, "self"), "line")], &Vec::new()));
} })
})), ("_read_string", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t27_bound = py_bind("_read_string", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_start = cell(v_unbound());
let v_start_line = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_start_line = v_start_line.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_start_line, py_attr(&cell_load(&v_self, "self"), "line"));
    let t28_obj = cell_load(&v_self, "self");
    py_set_attr(&t28_obj, "pos", py_aug_assign("+", &py_attr(&t28_obj, "pos"), &v_int(1)));
    cell_store(&v_start, py_attr(&cell_load(&v_self, "self"), "pos"));
    while py_truthy(&v_bool(py_compare_op("<", &py_attr(&cell_load(&v_self, "self"), "pos"), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_self, "self"), "source")], &Vec::new())))) {
        let t30_code = py_run_loop_body({ let v_char = v_char.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_start = v_start.clone(); let v_start_line = v_start_line.clone(); move || {
    cell_store(&v_char, py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &py_attr(&cell_load(&v_self, "self"), "pos")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\"")))) {
        cell_store(&v_text, py_subscript(&py_attr(&cell_load(&v_self, "self"), "source"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_attr(&cell_load(&v_self, "self"), "pos"), step: v_none() }))));
        let t31_obj = cell_load(&v_self, "self");
        py_set_attr(&t31_obj, "pos", py_aug_assign("+", &py_attr(&t31_obj, "pos"), &v_int(1)));
        signal_return(py_call(&py_load_global(&g_get("lexer.Token"), "Token"), &vec![py_attr(&py_load_global(&g_get("lexer.TokenType"), "TokenType"), "STRING"), cell_load(&v_text, "text"), cell_load(&v_start_line, "start_line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_str("\n  "), &cell_load(&v_char, "char")))) {
        let t32_obj = cell_load(&v_self, "self");
        py_set_attr(&t32_obj, "line", py_aug_assign("+", &py_attr(&t32_obj, "line"), &v_int(1)));
    }
    let t33_obj = cell_load(&v_self, "self");
    py_set_attr(&t33_obj, "pos", py_aug_assign("+", &py_attr(&t33_obj, "pos"), &v_int(1)));
} });
        if t30_code == 1 { break; }
    }
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_start_line, "start_line"), 0, ""), ": unterminated string"]))], &Vec::new()));
} })
}))], t1_class_vars.clone());
    g_set("lexer.Lexer", t34_class);
}
