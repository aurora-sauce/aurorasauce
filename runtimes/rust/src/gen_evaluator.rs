// 📌 生成コード: src/asl/evaluator.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, non_snake_case, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init_evaluator() {
    g_set("evaluator.datetime", py_module_of("datetime"));
    g_set("evaluator.math", py_module_of("math"));
    g_set("evaluator.os", py_module_of("os"));
    g_set("evaluator.re", py_module_of("re"));
    g_set("evaluator.secrets", py_module_of("secrets"));
    g_set("evaluator.time", py_module_of("time"));
    g_set("evaluator.Callable", v_none());
    g_set("evaluator.Iterable", v_none());
    g_set("evaluator.Mapping", v_none());
    g_set("evaluator.ROUND_HALF_UP", py_attr(&py_module_of("decimal"), "ROUND_HALF_UP"));
    g_set("evaluator.Decimal", py_attr(&py_module_of("decimal"), "Decimal"));
    g_set("evaluator.localcontext", py_attr(&py_module_of("decimal"), "localcontext"));
    g_set("evaluator.Path", py_attr(&py_module_of("pathlib"), "Path"));
    g_set("evaluator._BUILTIN_ARITY", py_load_global(&g_get("_evaluator_arity._BUILTIN_ARITY"), "_BUILTIN_ARITY"));
    g_set("evaluator._BuiltinMixin", py_load_global(&g_get("_evaluator_builtin._BuiltinMixin"), "_BuiltinMixin"));
    g_set("evaluator._COLLECTION_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._COLLECTION_BUILTINS"), "_COLLECTION_BUILTINS"));
    g_set("evaluator._DATE_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._DATE_BUILTINS"), "_DATE_BUILTINS"));
    g_set("evaluator._ENCODING_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._ENCODING_BUILTINS"), "_ENCODING_BUILTINS"));
    g_set("evaluator._FILE_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._FILE_BUILTINS"), "_FILE_BUILTINS"));
    g_set("evaluator._LIST_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._LIST_BUILTINS"), "_LIST_BUILTINS"));
    g_set("evaluator._PATTERN_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._PATTERN_BUILTINS"), "_PATTERN_BUILTINS"));
    g_set("evaluator._RANDOM_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._RANDOM_BUILTINS"), "_RANDOM_BUILTINS"));
    g_set("evaluator._STATISTICS_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._STATISTICS_BUILTINS"), "_STATISTICS_BUILTINS"));
    g_set("evaluator._TYPE_BUILTINS", py_load_global(&g_get("_evaluator_builtin_groups._TYPE_BUILTINS"), "_TYPE_BUILTINS"));
    g_set("evaluator._CollectionMixin", py_load_global(&g_get("_evaluator_collection._CollectionMixin"), "_CollectionMixin"));
    g_set("evaluator._BASE32_CROCKFORD_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE32_CROCKFORD_ALPHABET"), "_BASE32_CROCKFORD_ALPHABET"));
    g_set("evaluator._BASE36_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE36_ALPHABET"), "_BASE36_ALPHABET"));
    g_set("evaluator._BASE45_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE45_ALPHABET"), "_BASE45_ALPHABET"));
    g_set("evaluator._BASE58_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE58_ALPHABET"), "_BASE58_ALPHABET"));
    g_set("evaluator._BASE58_LIMIT", py_load_global(&g_get("_evaluator_common._BASE58_LIMIT"), "_BASE58_LIMIT"));
    g_set("evaluator._BASE62_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE62_ALPHABET"), "_BASE62_ALPHABET"));
    g_set("evaluator._BASE91_ALPHABET", py_load_global(&g_get("_evaluator_common._BASE91_ALPHABET"), "_BASE91_ALPHABET"));
    g_set("evaluator._DATE_TEXT", py_load_global(&g_get("_evaluator_common._DATE_TEXT"), "_DATE_TEXT"));
    g_set("evaluator._ENCODING_LIMIT", py_load_global(&g_get("_evaluator_common._ENCODING_LIMIT"), "_ENCODING_LIMIT"));
    g_set("evaluator._FORMAT_PRECISION_LIMIT", py_load_global(&g_get("_evaluator_common._FORMAT_PRECISION_LIMIT"), "_FORMAT_PRECISION_LIMIT"));
    g_set("evaluator._FORMAT_SPEC", py_load_global(&g_get("_evaluator_common._FORMAT_SPEC"), "_FORMAT_SPEC"));
    g_set("evaluator._FORMAT_WIDTH_LIMIT", py_load_global(&g_get("_evaluator_common._FORMAT_WIDTH_LIMIT"), "_FORMAT_WIDTH_LIMIT"));
    g_set("evaluator._LIST_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"));
    g_set("evaluator._MASK64", py_load_global(&g_get("_evaluator_common._MASK64"), "_MASK64"));
    g_set("evaluator._NO_VALUE", py_load_global(&g_get("_evaluator_common._NO_VALUE"), "_NO_VALUE"));
    g_set("evaluator._NUMBER_TEXT", py_load_global(&g_get("_evaluator_common._NUMBER_TEXT"), "_NUMBER_TEXT"));
    g_set("evaluator._PATTERN_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_LIMIT"), "_PATTERN_LIMIT"));
    g_set("evaluator._PATTERN_REPEAT_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_REPEAT_LIMIT"), "_PATTERN_REPEAT_LIMIT"));
    g_set("evaluator._PATTERN_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_RESULT_LIMIT"), "_PATTERN_RESULT_LIMIT"));
    g_set("evaluator._PATTERN_TEXT_LIMIT", py_load_global(&g_get("_evaluator_common._PATTERN_TEXT_LIMIT"), "_PATTERN_TEXT_LIMIT"));
    g_set("evaluator._TEXT_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._TEXT_RESULT_LIMIT"), "_TEXT_RESULT_LIMIT"));
    g_set("evaluator._TIME_TEXT", py_load_global(&g_get("_evaluator_common._TIME_TEXT"), "_TIME_TEXT"));
    g_set("evaluator._URL_SAFE", py_load_global(&g_get("_evaluator_common._URL_SAFE"), "_URL_SAFE"));
    g_set("evaluator._WAIT_LIMIT", py_load_global(&g_get("_evaluator_common._WAIT_LIMIT"), "_WAIT_LIMIT"));
    g_set("evaluator._WEEKDAY_NAMES", py_load_global(&g_get("_evaluator_common._WEEKDAY_NAMES"), "_WEEKDAY_NAMES"));
    g_set("evaluator._WHILE_LIMIT", py_load_global(&g_get("_evaluator_common._WHILE_LIMIT"), "_WHILE_LIMIT"));
    g_set("evaluator._XX_ALPHABET", py_load_global(&g_get("_evaluator_common._XX_ALPHABET"), "_XX_ALPHABET"));
    g_set("evaluator._Z85_ALPHABET", py_load_global(&g_get("_evaluator_common._Z85_ALPHABET"), "_Z85_ALPHABET"));
    g_set("evaluator.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("evaluator.Environment", py_load_global(&g_get("_evaluator_common.Environment"), "Environment"));
    g_set("evaluator.InputEndedError", py_load_global(&g_get("_evaluator_common.InputEndedError"), "InputEndedError"));
    g_set("evaluator._BreakSignal", py_load_global(&g_get("_evaluator_common._BreakSignal"), "_BreakSignal"));
    g_set("evaluator._ContinueSignal", py_load_global(&g_get("_evaluator_common._ContinueSignal"), "_ContinueSignal"));
    g_set("evaluator._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("evaluator._path_suffix", py_load_global(&g_get("_evaluator_common._path_suffix"), "_path_suffix"));
    g_set("evaluator._ServeSignal", py_load_global(&g_get("_evaluator_common._ServeSignal"), "_ServeSignal"));
    g_set("evaluator._DataFormatMixin", py_load_global(&g_get("_evaluator_data_format._DataFormatMixin"), "_DataFormatMixin"));
    g_set("evaluator._DateMixin", py_load_global(&g_get("_evaluator_date._DateMixin"), "_DateMixin"));
    g_set("evaluator._DictMixin", py_load_global(&g_get("_evaluator_dict._DictMixin"), "_DictMixin"));
    g_set("evaluator._DictExpansionMixin", py_load_global(&g_get("_evaluator_dict_expansion._DictExpansionMixin"), "_DictExpansionMixin"));
    g_set("evaluator._EncodingMixin", py_load_global(&g_get("_evaluator_encoding._EncodingMixin"), "_EncodingMixin"));
    g_set("evaluator._FileMixin", py_load_global(&g_get("_evaluator_file._FileMixin"), "_FileMixin"));
    g_set("evaluator._FileExpansionMixin", py_load_global(&g_get("_evaluator_file_expansion._FileExpansionMixin"), "_FileExpansionMixin"));
    g_set("evaluator._JsonCsvMixin", py_load_global(&g_get("_evaluator_json_csv._JsonCsvMixin"), "_JsonCsvMixin"));
    g_set("evaluator._ListMixin", py_load_global(&g_get("_evaluator_list._ListMixin"), "_ListMixin"));
    g_set("evaluator._ListExpansionMixin", py_load_global(&g_get("_evaluator_list_expansion._ListExpansionMixin"), "_ListExpansionMixin"));
    g_set("evaluator._NumericMixin", py_load_global(&g_get("_evaluator_numeric._NumericMixin"), "_NumericMixin"));
    g_set("evaluator._NumericExpansionMixin", py_load_global(&g_get("_evaluator_numeric_expansion._NumericExpansionMixin"), "_NumericExpansionMixin"));
    g_set("evaluator._PatternMixin", py_load_global(&g_get("_evaluator_pattern._PatternMixin"), "_PatternMixin"));
    g_set("evaluator._RandomMixin", py_load_global(&g_get("_evaluator_random._RandomMixin"), "_RandomMixin"));
    g_set("evaluator._RandomDistributionMixin", py_load_global(&g_get("_evaluator_random_distribution._RandomDistributionMixin"), "_RandomDistributionMixin"));
    g_set("evaluator._StatisticsMixin", py_load_global(&g_get("_evaluator_statistics._StatisticsMixin"), "_StatisticsMixin"));
    g_set("evaluator._StatisticsCalcMixin", py_load_global(&g_get("_evaluator_statistics_calc._StatisticsCalcMixin"), "_StatisticsCalcMixin"));
    g_set("evaluator._StringMixin", py_load_global(&g_get("_evaluator_string._StringMixin"), "_StringMixin"));
    g_set("evaluator.AddStatement", py_load_global(&g_get("ast.AddStatement"), "AddStatement"));
    g_set("evaluator.AskExpr", py_load_global(&g_get("ast.AskExpr"), "AskExpr"));
    g_set("evaluator.AssignStatement", py_load_global(&g_get("ast.AssignStatement"), "AssignStatement"));
    g_set("evaluator.BinaryExpr", py_load_global(&g_get("ast.BinaryExpr"), "BinaryExpr"));
    g_set("evaluator.BoolLiteral", py_load_global(&g_get("ast.BoolLiteral"), "BoolLiteral"));
    g_set("evaluator.BreakStatement", py_load_global(&g_get("ast.BreakStatement"), "BreakStatement"));
    g_set("evaluator.CallExpr", py_load_global(&g_get("ast.CallExpr"), "CallExpr"));
    g_set("evaluator.CallStatement", py_load_global(&g_get("ast.CallStatement"), "CallStatement"));
    g_set("evaluator.ContinueStatement", py_load_global(&g_get("ast.ContinueStatement"), "ContinueStatement"));
    g_set("evaluator.DictLiteral", py_load_global(&g_get("ast.DictLiteral"), "DictLiteral"));
    g_set("evaluator.ExprStatement", py_load_global(&g_get("ast.ExprStatement"), "ExprStatement"));
    g_set("evaluator.Identifier", py_load_global(&g_get("ast.Identifier"), "Identifier"));
    g_set("evaluator.IfStatement", py_load_global(&g_get("ast.IfStatement"), "IfStatement"));
    g_set("evaluator.ImportStatement", py_load_global(&g_get("ast.ImportStatement"), "ImportStatement"));
    g_set("evaluator.IndexAssignStatement", py_load_global(&g_get("ast.IndexAssignStatement"), "IndexAssignStatement"));
    g_set("evaluator.IndexExpr", py_load_global(&g_get("ast.IndexExpr"), "IndexExpr"));
    g_set("evaluator.ListLiteral", py_load_global(&g_get("ast.ListLiteral"), "ListLiteral"));
    g_set("evaluator.NumberLiteral", py_load_global(&g_get("ast.NumberLiteral"), "NumberLiteral"));
    g_set("evaluator.RecipeDef", py_load_global(&g_get("ast.RecipeDef"), "RecipeDef"));
    g_set("evaluator.RepeatStatement", py_load_global(&g_get("ast.RepeatStatement"), "RepeatStatement"));
    g_set("evaluator.SayStatement", py_load_global(&g_get("ast.SayStatement"), "SayStatement"));
    g_set("evaluator.ServeStatement", py_load_global(&g_get("ast.ServeStatement"), "ServeStatement"));
    g_set("evaluator.StringLiteral", py_load_global(&g_get("ast.StringLiteral"), "StringLiteral"));
    g_set("evaluator.TryStatement", py_load_global(&g_get("ast.TryStatement"), "TryStatement"));
    g_set("evaluator.WhileStatement", py_load_global(&g_get("ast.WhileStatement"), "WhileStatement"));
    g_set("evaluator.Lexer", py_load_global(&g_get("lexer.Lexer"), "Lexer"));
    g_set("evaluator.Parser", py_load_global(&g_get("parser.Parser"), "Parser"));
    g_set("evaluator.KEYWORDS", py_load_global(&g_get("suggestions.KEYWORDS"), "KEYWORDS"));
    g_set("evaluator._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t199_class = py_make_class("Evaluator", vec![py_load_global(&g_get("evaluator._BuiltinMixin"), "_BuiltinMixin"), py_load_global(&g_get("evaluator._ListMixin"), "_ListMixin"), py_load_global(&g_get("evaluator._StatisticsMixin"), "_StatisticsMixin"), py_load_global(&g_get("evaluator._StatisticsCalcMixin"), "_StatisticsCalcMixin"), py_load_global(&g_get("evaluator._CollectionMixin"), "_CollectionMixin"), py_load_global(&g_get("evaluator._ListExpansionMixin"), "_ListExpansionMixin"), py_load_global(&g_get("evaluator._DictMixin"), "_DictMixin"), py_load_global(&g_get("evaluator._DictExpansionMixin"), "_DictExpansionMixin"), py_load_global(&g_get("evaluator._JsonCsvMixin"), "_JsonCsvMixin"), py_load_global(&g_get("evaluator._DataFormatMixin"), "_DataFormatMixin"), py_load_global(&g_get("evaluator._PatternMixin"), "_PatternMixin"), py_load_global(&g_get("evaluator._EncodingMixin"), "_EncodingMixin"), py_load_global(&g_get("evaluator._FileMixin"), "_FileMixin"), py_load_global(&g_get("evaluator._FileExpansionMixin"), "_FileExpansionMixin"), py_load_global(&g_get("evaluator._DateMixin"), "_DateMixin"), py_load_global(&g_get("evaluator._RandomMixin"), "_RandomMixin"), py_load_global(&g_get("evaluator._RandomDistributionMixin"), "_RandomDistributionMixin"), py_load_global(&g_get("evaluator._NumericMixin"), "_NumericMixin"), py_load_global(&g_get("evaluator._NumericExpansionMixin"), "_NumericExpansionMixin"), py_load_global(&g_get("evaluator._StringMixin"), "_StringMixin")], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("__init__", &["input_fn", "seed", "source_path", "clock", "arguments", "environ", "sleeper"], vec![v_none(), v_none(), v_none(), v_none(), v_none(), v_none(), v_none()], &[], vec![], args, kwargs);
let v_input_fn = cell(t2_bound[0].clone());
let v_seed = cell(t2_bound[1].clone());
let v_source_path = cell(t2_bound[2].clone());
let v_clock = cell(t2_bound[3].clone());
let v_arguments = cell(t2_bound[4].clone());
let v_environ = cell(t2_bound[5].clone());
let v_sleeper = cell(t2_bound[6].clone());
let v_self = cell(self_value.clone());
let v_main_path = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
py_set_attr(&cell_load(&v_self, "self"), "_input", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_input_fn, "input_fn"), &v_none()))), move || py_builtin("input"), { let v_input_fn = v_input_fn.clone(); move || cell_load(&v_input_fn, "input_fn") }));
py_set_attr(&cell_load(&v_self, "self"), "_clock", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_clock, "clock"), &v_none()))), move || py_attr(&py_attr(&py_load_global(&g_get("evaluator.datetime"), "datetime"), "datetime"), "now"), { let v_clock = v_clock.clone(); move || cell_load(&v_clock, "clock") }));
py_set_attr(&cell_load(&v_self, "self"), "_arguments", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_arguments, "arguments"), &v_none()))), move || v_list(vec![]), { let v_arguments = v_arguments.clone(); move || py_call_no_kw(&py_builtin("list"), &[cell_load(&v_arguments, "arguments")]) }));
py_set_attr(&cell_load(&v_self, "self"), "_environ", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_environ, "environ"), &v_none()))), v_none, { let v_environ = v_environ.clone(); move || py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_environ, "environ")]) }));
py_set_attr(&cell_load(&v_self, "self"), "_sleeper", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_sleeper, "sleeper"), &v_none()))), move || py_attr(&py_load_global(&g_get("evaluator.time"), "time"), "sleep"), { let v_sleeper = v_sleeper.clone(); move || cell_load(&v_sleeper, "sleeper") }));
py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_seed, "seed"), &v_none()))), move || py_call_method_no_kw(&py_load_global(&g_get("evaluator.secrets"), "secrets"), "randbits", &[v_int(64)]), { let v_seed = v_seed.clone(); move || py_bin_op("&", &cell_load(&v_seed, "seed"), &py_load_global(&g_get("evaluator._MASK64"), "_MASK64")) }));
py_set_attr(&cell_load(&v_self, "self"), "env", py_call_no_kw(&py_load_global(&g_get("evaluator.Environment"), "Environment"), &[]));
py_set_attr(&cell_load(&v_self, "self"), "recipes", py_dict_literal(vec![]));
cell_store(&v_main_path, py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_source_path, "source_path"), &v_none()))), v_none, { let v_source_path = v_source_path.clone(); move || py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("evaluator.Path"), "Path"), &[cell_load(&v_source_path, "source_path")]), "resolve", &[]) }));
py_set_attr(&cell_load(&v_self, "self"), "_import_stack", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_main_path, "main_path"), &v_none()))), move || v_list(vec![]), { let v_main_path = v_main_path.clone(); let v_self = v_self.clone(); move || v_list(vec![v_tuple(vec![cell_load(&v_main_path, "main_path"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_identity", &[cell_load(&v_main_path, "main_path")])])]) }));
py_set_attr(&cell_load(&v_self, "self"), "_imported", py_call_no_kw(&py_builtin("set"), &[]));
py_set_attr(&cell_load(&v_self, "self"), "_dir_stack", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_main_path, "main_path"), &v_none()))), move || v_list(vec![]), { let v_main_path = v_main_path.clone(); move || v_list(vec![py_attr(&cell_load(&v_main_path, "main_path"), "parent")]) }));
py_set_attr(&cell_load(&v_self, "self"), "_source_stack", v_list(vec![v_none()]));
py_set_attr(&cell_load(&v_self, "self"), "_recipe_sources", py_dict_literal(vec![]));
v_none()
})), ("evaluate", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t3_bound = py_bind("evaluate", &["statements"], vec![], &[], vec![], args, kwargs);
let v_statements = cell(t3_bound[0].clone());
let v_self = cell(self_value.clone());
let v_signal = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t5_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statements = v_statements.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[cell_load(&v_statements, "statements"), py_attr(&cell_load(&v_self, "self"), "env")]);
} }));
match t5_result {
    Ok(()) => {}
    Err(t6_exc) => {
        let t6_exc = match t6_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t7_matched = false;
        if !t7_matched && py_exc_matches(&t6_exc, &v_tuple(vec![py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal"), py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal")])) {
            t7_matched = true;
            py_current_exc_push(t6_exc.clone());
            cell_store(&v_signal, t6_exc.clone());
            let t8_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_signal = v_signal.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_signal, "signal"), "line"), 0, ""), ": break / continue は繰り返し（repeat / while）の中で使ってください"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_signal, v_unbound());
            if let Err(payload) = t8_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t7_matched && py_exc_matches(&t6_exc, &py_load_global(&g_get("evaluator._ServeSignal"), "_ServeSignal")) {
            t7_matched = true;
            py_current_exc_push(t6_exc.clone());
            cell_store(&v_signal, t6_exc.clone());
            let t9_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_signal = v_signal.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_signal, "signal"), "line"), 0, ""), ": serve はレシピの中で使ってください"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_signal, v_unbound());
            if let Err(payload) = t9_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t7_matched {
            py_raise_value(t6_exc);
        }
    }
}
v_none()
})), ("_execute_all", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t10_bound = py_bind("_execute_all", &["statements", "env"], vec![], &[], vec![], args, kwargs);
let v_statements = cell(t10_bound[0].clone());
let v_env = cell(t10_bound[1].clone());
let v_self = cell(self_value.clone());
let v_statement = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t11_iter = py_iterate(&cell_load(&v_statements, "statements"));
loop {
    let Some(t13_item) = py_iter_next(&t11_iter) else { break; };
    cell_store(&v_statement, t13_item);
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute", &[cell_load(&v_statement, "statement"), cell_load(&v_env, "env")]);
}
v_none()
})), ("_execute", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t14_bound = py_bind("_execute", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t14_bound[0].clone());
let v_env = cell(t14_bound[1].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.SayStatement"), "SayStatement")])) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")]));
    let _ = py_call_no_kw(&py_builtin("print"), &[v_string(py_fstr(&["AURORA: ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_value, "value")]), 0, "")]))]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.AddStatement"), "AddStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_env, "env"), "check_define", &[py_attr(&cell_load(&v_statement, "statement"), "name"), py_attr(&cell_load(&v_statement, "statement"), "line")]);
    let _ = py_call_method_no_kw(&cell_load(&v_env, "env"), "define", &[py_attr(&cell_load(&v_statement, "statement"), "name"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")]), py_attr(&cell_load(&v_statement, "statement"), "line")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.AssignStatement"), "AssignStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_env, "env"), "check_assign", &[py_attr(&cell_load(&v_statement, "statement"), "name"), py_attr(&cell_load(&v_statement, "statement"), "line")]);
    let _ = py_call_method_no_kw(&cell_load(&v_env, "env"), "assign", &[py_attr(&cell_load(&v_statement, "statement"), "name"), py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")]), py_attr(&cell_load(&v_statement, "statement"), "line")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.IndexAssignStatement"), "IndexAssignStatement")])) {
    cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "target"), cell_load(&v_env, "env")]));
    cell_store(&v_index, py_call_method(&cell_load(&v_self, "self"), "_checked_index", &[cell_load(&v_target, "target"), py_attr(&cell_load(&v_statement, "statement"), "index"), cell_load(&v_env, "env"), py_attr(&cell_load(&v_statement, "statement"), "line")], &py_kwargs(vec![(Some("for_assign"), v_bool(true))])));
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), py_builtin("str")])) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": 文字列の文字は書き換えられません（replace で新しい文字列を作ってください）"]))]));
    }
    py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])])), &v_none());
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")]));
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), py_builtin("list")]), { let v_index = v_index.clone(); let v_target = v_target.clone(); move || v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_index, "index"), py_builtin("int")]), { let v_index = v_index.clone(); let v_target = v_target.clone(); move || {
    let t15_cmp = v_int(0);
    let mut t16_cmp_result = true;
    let t17_cmp = if t16_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t16_cmp_result && !py_compare_op("<=", &t15_cmp, &t17_cmp) { t16_cmp_result = false; }
    let t18_cmp = if t16_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]) } else { v_none() };
    if t16_cmp_result && !py_compare_op("<", &t17_cmp, &t18_cmp) { t16_cmp_result = false; }
    v_bool(t16_cmp_result)
} }))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": 添字 ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
    }
    py_set_item(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"), &cell_load(&v_value, "value"));
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.IfStatement"), "IfStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_if", &[cell_load(&v_statement, "statement"), cell_load(&v_env, "env")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.RepeatStatement"), "RepeatStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_repeat", &[cell_load(&v_statement, "statement"), cell_load(&v_env, "env")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.RecipeDef"), "RecipeDef")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_define_recipe", &[cell_load(&v_statement, "statement")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ImportStatement"), "ImportStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_import", &[cell_load(&v_statement, "statement"), cell_load(&v_env, "env")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.CallStatement"), "CallStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_call", &[py_attr(&cell_load(&v_statement, "statement"), "call"), cell_load(&v_env, "env")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ExprStatement"), "ExprStatement")])) {
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[py_attr(&cell_load(&v_statement, "statement"), "expression"), py_load_global(&g_get("evaluator.CallExpr"), "CallExpr")])) {
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_call", &[py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")]));
        if py_truthy(&v_bool(!py_is(&cell_load(&v_value, "value"), &py_load_global(&g_get("evaluator._NO_VALUE"), "_NO_VALUE")))) {
            let _ = py_call_no_kw(&py_builtin("print"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_value, "value")])]);
        }
        return v_none();
    }
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")]));
    let _ = py_call_no_kw(&py_builtin("print"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_value, "value")])]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.TryStatement"), "TryStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_try", &[cell_load(&v_statement, "statement"), cell_load(&v_env, "env")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.WhileStatement"), "WhileStatement")])) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_while", &[cell_load(&v_statement, "statement"), cell_load(&v_env, "env")]);
    return v_none();
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.BreakStatement"), "BreakStatement")])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal"), &[py_attr(&cell_load(&v_statement, "statement"), "line")]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ContinueStatement"), "ContinueStatement")])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal"), &[py_attr(&cell_load(&v_statement, "statement"), "line")]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ServeStatement"), "ServeStatement")])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator._ServeSignal"), "_ServeSignal"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")]), py_attr(&cell_load(&v_statement, "statement"), "line")]));
}
py_raise_obj(&py_call_no_kw(&py_builtin("RuntimeError"), &[v_str("unknown AST node")]));
})), ("_execute_try", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("_execute_try", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t19_bound[0].clone());
let v_env = cell(t19_bound[1].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t21_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_statement, "statement"), "body"), cell_load(&v_env, "env")]);
} }));
match t21_result {
    Ok(()) => {}
    Err(t22_exc) => {
        let t22_exc = match t22_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t23_matched = false;
        if !t23_matched && py_exc_matches(&t22_exc, &py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError")) {
            t23_matched = true;
            py_current_exc_push(t22_exc.clone());
            cell_store(&v_error, t22_exc.clone());
            let t24_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); let v_error = v_error.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_rescue", &[cell_load(&v_statement, "statement"), cell_load(&v_env, "env"), cell_load(&v_error, "error")]);
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t24_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t23_matched {
            py_raise_value(t22_exc);
        }
    }
}
v_none()
})), ("_execute_rescue", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("_execute_rescue", &["statement", "env", "error"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t25_bound[0].clone());
let v_env = cell(t25_bound[1].clone());
let v_error = cell(t25_bound[2].clone());
let v_self = cell(self_value.clone());
let v_had_value = cell(v_unbound());
let v_name = cell(v_unbound());
let v_previous = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_name, py_attr(&cell_load(&v_statement, "statement"), "error_name"));
if py_truthy(&v_bool(py_is(&cell_load(&v_name, "name"), &v_none()))) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_statement, "statement"), "rescue_body"), cell_load(&v_env, "env")]);
    return v_none();
}
cell_store(&v_had_value, v_bool(py_contains(&py_attr(&cell_load(&v_env, "env"), "bindings"), &cell_load(&v_name, "name"))));
cell_store(&v_previous, py_call_method_no_kw(&py_attr(&cell_load(&v_env, "env"), "bindings"), "get", &[cell_load(&v_name, "name")]));
py_set_item(&py_attr(&cell_load(&v_env, "env"), "bindings"), &cell_load(&v_name, "name"), &py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]));
let t29_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let t27_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_statement, "statement"), "rescue_body"), cell_load(&v_env, "env")]);
} }));
    match t27_result {
        Ok(()) => {}
        Err(t28_exc) => {
            std::panic::resume_unwind(t28_exc);
        }
    }
} }));
if py_truthy(&cell_load(&v_had_value, "had_value")) {
    py_set_item(&py_attr(&cell_load(&v_env, "env"), "bindings"), &cell_load(&v_name, "name"), &cell_load(&v_previous, "previous"));
} else {
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_env, "env"), "bindings"), "pop", &[cell_load(&v_name, "name"), v_none()]);
}
if let Err(payload) = t29_result {
    std::panic::resume_unwind(payload);
}
v_none()
})), ("_execute_import", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t30_bound = py_bind("_execute_import", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t30_bound[0].clone());
let v_env = cell(t30_bound[1].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_candidate = cell(v_unbound());
let v_chain = cell(v_unbound());
let v_display = cell(v_unbound());
let v_error = cell(v_unbound());
let v_identity = cell(v_unbound());
let v_line = cell(v_unbound());
let v_program = cell(v_unbound());
let v_resolved = cell(v_unbound());
let v_saved_bindings = cell(v_unbound());
let v_saved_imported = cell(v_unbound());
let v_saved_recipes = cell(v_unbound());
let v_saved_sources = cell(v_unbound());
let v_source = cell(v_unbound());
let v_wrapped = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_line, py_attr(&cell_load(&v_statement, "statement"), "line"));
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_attr(&cell_load(&v_statement, "statement"), "path"), "strip", &[])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": import のファイル名は空にできません"]))]));
}
if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_statement, "statement"), "path"), &v_str("\u{0}")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": import のパスに使えない文字が含まれています"]))]));
}
cell_store(&v_candidate, py_call_no_kw(&py_load_global(&g_get("evaluator.Path"), "Path"), &[py_attr(&cell_load(&v_statement, "statement"), "path")]));
if py_truthy(&py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._path_suffix"), "_path_suffix"), &[cell_load(&v_candidate, "candidate")]))), { let v_candidate = v_candidate.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str(""), v_str("."), v_str("..")]), &py_attr(&cell_load(&v_candidate, "candidate"), "name"))) })) {
    cell_store(&v_candidate, py_call_method_no_kw(&cell_load(&v_candidate, "candidate"), "with_suffix", &[v_str(".asl")]));
}
cell_store(&v_base, py_cond(py_truthy(&py_attr(&cell_load(&v_self, "self"), "_dir_stack")), { let v_self = v_self.clone(); move || py_subscript(&py_attr(&cell_load(&v_self, "self"), "_dir_stack"), &py_unary("-", &v_int(1))) }, move || py_call_method_no_kw(&py_load_global(&g_get("evaluator.Path"), "Path"), "cwd", &[])));
cell_store(&v_resolved, py_call_method_no_kw(&py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_candidate, "candidate"), "is_absolute", &[])), { let v_candidate = v_candidate.clone(); move || cell_load(&v_candidate, "candidate") }, { let v_base = v_base.clone(); let v_candidate = v_candidate.clone(); move || py_bin_op("/", &cell_load(&v_base, "base"), &cell_load(&v_candidate, "candidate")) }), "resolve", &[]));
cell_store(&v_identity, py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_identity", &[cell_load(&v_resolved, "resolved")]));
if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "_imported"), &cell_load(&v_identity, "identity")))) {
    return v_none();
}
if py_truthy(&v_bool(py_contains(&{ let v_self = v_self.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t31_iter = py_iterate(&py_attr(&cell_load(&v_self, "self"), "_import_stack"));
    loop {
        let Some(t32_item) = py_iter_next(&t31_iter) else { break; };
        cell_store(&v_item, t32_item);
        items.push(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
    }
    v_list(items)
} }, &cell_load(&v_identity, "identity")))) {
    cell_store(&v_chain, py_call_method_no_kw(&v_str(" → "), "join", &[py_bin_op("+", &{ let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let v_path = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t33_iter = py_iterate(&py_attr(&cell_load(&v_self, "self"), "_import_stack"));
    loop {
        let Some(t34_item) = py_iter_next(&t33_iter) else { break; };
        let t35_unpack = py_unpack(&t34_item, 2);
        cell_store(&v_path, t35_unpack[0].clone());
        cell_store(&v__, t35_unpack[1].clone());
        items.push(py_attr(&cell_load(&v_path, "path"), "name"));
    }
    v_list(items)
} }, &v_list(vec![py_attr(&cell_load(&v_resolved, "resolved"), "name")]))]));
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの取り込みが循環しています（", &py_fstr_value(&cell_load(&v_chain, "chain"), 0, ""), "）"]))]));
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_resolved, "resolved"), "is_dir", &[])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込めません（ディレクトリです）: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))]));
}
let t37_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_source = v_source.clone(); let v_resolved = v_resolved.clone(); move || {
    cell_store(&v_source, py_call_method(&cell_load(&v_resolved, "resolved"), "read_text", &[], &py_kwargs(vec![(Some("encoding"), v_str("utf-8-sig"))])));
} }));
match t37_result {
    Ok(()) => {}
    Err(t38_exc) => {
        let t38_exc = match t38_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t39_matched = false;
        if !t39_matched && py_exc_matches(&t38_exc, &py_builtin("FileNotFoundError")) {
            t39_matched = true;
            py_current_exc_push(t38_exc.clone());
            let t40_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込むファイルが見つかりません: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t40_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t39_matched && py_exc_matches(&t38_exc, &py_builtin("IsADirectoryError")) {
            t39_matched = true;
            py_current_exc_push(t38_exc.clone());
            let t41_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込めません（ディレクトリです）: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t41_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t39_matched && py_exc_matches(&t38_exc, &py_builtin("UnicodeDecodeError")) {
            t39_matched = true;
            py_current_exc_push(t38_exc.clone());
            let t42_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込むファイルの文字コードが UTF-8 ではありません: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t42_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t39_matched && py_exc_matches(&t38_exc, &py_builtin("OSError")) {
            t39_matched = true;
            py_current_exc_push(t38_exc.clone());
            cell_store(&v_error, t38_exc.clone());
            let t43_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込むファイルを開けません: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t43_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t39_matched {
            py_raise_value(t38_exc);
        }
    }
}
cell_store(&v_display, py_call_method_no_kw(&cell_load(&v_self, "self"), "_display_path", &[cell_load(&v_resolved, "resolved")]));
let t45_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_program = v_program.clone(); let v_source = v_source.clone(); move || {
    cell_store(&v_program, py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("evaluator.Parser"), "Parser"), &[py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("evaluator.Lexer"), "Lexer"), &[cell_load(&v_source, "source")]), "tokenize", &[])]), "parse", &[]));
} }));
match t45_result {
    Ok(()) => {}
    Err(t46_exc) => {
        let t46_exc = match t46_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t47_matched = false;
        if !t47_matched && py_exc_matches(&t46_exc, &py_builtin("SyntaxError")) {
            t47_matched = true;
            py_current_exc_push(t46_exc.clone());
            cell_store(&v_error, t46_exc.clone());
            let t48_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_error = v_error.clone(); let v_display = v_display.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_builtin("SyntaxError"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_with_source", &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]), cell_load(&v_display, "display")])]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t48_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t47_matched {
            py_raise_value(t46_exc);
        }
    }
}
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_import_stack"), "append", &[v_tuple(vec![cell_load(&v_resolved, "resolved"), cell_load(&v_identity, "identity")])]);
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_dir_stack"), "append", &[py_attr(&cell_load(&v_resolved, "resolved"), "parent")]);
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_source_stack"), "append", &[cell_load(&v_display, "display")]);
cell_store(&v_saved_bindings, py_call_no_kw(&py_builtin("dict"), &[py_attr(&cell_load(&v_env, "env"), "bindings")]));
cell_store(&v_saved_recipes, py_call_no_kw(&py_builtin("dict"), &[py_attr(&cell_load(&v_self, "self"), "recipes")]));
cell_store(&v_saved_sources, py_call_no_kw(&py_builtin("dict"), &[py_attr(&cell_load(&v_self, "self"), "_recipe_sources")]));
cell_store(&v_saved_imported, py_call_no_kw(&py_builtin("set"), &[py_attr(&cell_load(&v_self, "self"), "_imported")]));
let t55_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_program = v_program.clone(); let v_env = v_env.clone(); let v_saved_bindings = v_saved_bindings.clone(); let v_saved_recipes = v_saved_recipes.clone(); let v_saved_sources = v_saved_sources.clone(); let v_saved_imported = v_saved_imported.clone(); let v_error = v_error.clone(); let v_wrapped = v_wrapped.clone(); let v_display = v_display.clone(); move || {
    let t50_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_program = v_program.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[cell_load(&v_program, "program"), cell_load(&v_env, "env")]);
} }));
    match t50_result {
        Ok(()) => {}
        Err(t51_exc) => {
            let t51_exc = match t51_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t52_matched = false;
            if !t52_matched && py_exc_matches(&t51_exc, &py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError")) {
                t52_matched = true;
                py_current_exc_push(t51_exc.clone());
                cell_store(&v_error, t51_exc.clone());
                let t53_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_env = v_env.clone(); let v_saved_bindings = v_saved_bindings.clone(); let v_self = v_self.clone(); let v_saved_recipes = v_saved_recipes.clone(); let v_saved_sources = v_saved_sources.clone(); let v_saved_imported = v_saved_imported.clone(); let v_error = v_error.clone(); let v_wrapped = v_wrapped.clone(); let v_display = v_display.clone(); move || {
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_env, "env"), "bindings"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_env, "env"), "bindings"), "update", &[cell_load(&v_saved_bindings, "saved_bindings")]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "recipes"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "recipes"), "update", &[cell_load(&v_saved_recipes, "saved_recipes")]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "update", &[cell_load(&v_saved_sources, "saved_sources")]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_imported"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_imported"), "update", &[cell_load(&v_saved_imported, "saved_imported")]);
    if py_truthy(&py_attr(&cell_load(&v_error, "error"), "source_attributed")) {
        py_reraise();
    }
    cell_store(&v_wrapped, py_call_no_kw(&py_call_no_kw(&py_builtin("type"), &[cell_load(&v_error, "error")]), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_with_source", &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]), cell_load(&v_display, "display")])]));
    py_set_attr(&cell_load(&v_wrapped, "wrapped"), "source_attributed", v_bool(true));
    py_raise_obj(&cell_load(&v_wrapped, "wrapped"));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t53_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t52_matched && py_exc_matches(&t51_exc, &py_builtin("BaseException")) {
                t52_matched = true;
                py_current_exc_push(t51_exc.clone());
                let t54_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_env = v_env.clone(); let v_saved_bindings = v_saved_bindings.clone(); let v_self = v_self.clone(); let v_saved_recipes = v_saved_recipes.clone(); let v_saved_sources = v_saved_sources.clone(); let v_saved_imported = v_saved_imported.clone(); move || {
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_env, "env"), "bindings"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_env, "env"), "bindings"), "update", &[cell_load(&v_saved_bindings, "saved_bindings")]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "recipes"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "recipes"), "update", &[cell_load(&v_saved_recipes, "saved_recipes")]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "update", &[cell_load(&v_saved_sources, "saved_sources")]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_imported"), "clear", &[]);
    let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_imported"), "update", &[cell_load(&v_saved_imported, "saved_imported")]);
    py_reraise();
} }));
                py_current_exc_pop();
                if let Err(payload) = t54_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t52_matched {
                py_raise_value(t51_exc);
            }
        }
    }
} }));
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_import_stack"), "pop", &[]);
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_dir_stack"), "pop", &[]);
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_source_stack"), "pop", &[]);
if let Err(payload) = t55_result {
    std::panic::resume_unwind(payload);
}
let _ = py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_imported"), "add", &[cell_load(&v_identity, "identity")]);
v_none()
})), ("_file_identity", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t56_bound = py_bind("_file_identity", &["path"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t56_bound[0].clone());
let v_stat = cell(v_unbound());
py_run_func({ let v_path = v_path.clone(); let v_stat = v_stat.clone(); move || {
    let t58_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_stat = v_stat.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_stat, py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]));
} }));
    match t58_result {
        Ok(()) => {}
        Err(t59_exc) => {
            let t59_exc = match t59_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t60_matched = false;
            if !t60_matched && py_exc_matches(&t59_exc, &py_builtin("OSError")) {
                t60_matched = true;
                py_current_exc_push(t59_exc.clone());
                let t61_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(v_tuple(vec![v_str("path"), py_call_no_kw(&py_builtin("str"), &[cell_load(&v_path, "path")])]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t61_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t60_matched {
                py_raise_value(t59_exc);
            }
        }
    }
    signal_return(v_tuple(vec![v_str("inode"), py_attr(&cell_load(&v_stat, "stat"), "st_dev"), py_attr(&cell_load(&v_stat, "stat"), "st_ino")]));
} })
})), ("_display_path", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t62_bound = py_bind("_display_path", &["resolved"], vec![], &[], vec![], args, kwargs);
let v_resolved = cell(t62_bound[0].clone());
py_run_func({ let v_resolved = v_resolved.clone(); move || {
    let t64_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_resolved = v_resolved.clone(); move || {
    signal_return(py_call_no_kw(&py_builtin("str"), &[py_call_method_no_kw(&cell_load(&v_resolved, "resolved"), "relative_to", &[py_call_method_no_kw(&py_load_global(&g_get("evaluator.Path"), "Path"), "cwd", &[])])]));
} }));
    match t64_result {
        Ok(()) => {}
        Err(t65_exc) => {
            let t65_exc = match t65_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t66_matched = false;
            if !t66_matched && py_exc_matches(&t65_exc, &py_builtin("ValueError")) {
                t66_matched = true;
                py_current_exc_push(t65_exc.clone());
                let t67_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_resolved = v_resolved.clone(); move || {
    signal_return(py_call_no_kw(&py_builtin("str"), &[cell_load(&v_resolved, "resolved")]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t67_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t66_matched {
                py_raise_value(t65_exc);
            }
        }
    }
} })
})), ("_with_source", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t68_bound = py_bind("_with_source", &["message", "display"], vec![], &[], vec![], args, kwargs);
let v_message = cell(t68_bound[0].clone());
let v_display = cell(t68_bound[1].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_is(&cell_load(&v_display, "display"), &v_none()))) {
    return cell_load(&v_message, "message");
}
return py_call_method(&py_load_global(&g_get("evaluator.re"), "re"), "sub", &[v_str("^line (\\d+):"), { let v_display = v_display.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t69_bound = py_bind("<lambda>", &["match"], vec![], &[], vec![], args, kwargs);
let v_match = cell(t69_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_display, "display"), 0, ""), ":", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(1)]), 0, ""), ":"]));
}) }, cell_load(&v_message, "message")], &py_kwargs(vec![(Some("count"), v_int(1))]));
})), ("_define_recipe", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t70_bound = py_bind("_define_recipe", &["statement"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t70_bound[0].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "recipes"), &py_attr(&cell_load(&v_statement, "statement"), "name")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "name"), 0, ""), "' はすでに定義されています"]))]));
}
py_set_item(&py_attr(&cell_load(&v_self, "self"), "recipes"), &py_attr(&cell_load(&v_statement, "statement"), "name"), &cell_load(&v_statement, "statement"));
py_set_item(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), &py_attr(&cell_load(&v_statement, "statement"), "name"), &py_subscript(&py_attr(&cell_load(&v_self, "self"), "_source_stack"), &py_unary("-", &v_int(1))));
v_none()
})), ("_call", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t71_bound = py_bind("_call", &["call", "env"], vec![], &[], vec![], args, kwargs);
let v_call = cell(t71_bound[0].clone());
let v_env = cell(t71_bound[1].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
let v_local = cell(v_unbound());
let v_parameter = cell(v_unbound());
let v_recipe = cell(v_unbound());
let v_signal = cell(v_unbound());
let v_value = cell(v_unbound());
let v_values = cell(v_unbound());
let v_wrapped = cell(v_unbound());
py_run_func({ let v_call = v_call.clone(); let v_env = v_env.clone(); let v_error = v_error.clone(); let v_local = v_local.clone(); let v_parameter = v_parameter.clone(); let v_recipe = v_recipe.clone(); let v_self = v_self.clone(); let v_signal = v_signal.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_wrapped = v_wrapped.clone(); move || {
    cell_store(&v_recipe, py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "recipes"), "get", &[py_attr(&cell_load(&v_call, "call"), "name")]));
    if py_truthy(&py_and(&v_bool(py_is(&cell_load(&v_recipe, "recipe"), &v_none())), { let v_call = v_call.clone(); move || v_bool(py_contains(&py_load_global(&g_get("evaluator._BUILTIN_ARITY"), "_BUILTIN_ARITY"), &py_attr(&cell_load(&v_call, "call"), "name"))) })) {
        let t73_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_call = v_call.clone(); let v_env = v_env.clone(); move || {
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_builtin", &[cell_load(&v_call, "call"), cell_load(&v_env, "env")]));
} }));
        match t73_result {
            Ok(()) => {}
            Err(t74_exc) => {
                let t74_exc = match t74_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t75_matched = false;
                if !t75_matched && py_exc_matches(&t74_exc, &py_builtin("OverflowError")) {
                    t75_matched = true;
                    py_current_exc_push(t74_exc.clone());
                    let t76_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_call = v_call.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t76_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t75_matched && py_exc_matches(&t74_exc, &py_builtin("ValueError")) {
                    t75_matched = true;
                    py_current_exc_push(t74_exc.clone());
                    cell_store(&v_error, t74_exc.clone());
                    let t77_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_error = v_error.clone(); let v_call = v_call.clone(); move || {
    if py_truthy(&v_bool(!py_contains(&py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]), &v_str("Exceeds the limit")))) {
        py_reraise();
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": 桁数が大きすぎて表示できません（4300 桁を超える整数です）"]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t77_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t75_matched {
                    py_raise_value(t74_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_is(&cell_load(&v_recipe, "recipe"), &v_none()))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), "' は定義されていません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("evaluator._suggestion"), "_suggestion"), &[py_attr(&cell_load(&v_call, "call"), "name"), v_list(py_arg_list(vec![ArgPart::Star(py_attr(&cell_load(&v_self, "self"), "recipes")), ArgPart::Star(py_load_global(&g_get("evaluator._BUILTIN_ARITY"), "_BUILTIN_ARITY")), ArgPart::Star(py_load_global(&g_get("evaluator.KEYWORDS"), "KEYWORDS"))]))]), 0, "")]))]));
    }
    if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_call, "call"), "arguments")]), &py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_recipe, "recipe"), "parameters")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), "' の引数は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_recipe, "recipe"), "parameters")]), 0, ""), " 個ですが、", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[py_attr(&cell_load(&v_call, "call"), "arguments")]), 0, ""), " 個渡されています"]))]));
    }
    cell_store(&v_values, { let v_call = v_call.clone(); let v_self = v_self.clone(); let v_env = v_env.clone(); {
    let v_argument = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t78_iter = py_iterate(&py_attr(&cell_load(&v_call, "call"), "arguments"));
    loop {
        let Some(t79_item) = py_iter_next(&t78_iter) else { break; };
        cell_store(&v_argument, t79_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[cell_load(&v_argument, "argument"), cell_load(&v_env, "env")]));
    }
    v_list(items)
} });
    cell_store(&v_local, py_call(&py_load_global(&g_get("evaluator.Environment"), "Environment"), &[], &py_kwargs(vec![(Some("parent"), py_attr(&cell_load(&v_self, "self"), "env"))])));
    let t80_iter = py_iterate(&py_call(&py_builtin("zip"), &[py_attr(&cell_load(&v_recipe, "recipe"), "parameters"), cell_load(&v_values, "values")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t82_item) = py_iter_next(&t80_iter) else { break; };
        let t83_unpack = py_unpack(&t82_item, 2);
        cell_store(&v_parameter, t83_unpack[0].clone());
        cell_store(&v_value, t83_unpack[1].clone());
        py_set_item(&py_attr(&cell_load(&v_local, "local"), "bindings"), &cell_load(&v_parameter, "parameter"), &cell_load(&v_value, "value"));
    }
    let t85_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_recipe = v_recipe.clone(); let v_local = v_local.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_recipe, "recipe"), "body"), cell_load(&v_local, "local")]);
} }));
    match t85_result {
        Ok(()) => {}
        Err(t86_exc) => {
            let t86_exc = match t86_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t87_matched = false;
            if !t87_matched && py_exc_matches(&t86_exc, &py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError")) {
                t87_matched = true;
                py_current_exc_push(t86_exc.clone());
                cell_store(&v_error, t86_exc.clone());
                let t88_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_wrapped = v_wrapped.clone(); let v_error = v_error.clone(); let v_self = v_self.clone(); let v_call = v_call.clone(); move || {
    cell_store(&v_wrapped, py_call_no_kw(&py_call_no_kw(&py_builtin("type"), &[cell_load(&v_error, "error")]), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_with_source", &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_error, "error")]), py_call_method_no_kw(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "get", &[py_attr(&cell_load(&v_call, "call"), "name")])])]));
    py_set_attr(&cell_load(&v_wrapped, "wrapped"), "source_attributed", v_bool(true));
    py_raise_obj(&cell_load(&v_wrapped, "wrapped"));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t88_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t87_matched && py_exc_matches(&t86_exc, &v_tuple(vec![py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal"), py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal")])) {
                t87_matched = true;
                py_current_exc_push(t86_exc.clone());
                cell_store(&v_signal, t86_exc.clone());
                let t89_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_signal = v_signal.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_signal, "signal"), "line"), 0, ""), ": break / continue は繰り返し（repeat / while）の中で使ってください"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_signal, v_unbound());
                if let Err(payload) = t89_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t87_matched && py_exc_matches(&t86_exc, &py_load_global(&g_get("evaluator._ServeSignal"), "_ServeSignal")) {
                t87_matched = true;
                py_current_exc_push(t86_exc.clone());
                cell_store(&v_signal, t86_exc.clone());
                let t90_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_signal = v_signal.clone(); move || {
    signal_return(py_attr(&cell_load(&v_signal, "signal"), "value"));
} }));
                py_current_exc_pop();
                cell_store(&v_signal, v_unbound());
                if let Err(payload) = t90_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t87_matched {
                py_raise_value(t86_exc);
            }
        }
    }
    signal_return(py_load_global(&g_get("evaluator._NO_VALUE"), "_NO_VALUE"));
} })
})), ("_format_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t91_bound = py_bind("_format_builtin", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t91_bound[0].clone());
let v_line = cell(t91_bound[1].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_arguments = cell(v_unbound());
let v_auto_index = cell(v_unbound());
let v_char = cell(v_unbound());
let v_content = cell(v_unbound());
let v_end = cell(v_unbound());
let v_index = cell(v_unbound());
let v_index_text = cell(v_unbound());
let v_mode = cell(v_unbound());
let v_position = cell(v_unbound());
let v_result = cell(v_unbound());
let v_spec = cell(v_unbound());
let v_template = cell(v_unbound());
let v_used = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_template, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_template, "template"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の書式は文字列で書いてください"]))]));
}
cell_store(&v_arguments, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
cell_store(&v_result, v_list(vec![]));
cell_store(&v_used, py_call_no_kw(&py_builtin("set"), &[]));
cell_store(&v_mode, v_none());
cell_store(&v_auto_index, v_int(0));
cell_store(&v_position, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_template, "template")])))) {
    cell_store(&v_char, py_subscript(&cell_load(&v_template, "template"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("{")))) {
        if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_template, "template"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))), &v_str("{")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[v_str("{")]);
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
            continue;
        }
        cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_template, "template"), "find", &[v_str("}"), py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の波括弧が閉じていません"]))]));
        }
        cell_store(&v_content, py_subscript(&cell_load(&v_template, "template"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: cell_load(&v_end, "end"), step: v_none() }))));
        let t93_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_content, "content"), "partition", &[v_str(":")]), 3);
        cell_store(&v_index_text, t93_unpack[0].clone());
        cell_store(&v__, t93_unpack[1].clone());
        cell_store(&v_spec, t93_unpack[2].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_index_text, "index_text"), &v_str("")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_mode, "mode"), &v_str("explicit")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format では {} と{{0}} のような位置指定を混ぜられません"]))]));
            }
            cell_store(&v_mode, v_str("auto"));
            cell_store(&v_index, cell_load(&v_auto_index, "auto_index"));
            cell_store(&v_auto_index, py_aug_assign("+", &cell_load(&v_auto_index, "auto_index"), &v_int(1)));
        } else {
            if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_index_text, "index_text"), "isascii", &[]), { let v_index_text = v_index_text.clone(); move || py_call_method_no_kw(&cell_load(&v_index_text, "index_text"), "isdigit", &[]) })) {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_mode, "mode"), &v_str("auto")))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format では {} と{{0}} のような位置指定を混ぜられません"]))]));
                }
                cell_store(&v_mode, v_str("explicit"));
                cell_store(&v_index, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_index_text, "index_text")]), &v_int(9)))), { let v_index_text = v_index_text.clone(); move || py_call_no_kw(&py_builtin("int"), &[cell_load(&v_index_text, "index_text")]) }, move || py_unary("-", &v_int(1))));
            } else {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の波括弧の中は空か、0 から始まる位置の数で書いてください"]))]));
            }
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &v_int(0))), { let v_index = v_index.clone(); let v_arguments = v_arguments.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_arguments, "arguments")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format に渡した値が足りません"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_used, "used"), "add", &[cell_load(&v_index, "index")]);
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_format_value", &[py_subscript(&cell_load(&v_arguments, "arguments"), &cell_load(&v_index, "index")), cell_load(&v_spec, "spec"), cell_load(&v_line, "line")])]);
        cell_store(&v_position, py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("}")))) {
            if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_template, "template"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))), &v_str("}")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[v_str("}")]);
                cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
                continue;
            }
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の波括弧が対応していません（}} は }} と書きます）"]))]));
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_char, "char")]);
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        }
    }
}
if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_used, "used")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_arguments, "arguments")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format に渡した値が ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_arguments, "arguments")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_used, "used")])), 0, ""), " 個余っています"]))]));
}
return py_call_method_no_kw(&v_str(""), "join", &[cell_load(&v_result, "result")]);
})), ("_format_value", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t94_bound = py_bind("_format_value", &["value", "spec", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t94_bound[0].clone());
let v_spec = cell(t94_bound[1].clone());
let v_line = cell(t94_bound[2].clone());
let v_self = cell(self_value.clone());
let v_align = cell(v_unbound());
let v_context = cell(v_unbound());
let v_core = cell(v_unbound());
let v_decimal = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_dot = cell(v_unbound());
let v_effective_align = cell(v_unbound());
let v_fill = cell(v_unbound());
let v_fill_char = cell(v_unbound());
let v_fraction_part = cell(v_unbound());
let v_group = cell(v_unbound());
let v_grouped = cell(v_unbound());
let v_integer_part = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_left = cell(v_unbound());
let v_magnitude = cell(v_unbound());
let v_match = cell(v_unbound());
let v_negative = cell(v_unbound());
let v_numeric = cell(v_unbound());
let v_padding = cell(v_unbound());
let v_prec_text = cell(v_unbound());
let v_precision = cell(v_unbound());
let v_quantized = cell(v_unbound());
let v_sign = cell(v_unbound());
let v_sign_text = cell(v_unbound());
let v_width = cell(v_unbound());
let v_width_text = cell(v_unbound());
let v_zero = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_match, py_call_method_no_kw(&py_load_global(&g_get("evaluator._FORMAT_SPEC"), "_FORMAT_SPEC"), "fullmatch", &[cell_load(&v_spec, "spec")]));
if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_match, "match"), &v_none())), { let v_match = v_match.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("{"), v_str("}")]), &py_call_method_no_kw(&cell_load(&v_match, "match"), "group", &[v_int(1)]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の書式指定 ':", &py_fstr_value(&cell_load(&v_spec, "spec"), 0, ""), "' が正しくありません"]))]));
}
let t95_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_match, "match"), "groups", &[]), 8);
cell_store(&v_fill, t95_unpack[0].clone());
cell_store(&v_align, t95_unpack[1].clone());
cell_store(&v_sign, t95_unpack[2].clone());
cell_store(&v_zero, t95_unpack[3].clone());
cell_store(&v_width_text, t95_unpack[4].clone());
cell_store(&v_group, t95_unpack[5].clone());
cell_store(&v_prec_text, t95_unpack[6].clone());
cell_store(&v_kind, t95_unpack[7].clone());
cell_store(&v_width, py_cond(py_truthy(&py_and(&cell_load(&v_width_text, "width_text"), { let v_width_text = v_width_text.clone(); move || v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_width_text, "width_text")]), &v_int(4))) })), { let v_width_text = v_width_text.clone(); move || py_call_no_kw(&py_builtin("int"), &[cell_load(&v_width_text, "width_text")]) }, v_none));
if py_truthy(&py_and(&cell_load(&v_width_text, "width_text"), { let v_width_text = v_width_text.clone(); let v_width = v_width.clone(); move || py_or(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_width_text, "width_text")]), &v_int(4))), { let v_width = v_width.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_width, "width"), &py_load_global(&g_get("evaluator._FORMAT_WIDTH_LIMIT"), "_FORMAT_WIDTH_LIMIT"))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の幅は ", &py_fstr_value(&py_load_global(&g_get("evaluator._FORMAT_WIDTH_LIMIT"), "_FORMAT_WIDTH_LIMIT"), 0, ""), " までです"]))]));
}
cell_store(&v_precision, py_cond(py_truthy(&py_and(&v_bool(!py_is(&cell_load(&v_prec_text, "prec_text"), &v_none())), { let v_prec_text = v_prec_text.clone(); move || v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_prec_text, "prec_text")]), &v_int(3))) })), { let v_prec_text = v_prec_text.clone(); move || py_call_no_kw(&py_builtin("int"), &[cell_load(&v_prec_text, "prec_text")]) }, v_none));
if py_truthy(&py_and(&v_bool(!py_is(&cell_load(&v_prec_text, "prec_text"), &v_none())), { let v_prec_text = v_prec_text.clone(); let v_precision = v_precision.clone(); move || py_or(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_prec_text, "prec_text")]), &v_int(3))), { let v_precision = v_precision.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_precision, "precision"), &py_load_global(&g_get("evaluator._FORMAT_PRECISION_LIMIT"), "_FORMAT_PRECISION_LIMIT"))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の小数点以下の桁数は ", &py_fstr_value(&py_load_global(&g_get("evaluator._FORMAT_PRECISION_LIMIT"), "_FORMAT_PRECISION_LIMIT"), 0, ""), " までです"]))]));
}
if py_truthy(&py_and(&cell_load(&v_zero, "zero"), { let v_fill = v_fill.clone(); let v_align = v_align.clone(); move || py_or(&v_bool(!py_is(&cell_load(&v_fill, "fill"), &v_none())), { let v_align = v_align.clone(); move || v_bool(!py_is(&cell_load(&v_align, "align"), &v_none())) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の 0 埋めは寄せ方や埋める文字と同時には書けません"]))]));
}
cell_store(&v_numeric, py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")]));
if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("f"), v_str("%"), v_str("d")]), &cell_load(&v_kind, "kind"))), { let v_numeric = v_numeric.clone(); move || v_bool(!py_truthy(&cell_load(&v_numeric, "numeric"))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の :", &py_fstr_value(&cell_load(&v_kind, "kind"), 0, ""), " は数値にだけ使えます"]))]));
}
if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("d"))), { let v_precision = v_precision.clone(); move || v_bool(!py_is(&cell_load(&v_precision, "precision"), &v_none())) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の :d に小数点以下の桁数は書けません"]))]));
}
if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("s"))), { let v_sign = v_sign.clone(); let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_sign, "sign"), { let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_zero, "zero"), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の符号・0 埋め・桁区切りは数値にだけ使えます"]))]));
}
if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_numeric, "numeric"))), { let v_sign = v_sign.clone(); let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_sign, "sign"), { let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_zero, "zero"), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の符号・0 埋め・桁区切りは数値にだけ使えます"]))]));
}
if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_kind = v_kind.clone(); let v_precision = v_precision.clone(); move || py_and(&v_bool(py_contains(&v_tuple(vec![v_none(), v_str("s")]), &cell_load(&v_kind, "kind"))), { let v_precision = v_precision.clone(); move || v_bool(!py_is(&cell_load(&v_precision, "precision"), &v_none())) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format で数値の小数点以下の桁数を決めるときは :.2f のように f か % を付けてください"]))]));
}
if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_sign = v_sign.clone(); let v_zero = v_zero.clone(); let v_group = v_group.clone(); let v_kind = v_kind.clone(); let v_value = v_value.clone(); move || py_and(&py_or(&cell_load(&v_sign, "sign"), { let v_zero = v_zero.clone(); let v_group = v_group.clone(); let v_kind = v_kind.clone(); move || py_or(&cell_load(&v_zero, "zero"), { let v_group = v_group.clone(); let v_kind = v_kind.clone(); move || py_or(&cell_load(&v_group, "group"), { let v_kind = v_kind.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("f"), v_str("%"), v_str("d")]), &cell_load(&v_kind, "kind"))) }) }) }), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("evaluator.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format で整形できるのは有限の数値だけです"]))]));
}
cell_store(&v_sign_text, v_str(""));
if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_kind = v_kind.clone(); move || v_bool(!py_eq(&cell_load(&v_kind, "kind"), &v_str("s"))) })) {
    cell_store(&v_negative, py_or(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op("<", &py_call_method_no_kw(&py_load_global(&g_get("evaluator.math"), "math"), "copysign", &[v_float(1.0), cell_load(&v_value, "value")]), &v_int(0))) }));
    if py_truthy(&cell_load(&v_negative, "negative")) {
        cell_store(&v_sign_text, v_str("-"));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_sign, "sign"), &v_str("+")))) {
            cell_store(&v_sign_text, v_str("+"));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_sign, "sign"), &v_str(" ")))) {
                cell_store(&v_sign_text, v_str(" "));
            }
        }
    }
    cell_store(&v_magnitude, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("f"), v_str("%")]), &cell_load(&v_kind, "kind")))) {
        cell_store(&v_digits, py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_precision, "precision"), &v_none()))), move || v_int(2), { let v_precision = v_precision.clone(); move || cell_load(&v_precision, "precision") }));
        cell_store(&v_decimal, py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_magnitude, "magnitude"), py_builtin("float")])), { let v_magnitude = v_magnitude.clone(); move || py_call_no_kw(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_magnitude, "magnitude")])]) }, { let v_magnitude = v_magnitude.clone(); move || py_call_no_kw(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &[cell_load(&v_magnitude, "magnitude")]) }));
        let t96_mgr = py_call_no_kw(&py_load_global(&g_get("evaluator.localcontext"), "localcontext"), &[]);
        let t97_entered = py_with_enter(&t96_mgr);
        cell_store(&v_context, t97_entered);
        let t98_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_context = v_context.clone(); let v_decimal = v_decimal.clone(); let v_digits = v_digits.clone(); let v_kind = v_kind.clone(); let v_quantized = v_quantized.clone(); move || {
    py_set_attr(&cell_load(&v_context, "context"), "prec", py_call_no_kw(&py_builtin("max"), &[v_int(50), py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[py_attr(&py_call_method_no_kw(&cell_load(&v_decimal, "decimal"), "as_tuple", &[]), "digits")]), &cell_load(&v_digits, "digits")), &v_int(10)), py_bin_op("+", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_decimal, "decimal"), "adjusted", &[]), &cell_load(&v_digits, "digits")), &v_int(10))]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("%")))) {
        cell_store(&v_decimal, py_aug_assign("*", &cell_load(&v_decimal, "decimal"), &v_int(100)));
    }
    cell_store(&v_quantized, py_call_method(&cell_load(&v_decimal, "decimal"), "quantize", &[py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &[v_int(1)]), "scaleb", &[py_unary("-", &cell_load(&v_digits, "digits"))])], &py_kwargs(vec![(Some("rounding"), py_load_global(&g_get("evaluator.ROUND_HALF_UP"), "ROUND_HALF_UP"))])));
} }));
        match t98_result {
            Ok(()) => { py_with_exit(&t96_mgr, None); }
            Err(t99_payload) => {
                match t99_payload.downcast::<Value>() {
                    Ok(boxed) => {
                        if !py_with_exit(&t96_mgr, Some(&*boxed)) {
                            py_raise_value(*boxed);
                        }
                    }
                    Err(payload) => {
                        py_with_exit(&t96_mgr, None);
                        std::panic::resume_unwind(payload);
                    }
                }
            }
        }
        cell_store(&v_core, py_call_no_kw(&py_builtin("format"), &[cell_load(&v_quantized, "quantized"), v_str("f")]));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("d")))) {
            if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_magnitude, "magnitude"), py_builtin("float")]), { let v_magnitude = v_magnitude.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_magnitude, "magnitude"), "is_integer", &[]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の :d は整数の値にだけ使えます"]))]));
            }
            cell_store(&v_core, py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_builtin("int"), &[cell_load(&v_magnitude, "magnitude")])]));
        } else {
            if py_truthy(&py_and(&cell_load(&v_group, "group"), { let v_magnitude = v_magnitude.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_magnitude, "magnitude"), py_builtin("float")]) })) {
                cell_store(&v_core, py_call_no_kw(&py_builtin("format"), &[py_call_no_kw(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_magnitude, "magnitude")])]), v_str("f")]));
            } else {
                cell_store(&v_core, py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_magnitude, "magnitude")]));
            }
        }
    }
    if py_truthy(&cell_load(&v_group, "group")) {
        let t100_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_core, "core"), "partition", &[v_str(".")]), 3);
        cell_store(&v_integer_part, t100_unpack[0].clone());
        cell_store(&v_dot, t100_unpack[1].clone());
        cell_store(&v_fraction_part, t100_unpack[2].clone());
        cell_store(&v_grouped, v_string(py_fstr(&[&py_fstr_value(&py_call_no_kw(&py_builtin("int"), &[cell_load(&v_integer_part, "integer_part")]), 0, &py_str(&v_string(py_fstr(&[","]))))])));
        cell_store(&v_core, py_bin_op("+", &py_bin_op("+", &cell_load(&v_grouped, "grouped"), &cell_load(&v_dot, "dot")), &cell_load(&v_fraction_part, "fraction_part")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("%")))) {
        cell_store(&v_core, py_aug_assign("+", &cell_load(&v_core, "core"), &v_str("%")));
    }
} else {
    cell_store(&v_core, py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_value, "value")]));
    if py_truthy(&v_bool(!py_is(&cell_load(&v_precision, "precision"), &v_none()))) {
        cell_store(&v_core, py_subscript(&cell_load(&v_core, "core"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_precision, "precision"), step: v_none() }))));
    }
}
if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_width, "width"), &v_none())), { let v_width = v_width.clone(); let v_sign_text = v_sign_text.clone(); let v_core = v_core.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_width, "width"), &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_sign_text, "sign_text")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")])))) })) {
    return py_bin_op("+", &cell_load(&v_sign_text, "sign_text"), &cell_load(&v_core, "core"));
}
cell_store(&v_padding, py_bin_op("-", &py_bin_op("-", &cell_load(&v_width, "width"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_sign_text, "sign_text")])), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_core, "core")])));
if py_truthy(&cell_load(&v_zero, "zero")) {
    return py_bin_op("+", &py_bin_op("+", &cell_load(&v_sign_text, "sign_text"), &py_bin_op("*", &v_str("0"), &cell_load(&v_padding, "padding"))), &cell_load(&v_core, "core"));
}
cell_store(&v_fill_char, py_cond(py_truthy(&v_bool(!py_is(&cell_load(&v_fill, "fill"), &v_none()))), { let v_fill = v_fill.clone(); move || cell_load(&v_fill, "fill") }, move || v_str(" ")));
cell_store(&v_effective_align, cell_load(&v_align, "align"));
if py_truthy(&v_bool(py_is(&cell_load(&v_effective_align, "effective_align"), &v_none()))) {
    cell_store(&v_effective_align, py_cond(py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_kind = v_kind.clone(); move || v_bool(!py_eq(&cell_load(&v_kind, "kind"), &v_str("s"))) })), move || v_str(">"), move || v_str("<")));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_effective_align, "effective_align"), &v_str("<")))) {
    return py_bin_op("+", &py_bin_op("+", &cell_load(&v_sign_text, "sign_text"), &cell_load(&v_core, "core")), &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &cell_load(&v_padding, "padding")));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_effective_align, "effective_align"), &v_str(">")))) {
    return py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &cell_load(&v_padding, "padding")), &cell_load(&v_sign_text, "sign_text")), &cell_load(&v_core, "core"));
}
cell_store(&v_left, py_bin_op("//", &cell_load(&v_padding, "padding"), &v_int(2)));
return py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &cell_load(&v_left, "left")), &cell_load(&v_sign_text, "sign_text")), &cell_load(&v_core, "core")), &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &py_bin_op("-", &cell_load(&v_padding, "padding"), &cell_load(&v_left, "left"))));
})), ("_type_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t101_bound = py_bind("_type_builtin", &["name", "value"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t101_bound[0].clone());
let v_value = cell(t101_bound[1].clone());
let v_self = cell(self_value.clone());
let v_integral = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("type_of")))) {
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("bool")])) {
        return v_str("真偽値");
    }
    if py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")])) {
        return v_str("数値");
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
        return v_str("文字列");
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])) {
        return v_str("リスト");
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])) {
        return v_str("辞書");
    }
    return v_str("なし");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_number")))) {
    return py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_text")))) {
    return py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_boolean")))) {
    return py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("bool")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_list")))) {
    return py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_dict")))) {
    return py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")]);
}
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("evaluator.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
    return v_bool(false);
}
cell_store(&v_integral, py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")]), { let v_value = v_value.clone(); move || py_call_method_no_kw(&cell_load(&v_value, "value"), "is_integer", &[]) }));
return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_integer")))), { let v_integral = v_integral.clone(); move || cell_load(&v_integral, "integral") }, { let v_integral = v_integral.clone(); move || v_bool(!py_truthy(&cell_load(&v_integral, "integral"))) });
})), ("_wait_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t102_bound = py_bind("_wait_builtin", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t102_bound[0].clone());
let v_line = cell(t102_bound[1].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("evaluator.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wait の秒数は数値で書いてください"]))]));
}
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wait の秒数は 0 以上で書いてください"]))]));
}
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_load_global(&g_get("evaluator._WAIT_LIMIT"), "_WAIT_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wait で待てるのは ", &py_fstr_value(&py_load_global(&g_get("evaluator._WAIT_LIMIT"), "_WAIT_LIMIT"), 0, ""), " 秒（1 時間）までです"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_sleeper", &[py_call_no_kw(&py_builtin("float"), &[cell_load(&v_value, "value")])]);
return cell_load(&v_value, "value");
})), ("_env_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t103_bound = py_bind("_env_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t103_bound[0].clone());
let v_values = cell(t103_bound[1].clone());
let v_line = cell(t103_bound[2].clone());
let v_self = cell(self_value.clone());
let v_default = cell(v_unbound());
let v_source = cell(v_unbound());
let v_var_name = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_var_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_var_name, "var_name"))), { let v_var_name = v_var_name.clone(); move || py_or(&v_bool(py_contains(&cell_load(&v_var_name, "var_name"), &v_str("="))), { let v_var_name = v_var_name.clone(); move || v_bool(py_contains(&cell_load(&v_var_name, "var_name"), &v_str("\u{0}"))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の名前は空でない文字列で書いてください（= は含められません）"]))]));
}
cell_store(&v_source, py_cond(py_truthy(&v_bool(py_is(&py_attr(&cell_load(&v_self, "self"), "_environ"), &v_none()))), move || py_attr(&py_load_global(&g_get("evaluator.os"), "os"), "environ"), { let v_self = v_self.clone(); move || py_attr(&cell_load(&v_self, "self"), "_environ") }));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_env")))) {
    return v_bool(py_contains(&cell_load(&v_source, "source"), &cell_load(&v_var_name, "var_name")));
}
cell_store(&v_default, v_str(""));
if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))) {
    cell_store(&v_default, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
}
return py_call_method_no_kw(&cell_load(&v_source, "source"), "get", &[cell_load(&v_var_name, "var_name"), cell_load(&v_default, "default")]);
})), ("_parse_moment", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t104_bound = py_bind("_parse_moment", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t104_bound[0].clone());
let v_line = cell(t104_bound[1].clone());
let v_name = cell(t104_bound[2].clone());
let v_groups = cell(v_unbound());
let v_has_time = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_moment = cell(v_unbound());
let v_parts = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは日付・日時の文字列だけです"]))]));
}
cell_store(&v_matched, py_call_method_no_kw(&py_load_global(&g_get("evaluator._DATE_TEXT"), "_DATE_TEXT"), "fullmatch", &[py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])]));
if py_truthy(&v_bool(py_is(&cell_load(&v_matched, "matched"), &v_none()))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": '", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "' は日付・日時の形ではありません（例: \"2026-12-23\"、\"2026-12-23 13:05:09\"）"]))]));
}
cell_store(&v_groups, py_call_method_no_kw(&cell_load(&v_matched, "matched"), "groups", &[]));
cell_store(&v_has_time, v_bool(!py_is(&py_subscript(&cell_load(&v_groups, "groups"), &v_int(3)), &v_none())));
cell_store(&v_parts, { let v_groups = v_groups.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t105_iter = py_iterate(&cell_load(&v_groups, "groups"));
    loop {
        let Some(t106_item) = py_iter_next(&t105_iter) else { break; };
        cell_store(&v_group, t106_item);
        if py_truthy(&v_bool(!py_is(&cell_load(&v_group, "group"), &v_none()))) {
            items.push(py_call_no_kw(&py_builtin("int"), &[cell_load(&v_group, "group")]));
        }
    }
    v_list(items)
} });
cell_store(&v_moment, py_call_method_no_kw(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_make_moment", &[cell_load(&v_parts, "parts"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
return v_tuple(vec![cell_load(&v_moment, "moment"), cell_load(&v_has_time, "has_time")]);
})), ("_days_in_month", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("_days_in_month", &["year", "month"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t107_bound[0].clone());
let v_month = cell(t107_bound[1].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_month, "month"), &v_int(2)))) {
    return py_cond(py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_is_leap_year", &[cell_load(&v_year, "year")])), move || v_int(29), move || v_int(28));
}
return py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_int(4), v_int(6), v_int(9), v_int(11)]), &cell_load(&v_month, "month")))), move || v_int(30), move || v_int(31));
})), ("_shift_months", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t108_bound = py_bind("_shift_months", &["moment", "months"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t108_bound[0].clone());
let v_months = cell(t108_bound[1].clone());
let v_day = cell(v_unbound());
let v_index = cell(v_unbound());
let v_month = cell(v_unbound());
let v_month_zero = cell(v_unbound());
let v_year = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(12)), &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1))), &cell_load(&v_months, "months")));
let t109_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_index, "index"), v_int(12)]), 2);
cell_store(&v_year, t109_unpack[0].clone());
cell_store(&v_month_zero, t109_unpack[1].clone());
if py_truthy(&v_bool(!py_truthy(&{
    let t110_cmp = v_int(1);
    let mut t111_cmp_result = true;
    let t112_cmp = if t111_cmp_result { cell_load(&v_year, "year") } else { v_none() };
    if t111_cmp_result && !py_compare_op("<=", &t110_cmp, &t112_cmp) { t111_cmp_result = false; }
    let t113_cmp = if t111_cmp_result { v_int(9999) } else { v_none() };
    if t111_cmp_result && !py_compare_op("<=", &t112_cmp, &t113_cmp) { t111_cmp_result = false; }
    v_bool(t111_cmp_result)
}))) {
    return v_none();
}
cell_store(&v_month, py_bin_op("+", &cell_load(&v_month_zero, "month_zero"), &v_int(1)));
cell_store(&v_day, py_call_no_kw(&py_builtin("min"), &[py_attr(&cell_load(&v_moment, "moment"), "day"), py_call_method_no_kw(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_days_in_month", &[cell_load(&v_year, "year"), cell_load(&v_month, "month")])]));
return py_call_method(&cell_load(&v_moment, "moment"), "replace", &[], &py_kwargs(vec![(Some("year"), cell_load(&v_year, "year")), (Some("month"), cell_load(&v_month, "month")), (Some("day"), cell_load(&v_day, "day"))]));
})), ("_complete_months", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t114_bound = py_bind("_complete_months", &["start", "end"], vec![], &[], vec![], args, kwargs);
let v_start = cell(t114_bound[0].clone());
let v_end = cell(t114_bound[1].clone());
let v_anchor = cell(v_unbound());
let v_months = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")))) {
    return py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_complete_months", &[cell_load(&v_end, "end"), cell_load(&v_start, "start")]));
}
cell_store(&v_months, py_bin_op("+", &py_bin_op("*", &py_bin_op("-", &py_attr(&cell_load(&v_end, "end"), "year"), &py_attr(&cell_load(&v_start, "start"), "year")), &v_int(12)), &py_bin_op("-", &py_attr(&cell_load(&v_end, "end"), "month"), &py_attr(&cell_load(&v_start, "start"), "month"))));
cell_store(&v_anchor, py_call_method_no_kw(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_shift_months", &[py_call_method_no_kw(&py_load_global(&g_get("evaluator.datetime"), "datetime"), "datetime", &[py_attr(&cell_load(&v_start, "start"), "year"), py_attr(&cell_load(&v_start, "start"), "month"), py_attr(&cell_load(&v_start, "start"), "day")]), cell_load(&v_months, "months")]));
if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_anchor, "anchor"), &v_none())), { let v_anchor = v_anchor.clone(); let v_end = v_end.clone(); move || v_bool(py_compare_op(">", &py_call_method_no_kw(&cell_load(&v_anchor, "anchor"), "date", &[]), &cell_load(&v_end, "end"))) })) {
    cell_store(&v_months, py_aug_assign("-", &cell_load(&v_months, "months"), &v_int(1)));
}
return cell_load(&v_months, "months");
})), ("_business_days_between", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t115_bound = py_bind("_business_days_between", &["start", "end"], vec![], &[], vec![], args, kwargs);
let v_start = cell(t115_bound[0].clone());
let v_end = cell(t115_bound[1].clone());
let v_count = cell(v_unbound());
let v_days = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_weeks = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")))) {
    return py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_business_days_between", &[cell_load(&v_end, "end"), cell_load(&v_start, "start")]));
}
cell_store(&v_days, py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")), "days"));
let t116_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[cell_load(&v_days, "days"), v_int(7)]), 2);
cell_store(&v_weeks, t116_unpack[0].clone());
cell_store(&v_rest, t116_unpack[1].clone());
cell_store(&v_count, py_bin_op("*", &cell_load(&v_weeks, "weeks"), &v_int(5)));
let t117_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_rest, "rest")]));
loop {
    let Some(t119_item) = py_iter_next(&t117_iter) else { break; };
    cell_store(&v_offset, t119_item);
    if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call_method(&py_load_global(&g_get("evaluator.datetime"), "datetime"), "timedelta", &[], &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "weekday", &[]), &v_int(5)))) {
        cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
    }
}
return cell_load(&v_count, "count");
})), ("_require_candidates", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t120_bound = py_bind("_require_candidates", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t120_bound[0].clone());
let v_line = cell(t120_bound[1].clone());
let v_name = cell(t120_bound[2].clone());
let v_candidates = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_parts, py_call_method_no_kw(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_require_list", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_candidates, v_list(vec![]));
let t121_iter = py_iterate(&cell_load(&v_parts, "parts"));
loop {
    let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
    cell_store(&v_part, t123_item);
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_part, "part"), py_builtin("str")]))), { let v_part = v_part.clone(); move || v_bool(!py_truthy(&cell_load(&v_part, "part"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_candidates, "candidates"), &cell_load(&v_part, "part")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_candidates, "candidates"), "append", &[cell_load(&v_part, "part")]);
    }
}
return cell_load(&v_candidates, "candidates");
})), ("_require_number", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t124_bound = py_bind("_require_number", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t124_bound[0].clone());
let v_line = cell(t124_bound[1].clone());
let v_name = cell(t124_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは数値だけです"]))]));
}
return cell_load(&v_value, "value");
})), ("_require_integer", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t125_bound = py_bind("_require_integer", &["value", "line", "name", "label"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t125_bound[0].clone());
let v_line = cell(t125_bound[1].clone());
let v_name = cell(t125_bound[2].clone());
let v_label = cell(t125_bound[3].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は数値で書いてください"]))]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_value, "value"), "is_integer", &[]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は整数で書いてください"]))]));
}
return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_value, "value")]);
})), ("_slice_position", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t126_bound = py_bind("_slice_position", &["value", "line", "label"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t126_bound[0].clone());
let v_line = cell(t126_bound[1].clone());
let v_label = cell(t126_bound[2].clone());
let v_position = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_value, "value")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は数値で書いてください"]))]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_value, "value"), "is_integer", &[]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は整数で書いてください"]))]));
}
cell_store(&v_position, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_value, "value")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は 0 以上で書いてください"]))]));
}
return cell_load(&v_position, "position");
})), ("_require_list", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t127_bound = py_bind("_require_list", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t127_bound[0].clone());
let v_line = cell(t127_bound[1].clone());
let v_name = cell(t127_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのはリストだけです"]))]));
}
return cell_load(&v_value, "value");
})), ("_require_dict", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t128_bound = py_bind("_require_dict", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t128_bound[0].clone());
let v_line = cell(t128_bound[1].clone());
let v_name = cell(t128_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは辞書だけです"]))]));
}
return cell_load(&v_value, "value");
})), ("_require_key", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t129_bound = py_bind("_require_key", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t129_bound[0].clone());
let v_line = cell(t129_bound[1].clone());
let v_name = cell(t129_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは文字列で書いてください"]))]));
}
return cell_load(&v_value, "value");
})), ("_require_string", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t130_bound = py_bind("_require_string", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t130_bound[0].clone());
let v_line = cell(t130_bound[1].clone());
let v_name = cell(t130_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))]));
}
return cell_load(&v_value, "value");
})), ("_checked_index", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t131_bound = py_bind("_checked_index", &["target", "index_expr", "env", "line"], vec![], &["for_assign"], vec![v_bool(false)], args, kwargs);
let v_target = cell(t131_bound[0].clone());
let v_index_expr = cell(t131_bound[1].clone());
let v_env = cell(t131_bound[2].clone());
let v_line = cell(t131_bound[3].clone());
let v_for_assign = cell(t131_bound[4].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_noun = cell(v_unbound());
let v_position = cell(v_unbound());
let v_shown = cell(v_unbound());
let v_unit = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), v_tuple(vec![py_builtin("list"), py_builtin("str"), py_builtin("dict")])])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字で取り出せるのはリストか文字列か辞書だけです"]))]));
}
cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[cell_load(&v_index_expr, "index_expr"), cell_load(&v_env, "env")]));
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), py_builtin("dict")])) {
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_index, "index"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 辞書のキーは文字列で書いてください"]))]));
    }
    if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_for_assign, "for_assign"))), { let v_index = v_index.clone(); let v_target = v_target.clone(); move || v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("evaluator._suggestion"), "_suggestion"), &[cell_load(&v_index, "index"), cell_load(&v_target, "target")]), 0, "")]))]));
    }
    return cell_load(&v_index, "index");
}
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_index, "index")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字は数値で書いてください"]))]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_index, "index"), py_builtin("float")]), { let v_index = v_index.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_index, "index"), "is_integer", &[]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字は整数で書いてください"]))]));
}
cell_store(&v_position, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_index, "index")]));
if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
    cell_store(&v_unit, py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), py_builtin("str")])), move || v_str("文字"), move || v_str("個")));
    cell_store(&v_noun, py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), py_builtin("str")])), move || v_str("文字"), move || v_str("要素")));
    cell_store(&v_shown, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_call_method_no_kw(&cell_load(&v_position, "position"), "bit_length", &[]), &v_int(200)))), { let v_position = v_position.clone(); move || cell_load(&v_position, "position") }, move || v_str("大きすぎる数")));
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字 ", &py_fstr_value(&cell_load(&v_shown, "shown"), 0, ""), " は範囲外です（", &py_fstr_value(&cell_load(&v_noun, "noun"), 0, ""), "は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " ", &py_fstr_value(&cell_load(&v_unit, "unit"), 0, ""), "です）"]))]));
}
return cell_load(&v_position, "position");
})), ("_execute_if", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t132_bound = py_bind("_execute_if", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t132_bound[0].clone());
let v_env = cell(t132_bound[1].clone());
let v_self = cell(self_value.clone());
let v_condition = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_condition, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "condition"), cell_load(&v_env, "env")]));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_condition, "condition"), py_builtin("bool")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": if の条件は true か false で書いてください"]))]));
}
if py_truthy(&cell_load(&v_condition, "condition")) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_statement, "statement"), "then_branch"), cell_load(&v_env, "env")]);
} else {
    if py_truthy(&v_bool(!py_is(&py_attr(&cell_load(&v_statement, "statement"), "else_branch"), &v_none()))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_statement, "statement"), "else_branch"), cell_load(&v_env, "env")]);
    }
}
v_none()
})), ("_execute_repeat", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t133_bound = py_bind("_execute_repeat", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t133_bound[0].clone());
let v_env = cell(t133_bound[1].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_count = cell(v_unbound());
let v_line = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_line, py_attr(&cell_load(&v_statement, "statement"), "line"));
cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "count"), cell_load(&v_env, "env")]));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_count, "count")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat の回数は数値で書いてください"]))]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_count, "count"), py_builtin("float")]), { let v_count = v_count.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_count, "count"), "is_integer", &[]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat の回数は整数で書いてください"]))]));
}
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat の回数は 0 以上で書いてください"]))]));
}
let t134_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("int"), &[cell_load(&v_count, "count")])]));
loop {
    let Some(t136_item) = py_iter_next(&t134_iter) else { break; };
    cell_store(&v__, t136_item);
    let t137_code = py_run_loop_body({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let t139_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_statement, "statement"), "body"), cell_load(&v_env, "env")]);
} }));
    match t139_result {
        Ok(()) => {}
        Err(t140_exc) => {
            let t140_exc = match t140_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t141_matched = false;
            if !t141_matched && py_exc_matches(&t140_exc, &py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal")) {
                t141_matched = true;
                py_current_exc_push(t140_exc.clone());
                let t142_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_continue();
}));
                py_current_exc_pop();
                if let Err(payload) = t142_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t141_matched && py_exc_matches(&t140_exc, &py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal")) {
                t141_matched = true;
                py_current_exc_push(t140_exc.clone());
                let t143_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_break();
}));
                py_current_exc_pop();
                if let Err(payload) = t143_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t141_matched {
                py_raise_value(t140_exc);
            }
        }
    }
} });
    if t137_code == 1 { break; }
}
v_none()
})), ("_execute_while", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t144_bound = py_bind("_execute_while", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t144_bound[0].clone());
let v_env = cell(t144_bound[1].clone());
let v_self = cell(self_value.clone());
let v_condition = cell(v_unbound());
let v_iterations = cell(v_unbound());
let v_line = cell(v_unbound());
py_run_func({ let v_condition = v_condition.clone(); let v_env = v_env.clone(); let v_iterations = v_iterations.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); move || {
    cell_store(&v_line, py_attr(&cell_load(&v_statement, "statement"), "line"));
    cell_store(&v_iterations, v_int(0));
    while py_truthy(&v_bool(true)) {
        let t146_code = py_run_loop_body({ let v_condition = v_condition.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); let v_line = v_line.clone(); let v_iterations = v_iterations.clone(); move || {
    cell_store(&v_condition, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_statement, "statement"), "condition"), cell_load(&v_env, "env")]));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_condition, "condition"), py_builtin("bool")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": while の条件は true か false で書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_condition, "condition")))) {
        signal_return(v_none());
    }
    cell_store(&v_iterations, py_aug_assign("+", &cell_load(&v_iterations, "iterations"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_iterations, "iterations"), &py_load_global(&g_get("evaluator._WHILE_LIMIT"), "_WHILE_LIMIT")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": while の繰り返しが ", &py_fstr_value(&py_load_global(&g_get("evaluator._WHILE_LIMIT"), "_WHILE_LIMIT"), 0, ""), " 回を超えました（条件が変わらず、終わらなくなっていないか確かめてください）"]))]));
    }
    let t148_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_execute_all", &[py_attr(&cell_load(&v_statement, "statement"), "body"), cell_load(&v_env, "env")]);
} }));
    match t148_result {
        Ok(()) => {}
        Err(t149_exc) => {
            let t149_exc = match t149_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t150_matched = false;
            if !t150_matched && py_exc_matches(&t149_exc, &py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal")) {
                t150_matched = true;
                py_current_exc_push(t149_exc.clone());
                let t151_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_continue();
}));
                py_current_exc_pop();
                if let Err(payload) = t151_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t150_matched && py_exc_matches(&t149_exc, &py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal")) {
                t150_matched = true;
                py_current_exc_push(t149_exc.clone());
                let t152_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_none());
}));
                py_current_exc_pop();
                if let Err(payload) = t152_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t150_matched {
                py_raise_value(t149_exc);
            }
        }
    }
} });
        if t146_code == 1 { break; }
    }
} })
})), ("_value", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t153_bound = py_bind("_value", &["expression", "env"], vec![], &[], vec![], args, kwargs);
let v_expression = cell(t153_bound[0].clone());
let v_env = cell(t153_bound[1].clone());
let v_self = cell(self_value.clone());
let v_binary = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_key_expr = cell(v_unbound());
let v_node = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_spine = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let v_value_expr = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.StringLiteral"), "StringLiteral")])) {
    return py_attr(&cell_load(&v_expression, "expression"), "value");
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.NumberLiteral"), "NumberLiteral")])) {
    return py_attr(&cell_load(&v_expression, "expression"), "value");
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.BoolLiteral"), "BoolLiteral")])) {
    return py_attr(&cell_load(&v_expression, "expression"), "value");
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.Identifier"), "Identifier")])) {
    return py_call_method_no_kw(&cell_load(&v_env, "env"), "lookup", &[py_attr(&cell_load(&v_expression, "expression"), "name"), py_attr(&cell_load(&v_expression, "expression"), "line")]);
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.ListLiteral"), "ListLiteral")])) {
    return { let v_expression = v_expression.clone(); let v_self = v_self.clone(); let v_env = v_env.clone(); {
    let v_element = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t154_iter = py_iterate(&py_attr(&cell_load(&v_expression, "expression"), "elements"));
    loop {
        let Some(t155_item) = py_iter_next(&t154_iter) else { break; };
        cell_store(&v_element, t155_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[cell_load(&v_element, "element"), cell_load(&v_env, "env")]));
    }
    v_list(items)
} };
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.DictLiteral"), "DictLiteral")])) {
    cell_store(&v_result, py_dict_literal(vec![]));
    let t156_iter = py_iterate(&py_attr(&cell_load(&v_expression, "expression"), "entries"));
    loop {
        let Some(t158_item) = py_iter_next(&t156_iter) else { break; };
        let t159_unpack = py_unpack(&t158_item, 2);
        cell_store(&v_key_expr, t159_unpack[0].clone());
        cell_store(&v_value_expr, t159_unpack[1].clone());
        cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[cell_load(&v_key_expr, "key_expr"), cell_load(&v_env, "env")]));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "line"), 0, ""), ": 辞書のキーは文字列で書いてください"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[cell_load(&v_value_expr, "value_expr"), cell_load(&v_env, "env")]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.IndexExpr"), "IndexExpr")])) {
    cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_expression, "expression"), "target"), cell_load(&v_env, "env")]));
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_checked_index", &[cell_load(&v_target, "target"), py_attr(&cell_load(&v_expression, "expression"), "index"), cell_load(&v_env, "env"), py_attr(&cell_load(&v_expression, "expression"), "line")]));
    py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_target, "target"), v_tuple(vec![py_builtin("list"), py_builtin("str"), py_builtin("dict")])])), &v_none());
    return py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.AskExpr"), "AskExpr")])) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_ask", &[cell_load(&v_expression, "expression"), cell_load(&v_env, "env")]);
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.CallExpr"), "CallExpr")])) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_call", &[cell_load(&v_expression, "expression"), cell_load(&v_env, "env")]));
    if py_truthy(&v_bool(py_is(&cell_load(&v_value, "value"), &py_load_global(&g_get("evaluator._NO_VALUE"), "_NO_VALUE")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "name"), 0, ""), "' は値を返しません（serve がありません）"]))]));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.BinaryExpr"), "BinaryExpr")])) {
    cell_store(&v_spine, v_list(vec![]));
    cell_store(&v_node, cell_load(&v_expression, "expression"));
    while py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_node, "node"), py_load_global(&g_get("evaluator.BinaryExpr"), "BinaryExpr")])) {
        let _ = py_call_method_no_kw(&cell_load(&v_spine, "spine"), "append", &[cell_load(&v_node, "node")]);
        cell_store(&v_node, py_attr(&cell_load(&v_node, "node"), "left"));
    }
    cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[cell_load(&v_node, "node"), cell_load(&v_env, "env")]));
    let t161_iter = py_iterate(&py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_spine, "spine")]));
    loop {
        let Some(t163_item) = py_iter_next(&t161_iter) else { break; };
        cell_store(&v_binary, t163_item);
        cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_binary, "binary"), "right"), cell_load(&v_env, "env")]));
        cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_binary_values", &[cell_load(&v_result, "result"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_binary, "binary"), "operator"), py_attr(&cell_load(&v_binary, "binary"), "line")]));
    }
    return cell_load(&v_result, "result");
}
py_raise_obj(&py_call_no_kw(&py_builtin("RuntimeError"), &[v_str("unknown AST node")]));
})), ("_ask", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t164_bound = py_bind("_ask", &["expression", "env"], vec![], &[], vec![], args, kwargs);
let v_expression = cell(t164_bound[0].clone());
let v_env = cell(t164_bound[1].clone());
let v_self = cell(self_value.clone());
let v_answer = cell(v_unbound());
let v_prompt = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_prompt, py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_value", &[py_attr(&cell_load(&v_expression, "expression"), "prompt"), cell_load(&v_env, "env")])]));
let t166_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_answer = v_answer.clone(); let v_self = v_self.clone(); let v_prompt = v_prompt.clone(); move || {
    cell_store(&v_answer, py_call_method_no_kw(&cell_load(&v_self, "self"), "_input", &[cell_load(&v_prompt, "prompt")]));
} }));
match t166_result {
    Ok(()) => {}
    Err(t167_exc) => {
        let t167_exc = match t167_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t168_matched = false;
        if !t168_matched && py_exc_matches(&t167_exc, &py_builtin("EOFError")) {
            t168_matched = true;
            py_current_exc_push(t167_exc.clone());
            let t169_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_expression = v_expression.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.InputEndedError"), "InputEndedError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "line"), 0, ""), ": 入力が終わりました（ask に答える入力がありません）"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t169_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t168_matched {
            py_raise_value(t167_exc);
        }
    }
}
return py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_answer, "answer"), py_builtin("str")])), { let v_answer = v_answer.clone(); move || cell_load(&v_answer, "answer") }, { let v_answer = v_answer.clone(); move || py_call_no_kw(&py_builtin("str"), &[cell_load(&v_answer, "answer")]) });
})), ("_binary_values", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t170_bound = py_bind("_binary_values", &["left", "right", "operator", "line"], vec![], &[], vec![], args, kwargs);
let v_left = cell(t170_bound[0].clone());
let v_right = cell(t170_bound[1].clone());
let v_operator = cell(t170_bound[2].clone());
let v_line = cell(t170_bound[3].clone());
let v_self = cell(self_value.clone());
let v_equal = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("+")))) {
    if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("str")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("str")]) })) {
        return py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_left, "left")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_right, "right")]));
    }
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("list")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("list")]) })) {
        return v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_left, "left")), ArgPart::Star(cell_load(&v_right, "right"))]));
    }
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("dict")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("dict")]) })) {
        return py_dict_literal(vec![(None, cell_load(&v_left, "left")), (None, cell_load(&v_right, "right"))]);
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("dict")])) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 辞書に足せるのは辞書か文字列だけです"]))]));
    }
    if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("list")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("list")]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": リストに足せるのはリストか文字列だけです"]))]));
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("dict")])) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 辞書に足せるのは辞書か文字列だけです"]))]));
    }
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_arithmetic", &[cell_load(&v_left, "left"), cell_load(&v_right, "right"), cell_load(&v_operator, "operator"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("=="), v_str("!=")]), &cell_load(&v_operator, "operator")))) {
    cell_store(&v_equal, py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_left, "left"), cell_load(&v_right, "right"), py_call_no_kw(&py_builtin("set"), &[])]));
    return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("==")))), { let v_equal = v_equal.clone(); move || cell_load(&v_equal, "equal") }, { let v_equal = v_equal.clone(); move || v_bool(!py_truthy(&cell_load(&v_equal, "equal"))) });
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("<"), v_str("<="), v_str(">"), v_str(">=")]), &cell_load(&v_operator, "operator")))) {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_left, "left")]))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_right, "right")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 比べられるのは数値だけです"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("<")))) {
        return v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("<=")))) {
        return v_bool(py_compare_op("<=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str(">")))) {
        return v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    return v_bool(py_compare_op(">=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_arithmetic", &[cell_load(&v_left, "left"), cell_load(&v_right, "right"), cell_load(&v_operator, "operator"), cell_load(&v_line, "line")]);
})), ("_arithmetic", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t171_bound = py_bind("_arithmetic", &["left", "right", "operator", "line"], vec![], &[], vec![], args, kwargs);
let v_left = cell(t171_bound[0].clone());
let v_right = cell(t171_bound[1].clone());
let v_operator = cell(t171_bound[2].clone());
let v_line = cell(t171_bound[3].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_left = v_left.clone(); let v_line = v_line.clone(); let v_operator = v_operator.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_left, "left")]))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &[cell_load(&v_right, "right")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算できるのは数値だけです"]))]));
    }
    let t173_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_operator = v_operator.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("+")))) {
        signal_return(py_bin_op("+", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("-")))) {
        signal_return(py_bin_op("-", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("*")))) {
        signal_return(py_bin_op("*", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("/")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 で割ることはできません"]))]));
        }
        signal_return(py_bin_op("/", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("%")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 で割った余りは求められません"]))]));
        }
        signal_return(py_bin_op("%", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
} }));
    match t173_result {
        Ok(()) => {}
        Err(t174_exc) => {
            let t174_exc = match t174_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t175_matched = false;
            if !t175_matched && py_exc_matches(&t174_exc, &py_builtin("OverflowError")) {
                t175_matched = true;
                py_current_exc_push(t174_exc.clone());
                let t176_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t176_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t175_matched {
                py_raise_value(t174_exc);
            }
        }
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 知らない演算子 '", &py_fstr_value(&cell_load(&v_operator, "operator"), 0, ""), "' です"]))]));
} })
})), ("_equal", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t177_bound = py_bind("_equal", &["left", "right", "seen"], vec![], &[], vec![], args, kwargs);
let v_left = cell(t177_bound[0].clone());
let v_right = cell(t177_bound[1].clone());
let v_seen = cell(t177_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_pair = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("bool")]), &py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("bool")])))) {
    return v_bool(false);
}
if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("dict")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("dict")]) })) {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("dict")]))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("dict")]))) })) {
        return v_bool(false);
    }
    cell_store(&v_pair, v_tuple(vec![py_call_no_kw(&py_builtin("id"), &[cell_load(&v_left, "left")]), py_call_no_kw(&py_builtin("id"), &[cell_load(&v_right, "right")])]));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_pair, "pair")))) {
        return v_bool(true);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_pair, "pair")]);
    return py_and(&v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_left, "left"), "keys", &[]), &py_call_method_no_kw(&cell_load(&v_right, "right"), "keys", &[]))), { let v_left = v_left.clone(); let v_cls = v_cls.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_left = v_left.clone(); let v_cls = v_cls.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); {
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_left, "left")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t178_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t178_pull = t178_pull.clone(); let v_left = v_left.clone(); let v_cls = v_cls.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t179_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t179_item) = t179_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_key, t179_item);
                return Some(py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_equal", &[py_subscript(&cell_load(&v_left, "left"), &cell_load(&v_key, "key")), py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key")), cell_load(&v_seen, "seen")]));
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
} }]) });
}
if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("list")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("list")]) })) {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("list")]))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("list")]))) })) {
        return v_bool(false);
    }
    cell_store(&v_pair, v_tuple(vec![py_call_no_kw(&py_builtin("id"), &[cell_load(&v_left, "left")]), py_call_no_kw(&py_builtin("id"), &[cell_load(&v_right, "right")])]));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_pair, "pair")))) {
        return v_bool(true);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_pair, "pair")]);
    return py_and(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_left, "left")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_right, "right")]))), { let v_left = v_left.clone(); let v_right = v_right.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_left = v_left.clone(); let v_right = v_right.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); {
    let v_item_left = cell(v_unbound());
    let v_item_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_left, "left"), cell_load(&v_right, "right")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t180_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item_left = v_item_left.clone(); let v_item_right = v_item_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t180_pull = t180_pull.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t181_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t181_item) = t181_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t182_unpack = py_unpack(&t181_item, 2);
                cell_store(&v_item_left, t182_unpack[0].clone());
                cell_store(&v_item_right, t182_unpack[1].clone());
                return Some(py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_equal", &[cell_load(&v_item_left, "item_left"), cell_load(&v_item_right, "item_right"), cell_load(&v_seen, "seen")]));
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
} }]) });
}
return v_bool(py_eq(&cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
})), ("_display", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t183_bound = py_bind("_display", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t183_bound[0].clone());
let v_cls = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
return py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_display_inner", &[cell_load(&v_value, "value"), py_call_no_kw(&py_builtin("set"), &[])]);
})), ("_display_inner", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t184_bound = py_bind("_display_inner", &["value", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t184_bound[0].clone());
let v_seen = cell(t184_bound[1].clone());
let v_cls = cell(self_value.clone());
let v_items = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("bool")])) {
    return py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false"));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")])) {
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])))) {
        return v_str("{...}");
    }
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
    let t191_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    let t186_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    cell_store(&v_items, py_call_method_no_kw(&v_str(", "), "join", &[{ let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_value, "value"), "items", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t188_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t188_pull = t188_pull.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t189_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t189_item) = t189_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t190_unpack = py_unpack(&t189_item, 2);
                cell_store(&v_key, t190_unpack[0].clone());
                cell_store(&v_item, t190_unpack[1].clone());
                return Some(v_string(py_fstr(&["\"", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "\": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_display_element", &[cell_load(&v_item, "item"), cell_load(&v_seen, "seen")]), 0, "")])));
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
} }));
    match t186_result {
        Ok(()) => {}
        Err(t187_exc) => {
            std::panic::resume_unwind(t187_exc);
        }
    }
} }));
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "discard", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
    if let Err(payload) = t191_result {
        std::panic::resume_unwind(payload);
    }
    return v_string(py_fstr(&["{", &py_fstr_value(&cell_load(&v_items, "items"), 0, ""), "}"]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])) {
    if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])))) {
        return v_str("[...]");
    }
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
    let t197_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    let t193_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    cell_store(&v_items, py_call_method_no_kw(&v_str(", "), "join", &[{ let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t195_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t195_pull = t195_pull.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t196_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t196_item) = t196_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t196_item);
                return Some(py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_display_element", &[cell_load(&v_item, "item"), cell_load(&v_seen, "seen")]));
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
} }));
    match t193_result {
        Ok(()) => {}
        Err(t194_exc) => {
            std::panic::resume_unwind(t194_exc);
        }
    }
} }));
    let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "discard", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_value, "value")])]);
    if let Err(payload) = t197_result {
        std::panic::resume_unwind(payload);
    }
    return v_string(py_fstr(&["[", &py_fstr_value(&cell_load(&v_items, "items"), 0, ""), "]"]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")]), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call_method_no_kw(&cell_load(&v_value, "value"), "bit_length", &[]), &v_int(14000))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &[v_str("桁数が大きすぎて表示できません（4300 桁を超える整数です）")]));
}
return py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")]);
})), ("_display_element", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t198_bound = py_bind("_display_element", &["value", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t198_bound[0].clone());
let v_seen = cell(t198_bound[1].clone());
let v_cls = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
    return v_string(py_fstr(&["\"", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "\""]));
}
return py_call_method_no_kw(&cell_load(&v_cls, "cls"), "_display_inner", &[cell_load(&v_value, "value"), cell_load(&v_seen, "seen")]);
}))], t1_class_vars.clone());
    g_set("evaluator.Evaluator", t199_class);
}
