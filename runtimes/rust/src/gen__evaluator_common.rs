// 📌 生成コード: src/asl/_evaluator_common.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_common() {
    g_set("_evaluator_common.re", py_module_of("re"));
    g_set("_evaluator_common.Path", py_attr(&py_module_of("pathlib"), "Path"));
    g_set("_evaluator_common.KEYWORDS", py_load_global(&g_get("suggestions.KEYWORDS"), "KEYWORDS"));
    g_set("_evaluator_common._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t2_class = py_make_class("AslRuntimeError", vec![py_builtin("RuntimeError")], vec![], t1_class_vars.clone());
    t1_class_vars.borrow_mut().insert("source_attributed".to_string(), v_bool(false));
    g_set("_evaluator_common.AslRuntimeError", t2_class);
    let t3_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t4_class = py_make_class("InputEndedError", vec![py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError")], vec![], t3_class_vars.clone());
    g_set("_evaluator_common.InputEndedError", t4_class);
    let t5_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t15_class = py_make_class("Environment", vec![], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t6_bound = py_bind("__init__", &["parent"], vec![v_none()], &[], vec![], args, kwargs);
let v_parent = cell(t6_bound[0].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_parent = v_parent.clone(); let v_self = v_self.clone(); move || {
    py_set_attr(&cell_load(&v_self, "self"), "bindings", py_dict_literal(vec![]));
    py_set_attr(&cell_load(&v_self, "self"), "parent", cell_load(&v_parent, "parent"));
} })
})), ("names", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("names", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_names = cell(v_unbound());
py_run_func({ let v_names = v_names.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_names, py_call(&py_builtin("list"), &vec![py_attr(&cell_load(&v_self, "self"), "bindings")], &Vec::new()));
    if py_truthy(&v_bool((!py_is(&py_attr(&cell_load(&v_self, "self"), "parent"), &v_none())))) {
        let _ = py_call(&py_attr(&cell_load(&v_names, "names"), "extend"), &vec![py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "parent"), "names"), &Vec::new(), &Vec::new())], &Vec::new());
    }
    signal_return(cell_load(&v_names, "names"));
} })
})), ("check_define", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("check_define", &["name", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t8_bound[0].clone());
let v_line = cell(t8_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 変数 '", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "' はすでに定義されています"]))], &Vec::new()));
    }
} })
})), ("define", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t9_bound = py_bind("define", &["name", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t9_bound[0].clone());
let v_value = cell(t9_bound[1].clone());
let v_line = cell(t9_bound[2].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "check_define"), &vec![cell_load(&v_name, "name"), cell_load(&v_line, "line")], &Vec::new());
    py_set_item(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name"), &cell_load(&v_value, "value"));
} })
})), ("check_assign", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t10_bound = py_bind("check_assign", &["name", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t10_bound[0].clone());
let v_line = cell(t10_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name")))) {
        signal_return(v_none());
    }
    if py_truthy(&py_and(&v_bool((!py_is(&py_attr(&cell_load(&v_self, "self"), "parent"), &v_none()))), { let v_name = v_name.clone(); let v_self = v_self.clone(); move || v_bool(py_contains(&py_attr(&py_attr(&cell_load(&v_self, "self"), "parent"), "bindings"), &cell_load(&v_name, "name"))) })) {
        signal_return(v_none());
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 変数 '", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "' は定義されていません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_common._suggestion"), "_suggestion"), &vec![cell_load(&v_name, "name"), v_list(py_arg_list(vec![ArgPart::Star(py_call(&py_attr(&cell_load(&v_self, "self"), "names"), &Vec::new(), &Vec::new())), ArgPart::Star(py_load_global(&g_get("_evaluator_common.KEYWORDS"), "KEYWORDS"))]))], &Vec::new()), 0, "")]))], &Vec::new()));
} })
})), ("assign", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t11_bound = py_bind("assign", &["name", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t11_bound[0].clone());
let v_value = cell(t11_bound[1].clone());
let v_line = cell(t11_bound[2].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name")))) {
        py_set_item(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name"), &cell_load(&v_value, "value"));
        signal_return(v_none());
    }
    if py_truthy(&py_and(&v_bool((!py_is(&py_attr(&cell_load(&v_self, "self"), "parent"), &v_none()))), { let v_name = v_name.clone(); let v_self = v_self.clone(); move || v_bool(py_contains(&py_attr(&py_attr(&cell_load(&v_self, "self"), "parent"), "bindings"), &cell_load(&v_name, "name"))) })) {
        py_set_item(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name"), &cell_load(&v_value, "value"));
        signal_return(v_none());
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 変数 '", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "' は定義されていません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_common._suggestion"), "_suggestion"), &vec![cell_load(&v_name, "name"), v_list(py_arg_list(vec![ArgPart::Star(py_call(&py_attr(&cell_load(&v_self, "self"), "names"), &Vec::new(), &Vec::new())), ArgPart::Star(py_load_global(&g_get("_evaluator_common.KEYWORDS"), "KEYWORDS"))]))], &Vec::new()), 0, "")]))], &Vec::new()));
} })
})), ("lookup", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t12_bound = py_bind("lookup", &["name", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t12_bound[0].clone());
let v_line = cell(t12_bound[1].clone());
let v_self = cell(self_value.clone());
let v_scope = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_scope = v_scope.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name")))) {
        signal_return(py_subscript(&py_attr(&cell_load(&v_self, "self"), "bindings"), &cell_load(&v_name, "name")));
    }
    cell_store(&v_scope, py_attr(&cell_load(&v_self, "self"), "parent"));
    while py_truthy(&v_bool((!py_is(&cell_load(&v_scope, "scope"), &v_none())))) {
        let t14_code = py_run_loop_body({ let v_name = v_name.clone(); let v_scope = v_scope.clone(); move || {
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_scope, "scope"), "bindings"), &cell_load(&v_name, "name")))) {
        signal_return(py_subscript(&py_attr(&cell_load(&v_scope, "scope"), "bindings"), &cell_load(&v_name, "name")));
    }
    cell_store(&v_scope, py_attr(&cell_load(&v_scope, "scope"), "parent"));
} });
        if t14_code == 1 { break; }
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 変数 '", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "' は定義されていません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_common._suggestion"), "_suggestion"), &vec![cell_load(&v_name, "name"), v_list(py_arg_list(vec![ArgPart::Star(py_call(&py_attr(&cell_load(&v_self, "self"), "names"), &Vec::new(), &Vec::new())), ArgPart::Star(py_load_global(&g_get("_evaluator_common.KEYWORDS"), "KEYWORDS"))]))], &Vec::new()), 0, "")]))], &Vec::new()));
} })
}))], t5_class_vars.clone());
    g_set("_evaluator_common.Environment", t15_class);
    let t16_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t18_class = py_make_class("_BreakSignal", vec![py_builtin("Exception")], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t17_bound = py_bind("__init__", &["line"], vec![], &[], vec![], args, kwargs);
let v_line = cell(t17_bound[0].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); move || {
    let _ = py_call(&py_attr(&py_super_of(&py_load_global(&g_get("_evaluator_common._BreakSignal"), "_BreakSignal"), &cell_load(&v_self, "self")), "__init__"), &Vec::new(), &Vec::new());
    py_set_attr(&cell_load(&v_self, "self"), "line", cell_load(&v_line, "line"));
} })
}))], t16_class_vars.clone());
    g_set("_evaluator_common._BreakSignal", t18_class);
    let t19_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t21_class = py_make_class("_ContinueSignal", vec![py_builtin("Exception")], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t20_bound = py_bind("__init__", &["line"], vec![], &[], vec![], args, kwargs);
let v_line = cell(t20_bound[0].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); move || {
    let _ = py_call(&py_attr(&py_super_of(&py_load_global(&g_get("_evaluator_common._ContinueSignal"), "_ContinueSignal"), &cell_load(&v_self, "self")), "__init__"), &Vec::new(), &Vec::new());
    py_set_attr(&cell_load(&v_self, "self"), "line", cell_load(&v_line, "line"));
} })
}))], t19_class_vars.clone());
    g_set("_evaluator_common._ContinueSignal", t21_class);
    let t22_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t24_class = py_make_class("_ServeSignal", vec![py_builtin("Exception")], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t23_bound = py_bind("__init__", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t23_bound[0].clone());
let v_line = cell(t23_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    let _ = py_call(&py_attr(&py_super_of(&py_load_global(&g_get("_evaluator_common._ServeSignal"), "_ServeSignal"), &cell_load(&v_self, "self")), "__init__"), &Vec::new(), &Vec::new());
    py_set_attr(&cell_load(&v_self, "self"), "value", cell_load(&v_value, "value"));
    py_set_attr(&cell_load(&v_self, "self"), "line", cell_load(&v_line, "line"));
} })
}))], t22_class_vars.clone());
    g_set("_evaluator_common._ServeSignal", t24_class);
    g_set("_evaluator_common._NO_VALUE", py_call(&py_builtin("object"), &Vec::new(), &Vec::new()));
    g_set("_evaluator_common._WHILE_LIMIT", v_int(1000000));
    g_set("_evaluator_common._WAIT_LIMIT", v_int(3600));
    g_set("_evaluator_common._WEEKDAY_NAMES", v_tuple(vec![v_str("月曜日"), v_str("火曜日"), v_str("水曜日"), v_str("木曜日"), v_str("金曜日"), v_str("土曜日"), v_str("日曜日")]));
    g_set("_evaluator_common._DATE_TEXT", py_call(&py_attr(&py_load_global(&g_get("_evaluator_common.re"), "re"), "compile"), &vec![v_str("(\\d{4})-(\\d{2})-(\\d{2})(?:[ T](\\d{2}):(\\d{2}):(\\d{2}))?")], &Vec::new()));
    g_set("_evaluator_common._TIME_TEXT", py_call(&py_attr(&py_load_global(&g_get("_evaluator_common.re"), "re"), "compile"), &vec![v_str("(\\d{2}):(\\d{2})(?::(\\d{2}))?")], &Vec::new()));
    g_set("_evaluator_common._MASK64", py_bin_op("-", &py_bin_op("<<", &v_int(1), &v_int(64)), &v_int(1)));
    g_set("_evaluator_common._NUMBER_TEXT", py_call(&py_attr(&py_load_global(&g_get("_evaluator_common.re"), "re"), "compile"), &vec![v_str("[+-]?(?:[0-9]+(?:\\.[0-9]*)?|\\.[0-9]+)")], &Vec::new()));
    g_set("_evaluator_common._FORMAT_SPEC", py_call(&py_attr(&py_load_global(&g_get("_evaluator_common.re"), "re"), "compile"), &vec![v_str("(?:(.)?([<>^]))?([+\\- ])?(0)?([0-9]*)(,)?(?:\\.([0-9]+))?([fd%s])?"), py_attr(&py_load_global(&g_get("_evaluator_common.re"), "re"), "DOTALL")], &Vec::new()));
    g_set("_evaluator_common._FORMAT_WIDTH_LIMIT", v_int(1000));
    g_set("_evaluator_common._FORMAT_PRECISION_LIMIT", v_int(100));
    g_set("_evaluator_common._TEXT_RESULT_LIMIT", v_int(1000000));
    g_set("_evaluator_common._LIST_RESULT_LIMIT", v_int(1000000));
    g_set("_evaluator_common._PATTERN_LIMIT", v_int(500));
    g_set("_evaluator_common._PATTERN_TEXT_LIMIT", v_int(100000));
    g_set("_evaluator_common._PATTERN_REPEAT_LIMIT", v_int(1000));
    g_set("_evaluator_common._PATTERN_RESULT_LIMIT", v_int(100000));
    g_set("_evaluator_common._ENCODING_LIMIT", py_load_global(&g_get("_evaluator_common._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"));
    g_set("_evaluator_common._BASE58_LIMIT", v_int(4096));
    g_set("_evaluator_common._BASE58_ALPHABET", v_str("123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"));
    g_set("_evaluator_common._Z85_ALPHABET", v_str("0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#"));
    g_set("_evaluator_common._BASE45_ALPHABET", v_str("0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:"));
    g_set("_evaluator_common._BASE62_ALPHABET", v_str("0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"));
    g_set("_evaluator_common._BASE32_CROCKFORD_ALPHABET", v_str("0123456789ABCDEFGHJKMNPQRSTVWXYZ"));
    g_set("_evaluator_common._BASE36_ALPHABET", v_str("0123456789abcdefghijklmnopqrstuvwxyz"));
    g_set("_evaluator_common._BASE91_ALPHABET", v_str("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&()*+,./:;<=>?@[]^_`{|}~\""));
    g_set("_evaluator_common._XX_ALPHABET", v_str("+-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"));
    g_set("_evaluator_common._URL_SAFE", py_call(&py_builtin("frozenset"), &vec![v_str("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.~")], &Vec::new()));
    g_set("_evaluator_common._path_suffix", py_func("_path_suffix", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("_path_suffix", &["path"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t25_bound[0].clone());
let v_suffix = cell(v_unbound());
py_run_func({ let v_path = v_path.clone(); let v_suffix = v_suffix.clone(); move || {
    cell_store(&v_suffix, py_attr(&cell_load(&v_path, "path"), "suffix"));
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_suffix, "suffix"), &v_str(".")))), move || v_str(""), { let v_suffix = v_suffix.clone(); move || cell_load(&v_suffix, "suffix") }));
} })
}));
    g_set("_evaluator_common._is_number", py_func("_is_number", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t26_bound = py_bind("_is_number", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t26_bound[0].clone());
py_run_func({ let v_value = v_value.clone(); move || {
    signal_return(py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("int"), py_builtin("float")])], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("bool")], &Vec::new()))) }));
} })
}));
}
