// 📌 生成コード: src/asl/lsp.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init_lsp() {
    g_set("lsp.json", py_module_of("json"));
    g_set("lsp.re", py_module_of("re"));
    g_set("lsp.sys", py_module_of("sys"));
    g_set("lsp.BinaryIO", v_none());
    g_set("lsp.format_source", py_load_global(&g_get("formatter.format_source"), "format_source"));
    g_set("lsp.Lexer", py_load_global(&g_get("lexer.Lexer"), "Lexer"));
    g_set("lsp.Parser", py_load_global(&g_get("parser.Parser"), "Parser"));
    g_set("lsp.KEYWORDS", py_load_global(&g_get("suggestions.KEYWORDS"), "KEYWORDS"));
    g_set("lsp._KEYWORD_DOCS", py_dict_literal(vec![(Some(v_str("say")), v_str("式の値を表示します")), (Some(v_str("add")), v_str("変数を定義します")), (Some(v_str("if")), v_str("条件で分岐します")), (Some(v_str("else")), v_str("条件が成り立たないときの分岐です")), (Some(v_str("repeat")), v_str("回数を指定して繰り返します")), (Some(v_str("while")), v_str("条件が成り立つ間繰り返します")), (Some(v_str("recipe")), v_str("レシピ（関数）を定義します")), (Some(v_str("serve")), v_str("レシピから値を返します")), (Some(v_str("ask")), v_str("入力を文字列で受け取ります")), (Some(v_str("try")), v_str("エラーを rescue で受け止めます")), (Some(v_str("rescue")), v_str("try のエラーを受け止めます")), (Some(v_str("break")), v_str("繰り返しを抜けます")), (Some(v_str("continue")), v_str("繰り返しの次へ進みます")), (Some(v_str("import")), v_str("別の ASL ファイルを取り込みます")), (Some(v_str("true")), v_str("真を表します")), (Some(v_str("false")), v_str("偽を表します"))]));
    g_set("lsp._NAME", py_call(&py_attr(&py_load_global(&g_get("lsp.re"), "re"), "compile"), &vec![v_str("[A-Za-z_][A-Za-z0-9_]*")], &Vec::new()));
    g_set("lsp.diagnostics", py_func("diagnostics", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t1_bound = py_bind("diagnostics", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t1_bound[0].clone());
let v_error = cell(v_unbound());
let v_line = cell(v_unbound());
let v_match = cell(v_unbound());
let v_message = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_match = v_match.clone(); let v_message = v_message.clone(); let v_source = v_source.clone(); move || {
    let t3_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_source = v_source.clone(); move || {
    let _ = py_call(&py_attr(&py_call(&py_load_global(&g_get("lsp.Parser"), "Parser"), &vec![py_call(&py_attr(&py_call(&py_load_global(&g_get("lsp.Lexer"), "Lexer"), &vec![cell_load(&v_source, "source")], &Vec::new()), "tokenize"), &Vec::new(), &Vec::new())], &Vec::new()), "parse"), &Vec::new(), &Vec::new());
} }));
    match t3_result {
        Ok(()) => {}
        Err(t4_exc) => {
            let t4_exc = match t4_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t5_matched = false;
            if !t5_matched && py_exc_matches(&t4_exc, &py_builtin("SyntaxError")) {
                t5_matched = true;
                py_current_exc_push(t4_exc.clone());
                cell_store(&v_error, t4_exc.clone());
                let t6_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_match = v_match.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_message = v_message.clone(); move || {
    cell_store(&v_match, py_call(&py_attr(&py_load_global(&g_get("lsp.re"), "re"), "match"), &vec![v_str("line (\\d+):\\s*(.*)"), py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()), py_attr(&py_load_global(&g_get("lsp.re"), "re"), "S")], &Vec::new()));
    cell_store(&v_line, py_cond(py_truthy(&cell_load(&v_match, "match")), { let v_match = v_match.clone(); move || py_bin_op("-", &py_call(&py_builtin("int"), &vec![py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(1)], &Vec::new())], &Vec::new()), &v_int(1)) }, move || v_int(0)));
    cell_store(&v_message, py_cond(py_truthy(&cell_load(&v_match, "match")), { let v_match = v_match.clone(); move || py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(2)], &Vec::new()) }, { let v_error = v_error.clone(); move || py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()) }));
    signal_return(v_list(vec![py_dict_literal(vec![(Some(v_str("range")), py_dict_literal(vec![(Some(v_str("start")), py_dict_literal(vec![(Some(v_str("line")), py_call(&py_builtin("max"), &vec![cell_load(&v_line, "line"), v_int(0)], &Vec::new())), (Some(v_str("character")), v_int(0))])), (Some(v_str("end")), py_dict_literal(vec![(Some(v_str("line")), py_call(&py_builtin("max"), &vec![cell_load(&v_line, "line"), v_int(0)], &Vec::new())), (Some(v_str("character")), v_int(1))]))])), (Some(v_str("severity")), v_int(1)), (Some(v_str("source")), v_str("asl")), (Some(v_str("message")), cell_load(&v_message, "message"))])]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t6_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t5_matched {
                py_raise_value(t4_exc);
            }
        }
    }
    signal_return(v_list(vec![]));
} })
}));
    g_set("lsp.defined_names", py_func("defined_names", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("defined_names", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t7_bound[0].clone());
let v_found = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_line = cell(v_unbound());
let v_match = cell(v_unbound());
let v_number = cell(v_unbound());
let v_pattern = cell(v_unbound());
py_run_func({ let v_found = v_found.clone(); let v_kind = v_kind.clone(); let v_line = v_line.clone(); let v_match = v_match.clone(); let v_number = v_number.clone(); let v_pattern = v_pattern.clone(); let v_source = v_source.clone(); move || {
    cell_store(&v_found, v_list(vec![]));
    let t8_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_attr(&cell_load(&v_source, "source"), "splitlines"), &Vec::new(), &Vec::new())], &Vec::new()));
    loop {
        let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
        let t11_unpack = py_unpack(&t10_item, 2);
        cell_store(&v_number, t11_unpack[0].clone());
        cell_store(&v_line, t11_unpack[1].clone());
        let t12_code = py_run_loop_body({ let v_pattern = v_pattern.clone(); let v_kind = v_kind.clone(); let v_match = v_match.clone(); let v_line = v_line.clone(); let v_found = v_found.clone(); let v_number = v_number.clone(); move || {
    let t13_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("\\brecipe\\s+([A-Za-z_]\\w*)"), v_str("recipe")]), v_tuple(vec![v_str("\\badd\\s+([A-Za-z_]\\w*)"), v_str("variable")])]));
    loop {
        let Some(t15_item) = py_iter_next(&t13_iter) else { break; };
        let t16_unpack = py_unpack(&t15_item, 2);
        cell_store(&v_pattern, t16_unpack[0].clone());
        cell_store(&v_kind, t16_unpack[1].clone());
        let t17_code = py_run_loop_body({ let v_match = v_match.clone(); let v_pattern = v_pattern.clone(); let v_line = v_line.clone(); let v_found = v_found.clone(); let v_number = v_number.clone(); let v_kind = v_kind.clone(); move || {
    let t18_iter = py_iterate(&py_call(&py_attr(&py_load_global(&g_get("lsp.re"), "re"), "finditer"), &vec![cell_load(&v_pattern, "pattern"), cell_load(&v_line, "line")], &Vec::new()));
    loop {
        let Some(t20_item) = py_iter_next(&t18_iter) else { break; };
        cell_store(&v_match, t20_item);
        let t21_code = py_run_loop_body({ let v_found = v_found.clone(); let v_match = v_match.clone(); let v_number = v_number.clone(); let v_kind = v_kind.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_found, "found"), "append"), &vec![v_tuple(vec![py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(1)], &Vec::new()), cell_load(&v_number, "number"), cell_load(&v_kind, "kind")])], &Vec::new());
} });
        if t21_code == 1 { break; }
    }
} });
        if t17_code == 1 { break; }
    }
} });
        if t12_code == 1 { break; }
    }
    signal_return(cell_load(&v_found, "found"));
} })
}));
    g_set("lsp.completions", py_func("completions", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t22_bound = py_bind("completions", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t22_bound[0].clone());
let v__ = cell(v_unbound());
let v__BUILTIN_ARITY = cell(v_unbound());
let v_items = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_name = cell(v_unbound());
let v_seen = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v__BUILTIN_ARITY = v__BUILTIN_ARITY.clone(); let v_items = v_items.clone(); let v_kind = v_kind.clone(); let v_name = v_name.clone(); let v_seen = v_seen.clone(); let v_source = v_source.clone(); move || {
    cell_store(&v_items, {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t23_iter = py_iterate(&py_load_global(&g_get("lsp.KEYWORDS"), "KEYWORDS"));
    loop {
        let Some(t24_item) = py_iter_next(&t23_iter) else { break; };
        cell_store(&v_word, t24_item);
        items.push(py_dict_literal(vec![(Some(v_str("label")), cell_load(&v_word, "word")), (Some(v_str("kind")), v_int(14)), (Some(v_str("detail")), py_subscript(&py_load_global(&g_get("lsp._KEYWORD_DOCS"), "_KEYWORD_DOCS"), &cell_load(&v_word, "word")))]));
    }
    v_list(items)
});
    cell_store(&v_seen, py_call(&py_builtin("set"), &vec![py_load_global(&g_get("lsp.KEYWORDS"), "KEYWORDS")], &Vec::new()));
    let t25_iter = py_iterate(&py_call(&py_load_global(&g_get("lsp.defined_names"), "defined_names"), &vec![cell_load(&v_source, "source")], &Vec::new()));
    loop {
        let Some(t27_item) = py_iter_next(&t25_iter) else { break; };
        let t28_unpack = py_unpack(&t27_item, 3);
        cell_store(&v_name, t28_unpack[0].clone());
        cell_store(&v__, t28_unpack[1].clone());
        cell_store(&v_kind, t28_unpack[2].clone());
        let t29_code = py_run_loop_body({ let v_name = v_name.clone(); let v_seen = v_seen.clone(); let v_items = v_items.clone(); let v_kind = v_kind.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_name, "name"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_name, "name")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_items, "items"), "append"), &vec![py_dict_literal(vec![(Some(v_str("label")), cell_load(&v_name, "name")), (Some(v_str("kind")), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("recipe")))), move || v_int(3), move || v_int(6))), (Some(v_str("detail")), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("recipe")))), move || v_str("レシピ"), move || v_str("変数")))])], &Vec::new());
    }
} });
        if t29_code == 1 { break; }
    }
    cell_store(&v__BUILTIN_ARITY, py_load_global(&g_get("evaluator._BUILTIN_ARITY"), "_BUILTIN_ARITY"));
    let t30_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v__BUILTIN_ARITY, "_BUILTIN_ARITY")], &Vec::new()));
    loop {
        let Some(t32_item) = py_iter_next(&t30_iter) else { break; };
        cell_store(&v_name, t32_item);
        let t33_code = py_run_loop_body({ let v_name = v_name.clone(); let v_seen = v_seen.clone(); let v_items = v_items.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_name, "name"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_items, "items"), "append"), &vec![py_dict_literal(vec![(Some(v_str("label")), cell_load(&v_name, "name")), (Some(v_str("kind")), v_int(3)), (Some(v_str("detail")), v_str("組み込み"))])], &Vec::new());
    }
} });
        if t33_code == 1 { break; }
    }
    signal_return(cell_load(&v_items, "items"));
} })
}));
    g_set("lsp.hover", py_func("hover", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t34_bound = py_bind("hover", &["source", "line", "character"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t34_bound[0].clone());
let v_line = cell(t34_bound[1].clone());
let v_character = cell(t34_bound[2].clone());
let v_kinds = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_match = cell(v_unbound());
let v_text = cell(v_unbound());
let v_word = cell(v_unbound());
py_run_func({ let v_character = v_character.clone(); let v_kinds = v_kinds.clone(); let v_line = v_line.clone(); let v_lines = v_lines.clone(); let v_match = v_match.clone(); let v_source = v_source.clone(); let v_text = v_text.clone(); let v_word = v_word.clone(); move || {
    cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_source, "source"), "splitlines"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_line, "line"), &py_call(&py_builtin("len"), &vec![cell_load(&v_lines, "lines")], &Vec::new())))) {
        signal_return(v_none());
    }
    let t35_iter = py_iterate(&py_call(&py_attr(&py_load_global(&g_get("lsp._NAME"), "_NAME"), "finditer"), &vec![py_subscript(&cell_load(&v_lines, "lines"), &cell_load(&v_line, "line"))], &Vec::new()));
    loop {
        let Some(t37_item) = py_iter_next(&t35_iter) else { break; };
        cell_store(&v_match, t37_item);
        let t38_code = py_run_loop_body({ let v_match = v_match.clone(); let v_character = v_character.clone(); let v_word = v_word.clone(); let v_text = v_text.clone(); let v_kinds = v_kinds.clone(); let v_source = v_source.clone(); move || {
    if py_truthy(&{
    let t39_cmp = py_call(&py_attr(&cell_load(&v_match, "match"), "start"), &Vec::new(), &Vec::new());
    let mut t40_cmp_result = true;
    let t41_cmp = if t40_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t40_cmp_result && !py_compare_op("<=", &t39_cmp, &t41_cmp) { t40_cmp_result = false; }
    let t42_cmp = if t40_cmp_result { py_call(&py_attr(&cell_load(&v_match, "match"), "end"), &Vec::new(), &Vec::new()) } else { v_none() };
    if t40_cmp_result && !py_compare_op("<=", &t41_cmp, &t42_cmp) { t40_cmp_result = false; }
    v_bool(t40_cmp_result)
}) {
        cell_store(&v_word, py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(0)], &Vec::new()));
        if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("lsp._KEYWORD_DOCS"), "_KEYWORD_DOCS"), &cell_load(&v_word, "word")))) {
            cell_store(&v_text, v_string(py_fstr(&["**", &py_fstr_value(&cell_load(&v_word, "word"), 0, ""), "** — ", &py_fstr_value(&py_subscript(&py_load_global(&g_get("lsp._KEYWORD_DOCS"), "_KEYWORD_DOCS"), &cell_load(&v_word, "word")), 0, "")])));
        } else {
            cell_store(&v_kinds, { let v_source = v_source.clone(); {
    let v__ = cell(v_unbound());
    let v_k = cell(v_unbound());
    let v_n = cell(v_unbound());
    let result = v_dict();
    let t43_iter = py_iterate(&py_call(&py_load_global(&g_get("lsp.defined_names"), "defined_names"), &vec![cell_load(&v_source, "source")], &Vec::new()));
    loop {
        let Some(t44_item) = py_iter_next(&t43_iter) else { break; };
        let t45_unpack = py_unpack(&t44_item, 3);
        cell_store(&v_n, t45_unpack[0].clone());
        cell_store(&v__, t45_unpack[1].clone());
        cell_store(&v_k, t45_unpack[2].clone());
        py_dict_set(&result, &cell_load(&v_n, "n"), &cell_load(&v_k, "k"));
    }
    result
} });
            if py_truthy(&v_bool((!py_contains(&cell_load(&v_kinds, "kinds"), &cell_load(&v_word, "word"))))) {
                signal_return(v_none());
            }
            cell_store(&v_text, py_bin_op("+", &v_string(py_fstr(&["**", &py_fstr_value(&cell_load(&v_word, "word"), 0, ""), "** — "])), &py_cond(py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_kinds, "kinds"), &cell_load(&v_word, "word")), &v_str("recipe")))), move || v_str("レシピ"), move || v_str("変数"))));
        }
        signal_return(py_dict_literal(vec![(Some(v_str("contents")), py_dict_literal(vec![(Some(v_str("kind")), v_str("markdown")), (Some(v_str("value")), cell_load(&v_text, "text"))]))]));
    }
} });
        if t38_code == 1 { break; }
    }
    signal_return(v_none());
} })
}));
    g_set("lsp.symbols", py_func("symbols", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t46_bound = py_bind("symbols", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t46_bound[0].clone());
let v_kind = cell(v_unbound());
let v_line = cell(v_unbound());
let v_name = cell(v_unbound());
let v_result = cell(v_unbound());
let v_rng = cell(v_unbound());
py_run_func({ let v_kind = v_kind.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_rng = v_rng.clone(); let v_source = v_source.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t47_iter = py_iterate(&py_call(&py_load_global(&g_get("lsp.defined_names"), "defined_names"), &vec![cell_load(&v_source, "source")], &Vec::new()));
    loop {
        let Some(t49_item) = py_iter_next(&t47_iter) else { break; };
        let t50_unpack = py_unpack(&t49_item, 3);
        cell_store(&v_name, t50_unpack[0].clone());
        cell_store(&v_line, t50_unpack[1].clone());
        cell_store(&v_kind, t50_unpack[2].clone());
        let t51_code = py_run_loop_body({ let v_rng = v_rng.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_name = v_name.clone(); let v_kind = v_kind.clone(); move || {
    cell_store(&v_rng, py_dict_literal(vec![(Some(v_str("start")), py_dict_literal(vec![(Some(v_str("line")), cell_load(&v_line, "line")), (Some(v_str("character")), v_int(0))])), (Some(v_str("end")), py_dict_literal(vec![(Some(v_str("line")), cell_load(&v_line, "line")), (Some(v_str("character")), v_int(1))]))]));
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_dict_literal(vec![(Some(v_str("name")), cell_load(&v_name, "name")), (Some(v_str("kind")), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("recipe")))), move || v_int(12), move || v_int(13))), (Some(v_str("range")), cell_load(&v_rng, "rng")), (Some(v_str("selectionRange")), cell_load(&v_rng, "rng"))])], &Vec::new());
} });
        if t51_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
}));
    let t52_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t63_class = py_make_class("LanguageServer", vec![], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t53_bound = py_bind("__init__", &["reader", "writer"], vec![], &[], vec![], args, kwargs);
let v_reader = cell(t53_bound[0].clone());
let v_writer = cell(t53_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_reader = v_reader.clone(); let v_self = v_self.clone(); let v_writer = v_writer.clone(); move || {
    py_set_attr(&cell_load(&v_self, "self"), "reader", cell_load(&v_reader, "reader"));
    py_set_attr(&cell_load(&v_self, "self"), "writer", cell_load(&v_writer, "writer"));
    py_set_attr(&cell_load(&v_self, "self"), "documents", py_dict_literal(vec![]));
} })
})), ("_send", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t54_bound = py_bind("_send", &["payload"], vec![], &[], vec![], args, kwargs);
let v_payload = cell(t54_bound[0].clone());
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_payload = v_payload.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_body, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("lsp.json"), "json"), "dumps"), &vec![cell_load(&v_payload, "payload")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false))])), "encode"), &vec![v_str("utf-8")], &Vec::new()));
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "writer"), "write"), &vec![py_bin_op("+", &py_call(&py_attr(&v_string(py_fstr(&["Content-Length: ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_body, "body")], &Vec::new()), 0, ""), "\r\n\r\n"])), "encode"), &vec![v_str("ascii")], &Vec::new()), &cell_load(&v_body, "body"))], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "writer"), "flush"), &Vec::new(), &Vec::new());
} })
})), ("_read", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t55_bound = py_bind("_read", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_length = cell(v_unbound());
let v_line = cell(v_unbound());
py_run_func({ let v_length = v_length.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_length, v_none());
    while py_truthy(&v_bool(true)) {
        let t57_code = py_run_loop_body({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_length = v_length.clone(); move || {
    cell_store(&v_line, py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "reader"), "readline"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_line, "line")))) {
        signal_return(v_none());
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_bytes(vec![13, 10]), v_bytes(vec![10])]), &cell_load(&v_line, "line")))) {
        signal_break();
    }
    if py_truthy(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_line, "line"), "lower"), &Vec::new(), &Vec::new()), "startswith"), &vec![v_bytes(vec![99, 111, 110, 116, 101, 110, 116, 45, 108, 101, 110, 103, 116, 104, 58])], &Vec::new())) {
        cell_store(&v_length, py_call(&py_builtin("int"), &vec![py_subscript(&py_call(&py_attr(&cell_load(&v_line, "line"), "split"), &vec![v_bytes(vec![58]), v_int(1)], &Vec::new()), &v_int(1))], &Vec::new()));
    }
} });
        if t57_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_is(&cell_load(&v_length, "length"), &v_none()))) {
        signal_return(v_none());
    }
    signal_return(py_call(&py_attr(&py_load_global(&g_get("lsp.json"), "json"), "loads"), &vec![py_call(&py_attr(&py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "reader"), "read"), &vec![cell_load(&v_length, "length")], &Vec::new()), "decode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()));
} })
})), ("_publish", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t58_bound = py_bind("_publish", &["uri"], vec![], &[], vec![], args, kwargs);
let v_uri = cell(t58_bound[0].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); let v_uri = v_uri.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_send"), &vec![py_dict_literal(vec![(Some(v_str("jsonrpc")), v_str("2.0")), (Some(v_str("method")), v_str("textDocument/publishDiagnostics")), (Some(v_str("params")), py_dict_literal(vec![(Some(v_str("uri")), cell_load(&v_uri, "uri")), (Some(v_str("diagnostics")), py_call(&py_load_global(&g_get("lsp.diagnostics"), "diagnostics"), &vec![py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "documents"), "get"), &vec![cell_load(&v_uri, "uri"), v_str("")], &Vec::new())], &Vec::new()))]))])], &Vec::new());
} })
})), ("handle", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t59_bound = py_bind("handle", &["message"], vec![], &[], vec![], args, kwargs);
let v_message = cell(t59_bound[0].clone());
let v_self = cell(self_value.clone());
let v_changes = cell(v_unbound());
let v_doc = cell(v_unbound());
let v_formatted = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_method = cell(v_unbound());
let v_params = cell(v_unbound());
let v_position = cell(v_unbound());
let v_request_id = cell(v_unbound());
let v_result = cell(v_unbound());
let v_source = cell(v_unbound());
let v_uri = cell(v_unbound());
py_run_func({ let v_changes = v_changes.clone(); let v_doc = v_doc.clone(); let v_formatted = v_formatted.clone(); let v_lines = v_lines.clone(); let v_message = v_message.clone(); let v_method = v_method.clone(); let v_params = v_params.clone(); let v_position = v_position.clone(); let v_request_id = v_request_id.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_source = v_source.clone(); let v_uri = v_uri.clone(); move || {
    cell_store(&v_method, py_call(&py_attr(&cell_load(&v_message, "message"), "get"), &vec![v_str("method"), v_str("")], &Vec::new()));
    cell_store(&v_params, py_or(&py_call(&py_attr(&cell_load(&v_message, "message"), "get"), &vec![v_str("params")], &Vec::new()), move || py_dict_literal(vec![])));
    cell_store(&v_request_id, py_call(&py_attr(&cell_load(&v_message, "message"), "get"), &vec![v_str("id")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("exit")))) {
        signal_return(v_bool(false));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("initialize")))) {
        cell_store(&v_result, py_dict_literal(vec![(Some(v_str("capabilities")), py_dict_literal(vec![(Some(v_str("textDocumentSync")), v_int(1)), (Some(v_str("completionProvider")), py_dict_literal(vec![])), (Some(v_str("hoverProvider")), v_bool(true)), (Some(v_str("documentFormattingProvider")), v_bool(true)), (Some(v_str("documentSymbolProvider")), v_bool(true))]))]));
    } else {
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("textDocument/didOpen"), v_str("textDocument/didChange")]), &cell_load(&v_method, "method")))) {
            cell_store(&v_doc, py_or(&py_call(&py_attr(&cell_load(&v_params, "params"), "get"), &vec![v_str("textDocument")], &Vec::new()), move || py_dict_literal(vec![])));
            cell_store(&v_uri, py_call(&py_attr(&cell_load(&v_doc, "doc"), "get"), &vec![v_str("uri"), v_str("")], &Vec::new()));
            if py_truthy(&py_call(&py_attr(&cell_load(&v_method, "method"), "endswith"), &vec![v_str("didOpen")], &Vec::new())) {
                py_set_item(&py_attr(&cell_load(&v_self, "self"), "documents"), &cell_load(&v_uri, "uri"), &py_call(&py_attr(&cell_load(&v_doc, "doc"), "get"), &vec![v_str("text"), v_str("")], &Vec::new()));
            } else {
                cell_store(&v_changes, py_or(&py_call(&py_attr(&cell_load(&v_params, "params"), "get"), &vec![v_str("contentChanges")], &Vec::new()), move || v_list(vec![py_dict_literal(vec![])])));
                py_set_item(&py_attr(&cell_load(&v_self, "self"), "documents"), &cell_load(&v_uri, "uri"), &py_call(&py_attr(&py_subscript(&cell_load(&v_changes, "changes"), &py_unary("-", &v_int(1))), "get"), &vec![v_str("text"), v_str("")], &Vec::new()));
            }
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_publish"), &vec![cell_load(&v_uri, "uri")], &Vec::new());
            signal_return(v_bool(true));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/didClose")))) {
                cell_store(&v_uri, py_call(&py_attr(&py_or(&py_call(&py_attr(&cell_load(&v_params, "params"), "get"), &vec![v_str("textDocument")], &Vec::new()), move || py_dict_literal(vec![])), "get"), &vec![v_str("uri"), v_str("")], &Vec::new()));
                let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "documents"), "pop"), &vec![cell_load(&v_uri, "uri"), v_none()], &Vec::new());
                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_send"), &vec![py_dict_literal(vec![(Some(v_str("jsonrpc")), v_str("2.0")), (Some(v_str("method")), v_str("textDocument/publishDiagnostics")), (Some(v_str("params")), py_dict_literal(vec![(Some(v_str("uri")), cell_load(&v_uri, "uri")), (Some(v_str("diagnostics")), v_list(vec![]))]))])], &Vec::new());
                signal_return(v_bool(true));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("shutdown")))) {
                    cell_store(&v_result, v_none());
                } else {
                    cell_store(&v_uri, py_call(&py_attr(&py_or(&py_call(&py_attr(&cell_load(&v_params, "params"), "get"), &vec![v_str("textDocument")], &Vec::new()), move || py_dict_literal(vec![])), "get"), &vec![v_str("uri"), v_str("")], &Vec::new()));
                    cell_store(&v_source, py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "documents"), "get"), &vec![cell_load(&v_uri, "uri"), v_str("")], &Vec::new()));
                    cell_store(&v_position, py_or(&py_call(&py_attr(&cell_load(&v_params, "params"), "get"), &vec![v_str("position")], &Vec::new()), move || py_dict_literal(vec![])));
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/completion")))) {
                        cell_store(&v_result, py_call(&py_load_global(&g_get("lsp.completions"), "completions"), &vec![cell_load(&v_source, "source")], &Vec::new()));
                    } else {
                        if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/hover")))) {
                            cell_store(&v_result, py_call(&py_load_global(&g_get("lsp.hover"), "hover"), &vec![cell_load(&v_source, "source"), py_call(&py_attr(&cell_load(&v_position, "position"), "get"), &vec![v_str("line"), v_int(0)], &Vec::new()), py_call(&py_attr(&cell_load(&v_position, "position"), "get"), &vec![v_str("character"), v_int(0)], &Vec::new())], &Vec::new()));
                        } else {
                            if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/documentSymbol")))) {
                                cell_store(&v_result, py_call(&py_load_global(&g_get("lsp.symbols"), "symbols"), &vec![cell_load(&v_source, "source")], &Vec::new()));
                            } else {
                                if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/formatting")))) {
                                    cell_store(&v_formatted, py_call(&py_load_global(&g_get("lsp.format_source"), "format_source"), &vec![cell_load(&v_source, "source")], &Vec::new()));
                                    cell_store(&v_lines, py_call(&py_attr(&cell_load(&v_source, "source"), "splitlines"), &Vec::new(), &Vec::new()));
                                    cell_store(&v_result, py_cond(py_truthy(&v_bool((!py_eq(&cell_load(&v_formatted, "formatted"), &cell_load(&v_source, "source"))))), { let v_lines = v_lines.clone(); let v_formatted = v_formatted.clone(); move || v_list(vec![py_dict_literal(vec![(Some(v_str("range")), py_dict_literal(vec![(Some(v_str("start")), py_dict_literal(vec![(Some(v_str("line")), v_int(0)), (Some(v_str("character")), v_int(0))])), (Some(v_str("end")), py_dict_literal(vec![(Some(v_str("line")), py_call(&py_builtin("len"), &vec![cell_load(&v_lines, "lines")], &Vec::new())), (Some(v_str("character")), v_int(0))]))])), (Some(v_str("newText")), cell_load(&v_formatted, "formatted"))])]) }, move || v_list(vec![])));
                                } else {
                                    cell_store(&v_result, v_none());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if py_truthy(&v_bool((!py_is(&cell_load(&v_request_id, "request_id"), &v_none())))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_send"), &vec![py_dict_literal(vec![(Some(v_str("jsonrpc")), v_str("2.0")), (Some(v_str("id")), cell_load(&v_request_id, "request_id")), (Some(v_str("result")), cell_load(&v_result, "result"))])], &Vec::new());
    }
    signal_return(v_bool(true));
} })
})), ("serve", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t60_bound = py_bind("serve", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_message = cell(v_unbound());
py_run_func({ let v_message = v_message.clone(); let v_self = v_self.clone(); move || {
    while py_truthy(&v_bool(true)) {
        let t62_code = py_run_loop_body({ let v_message = v_message.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_message, py_call(&py_attr(&cell_load(&v_self, "self"), "_read"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_message, "message"), &v_none())), { let v_self = v_self.clone(); let v_message = v_message.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "handle"), &vec![cell_load(&v_message, "message")], &Vec::new()))) })) {
        signal_return(v_int(0));
    }
} });
        if t62_code == 1 { break; }
    }
} })
}))], t52_class_vars.clone());
    g_set("lsp.LanguageServer", t63_class);
    g_set("lsp.main", py_func("main", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t64_bound = py_bind("main", &[], vec![], &[], vec![], args, kwargs);
py_run_func({  move || {
    signal_return(py_call(&py_attr(&py_call(&py_load_global(&g_get("lsp.LanguageServer"), "LanguageServer"), &vec![py_attr(&py_attr(&py_load_global(&g_get("lsp.sys"), "sys"), "stdin"), "buffer"), py_attr(&py_attr(&py_load_global(&g_get("lsp.sys"), "sys"), "stdout"), "buffer")], &Vec::new()), "serve"), &Vec::new(), &Vec::new()));
} })
}));
}
