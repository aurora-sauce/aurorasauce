// 📌 生成コード: src/asl/lsp.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, non_snake_case, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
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
    g_set("lsp._NAME", py_call_method_no_kw(&py_load_global(&g_get("lsp.re"), "re"), "compile", &[v_str("[A-Za-z_][A-Za-z0-9_]*")]));
    g_set("lsp.diagnostics", py_func("diagnostics", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t1_bound = py_bind("diagnostics", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t1_bound[0].clone());
let v_error = cell(v_unbound());
let v_line = cell(v_unbound());
let v_match = cell(v_unbound());
let v_message = cell(v_unbound());
py_run_func({ let v_error = v_error.clone(); let v_line = v_line.clone(); let v_match = v_match.clone(); let v_message = v_message.clone(); let v_source = v_source.clone(); move || {
    let t3_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_source = v_source.clone(); move || {
    let _ = py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("lsp.Parser"), "Parser"), &[py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("lsp.Lexer"), "Lexer"), &[cell_load(&v_source, "source")]), "tokenize", &[])]), "parse", &[]);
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
    cell_store(&v_match, py_call_method_no_kw(&py_load_global(&g_get("lsp.re"), "re"), "match", &[v_str("line (\\d+):\\s*(.*)"), py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]), py_attr(&py_load_global(&g_get("lsp.re"), "re"), "S")]));
    cell_store(&v_line, py_cond(py_truthy(&cell_load(&v_match, "match")), { let v_match = v_match.clone(); move || py_bin_op("-", &py_call_no_kw(&py_builtin("int"), &[py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(1)])]), &v_int(1)) }, move || v_int(0)));
    cell_store(&v_message, py_cond(py_truthy(&cell_load(&v_match, "match")), { let v_match = v_match.clone(); move || py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(2)]) }, { let v_error = v_error.clone(); move || py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]) }));
    signal_return(v_list(vec![py_dict_literal(vec![(Some(v_str("range")), py_dict_literal(vec![(Some(v_str("start")), py_dict_literal(vec![(Some(v_str("line")), py_call_no_kw(&py_builtin("max"), &[cell_load(&v_line, "line"), v_int(0)])), (Some(v_str("character")), v_int(0))])), (Some(v_str("end")), py_dict_literal(vec![(Some(v_str("line")), py_call_no_kw(&py_builtin("max"), &[cell_load(&v_line, "line"), v_int(0)])), (Some(v_str("character")), v_int(1))]))])), (Some(v_str("severity")), v_int(1)), (Some(v_str("source")), v_str("asl")), (Some(v_str("message")), cell_load(&v_message, "message"))])]));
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_found, v_list(vec![]));
let t8_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[py_call_method_no_kw(&cell_load(&v_source, "source"), "splitlines", &[])]));
loop {
    let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
    let t11_unpack = py_unpack(&t10_item, 2);
    cell_store(&v_number, t11_unpack[0].clone());
    cell_store(&v_line, t11_unpack[1].clone());
    let t12_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("\\brecipe\\s+([A-Za-z_]\\w*)"), v_str("recipe")]), v_tuple(vec![v_str("\\badd\\s+([A-Za-z_]\\w*)"), v_str("variable")])]));
    loop {
        let Some(t14_item) = py_iter_next(&t12_iter) else { break; };
        let t15_unpack = py_unpack(&t14_item, 2);
        cell_store(&v_pattern, t15_unpack[0].clone());
        cell_store(&v_kind, t15_unpack[1].clone());
        let t16_iter = py_iterate(&py_call_method_no_kw(&py_load_global(&g_get("lsp.re"), "re"), "finditer", &[cell_load(&v_pattern, "pattern"), cell_load(&v_line, "line")]));
        loop {
            let Some(t18_item) = py_iter_next(&t16_iter) else { break; };
            cell_store(&v_match, t18_item);
            let _ = py_call_method_no_kw(&cell_load(&v_found, "found"), "append", &[v_tuple(vec![py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(1)]), cell_load(&v_number, "number"), cell_load(&v_kind, "kind")])]);
        }
    }
}
return cell_load(&v_found, "found");
}));
    g_set("lsp.completions", py_func("completions", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("completions", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t19_bound[0].clone());
let v__ = cell(v_unbound());
let v__BUILTIN_ARITY = cell(v_unbound());
let v_items = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_name = cell(v_unbound());
let v_seen = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_items, {
    let v_word = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t20_iter = py_iterate(&py_load_global(&g_get("lsp.KEYWORDS"), "KEYWORDS"));
    loop {
        let Some(t21_item) = py_iter_next(&t20_iter) else { break; };
        cell_store(&v_word, t21_item);
        items.push(py_dict_literal(vec![(Some(v_str("label")), cell_load(&v_word, "word")), (Some(v_str("kind")), v_int(14)), (Some(v_str("detail")), py_subscript(&py_load_global(&g_get("lsp._KEYWORD_DOCS"), "_KEYWORD_DOCS"), &cell_load(&v_word, "word")))]));
    }
    v_list(items)
});
cell_store(&v_seen, py_call_no_kw(&py_builtin("set"), &[py_load_global(&g_get("lsp.KEYWORDS"), "KEYWORDS")]));
let t22_iter = py_iterate(&py_call_no_kw(&py_load_global(&g_get("lsp.defined_names"), "defined_names"), &[cell_load(&v_source, "source")]));
loop {
    let Some(t24_item) = py_iter_next(&t22_iter) else { break; };
    let t25_unpack = py_unpack(&t24_item, 3);
    cell_store(&v_name, t25_unpack[0].clone());
    cell_store(&v__, t25_unpack[1].clone());
    cell_store(&v_kind, t25_unpack[2].clone());
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_name, "name")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_name, "name")]);
        let _ = py_call_method_no_kw(&cell_load(&v_items, "items"), "append", &[py_dict_literal(vec![(Some(v_str("label")), cell_load(&v_name, "name")), (Some(v_str("kind")), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("recipe")))), move || v_int(3), move || v_int(6))), (Some(v_str("detail")), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("recipe")))), move || v_str("レシピ"), move || v_str("変数")))])]);
    }
}
cell_store(&v__BUILTIN_ARITY, py_load_global(&g_get("evaluator._BUILTIN_ARITY"), "_BUILTIN_ARITY"));
let t26_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v__BUILTIN_ARITY, "_BUILTIN_ARITY")]));
loop {
    let Some(t28_item) = py_iter_next(&t26_iter) else { break; };
    cell_store(&v_name, t28_item);
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_name, "name")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_items, "items"), "append", &[py_dict_literal(vec![(Some(v_str("label")), cell_load(&v_name, "name")), (Some(v_str("kind")), v_int(3)), (Some(v_str("detail")), v_str("組み込み"))])]);
    }
}
return cell_load(&v_items, "items");
}));
    g_set("lsp.hover", py_func("hover", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t29_bound = py_bind("hover", &["source", "line", "character"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t29_bound[0].clone());
let v_line = cell(t29_bound[1].clone());
let v_character = cell(t29_bound[2].clone());
let v_kinds = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_match = cell(v_unbound());
let v_text = cell(v_unbound());
let v_word = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_source, "source"), "splitlines", &[]));
if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_line, "line"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lines, "lines")])))) {
    return v_none();
}
let t30_iter = py_iterate(&py_call_method_no_kw(&py_load_global(&g_get("lsp._NAME"), "_NAME"), "finditer", &[py_subscript(&cell_load(&v_lines, "lines"), &cell_load(&v_line, "line"))]));
loop {
    let Some(t32_item) = py_iter_next(&t30_iter) else { break; };
    cell_store(&v_match, t32_item);
    if py_truthy(&{
    let t33_cmp = py_call_method_no_kw(&cell_load(&v_match, "match"), "start", &[]);
    let mut t34_cmp_result = true;
    let t35_cmp = if t34_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t34_cmp_result && !py_compare_op("<=", &t33_cmp, &t35_cmp) { t34_cmp_result = false; }
    let t36_cmp = if t34_cmp_result { py_call_method_no_kw(&cell_load(&v_match, "match"), "end", &[]) } else { v_none() };
    if t34_cmp_result && !py_compare_op("<=", &t35_cmp, &t36_cmp) { t34_cmp_result = false; }
    v_bool(t34_cmp_result)
}) {
        cell_store(&v_word, py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(0)]));
        if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("lsp._KEYWORD_DOCS"), "_KEYWORD_DOCS"), &cell_load(&v_word, "word")))) {
            cell_store(&v_text, v_string(py_fstr(&["**", &py_fstr_value(&cell_load(&v_word, "word"), 0, ""), "** — ", &py_fstr_value(&py_subscript(&py_load_global(&g_get("lsp._KEYWORD_DOCS"), "_KEYWORD_DOCS"), &cell_load(&v_word, "word")), 0, "")])));
        } else {
            cell_store(&v_kinds, { let v_source = v_source.clone(); {
    let v__ = cell(v_unbound());
    let v_k = cell(v_unbound());
    let v_n = cell(v_unbound());
    let result = v_dict();
    let t37_iter = py_iterate(&py_call_no_kw(&py_load_global(&g_get("lsp.defined_names"), "defined_names"), &[cell_load(&v_source, "source")]));
    loop {
        let Some(t38_item) = py_iter_next(&t37_iter) else { break; };
        let t39_unpack = py_unpack(&t38_item, 3);
        cell_store(&v_n, t39_unpack[0].clone());
        cell_store(&v__, t39_unpack[1].clone());
        cell_store(&v_k, t39_unpack[2].clone());
        py_dict_set(&result, &cell_load(&v_n, "n"), &cell_load(&v_k, "k"));
    }
    result
} });
            if py_truthy(&v_bool(!py_contains(&cell_load(&v_kinds, "kinds"), &cell_load(&v_word, "word")))) {
                return v_none();
            }
            cell_store(&v_text, py_bin_op("+", &v_string(py_fstr(&["**", &py_fstr_value(&cell_load(&v_word, "word"), 0, ""), "** — "])), &py_cond(py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_kinds, "kinds"), &cell_load(&v_word, "word")), &v_str("recipe")))), move || v_str("レシピ"), move || v_str("変数"))));
        }
        return py_dict_literal(vec![(Some(v_str("contents")), py_dict_literal(vec![(Some(v_str("kind")), v_str("markdown")), (Some(v_str("value")), cell_load(&v_text, "text"))]))]);
    }
}
return v_none();
}));
    g_set("lsp.symbols", py_func("symbols", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t40_bound = py_bind("symbols", &["source"], vec![], &[], vec![], args, kwargs);
let v_source = cell(t40_bound[0].clone());
let v_kind = cell(v_unbound());
let v_line = cell(v_unbound());
let v_name = cell(v_unbound());
let v_result = cell(v_unbound());
let v_rng = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, v_list(vec![]));
let t41_iter = py_iterate(&py_call_no_kw(&py_load_global(&g_get("lsp.defined_names"), "defined_names"), &[cell_load(&v_source, "source")]));
loop {
    let Some(t43_item) = py_iter_next(&t41_iter) else { break; };
    let t44_unpack = py_unpack(&t43_item, 3);
    cell_store(&v_name, t44_unpack[0].clone());
    cell_store(&v_line, t44_unpack[1].clone());
    cell_store(&v_kind, t44_unpack[2].clone());
    cell_store(&v_rng, py_dict_literal(vec![(Some(v_str("start")), py_dict_literal(vec![(Some(v_str("line")), cell_load(&v_line, "line")), (Some(v_str("character")), v_int(0))])), (Some(v_str("end")), py_dict_literal(vec![(Some(v_str("line")), cell_load(&v_line, "line")), (Some(v_str("character")), v_int(1))]))]));
    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_dict_literal(vec![(Some(v_str("name")), cell_load(&v_name, "name")), (Some(v_str("kind")), py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("recipe")))), move || v_int(12), move || v_int(13))), (Some(v_str("range")), cell_load(&v_rng, "rng")), (Some(v_str("selectionRange")), cell_load(&v_rng, "rng"))])]);
}
return cell_load(&v_result, "result");
}));
    let t45_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t54_class = py_make_class("LanguageServer", vec![], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t46_bound = py_bind("__init__", &["reader", "writer"], vec![], &[], vec![], args, kwargs);
let v_reader = cell(t46_bound[0].clone());
let v_writer = cell(t46_bound[1].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
py_set_attr(&cell_load(&v_self, "self"), "reader", cell_load(&v_reader, "reader"));
py_set_attr(&cell_load(&v_self, "self"), "writer", cell_load(&v_writer, "writer"));
py_set_attr(&cell_load(&v_self, "self"), "documents", py_dict_literal(vec![]));
v_none()
})), ("_send", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t47_bound = py_bind("_send", &["payload"], vec![], &[], vec![], args, kwargs);
let v_payload = cell(t47_bound[0].clone());
let v_self = cell(self_value.clone());
let v_body = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_body, py_call_method_no_kw(&py_call_method(&py_load_global(&g_get("lsp.json"), "json"), "dumps", &[cell_load(&v_payload, "payload")], &py_kwargs(vec![(Some("ensure_ascii"), v_bool(false))])), "encode", &[v_str("utf-8")]));
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "writer"), "write", &[py_bin_op("+", &py_call_method_no_kw(&v_string(py_fstr(&["Content-Length: ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_body, "body")]), 0, ""), "\r\n\r\n"])), "encode", &[v_str("ascii")]), &cell_load(&v_body, "body"))]);
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "writer"), "flush", &[]);
v_none()
})), ("_read", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t48_bound = py_bind("_read", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_length = cell(v_unbound());
let v_line = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_length, v_none());
while py_truthy(&v_bool(true)) {
    cell_store(&v_line, py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "reader"), "readline", &[]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_line, "line")))) {
        return v_none();
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_bytes(vec![13, 10]), v_bytes(vec![10])]), &cell_load(&v_line, "line")))) {
        break;
    }
    if py_truthy(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_line, "line"), "lower", &[]), "startswith", &[v_bytes(vec![99, 111, 110, 116, 101, 110, 116, 45, 108, 101, 110, 103, 116, 104, 58])])) {
        cell_store(&v_length, py_call_no_kw(&py_builtin("int"), &[py_subscript(&py_call_method_no_kw(&cell_load(&v_line, "line"), "split", &[v_bytes(vec![58]), v_int(1)]), &v_int(1))]));
    }
}
if py_truthy(&v_bool(py_is(&cell_load(&v_length, "length"), &v_none()))) {
    return v_none();
}
return py_call_method_no_kw(&py_load_global(&g_get("lsp.json"), "json"), "loads", &[py_call_method_no_kw(&py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "reader"), "read", &[cell_load(&v_length, "length")]), "decode", &[v_str("utf-8")])]);
})), ("_publish", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t50_bound = py_bind("_publish", &["uri"], vec![], &[], vec![], args, kwargs);
let v_uri = cell(t50_bound[0].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_send", &[py_dict_literal(vec![(Some(v_str("jsonrpc")), v_str("2.0")), (Some(v_str("method")), v_str("textDocument/publishDiagnostics")), (Some(v_str("params")), py_dict_literal(vec![(Some(v_str("uri")), cell_load(&v_uri, "uri")), (Some(v_str("diagnostics")), py_call_no_kw(&py_load_global(&g_get("lsp.diagnostics"), "diagnostics"), &[py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "documents"), "get", &[cell_load(&v_uri, "uri"), v_str("")])]))]))])]);
v_none()
})), ("handle", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t51_bound = py_bind("handle", &["message"], vec![], &[], vec![], args, kwargs);
let v_message = cell(t51_bound[0].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_method, py_call_method_no_kw(&cell_load(&v_message, "message"), "get", &[v_str("method"), v_str("")]));
cell_store(&v_params, py_or(&py_call_method_no_kw(&cell_load(&v_message, "message"), "get", &[v_str("params")]), move || py_dict_literal(vec![])));
cell_store(&v_request_id, py_call_method_no_kw(&cell_load(&v_message, "message"), "get", &[v_str("id")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("exit")))) {
    return v_bool(false);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("initialize")))) {
    cell_store(&v_result, py_dict_literal(vec![(Some(v_str("capabilities")), py_dict_literal(vec![(Some(v_str("textDocumentSync")), v_int(1)), (Some(v_str("completionProvider")), py_dict_literal(vec![])), (Some(v_str("hoverProvider")), v_bool(true)), (Some(v_str("documentFormattingProvider")), v_bool(true)), (Some(v_str("documentSymbolProvider")), v_bool(true))]))]));
} else {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("textDocument/didOpen"), v_str("textDocument/didChange")]), &cell_load(&v_method, "method")))) {
        cell_store(&v_doc, py_or(&py_call_method_no_kw(&cell_load(&v_params, "params"), "get", &[v_str("textDocument")]), move || py_dict_literal(vec![])));
        cell_store(&v_uri, py_call_method_no_kw(&cell_load(&v_doc, "doc"), "get", &[v_str("uri"), v_str("")]));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_method, "method"), "endswith", &[v_str("didOpen")])) {
            py_set_item(&py_attr(&cell_load(&v_self, "self"), "documents"), &cell_load(&v_uri, "uri"), &py_call_method_no_kw(&cell_load(&v_doc, "doc"), "get", &[v_str("text"), v_str("")]));
        } else {
            cell_store(&v_changes, py_or(&py_call_method_no_kw(&cell_load(&v_params, "params"), "get", &[v_str("contentChanges")]), move || v_list(vec![py_dict_literal(vec![])])));
            py_set_item(&py_attr(&cell_load(&v_self, "self"), "documents"), &cell_load(&v_uri, "uri"), &py_call_method_no_kw(&py_subscript(&cell_load(&v_changes, "changes"), &py_unary("-", &v_int(1))), "get", &[v_str("text"), v_str("")]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_publish", &[cell_load(&v_uri, "uri")]);
        return v_bool(true);
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/didClose")))) {
            cell_store(&v_uri, py_call_method_no_kw(&py_or(&py_call_method_no_kw(&cell_load(&v_params, "params"), "get", &[v_str("textDocument")]), move || py_dict_literal(vec![])), "get", &[v_str("uri"), v_str("")]));
            let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "documents"), "pop", &[cell_load(&v_uri, "uri"), v_none()]);
            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_send", &[py_dict_literal(vec![(Some(v_str("jsonrpc")), v_str("2.0")), (Some(v_str("method")), v_str("textDocument/publishDiagnostics")), (Some(v_str("params")), py_dict_literal(vec![(Some(v_str("uri")), cell_load(&v_uri, "uri")), (Some(v_str("diagnostics")), v_list(vec![]))]))])]);
            return v_bool(true);
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("shutdown")))) {
                cell_store(&v_result, v_none());
            } else {
                cell_store(&v_uri, py_call_method_no_kw(&py_or(&py_call_method_no_kw(&cell_load(&v_params, "params"), "get", &[v_str("textDocument")]), move || py_dict_literal(vec![])), "get", &[v_str("uri"), v_str("")]));
                cell_store(&v_source, py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "documents"), "get", &[cell_load(&v_uri, "uri"), v_str("")]));
                cell_store(&v_position, py_or(&py_call_method_no_kw(&cell_load(&v_params, "params"), "get", &[v_str("position")]), move || py_dict_literal(vec![])));
                if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/completion")))) {
                    cell_store(&v_result, py_call_no_kw(&py_load_global(&g_get("lsp.completions"), "completions"), &[cell_load(&v_source, "source")]));
                } else {
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/hover")))) {
                        cell_store(&v_result, py_call_no_kw(&py_load_global(&g_get("lsp.hover"), "hover"), &[cell_load(&v_source, "source"), py_call_method_no_kw(&cell_load(&v_position, "position"), "get", &[v_str("line"), v_int(0)]), py_call_method_no_kw(&cell_load(&v_position, "position"), "get", &[v_str("character"), v_int(0)])]));
                    } else {
                        if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/documentSymbol")))) {
                            cell_store(&v_result, py_call_no_kw(&py_load_global(&g_get("lsp.symbols"), "symbols"), &[cell_load(&v_source, "source")]));
                        } else {
                            if py_truthy(&v_bool(py_eq(&cell_load(&v_method, "method"), &v_str("textDocument/formatting")))) {
                                cell_store(&v_formatted, py_call_no_kw(&py_load_global(&g_get("lsp.format_source"), "format_source"), &[cell_load(&v_source, "source")]));
                                cell_store(&v_lines, py_call_method_no_kw(&cell_load(&v_source, "source"), "splitlines", &[]));
                                cell_store(&v_result, py_cond(py_truthy(&v_bool(!py_eq(&cell_load(&v_formatted, "formatted"), &cell_load(&v_source, "source")))), { let v_lines = v_lines.clone(); let v_formatted = v_formatted.clone(); move || v_list(vec![py_dict_literal(vec![(Some(v_str("range")), py_dict_literal(vec![(Some(v_str("start")), py_dict_literal(vec![(Some(v_str("line")), v_int(0)), (Some(v_str("character")), v_int(0))])), (Some(v_str("end")), py_dict_literal(vec![(Some(v_str("line")), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lines, "lines")])), (Some(v_str("character")), v_int(0))]))])), (Some(v_str("newText")), cell_load(&v_formatted, "formatted"))])]) }, move || v_list(vec![])));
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
if py_truthy(&v_bool(!py_is(&cell_load(&v_request_id, "request_id"), &v_none()))) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_send", &[py_dict_literal(vec![(Some(v_str("jsonrpc")), v_str("2.0")), (Some(v_str("id")), cell_load(&v_request_id, "request_id")), (Some(v_str("result")), cell_load(&v_result, "result"))])]);
}
return v_bool(true);
})), ("serve", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t52_bound = py_bind("serve", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_message = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
while py_truthy(&v_bool(true)) {
    cell_store(&v_message, py_call_method_no_kw(&cell_load(&v_self, "self"), "_read", &[]));
    if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_message, "message"), &v_none())), { let v_self = v_self.clone(); let v_message = v_message.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "handle", &[cell_load(&v_message, "message")]))) })) {
        return v_int(0);
    }
}
v_none()
}))], t45_class_vars.clone());
    g_set("lsp.LanguageServer", t54_class);
    g_set("lsp.main", py_func("main", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t55_bound = py_bind("main", &[], vec![], &[], vec![], args, kwargs);
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("lsp.LanguageServer"), "LanguageServer"), &[py_attr(&py_attr(&py_load_global(&g_get("lsp.sys"), "sys"), "stdin"), "buffer"), py_attr(&py_attr(&py_load_global(&g_get("lsp.sys"), "sys"), "stdout"), "buffer")]), "serve", &[]);
}));
}
