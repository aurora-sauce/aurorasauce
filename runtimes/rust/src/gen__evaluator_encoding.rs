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
    let t391_class = py_make_class("_EncodingMixin", vec![], vec![("_encoding_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hash_shake128"), v_str("hash_shake256")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_length, v_int(32));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("バイト数")], &Vec::new()));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のバイト数は 1 から 512 までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_algorithm, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hash_shake128")))), move || py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "shake_128"), move || py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "shake_256")));
        signal_return(py_call(&py_attr(&py_call(&cell_load(&v_algorithm, "algorithm"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "hexdigest"), &vec![cell_load(&v_length, "length")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hash_md5"), v_str("hash_sha1"), v_str("hash_sha224"), v_str("hash_sha256"), v_str("hash_sha384"), v_str("hash_sha512"), v_str("hash_sha3_256"), v_str("hash_sha3_512"), v_str("hash_sha3_224"), v_str("hash_sha3_384"), v_str("hash_blake2s"), v_str("hash_blake2b"), v_str("hash_sha512_224"), v_str("hash_sha512_256")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_algorithm, py_subscript(&py_dict_literal(vec![(Some(v_str("hash_md5")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t7_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "md5"), &vec![cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))])));
} })
})), (Some(v_str("hash_sha1")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t8_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha1"), &vec![cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))])));
} })
})), (Some(v_str("hash_sha224")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha224")), (Some(v_str("hash_sha256")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256")), (Some(v_str("hash_sha384")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384")), (Some(v_str("hash_sha512")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512")), (Some(v_str("hash_sha3_256")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_256")), (Some(v_str("hash_sha3_512")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_512")), (Some(v_str("hash_sha3_224")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_224")), (Some(v_str("hash_sha3_384")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_384")), (Some(v_str("hash_blake2s")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2s")), (Some(v_str("hash_blake2b")), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2b")), (Some(v_str("hash_sha512_224")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t9_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new"), &vec![v_str("sha512_224"), cell_load(&v_data, "data")], &Vec::new()));
} })
})), (Some(v_str("hash_sha512_256")), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t10_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t10_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new"), &vec![v_str("sha512_256"), cell_load(&v_data, "data")], &Vec::new()));
} })
}))]), &cell_load(&v_name, "name")));
        signal_return(py_call(&py_attr(&py_call(&cell_load(&v_algorithm, "algorithm"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "hexdigest"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("hmac_md5"), v_str("hmac_sha1"), v_str("hmac_sha224"), v_str("hmac_sha256"), v_str("hmac_sha384"), v_str("hmac_sha512"), v_str("hmac_sha3_256"), v_str("hmac_sha3_512"), v_str("hmac_sha3_224"), v_str("hmac_sha3_384"), v_str("hmac_sha512_224"), v_str("hmac_sha512_256"), v_str("hmac_blake2s"), v_str("hmac_blake2b"), v_str("hmac_matches")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の鍵は空でない文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_key, "key")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の鍵は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
        }
        cell_store(&v_algorithms, py_dict_literal(vec![(Some(v_str("md5")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t11_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t11_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "md5"), &vec![cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))])));
} })
}), v_int(32)])), (Some(v_str("sha1")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t12_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t12_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha1"), &vec![cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))])));
} })
}), v_int(40)])), (Some(v_str("sha224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha224"), v_int(56)])), (Some(v_str("sha256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256"), v_int(64)])), (Some(v_str("sha384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384"), v_int(96)])), (Some(v_str("sha512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512"), v_int(128)])), (Some(v_str("sha3_256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_256"), v_int(64)])), (Some(v_str("sha3_512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_512"), v_int(128)])), (Some(v_str("sha3_224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_224"), v_int(56)])), (Some(v_str("sha3_384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_384"), v_int(96)])), (Some(v_str("sha512_224")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t13_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t13_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new"), &vec![v_str("sha512_224"), cell_load(&v_data, "data")], &Vec::new()));
} })
}), v_int(56)])), (Some(v_str("sha512_256")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t14_bound = py_bind("<lambda>", &["data"], vec![v_bytes(vec![])], &[], vec![], args, kwargs);
let v_data = cell(t14_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new"), &vec![v_str("sha512_256"), cell_load(&v_data, "data")], &Vec::new()));
} })
}), v_int(64)])), (Some(v_str("blake2s")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2s"), v_int(64)])), (Some(v_str("blake2b")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2b"), v_int(128)]))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hmac_matches")))) {
            cell_store(&v_algorithm_name, v_str("sha256"));
            if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(4)))) {
                cell_store(&v_algorithm_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            }
            cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_algorithms, "algorithms"), "get"), &vec![cell_load(&v_algorithm_name, "algorithm_name")], &Vec::new()));
            if py_truthy(&v_bool(py_is(&cell_load(&v_chosen, "chosen"), &v_none()))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"sha512_224\" / \"sha512_256\" / \"blake2s\" / \"blake2b\" のどれかで書いてください"]))], &Vec::new()));
            }
            let t15_unpack = py_unpack(&cell_load(&v_chosen, "chosen"), 2);
            cell_store(&v_digest, t15_unpack[0].clone());
            cell_store(&v_digits, t15_unpack[1].clone());
            cell_store(&v_expected, py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), "strip"), &Vec::new(), &Vec::new()), "lower"), &Vec::new(), &Vec::new()));
            if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_expected, "expected")], &Vec::new()), &cell_load(&v_digits, "digits")))), { let v_expected = v_expected.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_expected = v_expected.clone(); {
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
} }], &Vec::new()) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は ", &py_fstr_value(&cell_load(&v_algorithm_name, "algorithm_name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_digits, "digits"), 0, ""), " 桁の16 進数で書いてください"]))], &Vec::new()));
            }
        } else {
            let t18_unpack = py_unpack(&py_subscript(&cell_load(&v_algorithms, "algorithms"), &py_call(&py_attr(&cell_load(&v_name, "name"), "removeprefix"), &vec![v_str("hmac_")], &Vec::new())), 2);
            cell_store(&v_digest, t18_unpack[0].clone());
            cell_store(&v_digits, t18_unpack[1].clone());
            cell_store(&v_expected, v_none());
        }
        cell_store(&v_actual, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hmac"), "hmac"), "new"), &vec![py_call(&py_attr(&cell_load(&v_key, "key"), "encode"), &vec![v_str("utf-8")], &Vec::new()), py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), cell_load(&v_digest, "digest")], &Vec::new()), "hexdigest"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_expected, "expected"), &v_none()))) {
            signal_return(cell_load(&v_actual, "actual"));
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hmac"), "hmac"), "compare_digest"), &vec![cell_load(&v_actual, "actual"), cell_load(&v_expected, "expected")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("checksum_crc32"), v_str("checksum_adler32"), v_str("checksum_fnv1a_32"), v_str("checksum_fnv1a_64"), v_str("checksum_djb2"), v_str("checksum_fnv1_32"), v_str("checksum_fnv1_64"), v_str("checksum_sdbm"), v_str("checksum_jenkins_32"), v_str("checksum_bkdr"), v_str("checksum_crc32c"), v_str("checksum_elf"), v_str("checksum_ap"), v_str("checksum_js")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_checksum_value"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), py_subscript(&py_dict_literal(vec![(Some(v_str("checksum_crc32")), v_str("crc32")), (Some(v_str("checksum_adler32")), v_str("adler32")), (Some(v_str("checksum_fnv1a_32")), v_str("fnv1a32")), (Some(v_str("checksum_fnv1a_64")), v_str("fnv1a64")), (Some(v_str("checksum_djb2")), v_str("djb2")), (Some(v_str("checksum_fnv1_32")), v_str("fnv132")), (Some(v_str("checksum_fnv1_64")), v_str("fnv164")), (Some(v_str("checksum_sdbm")), v_str("sdbm")), (Some(v_str("checksum_jenkins_32")), v_str("jenkins32")), (Some(v_str("checksum_bkdr")), v_str("bkdr")), (Some(v_str("checksum_crc32c")), v_str("crc32c")), (Some(v_str("checksum_elf")), v_str("elf")), (Some(v_str("checksum_ap")), v_str("ap")), (Some(v_str("checksum_js")), v_str("js"))]), &cell_load(&v_name, "name"))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("checksum_matches")))) {
        cell_store(&v_expected, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("比べる数")], &Vec::new()));
        cell_store(&v_kind, v_str("crc32"));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))) {
            cell_store(&v_kind, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        }
        cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("crc32")), v_int(4294967295)), (Some(v_str("adler32")), v_int(4294967295)), (Some(v_str("fnv1a32")), v_int(4294967295)), (Some(v_str("fnv1a64")), v_int_str("18446744073709551615")), (Some(v_str("djb2")), v_int(4294967295)), (Some(v_str("fnv132")), v_int(4294967295)), (Some(v_str("fnv164")), v_int_str("18446744073709551615")), (Some(v_str("sdbm")), v_int(4294967295)), (Some(v_str("jenkins32")), v_int(4294967295)), (Some(v_str("bkdr")), v_int(4294967295)), (Some(v_str("crc32c")), v_int(4294967295)), (Some(v_str("elf")), v_int(4294967295)), (Some(v_str("ap")), v_int(4294967295)), (Some(v_str("js")), v_int(4294967295))]));
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_limits, "limits"), &cell_load(&v_kind, "kind"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の種類は \"crc32\" / \"adler32\" / \"fnv1a32\" / \"fnv1a64\" / \"djb2\" / \"fnv132\" / \"fnv164\" / \"sdbm\" / \"jenkins32\" / \"bkdr\" / \"crc32c\" / \"elf\" / \"ap\" / \"js\" のどれかで書いてください"]))], &Vec::new()));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の比べる数は 0 から ", &py_fstr_value(&py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_kind, "kind")), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_actual, py_call(&py_attr(&cell_load(&v_self, "self"), "_checksum_value"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), cell_load(&v_kind, "kind")], &Vec::new()));
        signal_return(v_bool(py_eq(&cell_load(&v_actual, "actual"), &cell_load(&v_expected, "expected"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hash_matches")))) {
        cell_store(&v_expected, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_stripped, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_expected, "expected"), "strip"), &Vec::new(), &Vec::new()), "lower"), &Vec::new(), &Vec::new()));
        cell_store(&v_named, py_dict_literal(vec![(Some(v_str("md5")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t23_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t23_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "md5"), &vec![cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))])));
} })
}), v_int(32)])), (Some(v_str("sha1")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t24_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t24_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha1"), &vec![cell_load(&v_data, "data")], &py_kwargs(vec![(Some("usedforsecurity"), v_bool(false))])));
} })
}), v_int(40)])), (Some(v_str("sha224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha224"), v_int(56)])), (Some(v_str("sha256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256"), v_int(64)])), (Some(v_str("sha384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384"), v_int(96)])), (Some(v_str("sha512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512"), v_int(128)])), (Some(v_str("sha3_256")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_256"), v_int(64)])), (Some(v_str("sha3_512")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_512"), v_int(128)])), (Some(v_str("sha3_224")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_224"), v_int(56)])), (Some(v_str("sha3_384")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha3_384"), v_int(96)])), (Some(v_str("blake2s")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2s"), v_int(64)])), (Some(v_str("blake2b")), v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "blake2b"), v_int(128)])), (Some(v_str("sha512_224")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t25_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new"), &vec![v_str("sha512_224"), cell_load(&v_data, "data")], &Vec::new()));
} })
}), v_int(56)])), (Some(v_str("sha512_256")), v_tuple(vec![py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t26_bound = py_bind("<lambda>", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t26_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "new"), &vec![v_str("sha512_256"), cell_load(&v_data, "data")], &Vec::new()));
} })
}), v_int(64)]))]));
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))) {
            cell_store(&v_algorithm_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_named, "named"), "get"), &vec![cell_load(&v_algorithm_name, "algorithm_name")], &Vec::new()));
            if py_truthy(&v_bool(py_is(&cell_load(&v_chosen, "chosen"), &v_none()))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"blake2s\" / \"blake2b\" / \"sha512_224\" / \"sha512_256\" のどれかで書いてください"]))], &Vec::new()));
            }
            let t27_unpack = py_unpack(&cell_load(&v_chosen, "chosen"), 2);
            cell_store(&v_algorithm, t27_unpack[0].clone());
            cell_store(&v_digits, t27_unpack[1].clone());
            if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &cell_load(&v_digits, "digits")))), { let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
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
} }], &Vec::new()) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のハッシュ値は ", &py_fstr_value(&cell_load(&v_algorithm_name, "algorithm_name"), 0, ""), " の ", &py_fstr_value(&cell_load(&v_digits, "digits"), 0, ""), " 桁の16 進数で書いてください"]))], &Vec::new()));
            }
        } else {
            cell_store(&v_algorithms, py_dict_literal(vec![(Some(v_int(64)), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha256")), (Some(v_int(96)), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha384")), (Some(v_int(128)), py_attr(&py_load_global(&g_get("_evaluator_encoding.hashlib"), "hashlib"), "sha512"))]));
            cell_store(&v_algorithm, py_call(&py_attr(&cell_load(&v_algorithms, "algorithms"), "get"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new())], &Vec::new()));
            if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_algorithm, "algorithm"), &v_none())), { let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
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
} }], &Vec::new()) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のハッシュ値は 64・96・128 桁の 16 進数で書いてください"]))], &Vec::new()));
            }
        }
        cell_store(&v_actual, py_call(&py_attr(&py_call(&cell_load(&v_algorithm, "algorithm"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "hexdigest"), &Vec::new(), &Vec::new()));
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.hmac"), "hmac"), "compare_digest"), &vec![cell_load(&v_actual, "actual"), cell_load(&v_stripped, "stripped")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_valid_base64"), v_str("is_valid_hex"), v_str("is_valid_url_encoded"), v_str("is_valid_base64_url"), v_str("is_valid_base32"), v_str("is_valid_base85"), v_str("is_valid_base32_hex"), v_str("is_valid_ascii85"), v_str("is_valid_quoted_printable"), v_str("is_valid_base58"), v_str("is_valid_z85"), v_str("is_valid_base45"), v_str("is_valid_base62"), v_str("is_valid_base32_crockford"), v_str("is_valid_base36"), v_str("is_valid_base91"), v_str("is_valid_uu"), v_str("is_valid_xx"), v_str("is_valid_utf7"), v_str("is_valid_morse")]), &cell_load(&v_name, "name")))) {
        let t33_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_text = v_text.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base64")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_hex")))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base64_url")))) {
                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_url_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base32")))) {
                    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                } else {
                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base85")))) {
                        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                    } else {
                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base32_hex")))) {
                            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                        } else {
                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_ascii85")))) {
                                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_ascii85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                            } else {
                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_quoted_printable")))) {
                                    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_quoted_printable_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                } else {
                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base58")))) {
                                        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base58_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                    } else {
                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_z85")))) {
                                            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_z85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                        } else {
                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base45")))) {
                                                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base45_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                            } else {
                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base62")))) {
                                                    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base62_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                } else {
                                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base32_crockford")))) {
                                                        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_crockford_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                    } else {
                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base36")))) {
                                                            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base36_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                        } else {
                                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_base91")))) {
                                                                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_base91_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                            } else {
                                                                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_uu")))) {
                                                                    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_uu_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                                } else {
                                                                    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_xx")))) {
                                                                        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_xx_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                                    } else {
                                                                        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_utf7")))) {
                                                                            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_utf7_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                                        } else {
                                                                            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_morse")))) {
                                                                                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_morse_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
                                                                            } else {
                                                                                let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_url_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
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
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_algorithm_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            cell_store(&v_digits, py_call(&py_attr(&cell_load(&v_digits_by_algorithm, "digits_by_algorithm"), "get"), &vec![cell_load(&v_algorithm_name, "algorithm_name")], &Vec::new()));
            if py_truthy(&v_bool(py_is(&cell_load(&v_digits, "digits"), &v_none()))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"blake2s\" / \"blake2b\" / \"sha512_224\" / \"sha512_256\" のどれかで書いてください"]))], &Vec::new()));
            }
            cell_store(&v_allowed, py_set_literal(vec![cell_load(&v_digits, "digits")]));
        } else {
            cell_store(&v_allowed, py_call(&py_builtin("set"), &vec![py_call(&py_attr(&cell_load(&v_digits_by_algorithm, "digits_by_algorithm"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
        signal_return(py_and(&v_bool(py_contains(&cell_load(&v_allowed, "allowed"), &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()))), { let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_stripped = v_stripped.clone(); {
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
} }], &Vec::new()) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ascii85_to_hex"), v_str("hex_to_ascii85"), v_str("quoted_printable_to_hex"), v_str("hex_to_quoted_printable")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ascii85_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_ascii85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_ascii85")))) {
                cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quoted_printable_to_hex")))) {
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_quoted_printable_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
                } else {
                    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_quoted_printable_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base58_to_hex"), v_str("hex_to_base58"), v_str("z85_to_hex"), v_str("hex_to_z85")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base58_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base58_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base58")))) {
                cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base58_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("z85_to_hex")))) {
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_z85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
                } else {
                    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_z85_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base45_to_hex"), v_str("hex_to_base45"), v_str("base62_to_hex"), v_str("hex_to_base62")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base45_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base45_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base45")))) {
                cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base45_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base62_to_hex")))) {
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base62_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
                } else {
                    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base62_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base91_to_hex"), v_str("hex_to_base91")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base91_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base91_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base91_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base91")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base91_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base91")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base91_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_uu")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_uu_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_uu")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_uu_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("xx_to_hex"), v_str("hex_to_xx")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("xx_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_xx_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_xx_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_xx")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_xx_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_xx")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_xx_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_utf7")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-7")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_utf7")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_utf7_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("uu_to_hex"), v_str("hex_to_uu")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("uu_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_uu_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_uu_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("encode_caesar"), v_str("decode_caesar")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_shift, py_bin_op("%", &py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()), &v_int(26)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_caesar")))) {
            cell_store(&v_shift, py_unary("-", &cell_load(&v_shift, "shift")));
        }
        cell_store(&v_result, py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); let v_shift = v_shift.clone(); {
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
                    *it1.borrow_mut() = Some(py_iterate(&v_tuple(vec![py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_char, "char"), "isupper"), &Vec::new(), &Vec::new())), move || v_int(65), move || v_int(97))])));
                }
                let t43_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t43_item) = t43_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_base, t43_item);
                return Some(py_cond(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_char, "char"), "isascii"), &Vec::new(), &Vec::new()), { let v_char = v_char.clone(); move || py_call(&py_attr(&cell_load(&v_char, "char"), "isalpha"), &Vec::new(), &Vec::new()) })), { let v_base = v_base.clone(); let v_char = v_char.clone(); let v_shift = v_shift.clone(); move || py_call(&py_builtin("chr"), &vec![py_bin_op("+", &cell_load(&v_base, "base"), &py_bin_op("%", &py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &cell_load(&v_base, "base")), &cell_load(&v_shift, "shift")), &v_int(26)))], &Vec::new()) }, { let v_char = v_char.clone(); move || cell_load(&v_char, "char") }));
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
} }], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("encode_atbash"), v_str("decode_atbash")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_text = v_text.clone(); {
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
                    *it1.borrow_mut() = Some(py_iterate(&v_tuple(vec![py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_char, "char"), "isupper"), &Vec::new(), &Vec::new())), move || v_int(65), move || v_int(97))])));
                }
                let t48_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t48_item) = t48_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_base, t48_item);
                return Some(py_cond(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_char, "char"), "isascii"), &Vec::new(), &Vec::new()), { let v_char = v_char.clone(); move || py_call(&py_attr(&cell_load(&v_char, "char"), "isalpha"), &Vec::new(), &Vec::new()) })), { let v_base = v_base.clone(); let v_char = v_char.clone(); move || py_call(&py_builtin("chr"), &vec![py_bin_op("-", &py_bin_op("+", &cell_load(&v_base, "base"), &v_int(25)), &py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &cell_load(&v_base, "base")))], &Vec::new()) }, { let v_char = v_char.clone(); move || cell_load(&v_char, "char") }));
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
} }], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_morse")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_morse_encode"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_morse")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_morse_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("checksum_luhn")))) {
        cell_store(&v_digits, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "replace"), &vec![v_str(" "), v_str("")], &Vec::new()), "replace"), &vec![v_str("-"), v_str("")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_digits, "digits")], &Vec::new()), &v_int(2))), { let v_digits = v_digits.clone(); move || py_or(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_digits, "digits"), "isascii"), &Vec::new(), &Vec::new()))), { let v_digits = v_digits.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_digits, "digits"), "isdigit"), &Vec::new(), &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は数字を 2 つ以上並べた形で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_total, v_int(0));
        let t49_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_digits, "digits")], &Vec::new())], &Vec::new()));
        loop {
            let Some(t51_item) = py_iter_next(&t49_iter) else { break; };
            let t52_unpack = py_unpack(&t51_item, 2);
            cell_store(&v_index, t52_unpack[0].clone());
            cell_store(&v_char, t52_unpack[1].clone());
            let t53_code = py_run_loop_body({ let v_value = v_value.clone(); let v_char = v_char.clone(); let v_index = v_index.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_value, py_call(&py_builtin("int"), &vec![cell_load(&v_char, "char")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_index, "index"), &v_int(2)), &v_int(1)))) {
        cell_store(&v_value, py_aug_assign("*", &cell_load(&v_value, "value"), &v_int(2)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(9)))) {
            cell_store(&v_value, py_aug_assign("-", &cell_load(&v_value, "value"), &v_int(9)));
        }
    }
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_value, "value")));
} });
            if t53_code == 1 { break; }
        }
        signal_return(v_bool(py_eq(&py_bin_op("%", &cell_load(&v_total, "total"), &v_int(10)), &v_int(0))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base45")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base45_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base45")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base45_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base62")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base62_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base62")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base62_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base32_crockford_to_hex"), v_str("hex_to_base32_crockford"), v_str("base36_to_hex"), v_str("hex_to_base36")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base32_crockford_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_crockford_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base32_crockford")))) {
                cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_crockford_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base36_to_hex")))) {
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base36_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
                } else {
                    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base36_encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base32_crockford")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_crockford_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base32_crockford")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_crockford_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base36")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base36_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base36")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base36_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base58")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_base58_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base58")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base58_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_z85")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_z85_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_z85")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_z85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_punycode")))) {
        let t55_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("punycode")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
} }));
        match t55_result {
            Ok(()) => {}
            Err(t56_exc) => {
                let t56_exc = match t56_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t57_matched = false;
                if !t57_matched && py_exc_matches(&t56_exc, &py_builtin("UnicodeError")) {
                    t57_matched = true;
                    py_current_exc_push(t56_exc.clone());
                    let t58_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode に変換できません"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t58_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t57_matched {
                    py_raise_value(t56_exc);
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_punycode")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_punycode_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_punycode")))) {
        let t60_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_text = v_text.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_punycode_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
} }));
        match t60_result {
            Ok(()) => {}
            Err(t61_exc) => {
                let t61_exc = match t61_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t62_matched = false;
                if !t62_matched && py_exc_matches(&t61_exc, &py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError")) {
                    t62_matched = true;
                    py_current_exc_push(t61_exc.clone());
                    let t63_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t63_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t62_matched {
                    py_raise_value(t61_exc);
                }
            }
        }
        signal_return(v_bool(true));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_ascii85")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_ascii85")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_ascii85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base32_hex_to_hex"), v_str("hex_to_base32_hex"), v_str("base85_to_hex"), v_str("hex_to_base85")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base32_hex_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base32_hex")))) {
                cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexencode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base85_to_hex")))) {
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
                } else {
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_quoted_printable")))) {
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_quoted_printable_encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_quoted_printable")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_quoted_printable_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base85")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base85")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base85_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base32_hex")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexencode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base32_hex")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base32_to_hex"), v_str("hex_to_base32")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base32_to_hex")))) {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        } else {
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base32")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base32")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base32_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("base64_to_base64_url"), v_str("base64_url_to_base64"), v_str("hex_to_base64_url"), v_str("base64_url_to_hex")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base64_to_base64_url")))) {
            cell_store(&v_data, py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64encode"), &vec![cell_load(&v_data, "data")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), "rstrip"), &vec![v_str("=")], &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base64_url_to_base64")))) {
                cell_store(&v_data, py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_url_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
                cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64encode"), &vec![cell_load(&v_data, "data")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base64_url")))) {
                    cell_store(&v_data, py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64encode"), &vec![cell_load(&v_data, "data")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), "rstrip"), &vec![v_str("=")], &Vec::new()));
                } else {
                    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_url_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_url_plus")))) {
        cell_store(&v_result, py_call(&py_load_global(&g_get("_evaluator_encoding.quote_plus"), "quote_plus"), &vec![cell_load(&v_text, "text")], &py_kwargs(vec![(Some("safe"), v_str(""))])));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_url_plus")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_url_bytes"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "replace"), &vec![v_str("+"), v_str(" ")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base64_url")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), "rstrip"), &vec![v_str("=")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base64_url")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_url_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("base64_to_hex")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hex_to_base64")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64encode"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_html")))) {
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.html"), "html"), "escape"), &vec![cell_load(&v_text, "text")], &py_kwargs(vec![(Some("quote"), v_bool(true))])));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_html")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.html"), "html"), "unescape"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_base64")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64encode"), &vec![py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_base64")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_base64_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_hex")))) {
        cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("utf-8")], &Vec::new()), "hex"), &Vec::new(), &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decode_hex")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_hex_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("encode_url")))) {
        cell_store(&v_pieces, v_list(vec![]));
        let t64_iter = py_iterate(&cell_load(&v_text, "text"));
        loop {
            let Some(t66_item) = py_iter_next(&t64_iter) else { break; };
            cell_store(&v_char, t66_item);
            let t67_code = py_run_loop_body({ let v_char = v_char.clone(); let v_pieces = v_pieces.clone(); move || {
    if py_truthy(&v_bool(py_contains(&py_load_global(&g_get("_evaluator_encoding._URL_SAFE"), "_URL_SAFE"), &cell_load(&v_char, "char")))) {
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "extend"), &vec![{ let v_char = v_char.clone(); {
    let v_byte = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_char, "char"), "encode"), &vec![v_str("utf-8")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t68_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_byte = v_byte.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t68_pull = t68_pull.clone(); let v_char = v_char.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t69_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t69_item) = t69_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_byte, t69_item);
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
} }], &Vec::new());
    }
} });
            if t67_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_check_encoding_result"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_decode_bytes"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_url_bytes"), &vec![cell_load(&v_text, "text"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()));
} })
})), ("_check_encoding_result", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t70_bound = py_bind("_check_encoding_result", &["result", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_result = cell(t70_bound[0].clone());
let v_name = cell(t70_bound[1].clone());
let v_line = cell(t70_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._ENCODING_LIMIT"), "_ENCODING_LIMIT"), 0, ""), " 文字までです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_decode_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t71_bound = py_bind("_decode_bytes", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t71_bound[0].clone());
let v_name = cell(t71_bound[1].clone());
let v_line = cell(t71_bound[2].clone());
py_run_func({ let v_data = v_data.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    let t73_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_data, "data"), "decode"), &vec![v_str("utf-8")], &Vec::new()));
} }));
    match t73_result {
        Ok(()) => {}
        Err(t74_exc) => {
            let t74_exc = match t74_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t75_matched = false;
            if !t75_matched && py_exc_matches(&t74_exc, &py_builtin("UnicodeDecodeError")) {
                t75_matched = true;
                py_current_exc_push(t74_exc.clone());
                let t76_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の中身は文字列（UTF-8）として読めません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t76_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t75_matched {
                py_raise_value(t74_exc);
            }
        }
    }
} })
})), ("_checksum_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t77_bound = py_bind("_checksum_value", &["data", "kind"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t77_bound[0].clone());
let v_kind = cell(t77_bound[1].clone());
let v__ = cell(v_unbound());
let v_byte = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_mask = cell(v_unbound());
let v_prime = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_byte = v_byte.clone(); let v_data = v_data.clone(); let v_high = v_high.clone(); let v_index = v_index.clone(); let v_kind = v_kind.clone(); let v_mask = v_mask.clone(); let v_prime = v_prime.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("crc32")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.zlib"), "zlib"), "crc32"), &vec![cell_load(&v_data, "data")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("adler32")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.zlib"), "zlib"), "adler32"), &vec![cell_load(&v_data, "data")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("djb2")))) {
        cell_store(&v_value, v_int(5381));
        let t78_iter = py_iterate(&cell_load(&v_data, "data"));
        loop {
            let Some(t80_item) = py_iter_next(&t78_iter) else { break; };
            cell_store(&v_byte, t80_item);
            let t81_code = py_run_loop_body({ let v_value = v_value.clone(); let v_byte = v_byte.clone(); move || {
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(33)), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
} });
            if t81_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("sdbm")))) {
        cell_store(&v_value, v_int(0));
        let t82_iter = py_iterate(&cell_load(&v_data, "data"));
        loop {
            let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
            cell_store(&v_byte, t84_item);
            let t85_code = py_run_loop_body({ let v_value = v_value.clone(); let v_byte = v_byte.clone(); move || {
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_byte, "byte"), &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(65599))), &v_int(4294967295)));
} });
            if t85_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("jenkins32")))) {
        cell_store(&v_value, v_int(0));
        let t86_iter = py_iterate(&cell_load(&v_data, "data"));
        loop {
            let Some(t88_item) = py_iter_next(&t86_iter) else { break; };
            cell_store(&v_byte, t88_item);
            let t89_code = py_run_loop_body({ let v_value = v_value.clone(); let v_byte = v_byte.clone(); move || {
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(10))), &v_int(4294967295)));
    cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(6))));
} });
            if t89_code == 1 { break; }
        }
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(3))), &v_int(4294967295)));
        cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(11))));
        cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &cell_load(&v_value, "value"), &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(15))), &v_int(4294967295)));
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("bkdr")))) {
        cell_store(&v_value, v_int(0));
        let t90_iter = py_iterate(&cell_load(&v_data, "data"));
        loop {
            let Some(t92_item) = py_iter_next(&t90_iter) else { break; };
            cell_store(&v_byte, t92_item);
            let t93_code = py_run_loop_body({ let v_value = v_value.clone(); let v_byte = v_byte.clone(); move || {
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(131)), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
} });
            if t93_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("crc32c")))) {
        cell_store(&v_value, v_int(4294967295));
        let t94_iter = py_iterate(&cell_load(&v_data, "data"));
        loop {
            let Some(t96_item) = py_iter_next(&t94_iter) else { break; };
            cell_store(&v_byte, t96_item);
            let t97_code = py_run_loop_body({ let v_value = v_value.clone(); let v_byte = v_byte.clone(); let v__ = v__.clone(); move || {
    cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &cell_load(&v_byte, "byte")));
    let t98_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(8)], &Vec::new()));
    loop {
        let Some(t100_item) = py_iter_next(&t98_iter) else { break; };
        cell_store(&v__, t100_item);
        let t101_code = py_run_loop_body({ let v_value = v_value.clone(); move || {
    if py_truthy(&py_bin_op("&", &cell_load(&v_value, "value"), &v_int(1))) {
        cell_store(&v_value, py_bin_op("^", &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(1)), &v_int(2197175160)));
    } else {
        cell_store(&v_value, py_aug_assign(">>", &cell_load(&v_value, "value"), &v_int(1)));
    }
} });
        if t101_code == 1 { break; }
    }
} });
            if t97_code == 1 { break; }
        }
        signal_return(py_bin_op("^", &cell_load(&v_value, "value"), &v_int(4294967295)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("elf")))) {
        cell_store(&v_value, v_int(0));
        let t102_iter = py_iterate(&cell_load(&v_data, "data"));
        loop {
            let Some(t104_item) = py_iter_next(&t102_iter) else { break; };
            cell_store(&v_byte, t104_item);
            let t105_code = py_run_loop_body({ let v_value = v_value.clone(); let v_byte = v_byte.clone(); let v_high = v_high.clone(); move || {
    cell_store(&v_value, py_bin_op("&", &py_bin_op("+", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(4)), &cell_load(&v_byte, "byte")), &v_int(4294967295)));
    cell_store(&v_high, py_bin_op("&", &cell_load(&v_value, "value"), &v_int(4026531840)));
    if py_truthy(&cell_load(&v_high, "high")) {
        cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_high, "high"), &v_int(24))));
    }
    cell_store(&v_value, py_aug_assign("&", &cell_load(&v_value, "value"), &py_bin_op("&", &py_unary("~", &cell_load(&v_high, "high")), &v_int(4294967295))));
} });
            if t105_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("ap")))) {
        cell_store(&v_value, v_int(2863311530));
        let t106_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_data, "data")], &Vec::new()));
        loop {
            let Some(t108_item) = py_iter_next(&t106_iter) else { break; };
            let t109_unpack = py_unpack(&t108_item, 2);
            cell_store(&v_index, t109_unpack[0].clone());
            cell_store(&v_byte, t109_unpack[1].clone());
            let t110_code = py_run_loop_body({ let v_index = v_index.clone(); let v_value = v_value.clone(); let v_byte = v_byte.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_index, "index"), &v_int(2)), &v_int(0)))) {
        cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op("&", &py_bin_op("^", &py_bin_op("^", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(7)), &cell_load(&v_byte, "byte")), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(3))), &v_int(4294967295))));
    } else {
        cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op("&", &py_unary("~", &py_bin_op("^", &py_bin_op("+", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(11)), &cell_load(&v_byte, "byte")), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(5)))), &v_int(4294967295))));
    }
    cell_store(&v_value, py_aug_assign("&", &cell_load(&v_value, "value"), &v_int(4294967295)));
} });
            if t110_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("js")))) {
        cell_store(&v_value, v_int(1315423911));
        let t111_iter = py_iterate(&cell_load(&v_data, "data"));
        loop {
            let Some(t113_item) = py_iter_next(&t111_iter) else { break; };
            cell_store(&v_byte, t113_item);
            let t114_code = py_run_loop_body({ let v_value = v_value.clone(); let v_byte = v_byte.clone(); move || {
    cell_store(&v_value, py_aug_assign("^", &cell_load(&v_value, "value"), &py_bin_op("&", &py_bin_op("+", &py_bin_op("+", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(5)), &cell_load(&v_byte, "byte")), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(2))), &v_int(4294967295))));
    cell_store(&v_value, py_aug_assign("&", &cell_load(&v_value, "value"), &v_int(4294967295)));
} });
            if t114_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fnv1a32"), v_str("fnv132")]), &cell_load(&v_kind, "kind")))) {
        let t115_unpack = py_unpack(&v_tuple(vec![v_int(2166136261), v_int(16777619), v_int(4294967295)]), 3);
        cell_store(&v_value, t115_unpack[0].clone());
        cell_store(&v_prime, t115_unpack[1].clone());
        cell_store(&v_mask, t115_unpack[2].clone());
    } else {
        cell_store(&v_value, v_int_str("14695981039346656037"));
        cell_store(&v_prime, v_int(1099511628211));
        cell_store(&v_mask, v_int_str("18446744073709551615"));
    }
    let t116_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t118_item) = py_iter_next(&t116_iter) else { break; };
        cell_store(&v_byte, t118_item);
        let t119_code = py_run_loop_body({ let v_kind = v_kind.clone(); let v_value = v_value.clone(); let v_byte = v_byte.clone(); let v_prime = v_prime.clone(); let v_mask = v_mask.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_kind, "kind"), "startswith"), &vec![v_str("fnv1a")], &Vec::new())) {
        cell_store(&v_value, py_bin_op("&", &py_bin_op("*", &py_bin_op("^", &cell_load(&v_value, "value"), &cell_load(&v_byte, "byte")), &cell_load(&v_prime, "prime")), &cell_load(&v_mask, "mask")));
    } else {
        cell_store(&v_value, py_bin_op("^", &py_bin_op("&", &py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_prime, "prime")), &cell_load(&v_mask, "mask")), &cell_load(&v_byte, "byte")));
    }
} });
        if t119_code == 1 { break; }
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_base91_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t120_bound = py_bind("_base91_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t120_bound[0].clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_byte = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_bits = v_bits.clone(); let v_buffer = v_buffer.clone(); let v_byte = v_byte.clone(); let v_data = v_data.clone(); let v_pieces = v_pieces.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_pieces, v_list(vec![]));
    cell_store(&v_buffer, v_int(0));
    cell_store(&v_bits, v_int(0));
    let t121_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
        cell_store(&v_byte, t123_item);
        let t124_code = py_run_loop_body({ let v_buffer = v_buffer.clone(); let v_byte = v_byte.clone(); let v_bits = v_bits.clone(); let v_value = v_value.clone(); let v_pieces = v_pieces.clone(); move || {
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
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("%", &cell_load(&v_value, "value"), &v_int(91)))], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("//", &cell_load(&v_value, "value"), &v_int(91)))], &Vec::new());
    }
} });
        if t124_code == 1 { break; }
    }
    if py_truthy(&cell_load(&v_bits, "bits")) {
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("%", &cell_load(&v_buffer, "buffer"), &v_int(91)))], &Vec::new());
        if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_bits, "bits"), &v_int(7))), { let v_buffer = v_buffer.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_buffer, "buffer"), &v_int(90))) })) {
            let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), &py_bin_op("//", &cell_load(&v_buffer, "buffer"), &v_int(91)))], &Vec::new());
        }
    }
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new()));
} })
})), ("_base91_bytes", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t125_bound = py_bind("_base91_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t125_bound[0].clone());
let v_name = cell(t125_bound[1].clone());
let v_line = cell(t125_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_pending = cell(v_unbound());
let v_result = cell(v_unbound());
let v_stripped = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_bits = v_bits.clone(); let v_buffer = v_buffer.clone(); let v_char = v_char.clone(); let v_cls = v_cls.clone(); let v_data = v_data.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pending = v_pending.clone(); let v_result = v_result.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t126_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t126_pull = t126_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t127_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t127_item) = t127_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t127_item);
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase91 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    cell_store(&v_buffer, v_int(0));
    cell_store(&v_bits, v_int(0));
    cell_store(&v_pending, py_unary("-", &v_int(1)));
    let t128_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
    loop {
        let Some(t130_item) = py_iter_next(&t128_iter) else { break; };
        cell_store(&v_char, t130_item);
        let t131_code = py_run_loop_body({ let v_value = v_value.clone(); let v_char = v_char.clone(); let v_pending = v_pending.clone(); let v_buffer = v_buffer.clone(); let v_bits = v_bits.clone(); let v_data = v_data.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._BASE91_ALPHABET"), "_BASE91_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_pending, "pending"), &v_int(0)))) {
        cell_store(&v_pending, cell_load(&v_value, "value"));
        signal_continue();
    }
    cell_store(&v_value, py_bin_op("+", &cell_load(&v_pending, "pending"), &py_bin_op("*", &cell_load(&v_value, "value"), &v_int(91))));
    cell_store(&v_buffer, py_aug_assign("|", &cell_load(&v_buffer, "buffer"), &py_bin_op("<<", &cell_load(&v_value, "value"), &cell_load(&v_bits, "bits"))));
    cell_store(&v_bits, py_aug_assign("+", &cell_load(&v_bits, "bits"), &py_cond(py_truthy(&v_bool(py_compare_op(">", &py_bin_op("&", &cell_load(&v_value, "value"), &v_int(8191)), &v_int(88)))), move || v_int(13), move || v_int(14))));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_bits, "bits"), &v_int(8)))) {
        let t133_code = py_run_loop_body({ let v_data = v_data.clone(); let v_buffer = v_buffer.clone(); let v_bits = v_bits.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "append"), &vec![py_bin_op("&", &cell_load(&v_buffer, "buffer"), &v_int(255))], &Vec::new());
    cell_store(&v_buffer, py_aug_assign(">>", &cell_load(&v_buffer, "buffer"), &v_int(8)));
    cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(8)));
} });
        if t133_code == 1 { break; }
    }
    cell_store(&v_pending, py_unary("-", &v_int(1)));
} });
        if t131_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_pending, "pending"), &v_int(0)))) {
        let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "append"), &vec![py_bin_op("&", &py_bin_op("|", &cell_load(&v_buffer, "buffer"), &py_bin_op("<<", &cell_load(&v_pending, "pending"), &cell_load(&v_bits, "bits"))), &v_int(255))], &Vec::new());
    }
    cell_store(&v_result, py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_cls, "cls"), "_base91_encode"), &vec![cell_load(&v_result, "result")], &Vec::new()), &cell_load(&v_stripped, "stripped"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase91 の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_morse_encode", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t134_bound = py_bind("_morse_encode", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t134_bound[0].clone());
let v_name = cell(t134_bound[1].clone());
let v_line = cell(t134_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_code = cell(v_unbound());
let v_codes = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_word = cell(v_unbound());
let v_words = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_cls = v_cls.clone(); let v_code = v_code.clone(); let v_codes = v_codes.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pieces = v_pieces.clone(); let v_text = v_text.clone(); let v_word = v_word.clone(); let v_words = v_words.clone(); move || {
    cell_store(&v_words, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "lower"), &Vec::new(), &Vec::new()), "split"), &Vec::new(), &Vec::new()));
    cell_store(&v_pieces, v_list(vec![]));
    let t135_iter = py_iterate(&cell_load(&v_words, "words"));
    loop {
        let Some(t137_item) = py_iter_next(&t135_iter) else { break; };
        cell_store(&v_word, t137_item);
        let t138_code = py_run_loop_body({ let v_codes = v_codes.clone(); let v_char = v_char.clone(); let v_word = v_word.clone(); let v_code = v_code.clone(); let v_cls = v_cls.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pieces = v_pieces.clone(); move || {
    cell_store(&v_codes, v_list(vec![]));
    let t139_iter = py_iterate(&cell_load(&v_word, "word"));
    loop {
        let Some(t141_item) = py_iter_next(&t139_iter) else { break; };
        cell_store(&v_char, t141_item);
        let t142_code = py_run_loop_body({ let v_code = v_code.clone(); let v_cls = v_cls.clone(); let v_char = v_char.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_codes = v_codes.clone(); move || {
    cell_store(&v_code, py_call(&py_attr(&py_attr(&cell_load(&v_cls, "cls"), "_MORSE_CODES"), "get"), &vec![cell_load(&v_char, "char")], &Vec::new()));
    if py_truthy(&v_bool(py_is(&cell_load(&v_code, "code"), &v_none()))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列にはモールス信号にできない文字が含まれています"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_codes, "codes"), "append"), &vec![cell_load(&v_code, "code")], &Vec::new());
} });
        if t142_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_call(&py_attr(&v_str(" "), "join"), &vec![cell_load(&v_codes, "codes")], &Vec::new())], &Vec::new());
} });
        if t138_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&v_str(" / "), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new()));
} })
})), ("_morse_text", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t143_bound = py_bind("_morse_text", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t143_bound[0].clone());
let v_name = cell(t143_bound[1].clone());
let v_line = cell(t143_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_char = cell(v_unbound());
let v_chars = cell(v_unbound());
let v_code = cell(v_unbound());
let v_result = cell(v_unbound());
let v_reverse = cell(v_unbound());
let v_word = cell(v_unbound());
let v_words = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_chars = v_chars.clone(); let v_cls = v_cls.clone(); let v_code = v_code.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_reverse = v_reverse.clone(); let v_text = v_text.clone(); let v_word = v_word.clone(); let v_words = v_words.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_text, "text")))) {
        signal_return(v_str(""));
    }
    cell_store(&v_reverse, { let v_cls = v_cls.clone(); {
    let v_char = cell(v_unbound());
    let v_code = cell(v_unbound());
    let result = v_dict();
    let t144_iter = py_iterate(&py_call(&py_attr(&py_attr(&cell_load(&v_cls, "cls"), "_MORSE_CODES"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t145_item) = py_iter_next(&t144_iter) else { break; };
        let t146_unpack = py_unpack(&t145_item, 2);
        cell_store(&v_char, t146_unpack[0].clone());
        cell_store(&v_code, t146_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_code, "code"), &cell_load(&v_char, "char"));
    }
    result
} });
    cell_store(&v_words, v_list(vec![]));
    let t147_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_text, "text"), "split"), &vec![v_str(" / ")], &Vec::new()));
    loop {
        let Some(t149_item) = py_iter_next(&t147_iter) else { break; };
        cell_store(&v_word, t149_item);
        let t150_code = py_run_loop_body({ let v_chars = v_chars.clone(); let v_code = v_code.clone(); let v_word = v_word.clone(); let v_char = v_char.clone(); let v_reverse = v_reverse.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_words = v_words.clone(); move || {
    cell_store(&v_chars, v_list(vec![]));
    let t151_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_word, "word"), "split"), &vec![v_str(" ")], &Vec::new()));
    loop {
        let Some(t153_item) = py_iter_next(&t151_iter) else { break; };
        cell_store(&v_code, t153_item);
        let t154_code = py_run_loop_body({ let v_char = v_char.clone(); let v_reverse = v_reverse.clone(); let v_code = v_code.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_chars = v_chars.clone(); move || {
    cell_store(&v_char, py_call(&py_attr(&cell_load(&v_reverse, "reverse"), "get"), &vec![cell_load(&v_code, "code")], &Vec::new()));
    if py_truthy(&v_bool(py_is(&cell_load(&v_char, "char"), &v_none()))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はモールス信号の形ではありません"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_chars, "chars"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
} });
        if t154_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_words, "words"), "append"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_chars, "chars")], &Vec::new())], &Vec::new());
} });
        if t150_code == 1 { break; }
    }
    cell_store(&v_result, py_call(&py_attr(&v_str(" "), "join"), &vec![cell_load(&v_words, "words")], &Vec::new()));
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_cls, "cls"), "_morse_encode"), &vec![cell_load(&v_result, "result"), cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new()), &cell_load(&v_text, "text"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はモールス信号の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_uu_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t155_bound = py_bind("_uu_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t155_bound[0].clone());
let v_chunk = cell(v_unbound());
let v_group = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_padded = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_start = cell(v_unbound());
let v_values = cell(v_unbound());
py_run_func({ let v_chunk = v_chunk.clone(); let v_data = v_data.clone(); let v_group = v_group.clone(); let v_index = v_index.clone(); let v_lines = v_lines.clone(); let v_padded = v_padded.clone(); let v_pieces = v_pieces.clone(); let v_start = v_start.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_lines, v_list(vec![]));
    let t156_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), v_int(45)], &Vec::new()));
    loop {
        let Some(t158_item) = py_iter_next(&t156_iter) else { break; };
        cell_store(&v_start, t158_item);
        let t159_code = py_run_loop_body({ let v_chunk = v_chunk.clone(); let v_data = v_data.clone(); let v_start = v_start.clone(); let v_pieces = v_pieces.clone(); let v_index = v_index.clone(); let v_group = v_group.clone(); let v_padded = v_padded.clone(); let v_values = v_values.clone(); let v_lines = v_lines.clone(); move || {
    cell_store(&v_chunk, py_subscript(&cell_load(&v_data, "data"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(45)), step: v_none() }))));
    cell_store(&v_pieces, v_list(vec![py_call(&py_builtin("chr"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new()), &v_int(32))], &Vec::new())]));
    let t160_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new()), v_int(3)], &Vec::new()));
    loop {
        let Some(t162_item) = py_iter_next(&t160_iter) else { break; };
        cell_store(&v_index, t162_item);
        let t163_code = py_run_loop_body({ let v_group = v_group.clone(); let v_chunk = v_chunk.clone(); let v_index = v_index.clone(); let v_padded = v_padded.clone(); let v_values = v_values.clone(); let v_pieces = v_pieces.clone(); move || {
    cell_store(&v_group, py_subscript(&cell_load(&v_chunk, "chunk"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)), step: v_none() }))));
    cell_store(&v_padded, py_bin_op("+", &cell_load(&v_group, "group"), &py_bin_op("*", &v_bytes(vec![0]), &py_bin_op("-", &v_int(3), &py_call(&py_builtin("len"), &vec![cell_load(&v_group, "group")], &Vec::new())))));
    cell_store(&v_values, v_tuple(vec![py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(2)), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(3)), &v_int(4)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(15)), &v_int(2)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(6))), py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(63))]));
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "extend"), &vec![{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t164_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t164_pull = t164_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t165_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t165_item) = t165_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t165_item);
                return Some(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))), move || v_str("`"), { let v_value = v_value.clone(); move || py_call(&py_builtin("chr"), &vec![py_bin_op("+", &cell_load(&v_value, "value"), &v_int(32))], &Vec::new()) }));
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
} }], &Vec::new());
} });
        if t163_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new())], &Vec::new());
} });
        if t159_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_lines, "lines")], &Vec::new()));
} })
})), ("_uu_bytes", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t166_bound = py_bind("_uu_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t166_bound[0].clone());
let v_name = cell(t166_bound[1].clone());
let v_line = cell(t166_bound[2].clone());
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
py_run_func({ let v_body = v_body.clone(); let v_cls = v_cls.clone(); let v_data = v_data.clone(); let v_decoded = v_decoded.clone(); let v_encoded = v_encoded.clone(); let v_first = v_first.clone(); let v_fourth = v_fourth.clone(); let v_index = v_index.clone(); let v_length = v_length.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_row = v_row.clone(); let v_second = v_second.clone(); let v_text = v_text.clone(); let v_third = v_third.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_body, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "endswith"), &vec![v_str("\n")], &Vec::new())), { let v_text = v_text.clone(); move || py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_body, "body")))) {
        if py_truthy(&cell_load(&v_text, "text")) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))], &Vec::new()));
        }
        signal_return(v_bytes(vec![]));
    }
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    let t167_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_body, "body"), "split"), &vec![v_str("\n")], &Vec::new()));
    loop {
        let Some(t169_item) = py_iter_next(&t167_iter) else { break; };
        cell_store(&v_row, t169_item);
        let t170_code = py_run_loop_body({ let v_row = v_row.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_length = v_length.clone(); let v_encoded = v_encoded.clone(); let v_values = v_values.clone(); let v_decoded = v_decoded.clone(); let v_index = v_index.clone(); let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); let v_fourth = v_fourth.clone(); let v_data = v_data.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_row, "row"))), { let v_row = v_row.clone(); move || v_bool(!py_truthy(&{
    let t171_cmp = v_int(33);
    let mut t172_cmp_result = true;
    let t173_cmp = if t172_cmp_result { py_call(&py_builtin("ord"), &vec![py_subscript(&cell_load(&v_row, "row"), &v_int(0))], &Vec::new()) } else { v_none() };
    if t172_cmp_result && !py_compare_op("<=", &t171_cmp, &t173_cmp) { t172_cmp_result = false; }
    let t174_cmp = if t172_cmp_result { v_int(77) } else { v_none() };
    if t172_cmp_result && !py_compare_op("<=", &t173_cmp, &t174_cmp) { t172_cmp_result = false; }
    v_bool(t172_cmp_result)
})) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_length, py_bin_op("-", &py_call(&py_builtin("ord"), &vec![py_subscript(&cell_load(&v_row, "row"), &v_int(0))], &Vec::new()), &v_int(32)));
    cell_store(&v_encoded, py_subscript(&cell_load(&v_row, "row"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_encoded, "encoded")], &Vec::new()), &py_bin_op("*", &py_bin_op("//", &py_bin_op("+", &cell_load(&v_length, "length"), &v_int(2)), &v_int(3)), &v_int(4))))), { let v_encoded = v_encoded.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_encoded, "encoded")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t175_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t175_pull = t175_pull.clone(); let v_encoded = v_encoded.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t176_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t176_item) = t176_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t176_item);
                return Some(v_bool(!py_truthy(&{
    let t177_cmp = v_int(32);
    let mut t178_cmp_result = true;
    let t179_cmp = if t178_cmp_result { py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()) } else { v_none() };
    if t178_cmp_result && !py_compare_op("<=", &t177_cmp, &t179_cmp) { t178_cmp_result = false; }
    let t180_cmp = if t178_cmp_result { v_int(96) } else { v_none() };
    if t178_cmp_result && !py_compare_op("<=", &t179_cmp, &t180_cmp) { t178_cmp_result = false; }
    v_bool(t178_cmp_result)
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_values, { let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t181_iter = py_iterate(&cell_load(&v_encoded, "encoded"));
    loop {
        let Some(t182_item) = py_iter_next(&t181_iter) else { break; };
        cell_store(&v_char, t182_item);
        items.push(py_cond(py_truthy(&v_bool(py_contains(&v_str(" `"), &cell_load(&v_char, "char")))), move || v_int(0), { let v_char = v_char.clone(); move || py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(32)) }));
    }
    v_list(items)
} });
    cell_store(&v_decoded, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    let t183_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), v_int(4)], &Vec::new()));
    loop {
        let Some(t185_item) = py_iter_next(&t183_iter) else { break; };
        cell_store(&v_index, t185_item);
        let t186_code = py_run_loop_body({ let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); let v_fourth = v_fourth.clone(); let v_values = v_values.clone(); let v_index = v_index.clone(); let v_decoded = v_decoded.clone(); move || {
    let t187_unpack = py_unpack(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(4)), step: v_none() }))), 4);
    cell_store(&v_first, t187_unpack[0].clone());
    cell_store(&v_second, t187_unpack[1].clone());
    cell_store(&v_third, t187_unpack[2].clone());
    cell_store(&v_fourth, t187_unpack[3].clone());
    let _ = py_call(&py_attr(&cell_load(&v_decoded, "decoded"), "extend"), &vec![v_tuple(vec![py_bin_op("|", &py_bin_op("<<", &cell_load(&v_first, "first"), &v_int(2)), &py_bin_op(">>", &cell_load(&v_second, "second"), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_second, "second"), &v_int(15)), &v_int(4)), &py_bin_op(">>", &cell_load(&v_third, "third"), &v_int(2))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_third, "third"), &v_int(3)), &v_int(6)), &cell_load(&v_fourth, "fourth"))])], &Vec::new());
} });
        if t186_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "extend"), &vec![py_subscript(&cell_load(&v_decoded, "decoded"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))], &Vec::new());
} });
        if t170_code == 1 { break; }
    }
    cell_store(&v_result, py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_cls, "cls"), "_uu_encode"), &vec![cell_load(&v_result, "result")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_body, "body"), "replace"), &vec![v_str(" "), v_str("`")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はuuencode の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_xx_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t188_bound = py_bind("_xx_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t188_bound[0].clone());
let v_chunk = cell(v_unbound());
let v_group = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lines = cell(v_unbound());
let v_padded = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_start = cell(v_unbound());
let v_values = cell(v_unbound());
py_run_func({ let v_chunk = v_chunk.clone(); let v_data = v_data.clone(); let v_group = v_group.clone(); let v_index = v_index.clone(); let v_lines = v_lines.clone(); let v_padded = v_padded.clone(); let v_pieces = v_pieces.clone(); let v_start = v_start.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_lines, v_list(vec![]));
    let t189_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), v_int(45)], &Vec::new()));
    loop {
        let Some(t191_item) = py_iter_next(&t189_iter) else { break; };
        cell_store(&v_start, t191_item);
        let t192_code = py_run_loop_body({ let v_chunk = v_chunk.clone(); let v_data = v_data.clone(); let v_start = v_start.clone(); let v_pieces = v_pieces.clone(); let v_index = v_index.clone(); let v_group = v_group.clone(); let v_padded = v_padded.clone(); let v_values = v_values.clone(); let v_lines = v_lines.clone(); move || {
    cell_store(&v_chunk, py_subscript(&cell_load(&v_data, "data"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(45)), step: v_none() }))));
    cell_store(&v_pieces, v_list(vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), &py_call(&py_builtin("len"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new()))]));
    let t193_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new()), v_int(3)], &Vec::new()));
    loop {
        let Some(t195_item) = py_iter_next(&t193_iter) else { break; };
        cell_store(&v_index, t195_item);
        let t196_code = py_run_loop_body({ let v_group = v_group.clone(); let v_chunk = v_chunk.clone(); let v_index = v_index.clone(); let v_padded = v_padded.clone(); let v_values = v_values.clone(); let v_pieces = v_pieces.clone(); move || {
    cell_store(&v_group, py_subscript(&cell_load(&v_chunk, "chunk"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)), step: v_none() }))));
    cell_store(&v_padded, py_bin_op("+", &cell_load(&v_group, "group"), &py_bin_op("*", &v_bytes(vec![0]), &py_bin_op("-", &v_int(3), &py_call(&py_builtin("len"), &vec![cell_load(&v_group, "group")], &Vec::new())))));
    cell_store(&v_values, v_tuple(vec![py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(2)), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(0)), &v_int(3)), &v_int(4)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(1)), &v_int(15)), &v_int(2)), &py_bin_op(">>", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(6))), py_bin_op("&", &py_subscript(&cell_load(&v_padded, "padded"), &v_int(2)), &v_int(63))]));
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "extend"), &vec![{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t197_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t197_pull = t197_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t198_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t198_item) = t198_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t198_item);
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
} }], &Vec::new());
} });
        if t196_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_lines, "lines"), "append"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new())], &Vec::new());
} });
        if t192_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&v_str("\n"), "join"), &vec![cell_load(&v_lines, "lines")], &Vec::new()));
} })
})), ("_xx_bytes", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t199_bound = py_bind("_xx_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t199_bound[0].clone());
let v_name = cell(t199_bound[1].clone());
let v_line = cell(t199_bound[2].clone());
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
py_run_func({ let v_body = v_body.clone(); let v_cls = v_cls.clone(); let v_data = v_data.clone(); let v_decoded = v_decoded.clone(); let v_encoded = v_encoded.clone(); let v_first = v_first.clone(); let v_fourth = v_fourth.clone(); let v_index = v_index.clone(); let v_length = v_length.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_row = v_row.clone(); let v_second = v_second.clone(); let v_text = v_text.clone(); let v_third = v_third.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_body, py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_text, "text"), "endswith"), &vec![v_str("\n")], &Vec::new())), { let v_text = v_text.clone(); move || py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_body, "body")))) {
        if py_truthy(&cell_load(&v_text, "text")) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))], &Vec::new()));
        }
        signal_return(v_bytes(vec![]));
    }
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    let t200_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_body, "body"), "split"), &vec![v_str("\n")], &Vec::new()));
    loop {
        let Some(t202_item) = py_iter_next(&t200_iter) else { break; };
        cell_store(&v_row, t202_item);
        let t203_code = py_run_loop_body({ let v_row = v_row.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_length = v_length.clone(); let v_encoded = v_encoded.clone(); let v_values = v_values.clone(); let v_decoded = v_decoded.clone(); let v_index = v_index.clone(); let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); let v_fourth = v_fourth.clone(); let v_data = v_data.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_row, "row"))), { let v_row = v_row.clone(); move || v_bool((!py_contains(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), &py_subscript(&cell_load(&v_row, "row"), &v_int(0))))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_length, py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), "index"), &vec![py_subscript(&cell_load(&v_row, "row"), &v_int(0))], &Vec::new()));
    cell_store(&v_encoded, py_subscript(&cell_load(&v_row, "row"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    if py_truthy(&py_or(&v_bool(!py_truthy(&{
    let t206_cmp = v_int(1);
    let mut t207_cmp_result = true;
    let t208_cmp = if t207_cmp_result { cell_load(&v_length, "length") } else { v_none() };
    if t207_cmp_result && !py_compare_op("<=", &t206_cmp, &t208_cmp) { t207_cmp_result = false; }
    let t209_cmp = if t207_cmp_result { v_int(45) } else { v_none() };
    if t207_cmp_result && !py_compare_op("<=", &t208_cmp, &t209_cmp) { t207_cmp_result = false; }
    v_bool(t207_cmp_result)
})), { let v_encoded = v_encoded.clone(); let v_length = v_length.clone(); move || py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_encoded, "encoded")], &Vec::new()), &py_bin_op("*", &py_bin_op("//", &py_bin_op("+", &cell_load(&v_length, "length"), &v_int(2)), &v_int(3)), &v_int(4))))), { let v_encoded = v_encoded.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_encoded, "encoded")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t204_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t204_pull = t204_pull.clone(); let v_encoded = v_encoded.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t205_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t205_item) = t205_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t205_item);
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
} }], &Vec::new()) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_values, { let v_encoded = v_encoded.clone(); {
    let v_char = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t210_iter = py_iterate(&cell_load(&v_encoded, "encoded"));
    loop {
        let Some(t211_item) = py_iter_next(&t210_iter) else { break; };
        cell_store(&v_char, t211_item);
        items.push(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._XX_ALPHABET"), "_XX_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new()));
    }
    v_list(items)
} });
    cell_store(&v_decoded, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    let t212_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), v_int(4)], &Vec::new()));
    loop {
        let Some(t214_item) = py_iter_next(&t212_iter) else { break; };
        cell_store(&v_index, t214_item);
        let t215_code = py_run_loop_body({ let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); let v_fourth = v_fourth.clone(); let v_values = v_values.clone(); let v_index = v_index.clone(); let v_decoded = v_decoded.clone(); move || {
    let t216_unpack = py_unpack(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(4)), step: v_none() }))), 4);
    cell_store(&v_first, t216_unpack[0].clone());
    cell_store(&v_second, t216_unpack[1].clone());
    cell_store(&v_third, t216_unpack[2].clone());
    cell_store(&v_fourth, t216_unpack[3].clone());
    let _ = py_call(&py_attr(&cell_load(&v_decoded, "decoded"), "extend"), &vec![v_tuple(vec![py_bin_op("|", &py_bin_op("<<", &cell_load(&v_first, "first"), &v_int(2)), &py_bin_op(">>", &cell_load(&v_second, "second"), &v_int(4))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_second, "second"), &v_int(15)), &v_int(4)), &py_bin_op(">>", &cell_load(&v_third, "third"), &v_int(2))), py_bin_op("|", &py_bin_op("<<", &py_bin_op("&", &cell_load(&v_third, "third"), &v_int(3)), &v_int(6)), &cell_load(&v_fourth, "fourth"))])], &Vec::new());
} });
        if t215_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "extend"), &vec![py_subscript(&cell_load(&v_decoded, "decoded"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))], &Vec::new());
} });
        if t203_code == 1 { break; }
    }
    cell_store(&v_result, py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_cls, "cls"), "_xx_encode"), &vec![cell_load(&v_result, "result")], &Vec::new()), &cell_load(&v_body, "body"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はxxencode の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_utf7_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t217_bound = py_bind("_utf7_text", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t217_bound[0].clone());
let v_name = cell(t217_bound[1].clone());
let v_line = cell(t217_bound[2].clone());
let v_result = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t218_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t218_pull = t218_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t219_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t219_item) = t219_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t219_item);
                return Some(v_bool(py_compare_op(">", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))));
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はUTF-7 の形ではありません"]))], &Vec::new()));
    }
    let t221_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("ascii")], &Vec::new()), "decode"), &vec![v_str("utf-7")], &Vec::new()));
} }));
    match t221_result {
        Ok(()) => {}
        Err(t222_exc) => {
            let t222_exc = match t222_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t223_matched = false;
            if !t223_matched && py_exc_matches(&t222_exc, &py_builtin("UnicodeError")) {
                t223_matched = true;
                py_current_exc_push(t222_exc.clone());
                let t224_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はUTF-7 の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t224_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t223_matched {
                py_raise_value(t222_exc);
            }
        }
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_result, "result"), "encode"), &vec![v_str("utf-7")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), &cell_load(&v_text, "text"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はUTF-7 の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_base32_crockford_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t225_bound = py_bind("_base32_crockford_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t225_bound[0].clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_byte = cell(v_unbound());
let v_pieces = cell(v_unbound());
py_run_func({ let v_bits = v_bits.clone(); let v_buffer = v_buffer.clone(); let v_byte = v_byte.clone(); let v_data = v_data.clone(); let v_pieces = v_pieces.clone(); move || {
    cell_store(&v_pieces, v_list(vec![]));
    cell_store(&v_buffer, v_int(0));
    cell_store(&v_bits, v_int(0));
    let t226_iter = py_iterate(&cell_load(&v_data, "data"));
    loop {
        let Some(t228_item) = py_iter_next(&t226_iter) else { break; };
        cell_store(&v_byte, t228_item);
        let t229_code = py_run_loop_body({ let v_buffer = v_buffer.clone(); let v_byte = v_byte.clone(); let v_bits = v_bits.clone(); let v_pieces = v_pieces.clone(); move || {
    cell_store(&v_buffer, py_bin_op("|", &py_bin_op("<<", &cell_load(&v_buffer, "buffer"), &v_int(8)), &cell_load(&v_byte, "byte")));
    cell_store(&v_bits, py_aug_assign("+", &cell_load(&v_bits, "bits"), &v_int(8)));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_bits, "bits"), &v_int(5)))) {
        let t231_code = py_run_loop_body({ let v_bits = v_bits.clone(); let v_pieces = v_pieces.clone(); let v_buffer = v_buffer.clone(); move || {
    cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(5)));
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"), &py_bin_op("&", &py_bin_op(">>", &cell_load(&v_buffer, "buffer"), &cell_load(&v_bits, "bits")), &v_int(31)))], &Vec::new());
} });
        if t231_code == 1 { break; }
    }
    cell_store(&v_buffer, py_aug_assign("&", &cell_load(&v_buffer, "buffer"), &py_bin_op("-", &py_bin_op("<<", &v_int(1), &cell_load(&v_bits, "bits")), &v_int(1))));
} });
        if t229_code == 1 { break; }
    }
    if py_truthy(&cell_load(&v_bits, "bits")) {
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"), &py_bin_op("&", &py_bin_op("<<", &cell_load(&v_buffer, "buffer"), &py_bin_op("-", &v_int(5), &cell_load(&v_bits, "bits"))), &v_int(31)))], &Vec::new());
    }
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new()));
} })
})), ("_base32_crockford_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t232_bound = py_bind("_base32_crockford_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t232_bound[0].clone());
let v_name = cell(t232_bound[1].clone());
let v_line = cell(t232_bound[2].clone());
let v_bits = cell(v_unbound());
let v_buffer = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_bits = v_bits.clone(); let v_buffer = v_buffer.clone(); let v_char = v_char.clone(); let v_data = v_data.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()), "upper"), &Vec::new(), &Vec::new()), "replace"), &vec![v_str("-"), v_str("")], &Vec::new()));
    cell_store(&v_stripped, py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "replace"), &vec![v_str("I"), v_str("1")], &Vec::new()), "replace"), &vec![v_str("L"), v_str("1")], &Vec::new()), "replace"), &vec![v_str("O"), v_str("0")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(3), v_int(6)]), &py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &v_int(8)))), { let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はCrockford Base32 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    cell_store(&v_buffer, v_int(0));
    cell_store(&v_bits, v_int(0));
    let t235_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
    loop {
        let Some(t237_item) = py_iter_next(&t235_iter) else { break; };
        cell_store(&v_char, t237_item);
        let t238_code = py_run_loop_body({ let v_buffer = v_buffer.clone(); let v_char = v_char.clone(); let v_bits = v_bits.clone(); let v_data = v_data.clone(); move || {
    cell_store(&v_buffer, py_bin_op("|", &py_bin_op("<<", &cell_load(&v_buffer, "buffer"), &v_int(5)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new())));
    cell_store(&v_bits, py_aug_assign("+", &cell_load(&v_bits, "bits"), &v_int(5)));
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_bits, "bits"), &v_int(8)))) {
        cell_store(&v_bits, py_aug_assign("-", &cell_load(&v_bits, "bits"), &v_int(8)));
        let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "append"), &vec![py_bin_op("&", &py_bin_op(">>", &cell_load(&v_buffer, "buffer"), &cell_load(&v_bits, "bits")), &v_int(255))], &Vec::new());
    }
    cell_store(&v_buffer, py_aug_assign("&", &cell_load(&v_buffer, "buffer"), &py_bin_op("-", &py_bin_op("<<", &v_int(1), &cell_load(&v_bits, "bits")), &v_int(1))));
} });
        if t238_code == 1 { break; }
    }
    if py_truthy(&cell_load(&v_buffer, "buffer")) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はCrockford Base32 の形ではありません"]))], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
} })
})), ("_base36_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t239_bound = py_bind("_base36_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t239_bound[0].clone());
let v_name = cell(t239_bound[1].clone());
let v_line = cell(t239_bound[2].clone());
let v_digits = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_remainder = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_digits = v_digits.clone(); let v_leading = v_leading.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_remainder = v_remainder.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
    cell_store(&v_leading, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_data, "data"), "lstrip"), &vec![v_bytes(vec![0])], &Vec::new())], &Vec::new())));
    cell_store(&v_number, py_cond(py_truthy(&cell_load(&v_data, "data")), { let v_data = v_data.clone(); move || py_call(&py_attr(&py_builtin("int"), "from_bytes"), &vec![cell_load(&v_data, "data"), v_str("big")], &Vec::new()) }, move || v_int(0)));
    cell_store(&v_digits, v_list(vec![]));
    while py_truthy(&cell_load(&v_number, "number")) {
        let t241_code = py_run_loop_body({ let v_number = v_number.clone(); let v_remainder = v_remainder.clone(); let v_digits = v_digits.clone(); move || {
    let t242_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_number, "number"), v_int(36)], &Vec::new()), 2);
    cell_store(&v_number, t242_unpack[0].clone());
    cell_store(&v_remainder, t242_unpack[1].clone());
    let _ = py_call(&py_attr(&cell_load(&v_digits, "digits"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE36_ALPHABET"), "_BASE36_ALPHABET"), &cell_load(&v_remainder, "remainder"))], &Vec::new());
} });
        if t241_code == 1 { break; }
    }
    signal_return(py_bin_op("+", &py_bin_op("*", &v_str("0"), &cell_load(&v_leading, "leading")), &py_call(&py_attr(&v_str(""), "join"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_digits, "digits")], &Vec::new())], &Vec::new())));
} })
})), ("_base36_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t243_bound = py_bind("_base36_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t243_bound[0].clone());
let v_name = cell(t243_bound[1].clone());
let v_line = cell(t243_bound[2].clone());
let v_body = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_char = v_char.clone(); let v_data = v_data.clone(); let v_leading = v_leading.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()), "lower"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t244_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t244_pull = t244_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t245_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t245_item) = t245_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t245_item);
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase36 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_leading, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "lstrip"), &vec![v_str("0")], &Vec::new())], &Vec::new())));
    cell_store(&v_number, v_int(0));
    let t246_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
    loop {
        let Some(t248_item) = py_iter_next(&t246_iter) else { break; };
        cell_store(&v_char, t248_item);
        let t249_code = py_run_loop_body({ let v_number = v_number.clone(); let v_char = v_char.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(36)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._BASE36_ALPHABET"), "_BASE36_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_attr(&cell_load(&v_number, "number"), "bit_length"), &Vec::new(), &Vec::new()), &py_bin_op("*", &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), &v_int(8))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
} });
        if t249_code == 1 { break; }
    }
    cell_store(&v_body, py_cond(py_truthy(&cell_load(&v_number, "number")), { let v_number = v_number.clone(); move || py_call(&py_attr(&cell_load(&v_number, "number"), "to_bytes"), &vec![py_bin_op("//", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_number, "number"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(7)), &v_int(8)), v_str("big")], &Vec::new()) }, move || v_bytes(vec![])));
    cell_store(&v_data, py_bin_op("+", &py_bin_op("*", &v_bytes(vec![0]), &cell_load(&v_leading, "leading")), &cell_load(&v_body, "body")));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_data, "data"));
} })
})), ("_base45_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t250_bound = py_bind("_base45_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t250_bound[0].clone());
let v_number = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_start = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_number = v_number.clone(); let v_pieces = v_pieces.clone(); let v_start = v_start.clone(); move || {
    cell_store(&v_pieces, v_list(vec![]));
    let t251_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &v_int(1)), v_int(2)], &Vec::new()));
    loop {
        let Some(t253_item) = py_iter_next(&t251_iter) else { break; };
        cell_store(&v_start, t253_item);
        let t254_code = py_run_loop_body({ let v_number = v_number.clone(); let v_data = v_data.clone(); let v_start = v_start.clone(); let v_pieces = v_pieces.clone(); move || {
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &py_subscript(&cell_load(&v_data, "data"), &cell_load(&v_start, "start")), &v_int(256)), &py_subscript(&cell_load(&v_data, "data"), &py_bin_op("+", &cell_load(&v_start, "start"), &v_int(1)))));
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("%", &cell_load(&v_number, "number"), &v_int(45)))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("%", &py_bin_op("//", &cell_load(&v_number, "number"), &v_int(45)), &v_int(45)))], &Vec::new());
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("//", &cell_load(&v_number, "number"), &v_int(2025)))], &Vec::new());
} });
        if t254_code == 1 { break; }
    }
    if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &v_int(2))) {
        cell_store(&v_number, py_subscript(&cell_load(&v_data, "data"), &py_unary("-", &v_int(1))));
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("%", &cell_load(&v_number, "number"), &v_int(45)))], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), &py_bin_op("//", &cell_load(&v_number, "number"), &v_int(45)))], &Vec::new());
    }
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new()));
} })
})), ("_base45_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t255_bound = py_bind("_base45_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t255_bound[0].clone());
let v_name = cell(t255_bound[1].clone());
let v_line = cell(t255_bound[2].clone());
let v_data = cell(v_unbound());
let v_group = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_number = cell(v_unbound());
let v_position = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_group = v_group.clone(); let v_limit = v_limit.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_position = v_position.clone(); let v_text = v_text.clone(); move || {
    if py_truthy(&py_or(&v_bool(py_eq(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new()), &v_int(3)), &v_int(1))), { let v_text = v_text.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t256_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t256_pull = t256_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t257_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t257_item) = t257_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t257_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase45 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    cell_store(&v_position, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
        let t259_code = py_run_loop_body({ let v_group = v_group.clone(); let v_text = v_text.clone(); let v_position = v_position.clone(); let v_number = v_number.clone(); let v_limit = v_limit.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_data = v_data.clone(); move || {
    cell_store(&v_group, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(3)), step: v_none() }))));
    cell_store(&v_number, py_call(&py_builtin("sum"), &vec![{ let v_group = v_group.clone(); {
    let v_char = cell(v_unbound());
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_group, "group")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t260_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t260_pull = t260_pull.clone(); let v_group = v_group.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t261_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t261_item) = t261_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t262_unpack = py_unpack(&t261_item, 2);
                cell_store(&v_index, t262_unpack[0].clone());
                cell_store(&v_char, t262_unpack[1].clone());
                return Some(py_bin_op("*", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._BASE45_ALPHABET"), "_BASE45_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new()), &py_bin_op("**", &v_int(45), &cell_load(&v_index, "index"))));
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
} }], &Vec::new()));
    cell_store(&v_limit, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_group, "group")], &Vec::new()), &v_int(3)))), move || v_int(65535), move || v_int(255)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &cell_load(&v_limit, "limit")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase45 の形ではありません"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "extend"), &vec![py_call(&py_attr(&cell_load(&v_number, "number"), "to_bytes"), &vec![py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_group, "group")], &Vec::new()), &v_int(3)))), move || v_int(2), move || v_int(1)), v_str("big")], &Vec::new())], &Vec::new());
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(3)));
} });
        if t259_code == 1 { break; }
    }
    signal_return(py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
} })
})), ("_base62_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t263_bound = py_bind("_base62_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t263_bound[0].clone());
let v_name = cell(t263_bound[1].clone());
let v_line = cell(t263_bound[2].clone());
let v_digits = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_remainder = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_digits = v_digits.clone(); let v_leading = v_leading.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_remainder = v_remainder.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
    cell_store(&v_leading, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_data, "data"), "lstrip"), &vec![v_bytes(vec![0])], &Vec::new())], &Vec::new())));
    cell_store(&v_number, py_cond(py_truthy(&cell_load(&v_data, "data")), { let v_data = v_data.clone(); move || py_call(&py_attr(&py_builtin("int"), "from_bytes"), &vec![cell_load(&v_data, "data"), v_str("big")], &Vec::new()) }, move || v_int(0)));
    cell_store(&v_digits, v_list(vec![]));
    while py_truthy(&cell_load(&v_number, "number")) {
        let t265_code = py_run_loop_body({ let v_number = v_number.clone(); let v_remainder = v_remainder.clone(); let v_digits = v_digits.clone(); move || {
    let t266_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_number, "number"), v_int(62)], &Vec::new()), 2);
    cell_store(&v_number, t266_unpack[0].clone());
    cell_store(&v_remainder, t266_unpack[1].clone());
    let _ = py_call(&py_attr(&cell_load(&v_digits, "digits"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE62_ALPHABET"), "_BASE62_ALPHABET"), &cell_load(&v_remainder, "remainder"))], &Vec::new());
} });
        if t265_code == 1 { break; }
    }
    signal_return(py_bin_op("+", &py_bin_op("*", &v_str("0"), &cell_load(&v_leading, "leading")), &py_call(&py_attr(&v_str(""), "join"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_digits, "digits")], &Vec::new())], &Vec::new())));
} })
})), ("_base62_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t267_bound = py_bind("_base62_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t267_bound[0].clone());
let v_name = cell(t267_bound[1].clone());
let v_line = cell(t267_bound[2].clone());
let v_body = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_char = v_char.clone(); let v_data = v_data.clone(); let v_leading = v_leading.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t268_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t268_pull = t268_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t269_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t269_item) = t269_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t269_item);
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase62 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_leading, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "lstrip"), &vec![v_str("0")], &Vec::new())], &Vec::new())));
    cell_store(&v_number, v_int(0));
    let t270_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
    loop {
        let Some(t272_item) = py_iter_next(&t270_iter) else { break; };
        cell_store(&v_char, t272_item);
        let t273_code = py_run_loop_body({ let v_number = v_number.clone(); let v_char = v_char.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(62)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._BASE62_ALPHABET"), "_BASE62_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_attr(&cell_load(&v_number, "number"), "bit_length"), &Vec::new(), &Vec::new()), &py_bin_op("*", &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), &v_int(8))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
} });
        if t273_code == 1 { break; }
    }
    cell_store(&v_body, py_cond(py_truthy(&cell_load(&v_number, "number")), { let v_number = v_number.clone(); move || py_call(&py_attr(&cell_load(&v_number, "number"), "to_bytes"), &vec![py_bin_op("//", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_number, "number"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(7)), &v_int(8)), v_str("big")], &Vec::new()) }, move || v_bytes(vec![])));
    cell_store(&v_data, py_bin_op("+", &py_bin_op("*", &v_bytes(vec![0]), &cell_load(&v_leading, "leading")), &cell_load(&v_body, "body")));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_data, "data"));
} })
})), ("_base58_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t274_bound = py_bind("_base58_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t274_bound[0].clone());
let v_name = cell(t274_bound[1].clone());
let v_line = cell(t274_bound[2].clone());
let v_digits = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_remainder = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_digits = v_digits.clone(); let v_leading = v_leading.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_remainder = v_remainder.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
    cell_store(&v_leading, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_data, "data"), "lstrip"), &vec![v_bytes(vec![0])], &Vec::new())], &Vec::new())));
    cell_store(&v_number, py_cond(py_truthy(&cell_load(&v_data, "data")), { let v_data = v_data.clone(); move || py_call(&py_attr(&py_builtin("int"), "from_bytes"), &vec![cell_load(&v_data, "data"), v_str("big")], &Vec::new()) }, move || v_int(0)));
    cell_store(&v_digits, v_list(vec![]));
    while py_truthy(&cell_load(&v_number, "number")) {
        let t276_code = py_run_loop_body({ let v_number = v_number.clone(); let v_remainder = v_remainder.clone(); let v_digits = v_digits.clone(); move || {
    let t277_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_number, "number"), v_int(58)], &Vec::new()), 2);
    cell_store(&v_number, t277_unpack[0].clone());
    cell_store(&v_remainder, t277_unpack[1].clone());
    let _ = py_call(&py_attr(&cell_load(&v_digits, "digits"), "append"), &vec![py_subscript(&py_load_global(&g_get("_evaluator_encoding._BASE58_ALPHABET"), "_BASE58_ALPHABET"), &cell_load(&v_remainder, "remainder"))], &Vec::new());
} });
        if t276_code == 1 { break; }
    }
    signal_return(py_bin_op("+", &py_bin_op("*", &v_str("1"), &cell_load(&v_leading, "leading")), &py_call(&py_attr(&v_str(""), "join"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_digits, "digits")], &Vec::new())], &Vec::new())));
} })
})), ("_base58_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t278_bound = py_bind("_base58_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t278_bound[0].clone());
let v_name = cell(t278_bound[1].clone());
let v_line = cell(t278_bound[2].clone());
let v_body = cell(v_unbound());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_leading = cell(v_unbound());
let v_number = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_body = v_body.clone(); let v_char = v_char.clone(); let v_data = v_data.clone(); let v_leading = v_leading.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t279_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t279_pull = t279_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t280_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t280_item) = t280_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t280_item);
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase58 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_leading, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "lstrip"), &vec![v_str("1")], &Vec::new())], &Vec::new())));
    cell_store(&v_number, v_int(0));
    let t281_iter = py_iterate(&cell_load(&v_stripped, "stripped"));
    loop {
        let Some(t283_item) = py_iter_next(&t281_iter) else { break; };
        cell_store(&v_char, t283_item);
        let t284_code = py_run_loop_body({ let v_number = v_number.clone(); let v_char = v_char.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(58)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._BASE58_ALPHABET"), "_BASE58_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_attr(&cell_load(&v_number, "number"), "bit_length"), &Vec::new(), &Vec::new()), &py_bin_op("*", &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), &v_int(8))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
} });
        if t284_code == 1 { break; }
    }
    cell_store(&v_body, py_cond(py_truthy(&cell_load(&v_number, "number")), { let v_number = v_number.clone(); move || py_call(&py_attr(&cell_load(&v_number, "number"), "to_bytes"), &vec![py_bin_op("//", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_number, "number"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(7)), &v_int(8)), v_str("big")], &Vec::new()) }, move || v_bytes(vec![])));
    cell_store(&v_data, py_bin_op("+", &py_bin_op("*", &v_bytes(vec![0]), &cell_load(&v_leading, "leading")), &cell_load(&v_body, "body")));
    if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_encoding._BASE58_LIMIT"), "_BASE58_LIMIT"), 0, ""), " バイトまでです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_data, "data"));
} })
})), ("_z85_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t285_bound = py_bind("_z85_encode", &["data", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t285_bound[0].clone());
let v_name = cell(t285_bound[1].clone());
let v_line = cell(t285_bound[2].clone());
let v_digits = cell(v_unbound());
let v_number = cell(v_unbound());
let v_pieces = cell(v_unbound());
let v_position = cell(v_unbound());
let v_remainder = cell(v_unbound());
let v_start = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_digits = v_digits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_pieces = v_pieces.clone(); let v_position = v_position.clone(); let v_remainder = v_remainder.clone(); let v_start = v_start.clone(); move || {
    if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), &v_int(4))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の対象は4 バイトの倍数で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_pieces, v_list(vec![]));
    let t286_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_data, "data")], &Vec::new()), v_int(4)], &Vec::new()));
    loop {
        let Some(t288_item) = py_iter_next(&t286_iter) else { break; };
        cell_store(&v_start, t288_item);
        let t289_code = py_run_loop_body({ let v_number = v_number.clone(); let v_data = v_data.clone(); let v_start = v_start.clone(); let v_digits = v_digits.clone(); let v_position = v_position.clone(); let v_remainder = v_remainder.clone(); let v_pieces = v_pieces.clone(); move || {
    cell_store(&v_number, py_call(&py_attr(&py_builtin("int"), "from_bytes"), &vec![py_subscript(&cell_load(&v_data, "data"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(4)), step: v_none() }))), v_str("big")], &Vec::new()));
    cell_store(&v_digits, py_bin_op("*", &v_list(vec![v_str("")]), &v_int(5)));
    let t290_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(4), py_unary("-", &v_int(1)), py_unary("-", &v_int(1))], &Vec::new()));
    loop {
        let Some(t292_item) = py_iter_next(&t290_iter) else { break; };
        cell_store(&v_position, t292_item);
        let t293_code = py_run_loop_body({ let v_number = v_number.clone(); let v_remainder = v_remainder.clone(); let v_digits = v_digits.clone(); let v_position = v_position.clone(); move || {
    let t294_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_number, "number"), v_int(85)], &Vec::new()), 2);
    cell_store(&v_number, t294_unpack[0].clone());
    cell_store(&v_remainder, t294_unpack[1].clone());
    py_set_item(&cell_load(&v_digits, "digits"), &cell_load(&v_position, "position"), &py_subscript(&py_load_global(&g_get("_evaluator_encoding._Z85_ALPHABET"), "_Z85_ALPHABET"), &cell_load(&v_remainder, "remainder")));
} });
        if t293_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_pieces, "pieces"), "append"), &vec![py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_digits, "digits")], &Vec::new())], &Vec::new());
} });
        if t289_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_pieces, "pieces")], &Vec::new()));
} })
})), ("_z85_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t295_bound = py_bind("_z85_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t295_bound[0].clone());
let v_name = cell(t295_bound[1].clone());
let v_line = cell(t295_bound[2].clone());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_number = cell(v_unbound());
let v_start = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_data = v_data.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_start = v_start.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &v_int(5)), { let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t296_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t296_pull = t296_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t297_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t297_item) = t297_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t297_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はZ85 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    let t298_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), v_int(5)], &Vec::new()));
    loop {
        let Some(t300_item) = py_iter_next(&t298_iter) else { break; };
        cell_store(&v_start, t300_item);
        let t301_code = py_run_loop_body({ let v_number = v_number.clone(); let v_char = v_char.clone(); let v_stripped = v_stripped.clone(); let v_start = v_start.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_data = v_data.clone(); move || {
    cell_store(&v_number, v_int(0));
    let t302_iter = py_iterate(&py_subscript(&cell_load(&v_stripped, "stripped"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &v_int(5)), step: v_none() }))));
    loop {
        let Some(t304_item) = py_iter_next(&t302_iter) else { break; };
        cell_store(&v_char, t304_item);
        let t305_code = py_run_loop_body({ let v_number = v_number.clone(); let v_char = v_char.clone(); move || {
    cell_store(&v_number, py_bin_op("+", &py_bin_op("*", &cell_load(&v_number, "number"), &v_int(85)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding._Z85_ALPHABET"), "_Z85_ALPHABET"), "index"), &vec![cell_load(&v_char, "char")], &Vec::new())));
} });
        if t305_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_number, "number"), &v_int(4294967295)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はZ85 の形ではありません"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "extend"), &vec![py_call(&py_attr(&cell_load(&v_number, "number"), "to_bytes"), &vec![v_int(4), v_str("big")], &Vec::new())], &Vec::new());
} });
        if t301_code == 1 { break; }
    }
    signal_return(py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
} })
})), ("_base64_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t306_bound = py_bind("_base64_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t306_bound[0].clone());
let v_name = cell(t306_bound[1].clone());
let v_line = cell(t306_bound[2].clone());
let v_stripped = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    let t308_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_stripped = v_stripped.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b64decode"), &vec![py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "encode"), &vec![v_str("ascii")], &Vec::new())], &py_kwargs(vec![(Some("validate"), v_bool(true))])));
} }));
    match t308_result {
        Ok(()) => {}
        Err(t309_exc) => {
            let t309_exc = match t309_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t310_matched = false;
            if !t310_matched && py_exc_matches(&t309_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
                t310_matched = true;
                py_current_exc_push(t309_exc.clone());
                let t311_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase64 の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t311_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t310_matched {
                py_raise_value(t309_exc);
            }
        }
    }
} })
})), ("_base64_url_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t312_bound = py_bind("_base64_url_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t312_bound[0].clone());
let v_name = cell(t312_bound[1].clone());
let v_line = cell(t312_bound[2].clone());
let v_padded = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_padded = v_padded.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t313_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t313_pull = t313_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t314_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t314_item) = t314_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t314_item);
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はURL 用 Base64 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_padded, py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "rstrip"), &vec![v_str("=")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_padded, "padded"), &v_str("="))), { let v_padded = v_padded.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_padded, "padded")], &Vec::new()), &v_int(4)), &v_int(1))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はURL 用 Base64 の形ではありません"]))], &Vec::new()));
    }
    cell_store(&v_padded, py_aug_assign("+", &cell_load(&v_padded, "padded"), &py_bin_op("*", &v_str("="), &py_bin_op("%", &py_unary("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_padded, "padded")], &Vec::new())), &v_int(4)))));
    let t316_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_padded = v_padded.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "urlsafe_b64decode"), &vec![py_call(&py_attr(&cell_load(&v_padded, "padded"), "encode"), &vec![v_str("ascii")], &Vec::new())], &Vec::new()));
} }));
    match t316_result {
        Ok(()) => {}
        Err(t317_exc) => {
            let t317_exc = match t317_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t318_matched = false;
            if !t318_matched && py_exc_matches(&t317_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
                t318_matched = true;
                py_current_exc_push(t317_exc.clone());
                let t319_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はURL 用 Base64 の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t319_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t318_matched {
                py_raise_value(t317_exc);
            }
        }
    }
} })
})), ("_base32_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t320_bound = py_bind("_base32_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t320_bound[0].clone());
let v_name = cell(t320_bound[1].clone());
let v_line = cell(t320_bound[2].clone());
let v_core = cell(v_unbound());
let v_data = cell(v_unbound());
let v_expected = cell(v_unbound());
let v_padding = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_core = v_core.clone(); let v_data = v_data.clone(); let v_expected = v_expected.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_padding = v_padding.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()), "upper"), &Vec::new(), &Vec::new()));
    cell_store(&v_core, py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "rstrip"), &vec![v_str("=")], &Vec::new()));
    cell_store(&v_padding, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new())));
    cell_store(&v_expected, py_bin_op("%", &py_unary("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new())), &v_int(8)));
    if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_core, "core"), &v_str("="))), { let v_core = v_core.clone(); let v_expected = v_expected.clone(); let v_padding = v_padding.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(3), v_int(6)]), &py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new()), &v_int(8)))), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); let v_core = v_core.clone(); move || py_or(&py_and(&cell_load(&v_padding, "padding"), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); move || v_bool((!py_eq(&cell_load(&v_padding, "padding"), &cell_load(&v_expected, "expected")))) }), { let v_core = v_core.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_core = v_core.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_core, "core")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t321_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t321_pull = t321_pull.clone(); let v_core = v_core.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t322_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t322_item) = t322_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t322_item);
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
} }], &Vec::new()) }) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32 の形ではありません"]))], &Vec::new()));
    }
    let t324_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_core = v_core.clone(); let v_expected = v_expected.clone(); move || {
    cell_store(&v_data, py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32decode"), &vec![py_call(&py_attr(&py_bin_op("+", &cell_load(&v_core, "core"), &py_bin_op("*", &v_str("="), &cell_load(&v_expected, "expected"))), "encode"), &vec![v_str("ascii")], &Vec::new())], &Vec::new()));
} }));
    match t324_result {
        Ok(()) => {}
        Err(t325_exc) => {
            let t325_exc = match t325_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t326_matched = false;
            if !t326_matched && py_exc_matches(&t325_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
                t326_matched = true;
                py_current_exc_push(t325_exc.clone());
                let t327_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32 の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t327_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t326_matched {
                py_raise_value(t325_exc);
            }
        }
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32encode"), &vec![cell_load(&v_data, "data")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), "rstrip"), &vec![v_str("=")], &Vec::new()), &cell_load(&v_core, "core"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32 の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_data, "data"));
} })
})), ("_base85_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t328_bound = py_bind("_base85_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t328_bound[0].clone());
let v_name = cell(t328_bound[1].clone());
let v_line = cell(t328_bound[2].clone());
let v_data = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &v_int(5)), &v_int(1)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase85 の形ではありません"]))], &Vec::new()));
    }
    let t330_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_stripped = v_stripped.clone(); move || {
    cell_store(&v_data, py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85decode"), &vec![py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "encode"), &vec![v_str("ascii")], &Vec::new())], &Vec::new()));
} }));
    match t330_result {
        Ok(()) => {}
        Err(t331_exc) => {
            let t331_exc = match t331_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t332_matched = false;
            if !t332_matched && py_exc_matches(&t331_exc, &v_tuple(vec![py_builtin("ValueError"), py_builtin("UnicodeEncodeError")])) {
                t332_matched = true;
                py_current_exc_push(t331_exc.clone());
                let t333_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase85 の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t333_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t332_matched {
                py_raise_value(t331_exc);
            }
        }
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b85encode"), &vec![cell_load(&v_data, "data")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), &cell_load(&v_stripped, "stripped"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase85 の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_data, "data"));
} })
})), ("_ascii85_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t334_bound = py_bind("_ascii85_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t334_bound[0].clone());
let v_name = cell(t334_bound[1].clone());
let v_line = cell(t334_bound[2].clone());
let v_data = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_data = v_data.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_eq(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &v_int(5)), &v_int(1))), { let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t335_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t335_pull = t335_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t336_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t336_item) = t336_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t336_item);
                return Some(v_bool(!py_truthy(&{
    let t337_cmp = v_str("!");
    let mut t338_cmp_result = true;
    let t339_cmp = if t338_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t338_cmp_result && !py_compare_op("<=", &t337_cmp, &t339_cmp) { t338_cmp_result = false; }
    let t340_cmp = if t338_cmp_result { v_str("u") } else { v_none() };
    if t338_cmp_result && !py_compare_op("<=", &t339_cmp, &t340_cmp) { t338_cmp_result = false; }
    v_bool(t338_cmp_result)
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はAscii85 の形ではありません"]))], &Vec::new()));
    }
    let t342_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_stripped = v_stripped.clone(); move || {
    cell_store(&v_data, py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85decode"), &vec![py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "encode"), &vec![v_str("ascii")], &Vec::new())], &Vec::new()));
} }));
    match t342_result {
        Ok(()) => {}
        Err(t343_exc) => {
            let t343_exc = match t343_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t344_matched = false;
            if !t344_matched && py_exc_matches(&t343_exc, &v_tuple(vec![py_builtin("ValueError"), py_builtin("UnicodeEncodeError")])) {
                t344_matched = true;
                py_current_exc_push(t343_exc.clone());
                let t345_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はAscii85 の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t345_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t344_matched {
                py_raise_value(t343_exc);
            }
        }
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "a85encode"), &vec![cell_load(&v_data, "data")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), &cell_load(&v_stripped, "stripped"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はAscii85 の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_data, "data"));
} })
})), ("_quoted_printable_encode", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t346_bound = py_bind("_quoted_printable_encode", &["data"], vec![], &[], vec![], args, kwargs);
let v_data = cell(t346_bound[0].clone());
py_run_func({ let v_data = v_data.clone(); move || {
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_data = v_data.clone(); {
    let v_byte = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_data, "data")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t347_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_byte = v_byte.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t347_pull = t347_pull.clone(); let v_data = v_data.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t348_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t348_item) = t348_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_byte, t348_item);
                return Some(py_cond(py_truthy(&py_and(&{
    let t349_cmp = v_int(33);
    let mut t350_cmp_result = true;
    let t351_cmp = if t350_cmp_result { cell_load(&v_byte, "byte") } else { v_none() };
    if t350_cmp_result && !py_compare_op("<=", &t349_cmp, &t351_cmp) { t350_cmp_result = false; }
    let t352_cmp = if t350_cmp_result { v_int(126) } else { v_none() };
    if t350_cmp_result && !py_compare_op("<=", &t351_cmp, &t352_cmp) { t350_cmp_result = false; }
    v_bool(t350_cmp_result)
}, { let v_byte = v_byte.clone(); move || v_bool((!py_eq(&cell_load(&v_byte, "byte"), &v_int(61)))) })), { let v_byte = v_byte.clone(); move || py_call(&py_builtin("chr"), &vec![cell_load(&v_byte, "byte")], &Vec::new()) }, { let v_byte = v_byte.clone(); move || v_string(py_fstr(&["=", &py_fstr_value(&cell_load(&v_byte, "byte"), 0, &py_str(&v_string(py_fstr(&["02X"]))))])) }));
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
} }], &Vec::new()));
} })
})), ("_punycode_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t353_bound = py_bind("_punycode_text", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t353_bound[0].clone());
let v_name = cell(t353_bound[1].clone());
let v_line = cell(t353_bound[2].clone());
let v_canonical = cell(v_unbound());
let v_decoded = cell(v_unbound());
py_run_func({ let v_canonical = v_canonical.clone(); let v_decoded = v_decoded.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_text = v_text.clone(); move || {
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_text = v_text.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_text, "text")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t354_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t354_pull = t354_pull.clone(); let v_text = v_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t355_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t355_item) = t355_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t355_item);
                return Some(v_bool(py_compare_op(">", &py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new()), &v_int(127))));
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode の形ではありません"]))], &Vec::new()));
    }
    let t357_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_decoded = v_decoded.clone(); let v_text = v_text.clone(); let v_canonical = v_canonical.clone(); move || {
    cell_store(&v_decoded, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "encode"), &vec![v_str("ascii")], &Vec::new()), "decode"), &vec![v_str("punycode")], &Vec::new()));
    cell_store(&v_canonical, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_decoded, "decoded"), "encode"), &vec![v_str("punycode")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()));
} }));
    match t357_result {
        Ok(()) => {}
        Err(t358_exc) => {
            let t358_exc = match t358_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t359_matched = false;
            if !t359_matched && py_exc_matches(&t358_exc, &v_tuple(vec![py_builtin("UnicodeError"), py_builtin("OverflowError")])) {
                t359_matched = true;
                py_current_exc_push(t358_exc.clone());
                let t360_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t360_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t359_matched {
                py_raise_value(t358_exc);
            }
        }
    }
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_canonical, "canonical"), &cell_load(&v_text, "text"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はPunycode の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_decoded, "decoded"));
} })
})), ("_quoted_printable_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t361_bound = py_bind("_quoted_printable_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t361_bound[0].clone());
let v_name = cell(t361_bound[1].clone());
let v_line = cell(t361_bound[2].clone());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_position = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_data = v_data.clone(); let v_digits = v_digits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_position = v_position.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    cell_store(&v_position, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
        let t363_code = py_run_loop_body({ let v_char = v_char.clone(); let v_text = v_text.clone(); let v_position = v_position.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_data = v_data.clone(); let v_digits = v_digits.clone(); move || {
    cell_store(&v_char, py_subscript(&cell_load(&v_text, "text"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_char, "char"), &v_str("="))))) {
        if py_truthy(&v_bool(!py_truthy(&py_or(&{
    let t364_cmp = v_str(" ");
    let mut t365_cmp_result = true;
    let t366_cmp = if t365_cmp_result { cell_load(&v_char, "char") } else { v_none() };
    if t365_cmp_result && !py_compare_op("<=", &t364_cmp, &t366_cmp) { t365_cmp_result = false; }
    let t367_cmp = if t365_cmp_result { v_str("~") } else { v_none() };
    if t365_cmp_result && !py_compare_op("<=", &t366_cmp, &t367_cmp) { t365_cmp_result = false; }
    v_bool(t365_cmp_result)
}, { let v_char = v_char.clone(); move || v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("\t"))) })))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はQuoted-Printable の形ではありません"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "append"), &vec![py_call(&py_builtin("ord"), &vec![cell_load(&v_char, "char")], &Vec::new())], &Vec::new());
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        signal_continue();
    }
    cell_store(&v_digits, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(3)), step: v_none() }))));
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_digits, "digits")], &Vec::new()), &v_int(2)))), { let v_digits = v_digits.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_digits = v_digits.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t368_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t368_pull = t368_pull.clone(); let v_digits = v_digits.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t369_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t369_item) = t369_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t369_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の = の後ろには16 進数を 2 桁書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "append"), &vec![py_call(&py_builtin("int"), &vec![cell_load(&v_digits, "digits"), v_int(16)], &Vec::new())], &Vec::new());
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(3)));
} });
        if t363_code == 1 { break; }
    }
    signal_return(py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
} })
})), ("_base32_hex_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t370_bound = py_bind("_base32_hex_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t370_bound[0].clone());
let v_name = cell(t370_bound[1].clone());
let v_line = cell(t370_bound[2].clone());
let v_core = cell(v_unbound());
let v_data = cell(v_unbound());
let v_expected = cell(v_unbound());
let v_padding = cell(v_unbound());
let v_stripped = cell(v_unbound());
py_run_func({ let v_core = v_core.clone(); let v_data = v_data.clone(); let v_expected = v_expected.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_padding = v_padding.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()), "upper"), &Vec::new(), &Vec::new()));
    cell_store(&v_core, py_call(&py_attr(&cell_load(&v_stripped, "stripped"), "rstrip"), &vec![v_str("=")], &Vec::new()));
    cell_store(&v_padding, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new())));
    cell_store(&v_expected, py_bin_op("%", &py_unary("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new())), &v_int(8)));
    if py_truthy(&py_or(&v_bool(py_contains(&cell_load(&v_core, "core"), &v_str("="))), { let v_core = v_core.clone(); let v_expected = v_expected.clone(); let v_padding = v_padding.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_int(1), v_int(3), v_int(6)]), &py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new()), &v_int(8)))), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); let v_core = v_core.clone(); move || py_or(&py_and(&cell_load(&v_padding, "padding"), { let v_padding = v_padding.clone(); let v_expected = v_expected.clone(); move || v_bool((!py_eq(&cell_load(&v_padding, "padding"), &cell_load(&v_expected, "expected")))) }), { let v_core = v_core.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_core = v_core.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_core, "core")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t371_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t371_pull = t371_pull.clone(); let v_core = v_core.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t372_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t372_item) = t372_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t372_item);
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
} }], &Vec::new()) }) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32hex の形ではありません"]))], &Vec::new()));
    }
    let t374_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_data = v_data.clone(); let v_core = v_core.clone(); let v_expected = v_expected.clone(); move || {
    cell_store(&v_data, py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexdecode"), &vec![py_call(&py_attr(&py_bin_op("+", &cell_load(&v_core, "core"), &py_bin_op("*", &v_str("="), &cell_load(&v_expected, "expected"))), "encode"), &vec![v_str("ascii")], &Vec::new())], &Vec::new()));
} }));
    match t374_result {
        Ok(()) => {}
        Err(t375_exc) => {
            let t375_exc = match t375_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t376_matched = false;
            if !t376_matched && py_exc_matches(&t375_exc, &v_tuple(vec![py_attr(&py_load_global(&g_get("_evaluator_encoding.binascii"), "binascii"), "Error"), py_builtin("UnicodeEncodeError")])) {
                t376_matched = true;
                py_current_exc_push(t375_exc.clone());
                let t377_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32hex の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t377_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t376_matched {
                py_raise_value(t375_exc);
            }
        }
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_encoding.base64"), "base64"), "b32hexencode"), &vec![cell_load(&v_data, "data")], &Vec::new()), "decode"), &vec![v_str("ascii")], &Vec::new()), "rstrip"), &vec![v_str("=")], &Vec::new()), &cell_load(&v_core, "core"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列はBase32hex の形ではありません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_data, "data"));
} })
})), ("_hex_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t378_bound = py_bind("_hex_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t378_bound[0].clone());
let v_name = cell(t378_bound[1].clone());
let v_line = cell(t378_bound[2].clone());
let v_stripped = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_stripped = v_stripped.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_stripped, py_call(&py_attr(&cell_load(&v_text, "text"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()), &v_int(2)), { let v_stripped = v_stripped.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_stripped = v_stripped.clone(); {
    let v_char = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_stripped, "stripped")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t379_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_char = v_char.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t379_pull = t379_pull.clone(); let v_stripped = v_stripped.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t380_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t380_item) = t380_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_char, t380_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は16 進数の形ではありません"]))], &Vec::new()));
    }
    let t382_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_stripped = v_stripped.clone(); move || {
    signal_return(py_call(&py_attr(&py_builtin("bytes"), "fromhex"), &vec![cell_load(&v_stripped, "stripped")], &Vec::new()));
} }));
    match t382_result {
        Ok(()) => {}
        Err(t383_exc) => {
            let t383_exc = match t383_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t384_matched = false;
            if !t384_matched && py_exc_matches(&t383_exc, &py_builtin("ValueError")) {
                t384_matched = true;
                py_current_exc_push(t383_exc.clone());
                let t385_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の文字列は16 進数の形ではありません"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t385_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t384_matched {
                py_raise_value(t383_exc);
            }
        }
    }
} })
})), ("_url_bytes", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t386_bound = py_bind("_url_bytes", &["text", "name", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t386_bound[0].clone());
let v_name = cell(t386_bound[1].clone());
let v_line = cell(t386_bound[2].clone());
let v_char = cell(v_unbound());
let v_data = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_position = cell(v_unbound());
py_run_func({ let v_char = v_char.clone(); let v_data = v_data.clone(); let v_digits = v_digits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_position = v_position.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_data, py_call(&py_builtin("bytearray"), &Vec::new(), &Vec::new()));
    cell_store(&v_position, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
        let t388_code = py_run_loop_body({ let v_char = v_char.clone(); let v_text = v_text.clone(); let v_position = v_position.clone(); let v_data = v_data.clone(); let v_digits = v_digits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_char, py_subscript(&cell_load(&v_text, "text"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_char, "char"), &v_str("%"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "extend"), &vec![py_call(&py_attr(&cell_load(&v_char, "char"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new());
        cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        signal_continue();
    }
    cell_store(&v_digits, py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(3)), step: v_none() }))));
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_digits, "digits")], &Vec::new()), &v_int(2)))), { let v_digits = v_digits.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_digits = v_digits.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t389_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t389_pull = t389_pull.clone(); let v_digits = v_digits.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t390_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t390_item) = t390_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t390_item);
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
} }], &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_encoding.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の % の後ろには16 進数を 2 桁書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_data, "data"), "append"), &vec![py_call(&py_builtin("int"), &vec![cell_load(&v_digits, "digits"), v_int(16)], &Vec::new())], &Vec::new());
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(3)));
} });
        if t388_code == 1 { break; }
    }
    signal_return(py_call(&py_builtin("bytes"), &vec![cell_load(&v_data, "data")], &Vec::new()));
} })
}))], t1_class_vars.clone());
    t1_class_vars.borrow_mut().insert("_MORSE_CODES".to_string(), py_dict_literal(vec![(Some(v_str("a")), v_str(".-")), (Some(v_str("b")), v_str("-...")), (Some(v_str("c")), v_str("-.-.")), (Some(v_str("d")), v_str("-..")), (Some(v_str("e")), v_str(".")), (Some(v_str("f")), v_str("..-.")), (Some(v_str("g")), v_str("--.")), (Some(v_str("h")), v_str("....")), (Some(v_str("i")), v_str("..")), (Some(v_str("j")), v_str(".---")), (Some(v_str("k")), v_str("-.-")), (Some(v_str("l")), v_str(".-..")), (Some(v_str("m")), v_str("--")), (Some(v_str("n")), v_str("-.")), (Some(v_str("o")), v_str("---")), (Some(v_str("p")), v_str(".--.")), (Some(v_str("q")), v_str("--.-")), (Some(v_str("r")), v_str(".-.")), (Some(v_str("s")), v_str("...")), (Some(v_str("t")), v_str("-")), (Some(v_str("u")), v_str("..-")), (Some(v_str("v")), v_str("...-")), (Some(v_str("w")), v_str(".--")), (Some(v_str("x")), v_str("-..-")), (Some(v_str("y")), v_str("-.--")), (Some(v_str("z")), v_str("--..")), (Some(v_str("0")), v_str("-----")), (Some(v_str("1")), v_str(".----")), (Some(v_str("2")), v_str("..---")), (Some(v_str("3")), v_str("...--")), (Some(v_str("4")), v_str("....-")), (Some(v_str("5")), v_str(".....")), (Some(v_str("6")), v_str("-....")), (Some(v_str("7")), v_str("--...")), (Some(v_str("8")), v_str("---..")), (Some(v_str("9")), v_str("----.")), (Some(v_str(".")), v_str(".-.-.-")), (Some(v_str(",")), v_str("--..--")), (Some(v_str("?")), v_str("..--..")), (Some(v_str("'")), v_str(".----.")), (Some(v_str("!")), v_str("-.-.--")), (Some(v_str("/")), v_str("-..-.")), (Some(v_str("(")), v_str("-.--.")), (Some(v_str(")")), v_str("-.--.-")), (Some(v_str("&")), v_str(".-...")), (Some(v_str(":")), v_str("---...")), (Some(v_str(";")), v_str("-.-.-.")), (Some(v_str("=")), v_str("-...-")), (Some(v_str("+")), v_str(".-.-.")), (Some(v_str("-")), v_str("-....-")), (Some(v_str("_")), v_str("..--.-")), (Some(v_str("\"")), v_str(".-..-.")), (Some(v_str("@")), v_str(".--.-."))]));
    g_set("_evaluator_encoding._EncodingMixin", t391_class);
}
