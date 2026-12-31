// 📌 生成コード: src/asl/_evaluator_encoding.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_encoding() {
    g_set("_evaluator_encoding.base64", py_module_of("base64"));
    g_set("_evaluator_encoding.binascii", py_module_of("binascii"));
    g_set("_evaluator_encoding.hashlib", py_module_of("hashlib"));
    g_set("_evaluator_encoding.hmac", py_module_of("hmac"));
    g_set("_evaluator_encoding.html", py_module_of("html"));
    g_set("_evaluator_encoding.zlib", py_module_of("zlib"));
    g_set("_evaluator_encoding.quote_plus", py_attr(&py_module_of("urllib.parse"), "quote_plus"));
    g_set("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"));
    g_set("_evaluator_encoding._BASE36_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE36_ALPHABET"), "_BASE36_ALPHABET"));
    g_set("_evaluator_encoding._BASE45_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE45_ALPHABET"), "_BASE45_ALPHABET"));
    g_set("_evaluator_encoding._BASE58_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE58_ALPHABET"), "_BASE58_ALPHABET"));
    g_set("_evaluator_encoding._BASE58_LIMIT", py_load_global(&g_get("_evaluator_common._BASE58_LIMIT"), "_BASE58_LIMIT"));
    g_set("_evaluator_encoding._BASE62_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE62_ALPHABET"), "_BASE62_ALPHABET"));
    g_set("_evaluator_encoding._BASE91_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE91_ALPHABET"), "_BASE91_ALPHABET"));
    g_set("_evaluator_encoding._ENCODING_LIMIT", py_load_global(&g_get("_evaluator_common._ENCODING_LIMIT"), "_ENCODING_LIMIT"));
    g_set("_evaluator_encoding._URL_SAFE", py_load_global(&g_get("_evaluator_common._URL_SAFE"), "_URL_SAFE"));
    g_set("_evaluator_encoding._XX_ALPHABET", py_load_global(&g_get("_evaluator_common._XX_ALPHABET"), "_XX_ALPHABET"));
    g_set("_evaluator_encoding._Z85_ALPHABET", py_load_global(&g_get("_evaluator_common._Z85_ALPHABET"), "_Z85_ALPHABET"));
    g_set("_evaluator_encoding.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t347_class = py_make_class("_EncodingMixin", vec![], vec![("_encoding_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_encoding_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_actual = cell(v_unbound());
let v_algorithm = cell(v_unbound());
let v_algorithm_name = cell(v_unbound());
let v_algorithms = cell(v_unbound());
let v_allowed = cell(v_unbound());
let v_char = cell(v_unbound());
let v_chosen = cell(v_unbound());
let v_data = cell(v_unbound());
let v_digest = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_digits_by_algorithm = cell(v_unbound());
let v_expected = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_length = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_named = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_result = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_stripped = cell(v_unbound());
let v_text = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_actual = v_actual.clone(); let v_algorithm = v_algorithm.clone(); let v_algorithm_name = v_algorithm_name.clone(); let v_algorithms = v_algorithms.clone(); let v_allowed = v_allowed.clone(); let v_char = v_char.clone(); let v_chosen = v_chosen.clone(); let v_data = v_data.clone(); let v_digest = v_digest.clone(); let v_digits = v_digits.clone(); let v_digits_by_algorithm = v_digits_by_algorithm.clone(); let v_expected = v_expected.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_kind = v_kind.clone(); let v_length = v_length.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_named = v_named.clone(); let v_pieces = v_pieces.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_shift = v_shift.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT"), 0, ""), " 文字までです"]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hash_shake128"), v_str("hash_shake256")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_length, v_int(32));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
            cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("バイト数")]));
        }
        if py_truthy(&v_bool(!py_truthy(&{
    let t3_cmp = v_int(1);
    let mut t4_cmp_result = true;
    let t5_cmp = if t4_cmp_result { cell_load(&v_length, "length") } else { v_none() };
    if t4_cmp_result && !py_compare_op("<=", &t3_cmp, &t5_cmp) { t4_cmp_result = false; }
    let t6_cmp = if t4_cmp_result { v_int(512) } else { v_none() };
    if t4_cmp_result && !py_compare_op("<=", &t5_cmp, &t6_cmp) { t4_cmp_result = false; }
    v_bool(t4_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のバイト数は 1 から 512 までで書いてください"]))]));
        }
        cell_store(&v_algorithm, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hash_shake128")))), move || py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "shake_128"), move || py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "shake_256")));
        signal_return(py_call_method_no_kw(&py_call_no_kw(&cell_load(&v_algorithm, "algorithm"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "hexdigest", &[cell_load(&v_length, "length")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hash_md5"), v_str("hash_sha1"), v_str("hash_sha224"), v_str("hash_sha256"), v_str("hash_sha384"), v_str("hash_sha512"), v_str("hash_sha3_256"), v_str("hash_sha3_512"), v_str("hash_sha3_224"), v_str("hash_sha3_384"), v_str("hash_blake2s"), v_str("hash_blake2b"), v_str("hash_sha512_224"), v_str("hash_sha512_256")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_algorithm, py_subscript(&py_dict_literal(vec![(Some(v_str("hash_md5")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t7_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "md5", &[cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))]));
})), (Some(v_str("hash_sha1")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t8_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha1", &[cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))]));
})), (Some(v_str("hash_sha224")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha224")), (Some(v_str("hash_sha256")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256")), (Some(v_str("hash_sha384")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384")), (Some(v_str("hash_sha512")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512")), (Some(v_str("hash_sha3_256")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_256")), (Some(v_str("hash_sha3_512")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_512")), (Some(v_str("hash_sha3_224")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_224")), (Some(v_str("hash_sha3_384")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_384")), (Some(v_str("hash_blake2s")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2s")), (Some(v_str("hash_blake2b")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2b")), (Some(v_str("hash_sha512_224")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t9_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new", &[v_str("sha512_224"), cell_load(&v_data, "data")]);
})), (Some(v_str("hash_sha512_256")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t10_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t10_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new", &[v_str("sha512_256"), cell_load(&v_data, "data")]);
}))]), &cell_load(&v_name, "name")));
        signal_return(py_call_method_no_kw(&py_call_no_kw(&cell_load(&v_algorithm, "algorithm"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "hexdigest", &[]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hmac_md5"), v_str("hmac_sha1"), v_str("hmac_sha224"), v_str("hmac_sha256"), v_str("hmac_sha384"), v_str("hmac_sha512"), v_str("hmac_sha3_256"), v_str("hmac_sha3_512"), v_str("hmac_sha3_224"), v_str("hmac_sha3_384"), v_str("hmac_sha512_224"), v_str("hmac_sha512_256"), v_str("hmac_blake2s"), v_str("hmac_blake2b"), v_str("hmac_matches")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の鍵は空でない文字列で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_key, "key")]), &py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の鍵は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT"), 0, ""), " 文字までです"]))]));
        }
        cell_store(&v_algorithms, py_dict_literal(vec![(Some(v_str("md5")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t11_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t11_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "md5", &[cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))]));
}), v_int(32)])), (Some(v_str("sha1")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t12_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t12_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha1", &[cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))]));
}), v_int(40)])), (Some(v_str("sha224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha224"), v_int(56)])), (Some(v_str("sha256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256"), v_int(64)])), (Some(v_str("sha384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384"), v_int(96)])), (Some(v_str("sha512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512"), v_int(128)])), (Some(v_str("sha3_256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_256"), v_int(64)])), (Some(v_str("sha3_512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_512"), v_int(128)])), (Some(v_str("sha3_224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_224"), v_int(56)])), (Some(v_str("sha3_384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_384"), v_int(96)])), (Some(v_str("sha512_224")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t13_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t13_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new", &[v_str("sha512_224"), cell_load(&v_data, "data")]);
}), v_int(56)])), (Some(v_str("sha512_256")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t14_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t14_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new", &[v_str("sha512_256"), cell_load(&v_data, "data")]);
}), v_int(64)])), (Some(v_str("blake2s")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2s"), v_int(64)])), (Some(v_str("blake2b")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2b"), v_int(128)]))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hmac_matches")))) {
            cell_store(&v_algorithm_name, v_str("sha256"));
            if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(4)))) {
                cell_store(&v_algorithm_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
            }
            cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_algorithms, "algorithms"), "get", &[cell_load(&v_algorithm_name, "algorithm_name")]));
            if py_truthy(&v_bool(py_is(&cell_load(&v_chosen, "chosen"), &v_none()))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"sha512_224\" / \"sha512_256\" / \"blake2s\" / \"blake2b\" のどれかで書いてください"]))]));
            }
            let t15_unpack = py_unpack(&cell_load(&v_chosen, "chosen"), 2);
            cell_store(&v_digest, t15_unpack[0].clone());
            cell_store(&v_digits, t15_unpack[1].clone());
            cell_store(&v_expected, py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), "strip", &[]), "lower", &[]));
            if py_truthy(&py_or(&v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_expected, "expected")]), &cell_load(&v_digits, "digits")))), { let v_expected = v_expected.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_expected = v_expected.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_expected, "expected")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t16_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t16_pull = t16_pull.clone(); let v_expected = v_expected.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t17_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t17_item) = t17_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t17_item);
                return Some(v_bool((!py_contains(&v_str("0123456789abcdef"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は ", &py_fstr_value(&cell_load(&v_algorithm_name, "algorithm_name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_digits, "digits"), 0, ""), " 桁の16 進数で書いてください"]))]));
            }
        } else {
            let t18_unpack = py_unpack(&py_subscript(&cell_load(&v_algorithms, "algorithms"), &py_call_method_no_kw(&cell_load(&v_name, "name"), "removeprefix", &[v_str("hmac_")])), 2);
            cell_store(&v_digest, t18_unpack[0].clone());
            cell_store(&v_digits, t18_unpack[1].clone());
            cell_store(&v_expected, v_none());
        }
        cell_store(&v_actual, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hmac"), "hmac"), "new", &[py_call_method_no_kw(&cell_load(&v_key, "key"), "encode", &[v_str("utf-8")]), py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), cell_load(&v_digest, "digest")]), "hexdigest", &[]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_expected, "expected"), &v_none()))) {
            signal_return(cell_load(&v_actual, "actual"));
        }
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hmac"), "hmac"), "compare_digest", &[cell_load(&v_actual, "actual"), cell_load(&v_expected, "expected")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("checksum_crc32"), v_str("checksum_adler32"), v_str("checksum_fnv1a_32"), v_str("checksum_fnv1a_64"), v_str("checksum_djb2"), v_str("checksum_fnv1_32"), v_str("checksum_fnv1_64"), v_str("checksum_sdbm"), v_str("checksum_jenkins_32"), v_str("checksum_bkdr"), v_str("checksum_crc32c"), v_str("checksum_elf"), v_str("checksum_ap"), v_str("checksum_js")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_checksum_value", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), py_subscript(&py_dict_literal(vec![(Some(v_str("checksum_crc32")), v_str("crc32")), (Some(v_str("checksum_adler32")), v_str("adler32")), (Some(v_str("checksum_fnv1a_32")), v_str("fnv1a32")), (Some(v_str("checksum_fnv1a_64")), v_str("fnv1a64")), (Some(v_str("checksum_djb2")), v_str("djb2")), (Some(v_str("checksum_fnv1_32")), v_str("fnv132")), (Some(v_str("checksum_fnv1_64")), v_str("fnv164")), (Some(v_str("checksum_sdbm")), v_str("sdbm")), (Some(v_str("checksum_jenkins_32")), v_str("jenkins32")), (Some(v_str("checksum_bkdr")), v_str("bkdr")), (Some(v_str("checksum_crc32c")), v_str("crc32c")), (Some(v_str("checksum_elf")), v_str("elf")), (Some(v_str("checksum_ap")), v_str("ap")), (Some(v_str("checksum_js")), v_str("js"))]), &cell_load(&v_name, "name"))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("checksum_matches")))) {
        cell_store(&v_expected, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("比べる数")]));
        cell_store(&v_kind, v_str("crc32"));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))) {
            cell_store(&v_kind, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        }
        cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("crc32")), v_int(4294967295)), (Some(v_str("adler32")), v_int(4294967295)), (Some(v_str("fnv1a32")), v_int(4294967295)), (Some(v_str("fnv1a64")), v_int_str("18446744073709551615")), (Some(v_str("djb2")), v_int(4294967295)), (Some(v_str("fnv132")), v_int(4294967295)), (Some(v_str("fnv164")), v_int_str("18446744073709551615")), (Some(v_str("sdbm")), v_int(4294967295)), (Some(v_str("jenkins32")), v_int(4294967295)), (Some(v_str("bkdr")), v_int(4294967295)), (Some(v_str("crc32c")), v_int(4294967295)), (Some(v_str("elf")), v_int(4294967295)), (Some(v_str("ap")), v_int(4294967295)), (Some(v_str("js")), v_int(4294967295))]));
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_limits, "limits"), &cell_load(&v_kind, "kind"))))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の種類は \"crc32\" / \"adler32\" / \"fnv1a32\" / \"fnv1a64\" / \"djb2\" / \"fnv132\" / \"fnv164\" / \"sdbm\" / \"jenkins32\" / \"bkdr\" / \"crc32c\" / \"elf\" / \"ap\" / \"js\" のどれかで書いてください"]))]));
        }
        if py_truthy(&v_bool(!py_truthy(&{
    let t19_cmp = v_int(0);
    let mut t20_cmp_result = true;
    let t21_cmp = if t20_cmp_result { cell_load(&v_expected, "expected") } else { v_none() };
    if t20_cmp_result && !py_compare_op("<=", &t19_cmp, &t21_cmp) { t20_cmp_result = false; }
    let t22_cmp = if t20_cmp_result { py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_kind, "kind")) } else { v_none() };
    if t20_cmp_result && !py_compare_op("<=", &t21_cmp, &t22_cmp) { t20_cmp_result = false; }
    v_bool(t20_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の比べる数は 0 から ", &py_fstr_value(&py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_kind, "kind")), 0, ""), " までで書いてください"]))]));
        }
        cell_store(&v_actual, py_call_method_no_kw(&cell_load(&v_self, "self"), "_checksum_value", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), cell_load(&v_kind, "kind")]));
        signal_return(v_bool(py_eq(&cell_load(&v_actual, "actual"), &cell_load(&v_expected, "expected"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hash_matches")))) {
        cell_store(&v_expected, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_stripped, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_expected, "expected"), "strip", &[]), "lower", &[]));
        cell_store(&v_named, py_dict_literal(vec![(Some(v_str("md5")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t23_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t23_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "md5", &[cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))]));
}), v_int(32)])), (Some(v_str("sha1")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t24_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t24_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha1", &[cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))]));
}), v_int(40)])), (Some(v_str("sha224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha224"), v_int(56)])), (Some(v_str("sha256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256"), v_int(64)])), (Some(v_str("sha384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384"), v_int(96)])), (Some(v_str("sha512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512"), v_int(128)])), (Some(v_str("sha3_256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_256"), v_int(64)])), (Some(v_str("sha3_512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_512"), v_int(128)])), (Some(v_str("sha3_224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_224"), v_int(56)])), (Some(v_str("sha3_384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_384"), v_int(96)])), (Some(v_str("blake2s")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2s"), v_int(64)])), (Some(v_str("blake2b")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2b"), v_int(128)])), (Some(v_str("sha512_224")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t25_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new", &[v_str("sha512_224"), cell_load(&v_data, "data")]);
}), v_int(56)])), (Some(v_str("sha512_256")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t26_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t26_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new", &[v_str("sha512_256"), cell_load(&v_data, "data")]);
}), v_int(64)]))]));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))) {
            cell_store(&v_algorithm_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
            cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_named, "named"), "get", &[cell_load(&v_algorithm_name, "algorithm_name")]));
            if py_truthy(&v_bool(py_is(&cell_load(&v_chosen, "chosen"), &v_none()))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"blake2s\" / \"blake2b\" / \"sha512_224\" / \"sha512_256\" のどれかで書いてください"]))]));
            }
            let t27_unpack = py_unpack(&cell_load(&v_chosen, "chosen"), 2);
            cell_store(&v_algorithm, t27_unpack[0].clone());
            cell_store(&v_digits, t27_unpack[1].clone());
            if py_truthy(&py_or(&v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &cell_load(&v_digits, "digits")))), { let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t28_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t28_pull = t28_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t29_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t29_item) = t29_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t29_item);
                return Some(v_bool((!py_contains(&v_str("0123456789abcdef"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のハッシュ値は ", &py_fstr_value(&cell_load(&v_algorithm_name, "algorithm_name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_digits, "digits"), 0, ""), " 桁の16 進数で書いてください"]))]));
            }
        } else {
            cell_store(&v_algorithms, py_dict_literal(vec![(Some(v_int(64)), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256")), (Some(v_int(96)), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384")), (Some(v_int(128)), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512"))]));
            cell_store(&v_algorithm, py_call_method_no_kw(&cell_load(&v_algorithms, "algorithms"), "get", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")])]));
            if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_algorithm, "algorithm"), &v_none())), { let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t30_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t30_pull = t30_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t31_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t31_item) = t31_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t31_item);
                return Some(v_bool((!py_contains(&v_str("0123456789abcdef"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のハッシュ値は 64・96・128 桁の 16 進数で書いてください"]))]));
            }
        }
        cell_store(&v_actual, py_call_method_no_kw(&py_call_no_kw(&cell_load(&v_algorithm, "algorithm"), &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "hexdigest", &[]));
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.hmac"), "hmac"), "compare_digest", &[cell_load(&v_actual, "actual"), cell_load(&v_stripped, "stripped")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_base64"), v_str("is_valid_hex"), v_str("is_valid_url_encoded"), v_str("is_valid_base64_url"), v_str("is_valid_base32"), v_str("is_valid_base85"), v_str("is_valid_base32_hex"), v_str("is_valid_ascii85"), v_str("is_valid_quoted_printable"), v_str("is_valid_base58"), v_str("is_valid_z85"), v_str("is_valid_base45"), v_str("is_valid_base62"), v_str("is_valid_base32_crockford"), v_str("is_valid_base36"), v_str("is_valid_base91"), v_str("is_valid_uu"), v_str("is_valid_xx"), v_str("is_valid_utf7"), v_str("is_valid_morse")]), &cell_load(&v_name, "name")))) {
        let t33_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base64")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_hex")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base64_url")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_url_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base32")))) {
                    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                } else {
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base85")))) {
                        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                    } else {
                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base32_hex")))) {
                            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                        } else {
                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_ascii85")))) {
                                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_ascii85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                            } else {
                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_quoted_printable")))) {
                                    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_quoted_printable_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                } else {
                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base58")))) {
                                        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base58_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                    } else {
                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_z85")))) {
                                            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_z85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                        } else {
                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base45")))) {
                                                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base45_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                            } else {
                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base62")))) {
                                                    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base62_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                } else {
                                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base32_crockford")))) {
                                                        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_crockford_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                    } else {
                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base36")))) {
                                                            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base36_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                        } else {
                                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base91")))) {
                                                                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_base91_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                            } else {
                                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_uu")))) {
                                                                    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_uu_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                                } else {
                                                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_xx")))) {
                                                                        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_xx_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                                    } else {
                                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_utf7")))) {
                                                                            let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_utf7_text", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                                        } else {
                                                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_morse")))) {
                                                                                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_morse_text", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                                            } else {
                                                                                let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_url_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
} }));
        match t33_result {
            Ok(()) => {}
            Err(t34_exc) => {
                let t34_exc = match t34_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t35_matched = false;
                if !t35_matched && py_exc_matches(&t34_exc, &py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError")) {
                    t35_matched = true;
                    py_current_exc_push(t34_exc.clone());
                    let t36_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t36_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t35_matched {
                    py_raise_value(t34_exc);
                }
            }
        }
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_hash")))) {
        cell_store(&v_digits_by_algorithm, py_dict_literal(vec![(Some(v_str("md5")), v_int(32)), (Some(v_str("sha1")), v_int(40)), (Some(v_str("sha224")), v_int(56)), (Some(v_str("sha256")), v_int(64)), (Some(v_str("sha384")), v_int(96)), (Some(v_str("sha512")), v_int(128)), (Some(v_str("sha3_224")), v_int(56)), (Some(v_str("sha3_256")), v_int(64)), (Some(v_str("sha3_384")), v_int(96)), (Some(v_str("sha3_512")), v_int(128)), (Some(v_str("blake2s")), v_int(64)), (Some(v_str("blake2b")), v_int(128)), (Some(v_str("sha512_224")), v_int(56)), (Some(v_str("sha512_256")), v_int(64))]));
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
            cell_store(&v_algorithm_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
            cell_store(&v_digits, py_call_method_no_kw(&cell_load(&v_digits_by_algorithm, "digits_by_algorithm"), "get", &[cell_load(&v_algorithm_name, "algorithm_name")]));
            if py_truthy(&v_bool(py_is(&cell_load(&v_digits, "digits"), &v_none()))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"blake2s\" / \"blake2b\" / \"sha512_224\" / \"sha512_256\" のどれかで書いてください"]))]));
            }
            cell_store(&v_allowed, py_set_literal(vec![cell_load(&v_digits, "digits")]));
        } else {
            cell_store(&v_allowed, py_call_no_kw(&py_builtin("set"), &[py_call_method_no_kw(&cell_load(&v_digits_by_algorithm, "digits_by_algorithm"), "values", &[])]));
        }
        cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
        signal_return(py_and(&v_bool(py_contains(&cell_load(&v_allowed, "allowed"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]))), { let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t37_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t37_pull = t37_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t38_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t38_item) = t38_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t38_item);
                return Some(v_bool(py_contains(&v_str("0123456789abcdefABCDEF"), &cell_load(&v_char, "char"))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ascii85_to_hex"), v_str("hex_to_ascii85"), v_str("quoted_printable_to_hex"), v_str("hex_to_quoted_printable")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ascii85_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_ascii85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_ascii85")))) {
                cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]), "decode", &[v_str("ascii")]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quoted_printable_to_hex")))) {
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_quoted_printable_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
                } else {
                    cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_quoted_printable_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]));
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base58_to_hex"), v_str("hex_to_base58"), v_str("z85_to_hex"), v_str("hex_to_z85")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base58_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base58_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base58")))) {
                cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base58_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("z85_to_hex")))) {
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_z85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
                } else {
                    cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_z85_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base45_to_hex"), v_str("hex_to_base45"), v_str("base62_to_hex"), v_str("hex_to_base62")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base45_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base45_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base45")))) {
                cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base45_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base62_to_hex")))) {
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base62_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
                } else {
                    cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base62_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base91_to_hex"), v_str("hex_to_base91")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base91_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base91_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base91_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base91")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base91_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base91")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base91_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_uu")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_uu_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_uu")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_uu_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("xx_to_hex"), v_str("hex_to_xx")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("xx_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_xx_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_xx_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_xx")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_xx_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_xx")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_xx_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_utf7")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-7")]), "decode", &[v_str("ascii")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_utf7")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_utf7_text", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("uu_to_hex"), v_str("hex_to_uu")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("uu_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_uu_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_uu_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("encode_caesar"), v_str("decode_caesar")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_shift, py_bin_op("%", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]), &v_int(26)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_caesar")))) {
            cell_store(&v_shift, py_unary("-", &cell_load(&v_shift, "shift")));
        }
        cell_store(&v_result, py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); let v_shift = v_shift.clone(); {
    let v_base = cell(v_unbound());
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t39_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_base = v_base.clone(); let v_char = v_char.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t39_pull = t39_pull.clone(); let v_text = v_text.clone(); let v_shift = v_shift.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t40_value = t39_pull.borrow().as_ref().unwrap().clone()(1);
                    if t40_value.is_some() { return t40_value; }
                    inner_active0.set(false);
                }
                let t41_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t41_item) = t41_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t41_item);
                inner_active0.set(true);
                let t42_value = t39_pull.borrow().as_ref().unwrap().clone()(1);
                if t42_value.is_some() { return t42_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&v_tuple(vec![py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isupper", &[])), move || v_int(65), move || v_int(97))])));
                }
                let t43_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t43_item) = t43_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_base, t43_item);
                return Some(py_cond(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isascii", &[]), { let v_char = v_char.clone(); move || py_call_method_no_kw(&cell_load(&v_char, "char"), "isalpha", &[]) })), { let v_base = v_base.clone(); let v_char = v_char.clone(); let v_shift = v_shift.clone(); move || py_call_no_kw(&py_builtin("chr"), &[py_bin_op("+", &cell_load(&v_base, "base"), &py_bin_op("%", &py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &cell_load(&v_base, "base")), &cell_load(&v_shift, "shift")), &v_int(26)))]) }, { let v_char = v_char.clone(); move || cell_load(&v_char, "char") }));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("encode_atbash"), v_str("decode_atbash")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, py_call_method_no_kw(&v_str(""), "join", &[{ let v_text = v_text.clone(); {
    let v_base = cell(v_unbound());
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_base = v_base.clone(); let v_char = v_char.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t44_pull = t44_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t45_value = t44_pull.borrow().as_ref().unwrap().clone()(1);
                    if t45_value.is_some() { return t45_value; }
                    inner_active0.set(false);
                }
                let t46_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t46_item) = t46_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t46_item);
                inner_active0.set(true);
                let t47_value = t44_pull.borrow().as_ref().unwrap().clone()(1);
                if t47_value.is_some() { return t47_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&v_tuple(vec![py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isupper", &[])), move || v_int(65), move || v_int(97))])));
                }
                let t48_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t48_item) = t48_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_base, t48_item);
                return Some(py_cond(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_char, "char"), "isascii", &[]), { let v_char = v_char.clone(); move || py_call_method_no_kw(&cell_load(&v_char, "char"), "isalpha", &[]) })), { let v_base = v_base.clone(); let v_char = v_char.clone(); move || py_call_no_kw(&py_builtin("chr"), &[py_bin_op("-", &py_bin_op("+", &cell_load(&v_base, "base"), &v_int(25)), &py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &cell_load(&v_base, "base")))]) }, { let v_char = v_char.clone(); move || cell_load(&v_char, "char") }));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_morse")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_morse_encode", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_morse")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_morse_text", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("checksum_luhn")))) {
        cell_store(&v_digits, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "replace", &[v_str(" "), v_str("")]), "replace", &[v_str("-"), v_str("")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_digits, "digits")]), &v_int(2))), { let v_digits = v_digits.clone(); move || py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_digits, "digits"), "isascii", &[]))), { let v_digits = v_digits.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_digits, "digits"), "isdigit", &[]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は数字を 2 つ以上並べた形で書いてください"]))]));
        }
        cell_store(&v_total, v_int(0));
        let t49_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_digits, "digits")])]));
        loop {
            let Some(t51_item) = py_iter_next(&t49_iter) else { break; };
            let t52_unpack = py_unpack(&t51_item, 2);
            cell_store(&v_index, t52_unpack[0].clone());
            cell_store(&v_char, t52_unpack[1].clone());
            cell_store(&v_value, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_char, "char")]));
            if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_index, "index"), &v_int(2)), &v_int(1)))) {
                cell_store(&v_value, py_aug_assign("*", &cell_load(&v_value, "value"), &v_int(2)));
                if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(9)))) {
                    cell_store(&v_value, py_aug_assign("-", &cell_load(&v_value, "value"), &v_int(9)));
                }
            }
            cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_value, "value")));
        }
        signal_return(v_bool(py_eq(&py_bin_op("%", &cell_load(&v_total, "total"), &v_int(10)), &v_int(0))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base45")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base45_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base45")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base45_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base62")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base62_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base62")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base62_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base32_crockford_to_hex"), v_str("hex_to_base32_crockford"), v_str("base36_to_hex"), v_str("hex_to_base36")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base32_crockford_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_crockford_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base32_crockford")))) {
                cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_crockford_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base36_to_hex")))) {
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base36_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
                } else {
                    cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base36_encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base32_crockford")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_crockford_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base32_crockford")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_crockford_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base36")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base36_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base36")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base36_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base58")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base58_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base58")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base58_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_z85")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_z85_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_z85")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_z85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_punycode")))) {
        let t54_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("punycode")]), "decode", &[v_str("ascii")]));
} }));
        match t54_result {
            Ok(()) => {}
            Err(t55_exc) => {
                let t55_exc = match t55_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t56_matched = false;
                if !t56_matched && py_exc_matches(&t55_exc, &py_builtin("UnicodeError")) {
                    t56_matched = true;
                    py_current_exc_push(t55_exc.clone());
                    let t57_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode に変換できません"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t57_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t56_matched {
                    py_raise_value(t55_exc);
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_punycode")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_punycode_text", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_punycode")))) {
        let t59_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_punycode_text", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]);
} }));
        match t59_result {
            Ok(()) => {}
            Err(t60_exc) => {
                let t60_exc = match t60_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t61_matched = false;
                if !t61_matched && py_exc_matches(&t60_exc, &py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError")) {
                    t61_matched = true;
                    py_current_exc_push(t60_exc.clone());
                    let t62_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t62_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t61_matched {
                    py_raise_value(t60_exc);
                }
            }
        }
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_ascii85")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "decode", &[v_str("ascii")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_ascii85")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_ascii85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base32_hex_to_hex"), v_str("hex_to_base32_hex"), v_str("base85_to_hex"), v_str("hex_to_base85")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base32_hex_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base32_hex")))) {
                cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexencode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]), "decode", &[v_str("ascii")]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base85_to_hex")))) {
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
                } else {
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]), "decode", &[v_str("ascii")]));
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_quoted_printable")))) {
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_quoted_printable_encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_quoted_printable")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_quoted_printable_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base85")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "decode", &[v_str("ascii")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base85")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base85_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base32_hex")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexencode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "decode", &[v_str("ascii")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base32_hex")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base32_to_hex"), v_str("hex_to_base32")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base32_to_hex")))) {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        } else {
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]), "decode", &[v_str("ascii")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base32")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "decode", &[v_str("ascii")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base32")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base32_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base64_to_base64_url"), v_str("base64_url_to_base64"), v_str("hex_to_base64_url"), v_str("base64_url_to_hex")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base64_to_base64_url")))) {
            cell_store(&v_data, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
            cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64encode", &[cell_load(&v_data, "data")]), "decode", &[v_str("ascii")]), "rstrip", &[v_str("=")]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base64_url_to_base64")))) {
                cell_store(&v_data, py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_url_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
                cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64encode", &[cell_load(&v_data, "data")]), "decode", &[v_str("ascii")]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base64_url")))) {
                    cell_store(&v_data, py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64encode", &[cell_load(&v_data, "data")]), "decode", &[v_str("ascii")]), "rstrip", &[v_str("=")]));
                } else {
                    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_url_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_url_plus")))) {
        cell_store(&v_result, py_call(&py_load_global(&g_get("_evaluator_encoding.quote_plus"), "quote_plus"), &[cell_load(&v_text, "text")], &py_kwargs(vec![(Some("safe"), v_str(""))])));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_url_plus")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_url_bytes", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "replace", &[v_str("+"), v_str(" ")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base64_url")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "decode", &[v_str("ascii")]), "rstrip", &[v_str("=")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base64_url")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_url_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base64_to_hex")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), "hex", &[]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base64")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64encode", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")])]), "decode", &[v_str("ascii")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_html")))) {
        cell_store(&v_result, py_call_method(&py_load_global(&g_get("_evaluator_encoding.html"), "html"), "escape", &[cell_load(&v_text, "text")], &py_kwargs(vec![(Some("quote"), v_bool(true))])));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_html")))) {
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.html"), "html"), "unescape", &[cell_load(&v_text, "text")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base64")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64encode", &[py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")])]), "decode", &[v_str("ascii")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base64")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_base64_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_hex")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("utf-8")]), "hex", &[]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_hex")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_hex_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_url")))) {
        cell_store(&v_pieces, v_list(vec![]));
        let t63_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t65_item) = py_iter_next(&t63_iter) else { break; };
            cell_store(&v_char, t65_item);
            if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_encoding._URL_SAFE"), "_URL_SAFE"), &cell_load(&v_char, "char")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[cell_load(&v_char, "char")]);
            } else {
                let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "extend", &[{ let v_char = v_char.clone(); {
    let v_byte = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_char, "char"), "encode", &[v_str("utf-8")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t66_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_byte = v_byte.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t66_pull = t66_pull.clone(); let v_char = v_char.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t67_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t67_item) = t67_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_byte, t67_item);
                return Some(v_string(py_fstr(&["%", &py_fstr_value(&cell_load(&v_byte, "byte"), 0, &py_str(&v_string(py_fstr(&["02X"]))))])));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_check_encoding_result", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_pieces, "pieces")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_decode_bytes", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_url_bytes", &[cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), cell_load(&v_name, "name"), cell_load(&v_line, "line")]));
} })
})), ("_check_encoding_result", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t68_bound = py_bind("_check_encoding_result", &["result", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_result = cell(t68_bound[0].clone());
let v_name = cell(t68_bound[1].clone());
let v_line = cell(t68_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_result, "result")]), &py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT"), 0, ""), " 文字までです"]))]));
}
return cell_load(&v_result, "result");
})), ("_decode_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t69_bound = py_bind("_decode_bytes", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t69_bound[0].clone());
let v_name = cell(t69_bound[1].clone());
let v_line = cell(t69_bound[2].clone());
py_run_func({ let v_data = v_data.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    let t71_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); move || {
    signal_return(py_call_method_no_kw(&cell_load(&v_data, "data"), "decode", &[v_str("utf-8")]));
} }));
    match t71_result {
        Ok(()) => {}
        Err(t72_exc) => {
            let t72_exc = match t72_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t73_matched = false;
            if !t73_matched && py_exc_matches(&t72_exc, &py_builtin("UnicodeDecodeError")) {
                t73_matched = true;
                py_current_exc_push(t72_exc.clone());
                let t74_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の中身は文字列（UTF-8）として読めません"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t74_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t73_matched {
                py_raise_value(t72_exc);
            }
        }
    }
} })
})), ("_checksum_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t75_bound = py_bind("_checksum_value", &["data", "kind"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t75_bound[0].clone());
let v_kind = cell(t75_bound[1].clone());
let v__ = cell(v_unbound());
let v_byte = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_mask = cell(v_unbound());
let v_prime = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("crc32")))) {
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.zlib"), "zlib"), "crc32", &[cell_load(&v_data, "data")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("adler32")))) {
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.zlib"), "zlib"), "adler32", &[cell_load(&v_data, "data")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("djb2")))) {
    cell_store(&v_value, v_int(5381));
    let t76_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t78_item) = py_iter_next(&t76_iter) else { break; };
        cell_store(&v_byte, t78_item);
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(33)), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("sdbm")))) {
    cell_store(&v_value, v_int(0));
    let t79_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t81_item) = py_iter_next(&t79_iter) else { break; };
        cell_store(&v_byte, t81_item);
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_byte, "byte"), &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(65599))), &v_int(4294967295)));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("jenkins32")))) {
    cell_store(&v_value, v_int(0));
    let t82_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
        cell_store(&v_byte, t84_item);
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(10))), &v_int(4294967295)));
        cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(6))));
    }
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(3))), &v_int(4294967295)));
    cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(11))));
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(15))), &v_int(4294967295)));
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("bkdr")))) {
    cell_store(&v_value, v_int(0));
    let t85_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t87_item) = py_iter_next(&t85_iter) else { break; };
        cell_store(&v_byte, t87_item);
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(131)), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("crc32c")))) {
    cell_store(&v_value, v_int(4294967295));
    let t88_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t90_item) = py_iter_next(&t88_iter) else { break; };
        cell_store(&v_byte, t90_item);
        cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &cell_load(&v_byte, "byte")));
        let t91_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(8)]));
        loop {
            let Some(t93_item) = py_iter_next(&t91_iter) else { break; };
            cell_store(&v__, t93_item);
            if py_truthy(&py_bin_op("&", &cell_load(&v_value, "value"), &v_int(1))) {
                cell_store(&v_value, py_bin_op("^", &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(1)), &v_int(2197175160)));
            } else {
                cell_store(&v_value, py_aug_assign(">>", &cell_load(&v_value, "value"), &v_int(1)));
            }
        }
    }
    return py_bin_op("^", &cell_load(&v_value, "value"), &v_int(4294967295));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("elf")))) {
    cell_store(&v_value, v_int(0));
    let t94_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t96_item) = py_iter_next(&t94_iter) else { break; };
        cell_store(&v_byte, t96_item);
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(4)), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
        cell_store(&v_high, py_bin_op("&", &cell_load(&v_value, "value"), &v_int(4026531840)));
        if py_truthy(&cell_load(&v_high, "high")) {
            cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_high, "high"), &v_int(24))));
        }
        cell_store(&v_value, py_aug_assign("&", &cell_load(&v_value, "value"), &py_bin_op("&", &py_unary("~", &cell_load(&v_high, "high")), &v_int(4294967295))));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("ap")))) {
    cell_store(&v_value, v_int(2863311530));
    let t97_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_data, "data")]));
    loop {
        let Some(t99_item) = py_iter_next(&t97_iter) else { break; };
        let t100_unpack = py_unpack(&t99_item, 2);
        cell_store(&v_index, t100_unpack[0].clone());
        cell_store(&v_byte, t100_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_index, "index"), &v_int(2)), &v_int(0)))) {
            cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op("&", &py_bin_op("^", &py_bin_op("^", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(7)), &cell_load(&v_byte, "byte")), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(3))), &v_int(4294967295))));
        } else {
            cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op("&", &py_unary("~", &py_bin_op("^", &py_bin_op("+", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(11)), &cell_load(&v_byte, "byte")), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(5)))), &v_int(4294967295))));
        }
        cell_store(&v_value, py_aug_assign("&", &cell_load(&v_value, "value"), &v_int(4294967295)));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("js")))) {
    cell_store(&v_value, v_int(1315423911));
    let t101_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t103_item) = py_iter_next(&t101_iter) else { break; };
        cell_store(&v_byte, t103_item);
        cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op("&", &py_bin_op("+", &py_bin_op("+", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(5)), &cell_load(&v_byte, "byte")), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(2))), &v_int(4294967295))));
        cell_store(&v_value, py_aug_assign("&", &cell_load(&v_value, "value"), &v_int(4294967295)));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fnv1a32"), v_str("fnv132")]), &cell_load(&v_kind, "kind")))) {
    let t104_unpack = py_unpack(&v_tuple(vec![v_int(2166136261), v_int(16777619), v_int(4294967295)]), 3);
    cell_store(&v_value, t104_unpack[0].clone());
    cell_store(&v_prime, t104_unpack[1].clone());
    cell_store(&v_mask, t104_unpack[2].clone());
} else {
    cell_store(&v_value, v_int_str("14695981039346656037"));
    cell_store(&v_prime, v_int(1099511628211));
    cell_store(&v_mask, v_int_str("18446744073709551615"));
}
let t105_iter = py_iterate(&cell_load(&v_data, "data"));
loop {
    let Some(t107_item) = py_iter_next(&t105_iter) else { break; };
    cell_store(&v_byte, t107_item);
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_kind, "kind"), "startswith", &[v_str("fnv1a")])) {
        cell_store(&v_value, py_bin_op("&", &py_bin_op("*", &py_bin_op("^", &cell_load(&v_value, "value"), &cell_load(&v_byte, "byte")), &cell_load(&v_prime, "prime")), &cell_load(&v_mask, "mask")));
    } else {
        cell_store(&v_value, py_bin_op("^", &py_bin_op("&", &py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_prime, "prime")), &cell_load(&v_mask, "mask")), &cell_load(&v_byte, "byte")));
    }
}
return cell_load(&v_value, "value");
})), ("_base91_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t108_bound = py_bind("_base91_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t108_bound[0].clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_byte = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_pieces, v_list(vec![]));
cell_store(&v_buffer, v_int(0));
cell_store(&v_bits, v_int(0));
let t109_iter = py_iterate(&cell_load(&v_data, "data"));
loop {
    let Some(t111_item) = py_iter_next(&t109_iter) else { break; };
    cell_store(&v_byte, t111_item);
    cell_store(&v_buffer, py_aug_assign("|", &cell_load(&v_buffer, "buffer"), &py_bin_op("<<", &cell_load(&v_byte, "byte"), &cell_load(&v_bits, "bits"))));
    cell_store(&v_bits, py_aug_assign("+", &cell_load(&v_bits, "bits"), &v_int(8)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_bits, "bits"), &v_int(13)))) {
        cell_store(&v_value, py_bin_op("&", &cell_load(&v_buffer, "buffer"), &v_int(8191)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(88)))) {
            cell_store(&v_buffer, py_aug_assign(">>", &cell_load(&v_buffer, "buffer"), &v_int(13)));
            cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(13)));
        } else {
            cell_store(&v_value, py_bin_op("&", &cell_load(&v_buffer, "buffer"), &v_int(16383)));
            cell_store(&v_buffer, py_aug_assign(">>", &cell_load(&v_buffer, "buffer"), &v_int(14)));
            cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(14)));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("%", &cell_load(&v_value, "value"), &v_int(91)))]);
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("//", &cell_load(&v_value, "value"), &v_int(91)))]);
    }
}
if py_truthy(&cell_load(&v_bits, "bits")) {
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("%", &cell_load(&v_buffer, "buffer"), &v_int(91)))]);
    if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_bits, "bits"), &v_int(7))), { let v_buffer = v_buffer.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_buffer, "buffer"), &v_int(90))) })) {
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("//", &cell_load(&v_buffer, "buffer"), &v_int(91)))]);
    }
}
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_pieces, "pieces")]);
})), ("_base91_bytes", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t112_bound = py_bind("_base91_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t112_bound[0].clone());
let v_name = cell(t112_bound[1].clone());
let v_line = cell(t112_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_pending = cell(v_unbound());
let v_result = cell(v_unbound());
let v_stripped = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t113_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t113_pull = t113_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t114_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t114_item) = t114_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t114_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase91 の形ではありません"]))]));
}
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
cell_store(&v_buffer, v_int(0));
cell_store(&v_bits, v_int(0));
cell_store(&v_pending, py_unary("-", &v_int(1)));
let t115_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
loop {
    let Some(t117_item) = py_iter_next(&t115_iter) else { break; };
    cell_store(&v_char, t117_item);
    cell_store(&v_value, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), "index", &[cell_load(&v_char, "char")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_pending, "pending"), &v_int(0)))) {
        cell_store(&v_pending, cell_load(&v_value, "value"));
        continue;
    }
    cell_store(&v_value, py_bin_op("+", &cell_load(&v_pending, "pending"), &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(91))));
    cell_store(&v_buffer, py_aug_assign("|", &cell_load(&v_buffer, "buffer"), &py_bin_op("<<", &cell_load(&v_value, "value"), &cell_load(&v_bits, "bits"))));
    cell_store(&v_bits, py_aug_assign("+", &cell_load(&v_bits, "bits"), &py_cond(py_truthy(&v_bool(py_compare_op(">", &py_bin_op("&", &cell_load(&v_value, "value"), &v_int(8191)), &v_int(88)))), move || v_int(13), move || v_int(14))));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_bits, "bits"), &v_int(8)))) {
        let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "append", &[py_bin_op("&", &cell_load(&v_buffer, "buffer"), &v_int(255))]);
        cell_store(&v_buffer, py_aug_assign(">>", &cell_load(&v_buffer, "buffer"), &v_int(8)));
        cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(8)));
    }
    cell_store(&v_pending, py_unary("-", &v_int(1)));
}
if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_pending, "pending"), &v_int(0)))) {
    let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "append", &[py_bin_op("&", &py_bin_op("|", &cell_load(&v_buffer, "buffer"), &py_bin_op("<<", &cell_load(&v_pending, "pending"), &cell_load(&v_bits, "bits"))), &v_int(255))]);
}
cell_store(&v_result, py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]));
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_base91_encode", &[cell_load(&v_result, "result")]), &cell_load(&v_stripped, "stripped"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase91 の形ではありません"]))]));
}
return cell_load(&v_result, "result");
})), ("_morse_encode", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t119_bound = py_bind("_morse_encode", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t119_bound[0].clone());
let v_name = cell(t119_bound[1].clone());
let v_line = cell(t119_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_code = cell(v_unbound());
let v_codes = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_word = cell(v_unbound());
let v_words = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_words, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "lower", &[]), "split", &[]));
cell_store(&v_pieces, v_list(vec![]));
let t120_iter = py_iterate(&cell_load(&v_words, "words"));
loop {
    let Some(t122_item) = py_iter_next(&t120_iter) else { break; };
    cell_store(&v_word, t122_item);
    cell_store(&v_codes, v_list(vec![]));
    let t123_iter = py_iterate(&cell_load(&v_word, "word"));
    loop {
        let Some(t125_item) = py_iter_next(&t123_iter) else { break; };
        cell_store(&v_char, t125_item);
        cell_store(&v_code, py_call_method_no_kw(&py_attr(&cell_load(&v_cls, "cls"), "_MORSE_CODES"), "get", &[cell_load(&v_char, "char")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_code, "code"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列にはモールス信号にできない文字が含まれています"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_codes, "codes"), "append", &[cell_load(&v_code, "code")]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_call_method_no_kw(&v_str(" "), "join", &[cell_load(&v_codes, "codes")])]);
}
return py_call_method_no_kw(&v_str(" / "), "join", &[cell_load(&v_pieces, "pieces")]);
})), ("_morse_text", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t126_bound = py_bind("_morse_text", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t126_bound[0].clone());
let v_name = cell(t126_bound[1].clone());
let v_line = cell(t126_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_chars = cell(v_unbound());
let v_code = cell(v_unbound());
let v_result = cell(v_unbound());
let v_reverse = cell(v_unbound());
let v_word = cell(v_unbound());
let v_words = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
    return v_str("");
}
cell_store(&v_reverse, { let v_cls = v_cls.clone(); {
    let v_char = cell(v_unbound());
    let v_code = cell(v_unbound());
    let result = v_dict();
    let t127_iter = py_iterate(&py_call_method_no_kw(&py_attr(&cell_load(&v_cls, "cls"), "_MORSE_CODES"), "items", &[]));
    loop {
        let Some(t128_item) = py_iter_next(&t127_iter) else { break; };
        let t129_unpack = py_unpack(&t128_item, 2);
        cell_store(&v_char, t129_unpack[0].clone());
        cell_store(&v_code, t129_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_code, "code"), &cell_load(&v_char, "char"));
    }
    result
} });
cell_store(&v_words, v_list(vec![]));
let t130_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_text, "text"), "split", &[v_str(" / ")]));
loop {
    let Some(t132_item) = py_iter_next(&t130_iter) else { break; };
    cell_store(&v_word, t132_item);
    cell_store(&v_chars, v_list(vec![]));
    let t133_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_word, "word"), "split", &[v_str(" ")]));
    loop {
        let Some(t135_item) = py_iter_next(&t133_iter) else { break; };
        cell_store(&v_code, t135_item);
        cell_store(&v_char, py_call_method_no_kw(&cell_load(&v_reverse, "reverse"), "get", &[cell_load(&v_code, "code")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_char, "char"), &v_none()))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はモールス信号の形ではありません"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_chars, "chars"), "append", &[cell_load(&v_char, "char")]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_words, "words"), "append", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_chars, "chars")])]);
}
cell_store(&v_result, py_call_method_no_kw(&v_str(" "), "join", &[cell_load(&v_words, "words")]));
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_morse_encode", &[cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")]), &cell_load(&v_text, "text"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はモールス信号の形ではありません"]))]));
}
return cell_load(&v_result, "result");
})), ("_uu_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t136_bound = py_bind("_uu_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t136_bound[0].clone());
let v_chunk = cell(v_unbound());
let v_group = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_padded = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_start = cell(v_unbound());
let v_values = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, v_list(vec![]));
let t137_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), v_int(45)]));
loop {
    let Some(t139_item) = py_iter_next(&t137_iter) else { break; };
    cell_store(&v_start, t139_item);
    cell_store(&v_chunk, py_subscript(&cell_load(&v_data, "data"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(45)), step: v_none() }))));
    cell_store(&v_pieces, v_list(vec![py_call_no_kw(&py_builtin("chr"), &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_chunk, "chunk")]), &v_int(32))])]));
    let t140_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_chunk, "chunk")]), v_int(3)]));
    loop {
        let Some(t142_item) = py_iter_next(&t140_iter) else { break; };
        cell_store(&v_index, t142_item);
        cell_store(&v_group, py_subscript(&cell_load(&v_chunk, "chunk"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)), step: v_none() }))));
        cell_store(&v_padded, py_bin_op("+", &cell_load(&v_group, "group"), &py_bin_op("*", &v_bytes(vec![0]), &py_bin_op("-", &v_int(3), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_group, "group")])))));
        cell_store(&v_values, v_tuple(vec![py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(2)), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(3)), &v_int(4)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(15)), &v_int(2)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(6))), py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(63))]));
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "extend", &[{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t143_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t143_pull = t143_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t144_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t144_item) = t144_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t144_item);
                return Some(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))), move || v_str("`"), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("chr"), &[py_bin_op("+", &cell_load(&v_value, "value"), &v_int(32))]) }));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_pieces, "pieces")])]);
}
return py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_lines, "lines")]);
})), ("_uu_bytes", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t145_bound = py_bind("_uu_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t145_bound[0].clone());
let v_name = cell(t145_bound[1].clone());
let v_line = cell(t145_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_data = cell(v_unbound());
let v_decoded = cell(v_unbound());
let v_encoded = cell(v_unbound());
let v_first = cell(v_unbound());
let v_fourth = cell(v_unbound());
let v_index = cell(v_unbound());
let v_length = cell(v_unbound());
let v_result = cell(v_unbound());
let v_row = cell(v_unbound());
let v_second = cell(v_unbound());
let v_third = cell(v_unbound());
let v_values = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_body, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "endswith", &[v_str("\n")])), { let v_text = v_text.clone(); move || py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }));
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_body, "body")))) {
    if py_truthy(&cell_load(&v_text, "text")) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))]));
    }
    return v_bytes(vec![]);
}
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
let t146_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_body, "body"), "split", &[v_str("\n")]));
loop {
    let Some(t148_item) = py_iter_next(&t146_iter) else { break; };
    cell_store(&v_row, t148_item);
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_row, "row"))), { let v_row = v_row.clone(); move || v_bool(!py_truthy(&{
    let t149_cmp = v_int(33);
    let mut t150_cmp_result = true;
    let t151_cmp = if t150_cmp_result { py_call_no_kw(&py_builtin("ord"), &[py_subscript(&cell_load(&v_row, "row"), &v_int(0))]) } else { v_none() };
    if t150_cmp_result && !py_compare_op("<=", &t149_cmp, &t151_cmp) { t150_cmp_result = false; }
    let t152_cmp = if t150_cmp_result { v_int(77) } else { v_none() };
    if t150_cmp_result && !py_compare_op("<=", &t151_cmp, &t152_cmp) { t150_cmp_result = false; }
    v_bool(t150_cmp_result)
})) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))]));
    }
    cell_store(&v_length, py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[py_subscript(&cell_load(&v_row, "row"), &v_int(0))]), &v_int(32)));
    cell_store(&v_encoded, py_subscript(&cell_load(&v_row, "row"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_encoded, "encoded")]), &py_bin_op("*", &py_bin_op("//", &py_bin_op("+", &cell_load(&v_length, "length"), &v_int(2)), &v_int(3)), &v_int(4))))), { let v_encoded = v_encoded.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_encoded, "encoded")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t153_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t153_pull = t153_pull.clone(); let v_encoded = v_encoded.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t154_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t154_item) = t154_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t154_item);
                return Some(v_bool(!py_truthy(&{
    let t155_cmp = v_int(32);
    let mut t156_cmp_result = true;
    let t157_cmp = if t156_cmp_result { py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]) } else { v_none() };
    if t156_cmp_result && !py_compare_op("<=", &t155_cmp, &t157_cmp) { t156_cmp_result = false; }
    let t158_cmp = if t156_cmp_result { v_int(96) } else { v_none() };
    if t156_cmp_result && !py_compare_op("<=", &t157_cmp, &t158_cmp) { t156_cmp_result = false; }
    v_bool(t156_cmp_result)
})));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))]));
    }
    cell_store(&v_values, { let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t159_iter = py_iterate(&cell_load(&v_encoded, "encoded"));
    loop {
        let Some(t160_item) = py_iter_next(&t159_iter) else { break; };
        cell_store(&v_char, t160_item);
        items.push(py_cond(py_truthy(&v_bool(py_contains(&v_str(" `"), &cell_load(&v_char, "char")))), move || v_int(0), { let v_char = v_char.clone(); move || py_bin_op("-", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(32)) }));
    }
    v_list(items)
} });
    cell_store(&v_decoded, py_call_no_kw(&py_builtin("bytearray"), &[]));
    let t161_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), v_int(4)]));
    loop {
        let Some(t163_item) = py_iter_next(&t161_iter) else { break; };
        cell_store(&v_index, t163_item);
        let t164_unpack = py_unpack(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(4)), step: v_none() }))), 4);
        cell_store(&v_first, t164_unpack[0].clone());
        cell_store(&v_second, t164_unpack[1].clone());
        cell_store(&v_third, t164_unpack[2].clone());
        cell_store(&v_fourth, t164_unpack[3].clone());
        let _ = py_call_method_no_kw(&cell_load(&v_decoded, "decoded"), "extend", &[v_tuple(vec![py_bin_op("|", &py_bin_op("<<", &cell_load(&v_first, "first"), &v_int(2)), &py_bin_op(">>", &cell_load(&v_second, "second"), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_second, "second"), &v_int(15)), &v_int(4)), &py_bin_op(">>", &cell_load(&v_third, "third"), &v_int(2))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_third, "third"), &v_int(3)), &v_int(6)), &cell_load(&v_fourth, "fourth"))])]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "extend", &[py_subscript(&cell_load(&v_decoded, "decoded"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))]);
}
cell_store(&v_result, py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]));
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_uu_encode", &[cell_load(&v_result, "result")]), &py_call_method_no_kw(&cell_load(&v_body, "body"), "replace", &[v_str(" "), v_str("`")]))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))]));
}
return cell_load(&v_result, "result");
})), ("_xx_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t165_bound = py_bind("_xx_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t165_bound[0].clone());
let v_chunk = cell(v_unbound());
let v_group = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_padded = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_start = cell(v_unbound());
let v_values = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lines, v_list(vec![]));
let t166_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), v_int(45)]));
loop {
    let Some(t168_item) = py_iter_next(&t166_iter) else { break; };
    cell_store(&v_start, t168_item);
    cell_store(&v_chunk, py_subscript(&cell_load(&v_data, "data"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(45)), step: v_none() }))));
    cell_store(&v_pieces, v_list(vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_chunk, "chunk")]))]));
    let t169_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_chunk, "chunk")]), v_int(3)]));
    loop {
        let Some(t171_item) = py_iter_next(&t169_iter) else { break; };
        cell_store(&v_index, t171_item);
        cell_store(&v_group, py_subscript(&cell_load(&v_chunk, "chunk"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)), step: v_none() }))));
        cell_store(&v_padded, py_bin_op("+", &cell_load(&v_group, "group"), &py_bin_op("*", &v_bytes(vec![0]), &py_bin_op("-", &v_int(3), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_group, "group")])))));
        cell_store(&v_values, v_tuple(vec![py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(2)), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(3)), &v_int(4)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(15)), &v_int(2)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(6))), py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(63))]));
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "extend", &[{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t172_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t172_pull = t172_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t173_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t173_item) = t173_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t173_item);
                return Some(py_subscript(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), &cell_load(&v_value, "value")));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_lines, "lines"), "append", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_pieces, "pieces")])]);
}
return py_call_method_no_kw(&v_str("\n"), "join", &[cell_load(&v_lines, "lines")]);
})), ("_xx_bytes", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t174_bound = py_bind("_xx_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t174_bound[0].clone());
let v_name = cell(t174_bound[1].clone());
let v_line = cell(t174_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_body = cell(v_unbound());
let v_data = cell(v_unbound());
let v_decoded = cell(v_unbound());
let v_encoded = cell(v_unbound());
let v_first = cell(v_unbound());
let v_fourth = cell(v_unbound());
let v_index = cell(v_unbound());
let v_length = cell(v_unbound());
let v_result = cell(v_unbound());
let v_row = cell(v_unbound());
let v_second = cell(v_unbound());
let v_third = cell(v_unbound());
let v_values = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_body, py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_text, "text"), "endswith", &[v_str("\n")])), { let v_text = v_text.clone(); move || py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }));
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_body, "body")))) {
    if py_truthy(&cell_load(&v_text, "text")) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))]));
    }
    return v_bytes(vec![]);
}
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
let t175_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_body, "body"), "split", &[v_str("\n")]));
loop {
    let Some(t177_item) = py_iter_next(&t175_iter) else { break; };
    cell_store(&v_row, t177_item);
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_row, "row"))), { let v_row = v_row.clone(); move || v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), &py_subscript(&cell_load(&v_row, "row"), &v_int(0))))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))]));
    }
    cell_store(&v_length, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), "index", &[py_subscript(&cell_load(&v_row, "row"), &v_int(0))]));
    cell_store(&v_encoded, py_subscript(&cell_load(&v_row, "row"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    if py_truthy(&py_or(&v_bool(!py_truthy(&{
    let t180_cmp = v_int(1);
    let mut t181_cmp_result = true;
    let t182_cmp = if t181_cmp_result { cell_load(&v_length, "length") } else { v_none() };
    if t181_cmp_result && !py_compare_op("<=", &t180_cmp, &t182_cmp) { t181_cmp_result = false; }
    let t183_cmp = if t181_cmp_result { v_int(45) } else { v_none() };
    if t181_cmp_result && !py_compare_op("<=", &t182_cmp, &t183_cmp) { t181_cmp_result = false; }
    v_bool(t181_cmp_result)
})), { let v_encoded = v_encoded.clone(); let v_length = v_length.clone(); move || py_or(&v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_encoded, "encoded")]), &py_bin_op("*", &py_bin_op("//", &py_bin_op("+", &cell_load(&v_length, "length"), &v_int(2)), &v_int(3)), &v_int(4))))), { let v_encoded = v_encoded.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_encoded, "encoded")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t178_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t178_pull = t178_pull.clone(); let v_encoded = v_encoded.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t179_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t179_item) = t179_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t179_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))]));
    }
    cell_store(&v_values, { let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t184_iter = py_iterate(&cell_load(&v_encoded, "encoded"));
    loop {
        let Some(t185_item) = py_iter_next(&t184_iter) else { break; };
        cell_store(&v_char, t185_item);
        items.push(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), "index", &[cell_load(&v_char, "char")]));
    }
    v_list(items)
} });
    cell_store(&v_decoded, py_call_no_kw(&py_builtin("bytearray"), &[]));
    let t186_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), v_int(4)]));
    loop {
        let Some(t188_item) = py_iter_next(&t186_iter) else { break; };
        cell_store(&v_index, t188_item);
        let t189_unpack = py_unpack(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(4)), step: v_none() }))), 4);
        cell_store(&v_first, t189_unpack[0].clone());
        cell_store(&v_second, t189_unpack[1].clone());
        cell_store(&v_third, t189_unpack[2].clone());
        cell_store(&v_fourth, t189_unpack[3].clone());
        let _ = py_call_method_no_kw(&cell_load(&v_decoded, "decoded"), "extend", &[v_tuple(vec![py_bin_op("|", &py_bin_op("<<", &cell_load(&v_first, "first"), &v_int(2)), &py_bin_op(">>", &cell_load(&v_second, "second"), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_second, "second"), &v_int(15)), &v_int(4)), &py_bin_op(">>", &cell_load(&v_third, "third"), &v_int(2))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_third, "third"), &v_int(3)), &v_int(6)), &cell_load(&v_fourth, "fourth"))])]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "extend", &[py_subscript(&cell_load(&v_decoded, "decoded"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))]);
}
cell_store(&v_result, py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]));
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_xx_encode", &[cell_load(&v_result, "result")]), &cell_load(&v_body, "body"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))]));
}
return cell_load(&v_result, "result");
})), ("_utf7_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t190_bound = py_bind("_utf7_text", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t190_bound[0].clone());
let v_name = cell(t190_bound[1].clone());
let v_line = cell(t190_bound[2].clone());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t191_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t191_pull = t191_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t192_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t192_item) = t192_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t192_item);
                return Some(v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はUTF-7 の形ではありません"]))]));
}
let t194_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("ascii")]), "decode", &[v_str("utf-7")]));
} }));
match t194_result {
    Ok(()) => {}
    Err(t195_exc) => {
        let t195_exc = match t195_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t196_matched = false;
        if !t196_matched && py_exc_matches(&t195_exc, &py_builtin("UnicodeError")) {
            t196_matched = true;
            py_current_exc_push(t195_exc.clone());
            let t197_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はUTF-7 の形ではありません"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t197_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t196_matched {
            py_raise_value(t195_exc);
        }
    }
}
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_result, "result"), "encode", &[v_str("utf-7")]), "decode", &[v_str("ascii")]), &cell_load(&v_text, "text"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はUTF-7 の形ではありません"]))]));
}
return cell_load(&v_result, "result");
})), ("_base32_crockford_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t198_bound = py_bind("_base32_crockford_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t198_bound[0].clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_byte = cell(v_unbound());
let v_pieces = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_pieces, v_list(vec![]));
cell_store(&v_buffer, v_int(0));
cell_store(&v_bits, v_int(0));
let t199_iter = py_iterate(&cell_load(&v_data, "data"));
loop {
    let Some(t201_item) = py_iter_next(&t199_iter) else { break; };
    cell_store(&v_byte, t201_item);
    cell_store(&v_buffer, py_bin_op("|", &py_bin_op("<<", &cell_load(&v_buffer, "buffer"), &v_int(8)), &cell_load(&v_byte, "byte")));
    cell_store(&v_bits, py_aug_assign("+", &cell_load(&v_bits, "bits"), &v_int(8)));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_bits, "bits"), &v_int(5)))) {
        cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(5)));
        let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"), &py_bin_op("&", &py_bin_op(">>", &cell_load(&v_buffer, "buffer"), &cell_load(&v_bits, "bits")), &v_int(31)))]);
    }
    cell_store(&v_buffer, py_aug_assign("&", &cell_load(&v_buffer, "buffer"), &py_bin_op("-", &py_bin_op("<<", &v_int(1), &cell_load(&v_bits, "bits")), &v_int(1))));
}
if py_truthy(&cell_load(&v_bits, "bits")) {
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"), &py_bin_op("&", &py_bin_op("<<", &cell_load(&v_buffer, "buffer"), &py_bin_op("-", &v_int(5), &cell_load(&v_bits, "bits"))), &v_int(31)))]);
}
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_pieces, "pieces")]);
})), ("_base32_crockford_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t203_bound = py_bind("_base32_crockford_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t203_bound[0].clone());
let v_name = cell(t203_bound[1].clone());
let v_line = cell(t203_bound[2].clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]), "upper", &[]), "replace", &[v_str("-"), v_str("")]));
cell_store(&v_stripped, py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "replace", &[v_str("I"), v_str("1")]), "replace", &[v_str("L"), v_str("1")]), "replace", &[v_str("O"), v_str("0")]));
if py_truthy(&py_or(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(3), v_int(6)]), &py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &v_int(8)))), { let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t204_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t204_pull = t204_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t205_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t205_item) = t205_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t205_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はCrockford Base32 の形ではありません"]))]));
}
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
cell_store(&v_buffer, v_int(0));
cell_store(&v_bits, v_int(0));
let t206_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
loop {
    let Some(t208_item) = py_iter_next(&t206_iter) else { break; };
    cell_store(&v_char, t208_item);
    cell_store(&v_buffer, py_bin_op("|", &py_bin_op("<<", &cell_load(&v_buffer, "buffer"), &v_int(5)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"), "index", &[cell_load(&v_char, "char")])));
    cell_store(&v_bits, py_aug_assign("+", &cell_load(&v_bits, "bits"), &v_int(5)));
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_bits, "bits"), &v_int(8)))) {
        cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(8)));
        let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "append", &[py_bin_op("&", &py_bin_op(">>", &cell_load(&v_buffer, "buffer"), &cell_load(&v_bits, "bits")), &v_int(255))]);
    }
    cell_store(&v_buffer, py_aug_assign("&", &cell_load(&v_buffer, "buffer"), &py_bin_op("-", &py_bin_op("<<", &v_int(1), &cell_load(&v_bits, "bits")), &v_int(1))));
}
if py_truthy(&cell_load(&v_buffer, "buffer")) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はCrockford Base32 の形ではありません"]))]));
}
return py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]);
})), ("_base36_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t209_bound = py_bind("_base36_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t209_bound[0].clone());
let v_name = cell(t209_bound[1].clone());
let v_line = cell(t209_bound[2].clone());
let v_digits = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_remainder = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
}
cell_store(&v_leading, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_data, "data"), "lstrip", &[v_bytes(vec![0])])])));
cell_store(&v_number, py_cond(py_truthy(&cell_load(&v_data, "data")), { let v_data = v_data.clone(); move || py_call_method_no_kw(&py_builtin("int"), "from_bytes", &[cell_load(&v_data, "data"), v_str("big")]) }, move || v_int(0)));
cell_store(&v_digits, v_list(vec![]));
while py_truthy(&cell_load(&v_number, "number")) {
    let t211_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_number, "number"), v_int(36)]), 2);
    cell_store(&v_number, t211_unpack[0].clone());
    cell_store(&v_remainder, t211_unpack[1].clone());
    let _ = py_call_method_no_kw(&cell_load(&v_digits, "digits"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE36_ALPHABET"), "_BASE36_ALPHABET"), &cell_load(&v_remainder, "remainder"))]);
}
return py_bin_op("+", &py_bin_op("*", &v_str("0"), &cell_load(&v_leading, "leading")), &py_call_method_no_kw(&v_str(""), "join", &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_digits, "digits")])]));
})), ("_base36_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t212_bound = py_bind("_base36_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t212_bound[0].clone());
let v_name = cell(t212_bound[1].clone());
let v_line = cell(t212_bound[2].clone());
let v_body = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]), "lower", &[]));
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t213_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t213_pull = t213_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t214_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t214_item) = t214_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t214_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._BASE36_ALPHABET"), "_BASE36_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase36 の形ではありません"]))]));
}
cell_store(&v_leading, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "lstrip", &[v_str("0")])])));
cell_store(&v_number, v_int(0));
let t215_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
loop {
    let Some(t217_item) = py_iter_next(&t215_iter) else { break; };
    cell_store(&v_char, t217_item);
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(36)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._BASE36_ALPHABET"), "_BASE36_ALPHABET"), "index", &[cell_load(&v_char, "char")])));
    if py_truthy(&v_bool(py_compare_op(">", &py_call_method_no_kw(&cell_load(&v_number, "number"), "bit_length", &[]), &py_bin_op("*", &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), &v_int(8))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
    }
}
cell_store(&v_body, py_cond(py_truthy(&cell_load(&v_number, "number")), { let v_number = v_number.clone(); move || py_call_method_no_kw(&cell_load(&v_number, "number"), "to_bytes", &[py_bin_op("//", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_number, "number"), "bit_length", &[]), &v_int(7)), &v_int(8)), v_str("big")]) }, move || v_bytes(vec![])));
cell_store(&v_data, py_bin_op("+", &py_bin_op("*", &v_bytes(vec![0]), &cell_load(&v_leading, "leading")), &cell_load(&v_body, "body")));
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
}
return cell_load(&v_data, "data");
})), ("_base45_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t218_bound = py_bind("_base45_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t218_bound[0].clone());
let v_number = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_start = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_pieces, v_list(vec![]));
let t219_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &v_int(1)), v_int(2)]));
loop {
    let Some(t221_item) = py_iter_next(&t219_iter) else { break; };
    cell_store(&v_start, t221_item);
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &py_subscript(&cell_load(&v_data, "data"), &cell_load(&v_start, "start")), &v_int(256)), &py_subscript(&cell_load(&v_data, "data"), &py_bin_op("+", &cell_load(&v_start, "start"), &v_int(1)))));
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("%", &cell_load(&v_number, "number"), &v_int(45)))]);
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("%", &py_bin_op("//", &cell_load(&v_number, "number"), &v_int(45)), &v_int(45)))]);
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("//", &cell_load(&v_number, "number"), &v_int(2025)))]);
}
if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &v_int(2))) {
    cell_store(&v_number, py_subscript(&cell_load(&v_data, "data"), &py_unary("-", &v_int(1))));
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("%", &cell_load(&v_number, "number"), &v_int(45)))]);
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("//", &cell_load(&v_number, "number"), &v_int(45)))]);
}
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_pieces, "pieces")]);
})), ("_base45_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t222_bound = py_bind("_base45_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t222_bound[0].clone());
let v_name = cell(t222_bound[1].clone());
let v_line = cell(t222_bound[2].clone());
let v_data = cell(v_unbound());
let v_group = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_number = cell(v_unbound());
let v_position = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_or(&v_bool(py_eq(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")]), &v_int(3)), &v_int(1))), { let v_text = v_text.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t223_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t223_pull = t223_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t224_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t224_item) = t224_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t224_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase45 の形ではありません"]))]));
}
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
cell_store(&v_position, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
    cell_store(&v_group, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(3)), step: v_none() }))));
    cell_store(&v_number, py_call_no_kw(&py_builtin("sum"), &[{ let v_group = v_group.clone(); {
    let v_char = cell(v_unbound());
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_group, "group")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t226_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t226_pull = t226_pull.clone(); let v_group = v_group.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t227_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t227_item) = t227_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t228_unpack = py_unpack(&t227_item, 2);
                cell_store(&v_index, t228_unpack[0].clone());
                cell_store(&v_char, t228_unpack[1].clone());
                return Some(py_bin_op("*", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), "index", &[cell_load(&v_char, "char")]), &py_bin_op("**", &v_int(45), &cell_load(&v_index, "index"))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    cell_store(&v_limit, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_group, "group")]), &v_int(3)))), move || v_int(65535), move || v_int(255)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &cell_load(&v_limit, "limit")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase45 の形ではありません"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "extend", &[py_call_method_no_kw(&cell_load(&v_number, "number"), "to_bytes", &[py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_group, "group")]), &v_int(3)))), move || v_int(2), move || v_int(1)), v_str("big")])]);
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(3)));
}
return py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]);
})), ("_base62_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t229_bound = py_bind("_base62_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t229_bound[0].clone());
let v_name = cell(t229_bound[1].clone());
let v_line = cell(t229_bound[2].clone());
let v_digits = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_remainder = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
}
cell_store(&v_leading, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_data, "data"), "lstrip", &[v_bytes(vec![0])])])));
cell_store(&v_number, py_cond(py_truthy(&cell_load(&v_data, "data")), { let v_data = v_data.clone(); move || py_call_method_no_kw(&py_builtin("int"), "from_bytes", &[cell_load(&v_data, "data"), v_str("big")]) }, move || v_int(0)));
cell_store(&v_digits, v_list(vec![]));
while py_truthy(&cell_load(&v_number, "number")) {
    let t231_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_number, "number"), v_int(62)]), 2);
    cell_store(&v_number, t231_unpack[0].clone());
    cell_store(&v_remainder, t231_unpack[1].clone());
    let _ = py_call_method_no_kw(&cell_load(&v_digits, "digits"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE62_ALPHABET"), "_BASE62_ALPHABET"), &cell_load(&v_remainder, "remainder"))]);
}
return py_bin_op("+", &py_bin_op("*", &v_str("0"), &cell_load(&v_leading, "leading")), &py_call_method_no_kw(&v_str(""), "join", &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_digits, "digits")])]));
})), ("_base62_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t232_bound = py_bind("_base62_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t232_bound[0].clone());
let v_name = cell(t232_bound[1].clone());
let v_line = cell(t232_bound[2].clone());
let v_body = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t233_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t233_pull = t233_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t234_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t234_item) = t234_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t234_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._BASE62_ALPHABET"), "_BASE62_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase62 の形ではありません"]))]));
}
cell_store(&v_leading, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "lstrip", &[v_str("0")])])));
cell_store(&v_number, v_int(0));
let t235_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
loop {
    let Some(t237_item) = py_iter_next(&t235_iter) else { break; };
    cell_store(&v_char, t237_item);
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(62)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._BASE62_ALPHABET"), "_BASE62_ALPHABET"), "index", &[cell_load(&v_char, "char")])));
    if py_truthy(&v_bool(py_compare_op(">", &py_call_method_no_kw(&cell_load(&v_number, "number"), "bit_length", &[]), &py_bin_op("*", &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), &v_int(8))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
    }
}
cell_store(&v_body, py_cond(py_truthy(&cell_load(&v_number, "number")), { let v_number = v_number.clone(); move || py_call_method_no_kw(&cell_load(&v_number, "number"), "to_bytes", &[py_bin_op("//", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_number, "number"), "bit_length", &[]), &v_int(7)), &v_int(8)), v_str("big")]) }, move || v_bytes(vec![])));
cell_store(&v_data, py_bin_op("+", &py_bin_op("*", &v_bytes(vec![0]), &cell_load(&v_leading, "leading")), &cell_load(&v_body, "body")));
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
}
return cell_load(&v_data, "data");
})), ("_base58_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t238_bound = py_bind("_base58_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t238_bound[0].clone());
let v_name = cell(t238_bound[1].clone());
let v_line = cell(t238_bound[2].clone());
let v_digits = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_remainder = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
}
cell_store(&v_leading, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_data, "data"), "lstrip", &[v_bytes(vec![0])])])));
cell_store(&v_number, py_cond(py_truthy(&cell_load(&v_data, "data")), { let v_data = v_data.clone(); move || py_call_method_no_kw(&py_builtin("int"), "from_bytes", &[cell_load(&v_data, "data"), v_str("big")]) }, move || v_int(0)));
cell_store(&v_digits, v_list(vec![]));
while py_truthy(&cell_load(&v_number, "number")) {
    let t240_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_number, "number"), v_int(58)]), 2);
    cell_store(&v_number, t240_unpack[0].clone());
    cell_store(&v_remainder, t240_unpack[1].clone());
    let _ = py_call_method_no_kw(&cell_load(&v_digits, "digits"), "append", &[py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE58_ALPHABET"), "_BASE58_ALPHABET"), &cell_load(&v_remainder, "remainder"))]);
}
return py_bin_op("+", &py_bin_op("*", &v_str("1"), &cell_load(&v_leading, "leading")), &py_call_method_no_kw(&v_str(""), "join", &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_digits, "digits")])]));
})), ("_base58_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t241_bound = py_bind("_base58_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t241_bound[0].clone());
let v_name = cell(t241_bound[1].clone());
let v_line = cell(t241_bound[2].clone());
let v_body = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t242_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t242_pull = t242_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t243_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t243_item) = t243_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t243_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._BASE58_ALPHABET"), "_BASE58_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase58 の形ではありません"]))]));
}
cell_store(&v_leading, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &py_call_no_kw(&py_builtin("len"), &[py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "lstrip", &[v_str("1")])])));
cell_store(&v_number, v_int(0));
let t244_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
loop {
    let Some(t246_item) = py_iter_next(&t244_iter) else { break; };
    cell_store(&v_char, t246_item);
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(58)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._BASE58_ALPHABET"), "_BASE58_ALPHABET"), "index", &[cell_load(&v_char, "char")])));
    if py_truthy(&v_bool(py_compare_op(">", &py_call_method_no_kw(&cell_load(&v_number, "number"), "bit_length", &[]), &py_bin_op("*", &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), &v_int(8))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
    }
}
cell_store(&v_body, py_cond(py_truthy(&cell_load(&v_number, "number")), { let v_number = v_number.clone(); move || py_call_method_no_kw(&cell_load(&v_number, "number"), "to_bytes", &[py_bin_op("//", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_number, "number"), "bit_length", &[]), &v_int(7)), &v_int(8)), v_str("big")]) }, move || v_bytes(vec![])));
cell_store(&v_data, py_bin_op("+", &py_bin_op("*", &v_bytes(vec![0]), &cell_load(&v_leading, "leading")), &cell_load(&v_body, "body")));
if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))]));
}
return cell_load(&v_data, "data");
})), ("_z85_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t247_bound = py_bind("_z85_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t247_bound[0].clone());
let v_name = cell(t247_bound[1].clone());
let v_line = cell(t247_bound[2].clone());
let v_digits = cell(v_unbound());
let v_number = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_position = cell(v_unbound());
let v_remainder = cell(v_unbound());
let v_start = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), &v_int(4))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は4 バイトの倍数で書いてください"]))]));
}
cell_store(&v_pieces, v_list(vec![]));
let t248_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_data, "data")]), v_int(4)]));
loop {
    let Some(t250_item) = py_iter_next(&t248_iter) else { break; };
    cell_store(&v_start, t250_item);
    cell_store(&v_number, py_call_method_no_kw(&py_builtin("int"), "from_bytes", &[py_subscript(&cell_load(&v_data, "data"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(4)), step: v_none() }))), v_str("big")]));
    cell_store(&v_digits, py_bin_op("*", &v_list(vec![v_str("")]), &v_int(5)));
    let t251_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(4), py_unary("-", &v_int(1)), py_unary("-", &v_int(1))]));
    loop {
        let Some(t253_item) = py_iter_next(&t251_iter) else { break; };
        cell_store(&v_position, t253_item);
        let t254_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_number, "number"), v_int(85)]), 2);
        cell_store(&v_number, t254_unpack[0].clone());
        cell_store(&v_remainder, t254_unpack[1].clone());
        py_set_item(&cell_load(&v_digits, "digits"), &cell_load(&v_position, "position"), &py_subscript(&py_load_global(&g_get("_evaluator_encoding._Z85_ALPHABET"), "_Z85_ALPHABET"), &cell_load(&v_remainder, "remainder")));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_pieces, "pieces"), "append", &[py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_digits, "digits")])]);
}
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_pieces, "pieces")]);
})), ("_z85_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t255_bound = py_bind("_z85_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t255_bound[0].clone());
let v_name = cell(t255_bound[1].clone());
let v_line = cell(t255_bound[2].clone());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_number = cell(v_unbound());
let v_start = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
if py_truthy(&py_or(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &v_int(5)), { let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t256_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t256_pull = t256_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t257_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t257_item) = t257_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t257_item);
                return Some(v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._Z85_ALPHABET"), "_Z85_ALPHABET"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はZ85 の形ではありません"]))]));
}
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
let t258_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), v_int(5)]));
loop {
    let Some(t260_item) = py_iter_next(&t258_iter) else { break; };
    cell_store(&v_start, t260_item);
    cell_store(&v_number, v_int(0));
    let t261_iter = py_iterate(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(5)), step: v_none() }))));
    loop {
        let Some(t263_item) = py_iter_next(&t261_iter) else { break; };
        cell_store(&v_char, t263_item);
        cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(85)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding._Z85_ALPHABET"), "_Z85_ALPHABET"), "index", &[cell_load(&v_char, "char")])));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &v_int(4294967295)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はZ85 の形ではありません"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "extend", &[py_call_method_no_kw(&cell_load(&v_number, "number"), "to_bytes", &[v_int(4), v_str("big")])]);
}
return py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]);
})), ("_base64_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t264_bound = py_bind("_base64_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t264_bound[0].clone());
let v_name = cell(t264_bound[1].clone());
let v_line = cell(t264_bound[2].clone());
let v_stripped = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
    let t266_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_stripped = v_stripped.clone(); move || {
    signal_return(py_call_method(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64decode", &[py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "encode", &[v_str("ascii")])], &py_kwargs(vec![(Some("validate"), v_bool(true))])));
} }));
    match t266_result {
        Ok(()) => {}
        Err(t267_exc) => {
            let t267_exc = match t267_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t268_matched = false;
            if !t268_matched && py_exc_matches(&t267_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
                t268_matched = true;
                py_current_exc_push(t267_exc.clone());
                let t269_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase64 の形ではありません"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t269_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t268_matched {
                py_raise_value(t267_exc);
            }
        }
    }
} })
})), ("_base64_url_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t270_bound = py_bind("_base64_url_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t270_bound[0].clone());
let v_name = cell(t270_bound[1].clone());
let v_line = cell(t270_bound[2].clone());
let v_padded = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_padded = v_padded.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
    if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t271_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t271_pull = t271_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t272_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t272_item) = t272_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t272_item);
                return Some(v_bool((!py_contains(&v_str("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_="), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はURL 用 Base64 の形ではありません"]))]));
    }
    cell_store(&v_padded, py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "rstrip", &[v_str("=")]));
    if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_padded, "padded"), &v_str("="))), { let v_padded = v_padded.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_padded, "padded")]), &v_int(4)), &v_int(1))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はURL 用 Base64 の形ではありません"]))]));
    }
    cell_store(&v_padded, py_aug_assign("+", &cell_load(&v_padded, "padded"), &py_bin_op("*", &v_str("="), &py_bin_op("%", &py_unary("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_padded, "padded")])), &v_int(4)))));
    let t274_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_padded = v_padded.clone(); move || {
    signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64decode", &[py_call_method_no_kw(&cell_load(&v_padded, "padded"), "encode", &[v_str("ascii")])]));
} }));
    match t274_result {
        Ok(()) => {}
        Err(t275_exc) => {
            let t275_exc = match t275_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t276_matched = false;
            if !t276_matched && py_exc_matches(&t275_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
                t276_matched = true;
                py_current_exc_push(t275_exc.clone());
                let t277_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はURL 用 Base64 の形ではありません"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t277_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t276_matched {
                py_raise_value(t275_exc);
            }
        }
    }
} })
})), ("_base32_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t278_bound = py_bind("_base32_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t278_bound[0].clone());
let v_name = cell(t278_bound[1].clone());
let v_line = cell(t278_bound[2].clone());
let v_core = cell(v_unbound());
let v_data = cell(v_unbound());
let v_expected = cell(v_unbound());
let v_padding = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]), "upper", &[]));
cell_store(&v_core, py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "rstrip", &[v_str("=")]));
cell_store(&v_padding, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")])));
cell_store(&v_expected, py_bin_op("%", &py_unary("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")])), &v_int(8)));
if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_core, "core"), &v_str("="))), { let v_core = v_core.clone(); let v_expected = v_expected.clone(); let v_padding = v_padding.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(3), v_int(6)]), &py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")]), &v_int(8)))), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); let v_core = v_core.clone(); move || py_or(&py_and(&cell_load(&v_padding, "padding"), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); move || v_bool((!py_eq(&cell_load(&v_padding, "padding"), &cell_load(&v_expected, "expected")))) }), { let v_core = v_core.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_core = v_core.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_core, "core")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t279_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t279_pull = t279_pull.clone(); let v_core = v_core.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t280_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t280_item) = t280_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t280_item);
                return Some(v_bool((!py_contains(&v_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32 の形ではありません"]))]));
}
let t282_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_core = v_core.clone(); let v_expected = v_expected.clone(); move || {
    cell_store(&v_data, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32decode", &[py_call_method_no_kw(&py_bin_op("+", &cell_load(&v_core, "core"), &py_bin_op("*", &v_str("="), &cell_load(&v_expected, "expected"))), "encode", &[v_str("ascii")])]));
} }));
match t282_result {
    Ok(()) => {}
    Err(t283_exc) => {
        let t283_exc = match t283_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t284_matched = false;
        if !t284_matched && py_exc_matches(&t283_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
            t284_matched = true;
            py_current_exc_push(t283_exc.clone());
            let t285_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32 の形ではありません"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t285_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t284_matched {
            py_raise_value(t283_exc);
        }
    }
}
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32encode", &[cell_load(&v_data, "data")]), "decode", &[v_str("ascii")]), "rstrip", &[v_str("=")]), &cell_load(&v_core, "core"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32 の形ではありません"]))]));
}
return cell_load(&v_data, "data");
})), ("_base85_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t286_bound = py_bind("_base85_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t286_bound[0].clone());
let v_name = cell(t286_bound[1].clone());
let v_line = cell(t286_bound[2].clone());
let v_data = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
if py_truthy(&v_bool(py_eq(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &v_int(5)), &v_int(1)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase85 の形ではありません"]))]));
}
let t288_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_stripped = v_stripped.clone(); move || {
    cell_store(&v_data, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85decode", &[py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "encode", &[v_str("ascii")])]));
} }));
match t288_result {
    Ok(()) => {}
    Err(t289_exc) => {
        let t289_exc = match t289_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t290_matched = false;
        if !t290_matched && py_exc_matches(&t289_exc, &v_tuple(vec![py_builtin("ValueError"), py_builtin("UnicodeEncodeError")])) {
            t290_matched = true;
            py_current_exc_push(t289_exc.clone());
            let t291_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase85 の形ではありません"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t291_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t290_matched {
            py_raise_value(t289_exc);
        }
    }
}
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85encode", &[cell_load(&v_data, "data")]), "decode", &[v_str("ascii")]), &cell_load(&v_stripped, "stripped"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase85 の形ではありません"]))]));
}
return cell_load(&v_data, "data");
})), ("_ascii85_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t292_bound = py_bind("_ascii85_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t292_bound[0].clone());
let v_name = cell(t292_bound[1].clone());
let v_line = cell(t292_bound[2].clone());
let v_data = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
if py_truthy(&py_or(&v_bool(py_eq(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &v_int(5)), &v_int(1))), { let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t293_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t293_pull = t293_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t294_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t294_item) = t294_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t294_item);
                return Some(v_bool(!py_truthy(&{
    let t295_cmp = v_str("!");
    let mut t296_cmp_result = true;
    let t297_cmp = if t296_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t296_cmp_result && !py_compare_op("<=", &t295_cmp, &t297_cmp) { t296_cmp_result = false; }
    let t298_cmp = if t296_cmp_result { v_str("u") } else { v_none() };
    if t296_cmp_result && !py_compare_op("<=", &t297_cmp, &t298_cmp) { t296_cmp_result = false; }
    v_bool(t296_cmp_result)
})));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はAscii85 の形ではありません"]))]));
}
let t300_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_stripped = v_stripped.clone(); move || {
    cell_store(&v_data, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85decode", &[py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "encode", &[v_str("ascii")])]));
} }));
match t300_result {
    Ok(()) => {}
    Err(t301_exc) => {
        let t301_exc = match t301_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t302_matched = false;
        if !t302_matched && py_exc_matches(&t301_exc, &v_tuple(vec![py_builtin("ValueError"), py_builtin("UnicodeEncodeError")])) {
            t302_matched = true;
            py_current_exc_push(t301_exc.clone());
            let t303_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はAscii85 の形ではありません"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t303_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t302_matched {
            py_raise_value(t301_exc);
        }
    }
}
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85encode", &[cell_load(&v_data, "data")]), "decode", &[v_str("ascii")]), &cell_load(&v_stripped, "stripped"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はAscii85 の形ではありません"]))]));
}
return cell_load(&v_data, "data");
})), ("_quoted_printable_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t304_bound = py_bind("_quoted_printable_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t304_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&v_str(""), "join", &[{ let v_data = v_data.clone(); {
    let v_byte = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_data, "data")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t305_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_byte = v_byte.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t305_pull = t305_pull.clone(); let v_data = v_data.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t306_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t306_item) = t306_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_byte, t306_item);
                return Some(py_cond(py_truthy(&py_and(&{
    let t307_cmp = v_int(33);
    let mut t308_cmp_result = true;
    let t309_cmp = if t308_cmp_result { cell_load(&v_byte, "byte") } else { v_none() };
    if t308_cmp_result && !py_compare_op("<=", &t307_cmp, &t309_cmp) { t308_cmp_result = false; }
    let t310_cmp = if t308_cmp_result { v_int(126) } else { v_none() };
    if t308_cmp_result && !py_compare_op("<=", &t309_cmp, &t310_cmp) { t308_cmp_result = false; }
    v_bool(t308_cmp_result)
}, { let v_byte = v_byte.clone(); move || v_bool((!py_eq(&cell_load(&v_byte, "byte"), &v_int(61)))) })), { let v_byte = v_byte.clone(); move || py_call_no_kw(&py_builtin("chr"), &[cell_load(&v_byte, "byte")]) }, { let v_byte = v_byte.clone(); move || v_string(py_fstr(&["=", &py_fstr_value(&cell_load(&v_byte, "byte"), 0, &py_str(&v_string(py_fstr(&["02X"]))))])) }));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
})), ("_punycode_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t311_bound = py_bind("_punycode_text", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t311_bound[0].clone());
let v_name = cell(t311_bound[1].clone());
let v_line = cell(t311_bound[2].clone());
let v_canonical = cell(v_unbound());
let v_decoded = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t312_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t312_pull = t312_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t313_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t313_item) = t313_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t313_item);
                return Some(v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")]), &v_int(127))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode の形ではありません"]))]));
}
let t315_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_decoded = v_decoded.clone(); let v_text = v_text.clone(); let v_canonical = v_canonical.clone(); move || {
    cell_store(&v_decoded, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "encode", &[v_str("ascii")]), "decode", &[v_str("punycode")]));
    cell_store(&v_canonical, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_decoded, "decoded"), "encode", &[v_str("punycode")]), "decode", &[v_str("ascii")]));
} }));
match t315_result {
    Ok(()) => {}
    Err(t316_exc) => {
        let t316_exc = match t316_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t317_matched = false;
        if !t317_matched && py_exc_matches(&t316_exc, &v_tuple(vec![py_builtin("UnicodeError"), py_builtin("OverflowError")])) {
            t317_matched = true;
            py_current_exc_push(t316_exc.clone());
            let t318_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode の形ではありません"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t318_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t317_matched {
            py_raise_value(t316_exc);
        }
    }
}
if py_truthy(&v_bool((!py_eq(&cell_load(&v_canonical, "canonical"), &cell_load(&v_text, "text"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode の形ではありません"]))]));
}
return cell_load(&v_decoded, "decoded");
})), ("_quoted_printable_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t319_bound = py_bind("_quoted_printable_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t319_bound[0].clone());
let v_name = cell(t319_bound[1].clone());
let v_line = cell(t319_bound[2].clone());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_position = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
cell_store(&v_position, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
    cell_store(&v_char, py_subscript(&cell_load(&v_text, "text"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_char, "char"), &v_str("="))))) {
        if py_truthy(&v_bool(!py_truthy(&py_or(&{
    let t321_cmp = v_str(" ");
    let mut t322_cmp_result = true;
    let t323_cmp = if t322_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t322_cmp_result && !py_compare_op("<=", &t321_cmp, &t323_cmp) { t322_cmp_result = false; }
    let t324_cmp = if t322_cmp_result { v_str("~") } else { v_none() };
    if t322_cmp_result && !py_compare_op("<=", &t323_cmp, &t324_cmp) { t322_cmp_result = false; }
    v_bool(t322_cmp_result)
}, { let v_char = v_char.clone(); move || v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\t"))) })))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はQuoted-Printable の形ではありません"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "append", &[py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_char, "char")])]);
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        continue;
    }
    cell_store(&v_digits, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(3)), step: v_none() }))));
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_digits, "digits")]), &v_int(2)))), { let v_digits = v_digits.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_digits = v_digits.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t325_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t325_pull = t325_pull.clone(); let v_digits = v_digits.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t326_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t326_item) = t326_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t326_item);
                return Some(v_bool((!py_contains(&v_str("0123456789abcdefABCDEF"), &cell_load(&v_digit, "digit")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の = の後ろには16 進数を 2 桁書いてください"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "append", &[py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digits, "digits"), v_int(16)])]);
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(3)));
}
return py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]);
})), ("_base32_hex_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t327_bound = py_bind("_base32_hex_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t327_bound[0].clone());
let v_name = cell(t327_bound[1].clone());
let v_line = cell(t327_bound[2].clone());
let v_core = cell(v_unbound());
let v_data = cell(v_unbound());
let v_expected = cell(v_unbound());
let v_padding = cell(v_unbound());
let v_stripped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_stripped, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]), "upper", &[]));
cell_store(&v_core, py_call_method_no_kw(&cell_load(&v_stripped, "stripped"), "rstrip", &[v_str("=")]));
cell_store(&v_padding, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")])));
cell_store(&v_expected, py_bin_op("%", &py_unary("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")])), &v_int(8)));
if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_core, "core"), &v_str("="))), { let v_core = v_core.clone(); let v_expected = v_expected.clone(); let v_padding = v_padding.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(3), v_int(6)]), &py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")]), &v_int(8)))), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); let v_core = v_core.clone(); move || py_or(&py_and(&cell_load(&v_padding, "padding"), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); move || v_bool((!py_eq(&cell_load(&v_padding, "padding"), &cell_load(&v_expected, "expected")))) }), { let v_core = v_core.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_core = v_core.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_core, "core")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t328_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t328_pull = t328_pull.clone(); let v_core = v_core.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t329_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t329_item) = t329_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t329_item);
                return Some(v_bool((!py_contains(&v_str("0123456789ABCDEFGHIJKLMNOPQRSTUV"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32hex の形ではありません"]))]));
}
let t331_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_core = v_core.clone(); let v_expected = v_expected.clone(); move || {
    cell_store(&v_data, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexdecode", &[py_call_method_no_kw(&py_bin_op("+", &cell_load(&v_core, "core"), &py_bin_op("*", &v_str("="), &cell_load(&v_expected, "expected"))), "encode", &[v_str("ascii")])]));
} }));
match t331_result {
    Ok(()) => {}
    Err(t332_exc) => {
        let t332_exc = match t332_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t333_matched = false;
        if !t333_matched && py_exc_matches(&t332_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
            t333_matched = true;
            py_current_exc_push(t332_exc.clone());
            let t334_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32hex の形ではありません"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t334_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t333_matched {
            py_raise_value(t332_exc);
        }
    }
}
if py_truthy(&v_bool((!py_eq(&py_call_method_no_kw(&py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexencode", &[cell_load(&v_data, "data")]), "decode", &[v_str("ascii")]), "rstrip", &[v_str("=")]), &cell_load(&v_core, "core"))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32hex の形ではありません"]))]));
}
return cell_load(&v_data, "data");
})), ("_hex_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t335_bound = py_bind("_hex_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t335_bound[0].clone());
let v_name = cell(t335_bound[1].clone());
let v_line = cell(t335_bound[2].clone());
let v_stripped = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call_method_no_kw(&cell_load(&v_text, "text"), "strip", &[]));
    if py_truthy(&py_or(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_stripped, "stripped")]), &v_int(2)), { let v_stripped = v_stripped.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t336_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t336_pull = t336_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t337_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t337_item) = t337_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t337_item);
                return Some(v_bool((!py_contains(&v_str("0123456789abcdefABCDEF"), &cell_load(&v_char, "char")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は16 進数の形ではありません"]))]));
    }
    let t339_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_stripped = v_stripped.clone(); move || {
    signal_return(py_call_method_no_kw(&py_builtin("bytes"), "fromhex", &[cell_load(&v_stripped, "stripped")]));
} }));
    match t339_result {
        Ok(()) => {}
        Err(t340_exc) => {
            let t340_exc = match t340_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t341_matched = false;
            if !t341_matched && py_exc_matches(&t340_exc, &py_builtin("ValueError")) {
                t341_matched = true;
                py_current_exc_push(t340_exc.clone());
                let t342_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は16 進数の形ではありません"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t342_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t341_matched {
                py_raise_value(t340_exc);
            }
        }
    }
} })
})), ("_url_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t343_bound = py_bind("_url_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t343_bound[0].clone());
let v_name = cell(t343_bound[1].clone());
let v_line = cell(t343_bound[2].clone());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_position = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_data, py_call_no_kw(&py_builtin("bytearray"), &[]));
cell_store(&v_position, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_text, "text")])))) {
    cell_store(&v_char, py_subscript(&cell_load(&v_text, "text"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_char, "char"), &v_str("%"))))) {
        let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "extend", &[py_call_method_no_kw(&cell_load(&v_char, "char"), "encode", &[v_str("utf-8")])]);
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        continue;
    }
    cell_store(&v_digits, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(3)), step: v_none() }))));
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_digits, "digits")]), &v_int(2)))), { let v_digits = v_digits.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_digits = v_digits.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t345_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t345_pull = t345_pull.clone(); let v_digits = v_digits.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t346_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t346_item) = t346_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t346_item);
                return Some(v_bool((!py_contains(&v_str("0123456789abcdefABCDEF"), &cell_load(&v_digit, "digit")))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の % の後ろには16 進数を 2 桁書いてください"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_data, "data"), "append", &[py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digits, "digits"), v_int(16)])]);
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(3)));
}
return py_call_no_kw(&py_builtin("bytes"), &[cell_load(&v_data, "data")]);
}))], t1_class_vars.clone());
    t1_class_vars.borrow_mut().insert("_MORSE_CODES".to_string(), py_dict_literal(vec![(Some(v_str("a")), v_str(".-")), (Some(v_str("b")), v_str("-...")), (Some(v_str("c")), v_str("-.-.")), (Some(v_str("d")), v_str("-..")), (Some(v_str("e")), v_str(".")), (Some(v_str("f")), v_str("..-.")), (Some(v_str("g")), v_str("--.")), (Some(v_str("h")), v_str("....")), (Some(v_str("i")), v_str("..")), (Some(v_str("j")), v_str(".---")), (Some(v_str("k")), v_str("-.-")), (Some(v_str("l")), v_str(".-..")), (Some(v_str("m")), v_str("--")), (Some(v_str("n")), v_str("-.")), (Some(v_str("o")), v_str("---")), (Some(v_str("p")), v_str(".--.")), (Some(v_str("q")), v_str("--.-")), (Some(v_str("r")), v_str(".-.")), (Some(v_str("s")), v_str("...")), (Some(v_str("t")), v_str("-")), (Some(v_str("u")), v_str("..-")), (Some(v_str("v")), v_str("...-")), (Some(v_str("w")), v_str(".--")), (Some(v_str("x")), v_str("-..-")), (Some(v_str("y")), v_str("-.--")), (Some(v_str("z")), v_str("--..")), (Some(v_str("0")), v_str("-----")), (Some(v_str("1")), v_str(".----")), (Some(v_str("2")), v_str("..---")), (Some(v_str("3")), v_str("...--")), (Some(v_str("4")), v_str("....-")), (Some(v_str("5")), v_str(".....")), (Some(v_str("6")), v_str("-....")), (Some(v_str("7")), v_str("--...")), (Some(v_str("8")), v_str("---..")), (Some(v_str("9")), v_str("----.")), (Some(v_str(".")), v_str(".-.-.-")), (Some(v_str(",")), v_str("--..--")), (Some(v_str("?")), v_str("..--..")), (Some(v_str("'")), v_str(".----.")), (Some(v_str("!")), v_str("-.-.--")), (Some(v_str("/")), v_str("-..-.")), (Some(v_str("(")), v_str("-.--.")), (Some(v_str(")")), v_str("-.--.-")), (Some(v_str("&")), v_str(".-...")), (Some(v_str(":")), v_str("---...")), (Some(v_str(";")), v_str("-.-.-.")), (Some(v_str("=")), v_str("-...-")), (Some(v_str("+")), v_str(".-.-.")), (Some(v_str("-")), v_str("-....-")), (Some(v_str("_")), v_str("..--.-")), (Some(v_str("\"")), v_str(".-..-.")), (Some(v_str("@")), v_str(".--.-."))]));
    g_set("_evaluator_encoding._EncodingMixin", t347_class);
}
