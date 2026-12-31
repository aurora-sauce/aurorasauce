// 📌 生成コード: src/asl/evaluator.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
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
    let t207_class = py_make_class("Evaluator", vec![py_load_global(&g_get("evaluator._BuiltinMixin"), "_BuiltinMixin"), py_load_global(&g_get("evaluator._ListMixin"), "_ListMixin"), py_load_global(&g_get("evaluator._StatisticsMixin"), "_StatisticsMixin"), py_load_global(&g_get("evaluator._StatisticsCalcMixin"), "_StatisticsCalcMixin"), py_load_global(&g_get("evaluator._CollectionMixin"), "_CollectionMixin"), py_load_global(&g_get("evaluator._ListExpansionMixin"), "_ListExpansionMixin"), py_load_global(&g_get("evaluator._DictMixin"), "_DictMixin"), py_load_global(&g_get("evaluator._DictExpansionMixin"), "_DictExpansionMixin"), py_load_global(&g_get("evaluator._JsonCsvMixin"), "_JsonCsvMixin"), py_load_global(&g_get("evaluator._DataFormatMixin"), "_DataFormatMixin"), py_load_global(&g_get("evaluator._PatternMixin"), "_PatternMixin"), py_load_global(&g_get("evaluator._EncodingMixin"), "_EncodingMixin"), py_load_global(&g_get("evaluator._FileMixin"), "_FileMixin"), py_load_global(&g_get("evaluator._FileExpansionMixin"), "_FileExpansionMixin"), py_load_global(&g_get("evaluator._DateMixin"), "_DateMixin"), py_load_global(&g_get("evaluator._RandomMixin"), "_RandomMixin"), py_load_global(&g_get("evaluator._RandomDistributionMixin"), "_RandomDistributionMixin"), py_load_global(&g_get("evaluator._NumericMixin"), "_NumericMixin"), py_load_global(&g_get("evaluator._NumericExpansionMixin"), "_NumericExpansionMixin"), py_load_global(&g_get("evaluator._StringMixin"), "_StringMixin")], vec![("__init__", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
py_run_func({ let v_arguments = v_arguments.clone(); let v_clock = v_clock.clone(); let v_environ = v_environ.clone(); let v_input_fn = v_input_fn.clone(); let v_main_path = v_main_path.clone(); let v_seed = v_seed.clone(); let v_self = v_self.clone(); let v_sleeper = v_sleeper.clone(); let v_source_path = v_source_path.clone(); move || {
    py_set_attr(&cell_load(&v_self, "self"), "_input", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_input_fn, "input_fn"), &v_none()))), move || py_builtin("input"), { let v_input_fn = v_input_fn.clone(); move || cell_load(&v_input_fn, "input_fn") }));
    py_set_attr(&cell_load(&v_self, "self"), "_clock", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_clock, "clock"), &v_none()))), move || py_attr(&py_attr(&py_load_global(&g_get("evaluator.datetime"), "datetime"), "datetime"), "now"), { let v_clock = v_clock.clone(); move || cell_load(&v_clock, "clock") }));
    py_set_attr(&cell_load(&v_self, "self"), "_arguments", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_arguments, "arguments"), &v_none()))), move || v_list(vec![]), { let v_arguments = v_arguments.clone(); move || py_call(&py_builtin("list"), &vec![cell_load(&v_arguments, "arguments")], &Vec::new()) }));
    py_set_attr(&cell_load(&v_self, "self"), "_environ", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_environ, "environ"), &v_none()))), move || v_none(), { let v_environ = v_environ.clone(); move || py_call(&py_builtin("dict"), &vec![cell_load(&v_environ, "environ")], &Vec::new()) }));
    py_set_attr(&cell_load(&v_self, "self"), "_sleeper", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_sleeper, "sleeper"), &v_none()))), move || py_attr(&py_load_global(&g_get("evaluator.time"), "time"), "sleep"), { let v_sleeper = v_sleeper.clone(); move || cell_load(&v_sleeper, "sleeper") }));
    py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_seed, "seed"), &v_none()))), move || py_call(&py_attr(&py_load_global(&g_get("evaluator.secrets"), "secrets"), "randbits"), &vec![v_int(64)], &Vec::new()), { let v_seed = v_seed.clone(); move || py_bin_op("&", &cell_load(&v_seed, "seed"), &py_load_global(&g_get("evaluator._MASK64"), "_MASK64")) }));
    py_set_attr(&cell_load(&v_self, "self"), "env", py_call(&py_load_global(&g_get("evaluator.Environment"), "Environment"), &Vec::new(), &Vec::new()));
    py_set_attr(&cell_load(&v_self, "self"), "recipes", py_dict_literal(vec![]));
    cell_store(&v_main_path, py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_source_path, "source_path"), &v_none()))), move || v_none(), { let v_source_path = v_source_path.clone(); move || py_call(&py_attr(&py_call(&py_load_global(&g_get("evaluator.Path"), "Path"), &vec![cell_load(&v_source_path, "source_path")], &Vec::new()), "resolve"), &Vec::new(), &Vec::new()) }));
    py_set_attr(&cell_load(&v_self, "self"), "_import_stack", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_main_path, "main_path"), &v_none()))), move || v_list(vec![]), { let v_main_path = v_main_path.clone(); let v_self = v_self.clone(); move || v_list(vec![v_tuple(vec![cell_load(&v_main_path, "main_path"), py_call(&py_attr(&cell_load(&v_self, "self"), "_file_identity"), &vec![cell_load(&v_main_path, "main_path")], &Vec::new())])]) }));
    py_set_attr(&cell_load(&v_self, "self"), "_imported", py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
    py_set_attr(&cell_load(&v_self, "self"), "_dir_stack", py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_main_path, "main_path"), &v_none()))), move || v_list(vec![]), { let v_main_path = v_main_path.clone(); move || v_list(vec![py_attr(&cell_load(&v_main_path, "main_path"), "parent")]) }));
    py_set_attr(&cell_load(&v_self, "self"), "_source_stack", v_list(vec![v_none()]));
    py_set_attr(&cell_load(&v_self, "self"), "_recipe_sources", py_dict_literal(vec![]));
} })
})), ("evaluate", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t3_bound = py_bind("evaluate", &["statements"], vec![], &[], vec![], args, kwargs);
let v_statements = cell(t3_bound[0].clone());
let v_self = cell(self_value.clone());
let v_signal = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_signal = v_signal.clone(); let v_statements = v_statements.clone(); move || {
    let t5_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statements = v_statements.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![cell_load(&v_statements, "statements"), py_attr(&cell_load(&v_self, "self"), "env")], &Vec::new());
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
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_signal, "signal"), "line"), 0, ""), ": break / continue は繰り返し（repeat / while）の中で使ってください"]))], &Vec::new()));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_signal, "signal"), "line"), 0, ""), ": serve はレシピの中で使ってください"]))], &Vec::new()));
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
} })
})), ("_execute_all", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t10_bound = py_bind("_execute_all", &["statements", "env"], vec![], &[], vec![], args, kwargs);
let v_statements = cell(t10_bound[0].clone());
let v_env = cell(t10_bound[1].clone());
let v_self = cell(self_value.clone());
let v_statement = cell(v_unbound());
py_run_func({ let v_env = v_env.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_statements = v_statements.clone(); move || {
    let t11_iter = py_iterate(&cell_load(&v_statements, "statements"));
    loop {
        let Some(t13_item) = py_iter_next(&t11_iter) else { break; };
        cell_store(&v_statement, t13_item);
        let t14_code = py_run_loop_body({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute"), &vec![cell_load(&v_statement, "statement"), cell_load(&v_env, "env")], &Vec::new());
} });
        if t14_code == 1 { break; }
    }
} })
})), ("_execute", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t15_bound = py_bind("_execute", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t15_bound[0].clone());
let v_env = cell(t15_bound[1].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_env = v_env.clone(); let v_index = v_index.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.SayStatement"), "SayStatement")], &Vec::new())) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")], &Vec::new()));
        let _ = py_call(&py_builtin("print"), &vec![v_string(py_fstr(&["AURORA: ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_value, "value")], &Vec::new()), 0, "")]))], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.AddStatement"), "AddStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_env, "env"), "check_define"), &vec![py_attr(&cell_load(&v_statement, "statement"), "name"), py_attr(&cell_load(&v_statement, "statement"), "line")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_env, "env"), "define"), &vec![py_attr(&cell_load(&v_statement, "statement"), "name"), py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")], &Vec::new()), py_attr(&cell_load(&v_statement, "statement"), "line")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.AssignStatement"), "AssignStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_env, "env"), "check_assign"), &vec![py_attr(&cell_load(&v_statement, "statement"), "name"), py_attr(&cell_load(&v_statement, "statement"), "line")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_env, "env"), "assign"), &vec![py_attr(&cell_load(&v_statement, "statement"), "name"), py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")], &Vec::new()), py_attr(&cell_load(&v_statement, "statement"), "line")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.IndexAssignStatement"), "IndexAssignStatement")], &Vec::new())) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "target"), cell_load(&v_env, "env")], &Vec::new()));
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_checked_index"), &vec![cell_load(&v_target, "target"), py_attr(&cell_load(&v_statement, "statement"), "index"), cell_load(&v_env, "env"), py_attr(&cell_load(&v_statement, "statement"), "line")], &py_kwargs(vec![(Some("for_assign"), v_bool(true))])));
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), py_builtin("str")], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": 文字列の文字は書き換えられません（replace で新しい文字列を作ってください）"]))], &Vec::new()));
        }
        py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), v_tuple(vec![py_builtin("list"), py_builtin("dict")])], &Vec::new())), &v_none());
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")], &Vec::new()));
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), py_builtin("list")], &Vec::new()), { let v_index = v_index.clone(); let v_target = v_target.clone(); move || v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_index, "index"), py_builtin("int")], &Vec::new()), { let v_index = v_index.clone(); let v_target = v_target.clone(); move || {
    let t16_cmp = v_int(0);
    let mut t17_cmp_result = true;
    let t18_cmp = if t17_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t17_cmp_result && !py_compare_op("<=", &t16_cmp, &t18_cmp) { t17_cmp_result = false; }
    let t19_cmp = if t17_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()) } else { v_none() };
    if t17_cmp_result && !py_compare_op("<", &t18_cmp, &t19_cmp) { t17_cmp_result = false; }
    v_bool(t17_cmp_result)
} }))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": 添字 ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        py_set_item(&cell_load(&v_target, "target"), &cell_load(&v_index, "index"), &cell_load(&v_value, "value"));
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.IfStatement"), "IfStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_if"), &vec![cell_load(&v_statement, "statement"), cell_load(&v_env, "env")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.RepeatStatement"), "RepeatStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_repeat"), &vec![cell_load(&v_statement, "statement"), cell_load(&v_env, "env")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.RecipeDef"), "RecipeDef")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_define_recipe"), &vec![cell_load(&v_statement, "statement")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ImportStatement"), "ImportStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_import"), &vec![cell_load(&v_statement, "statement"), cell_load(&v_env, "env")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.CallStatement"), "CallStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_call"), &vec![py_attr(&cell_load(&v_statement, "statement"), "call"), cell_load(&v_env, "env")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ExprStatement"), "ExprStatement")], &Vec::new())) {
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), py_load_global(&g_get("evaluator.CallExpr"), "CallExpr")], &Vec::new())) {
            cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_call"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")], &Vec::new()));
            if py_truthy(&v_bool((!py_is(&cell_load(&v_value, "value"), &py_load_global(&g_get("evaluator._NO_VALUE"), "_NO_VALUE"))))) {
                let _ = py_call(&py_builtin("print"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
            }
            signal_return(v_none());
        }
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")], &Vec::new()));
        let _ = py_call(&py_builtin("print"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.TryStatement"), "TryStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_try"), &vec![cell_load(&v_statement, "statement"), cell_load(&v_env, "env")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.WhileStatement"), "WhileStatement")], &Vec::new())) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_while"), &vec![cell_load(&v_statement, "statement"), cell_load(&v_env, "env")], &Vec::new());
        signal_return(v_none());
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.BreakStatement"), "BreakStatement")], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal"), &vec![py_attr(&cell_load(&v_statement, "statement"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ContinueStatement"), "ContinueStatement")], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal"), &vec![py_attr(&cell_load(&v_statement, "statement"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_statement, "statement"), py_load_global(&g_get("evaluator.ServeStatement"), "ServeStatement")], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator._ServeSignal"), "_ServeSignal"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "expression"), cell_load(&v_env, "env")], &Vec::new()), py_attr(&cell_load(&v_statement, "statement"), "line")], &Vec::new()));
    }
    py_raise_obj(&py_call(&py_builtin("RuntimeError"), &vec![v_str("unknown AST node")], &Vec::new()));
} })
})), ("_execute_try", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t20_bound = py_bind("_execute_try", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t20_bound[0].clone());
let v_env = cell(t20_bound[1].clone());
let v_self = cell(self_value.clone());
let v_error = cell(v_unbound());
py_run_func({ let v_env = v_env.clone(); let v_error = v_error.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); move || {
    let t22_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_statement, "statement"), "body"), cell_load(&v_env, "env")], &Vec::new());
} }));
    match t22_result {
        Ok(()) => {}
        Err(t23_exc) => {
            let t23_exc = match t23_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t24_matched = false;
            if !t24_matched && py_exc_matches(&t23_exc, &py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError")) {
                t24_matched = true;
                py_current_exc_push(t23_exc.clone());
                cell_store(&v_error, t23_exc.clone());
                let t25_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); let v_error = v_error.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_rescue"), &vec![cell_load(&v_statement, "statement"), cell_load(&v_env, "env"), cell_load(&v_error, "error")], &Vec::new());
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t25_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t24_matched {
                py_raise_value(t23_exc);
            }
        }
    }
} })
})), ("_execute_rescue", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t26_bound = py_bind("_execute_rescue", &["statement", "env", "error"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t26_bound[0].clone());
let v_env = cell(t26_bound[1].clone());
let v_error = cell(t26_bound[2].clone());
let v_self = cell(self_value.clone());
let v_had_value = cell(v_unbound());
let v_name = cell(v_unbound());
let v_previous = cell(v_unbound());
py_run_func({ let v_env = v_env.clone(); let v_error = v_error.clone(); let v_had_value = v_had_value.clone(); let v_name = v_name.clone(); let v_previous = v_previous.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); move || {
    cell_store(&v_name, py_attr(&cell_load(&v_statement, "statement"), "error_name"));
    if py_truthy(&v_bool(py_is(&cell_load(&v_name, "name"), &v_none()))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_statement, "statement"), "rescue_body"), cell_load(&v_env, "env")], &Vec::new());
        signal_return(v_none());
    }
    cell_store(&v_had_value, v_bool(py_contains(&py_attr(&cell_load(&v_env, "env"), "bindings"), &cell_load(&v_name, "name"))));
    cell_store(&v_previous, py_call(&py_attr(&py_attr(&cell_load(&v_env, "env"), "bindings"), "get"), &vec![cell_load(&v_name, "name")], &Vec::new()));
    py_set_item(&py_attr(&cell_load(&v_env, "env"), "bindings"), &cell_load(&v_name, "name"), &py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()));
    let t30_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let t28_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_statement, "statement"), "rescue_body"), cell_load(&v_env, "env")], &Vec::new());
} }));
    match t28_result {
        Ok(()) => {}
        Err(t29_exc) => {
            std::panic::resume_unwind(t29_exc);
        }
    }
} }));
    if py_truthy(&cell_load(&v_had_value, "had_value")) {
        py_set_item(&py_attr(&cell_load(&v_env, "env"), "bindings"), &cell_load(&v_name, "name"), &cell_load(&v_previous, "previous"));
    } else {
        let _ = py_call(&py_attr(&py_attr(&cell_load(&v_env, "env"), "bindings"), "pop"), &vec![cell_load(&v_name, "name"), v_none()], &Vec::new());
    }
    if let Err(payload) = t30_result {
        std::panic::resume_unwind(payload);
    }
} })
})), ("_execute_import", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t31_bound = py_bind("_execute_import", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t31_bound[0].clone());
let v_env = cell(t31_bound[1].clone());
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
py_run_func({ let v_base = v_base.clone(); let v_candidate = v_candidate.clone(); let v_chain = v_chain.clone(); let v_display = v_display.clone(); let v_env = v_env.clone(); let v_error = v_error.clone(); let v_identity = v_identity.clone(); let v_line = v_line.clone(); let v_program = v_program.clone(); let v_resolved = v_resolved.clone(); let v_saved_bindings = v_saved_bindings.clone(); let v_saved_imported = v_saved_imported.clone(); let v_saved_recipes = v_saved_recipes.clone(); let v_saved_sources = v_saved_sources.clone(); let v_self = v_self.clone(); let v_source = v_source.clone(); let v_statement = v_statement.clone(); let v_wrapped = v_wrapped.clone(); move || {
    cell_store(&v_line, py_attr(&cell_load(&v_statement, "statement"), "line"));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_attr(&cell_load(&v_statement, "statement"), "path"), "strip"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": import のファイル名は空にできません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_statement, "statement"), "path"), &v_str("\u{0}")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": import のパスに使えない文字が含まれています"]))], &Vec::new()));
    }
    cell_store(&v_candidate, py_call(&py_load_global(&g_get("evaluator.Path"), "Path"), &vec![py_attr(&cell_load(&v_statement, "statement"), "path")], &Vec::new()));
    if py_truthy(&py_and(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._path_suffix"), "_path_suffix"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new()))), { let v_candidate = v_candidate.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str(""), v_str("."), v_str("..")]), &py_attr(&cell_load(&v_candidate, "candidate"), "name")))) })) {
        cell_store(&v_candidate, py_call(&py_attr(&cell_load(&v_candidate, "candidate"), "with_suffix"), &vec![v_str(".asl")], &Vec::new()));
    }
    cell_store(&v_base, py_cond(py_truthy(&py_attr(&cell_load(&v_self, "self"), "_dir_stack")), { let v_self = v_self.clone(); move || py_subscript(&py_attr(&cell_load(&v_self, "self"), "_dir_stack"), &py_unary("-", &v_int(1))) }, move || py_call(&py_attr(&py_load_global(&g_get("evaluator.Path"), "Path"), "cwd"), &Vec::new(), &Vec::new())));
    cell_store(&v_resolved, py_call(&py_attr(&py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_candidate, "candidate"), "is_absolute"), &Vec::new(), &Vec::new())), { let v_candidate = v_candidate.clone(); move || cell_load(&v_candidate, "candidate") }, { let v_base = v_base.clone(); let v_candidate = v_candidate.clone(); move || py_bin_op("/", &cell_load(&v_base, "base"), &cell_load(&v_candidate, "candidate")) }), "resolve"), &Vec::new(), &Vec::new()));
    cell_store(&v_identity, py_call(&py_attr(&cell_load(&v_self, "self"), "_file_identity"), &vec![cell_load(&v_resolved, "resolved")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "_imported"), &cell_load(&v_identity, "identity")))) {
        signal_return(v_none());
    }
    if py_truthy(&v_bool(py_contains(&{ let v_self = v_self.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t32_iter = py_iterate(&py_attr(&cell_load(&v_self, "self"), "_import_stack"));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_item, t33_item);
        items.push(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
    }
    v_list(items)
} }, &cell_load(&v_identity, "identity")))) {
        cell_store(&v_chain, py_call(&py_attr(&v_str(" → "), "join"), &vec![py_bin_op("+", &{ let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let v_path = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t34_iter = py_iterate(&py_attr(&cell_load(&v_self, "self"), "_import_stack"));
    loop {
        let Some(t35_item) = py_iter_next(&t34_iter) else { break; };
        let t36_unpack = py_unpack(&t35_item, 2);
        cell_store(&v_path, t36_unpack[0].clone());
        cell_store(&v__, t36_unpack[1].clone());
        items.push(py_attr(&cell_load(&v_path, "path"), "name"));
    }
    v_list(items)
} }, &v_list(vec![py_attr(&cell_load(&v_resolved, "resolved"), "name")]))], &Vec::new()));
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの取り込みが循環しています（", &py_fstr_value(&cell_load(&v_chain, "chain"), 0, ""), "）"]))], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_resolved, "resolved"), "is_dir"), &Vec::new(), &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込めません（ディレクトリです）: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))], &Vec::new()));
    }
    let t38_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_source = v_source.clone(); let v_resolved = v_resolved.clone(); move || {
    cell_store(&v_source, py_call(&py_attr(&cell_load(&v_resolved, "resolved"), "read_text"), &Vec::new(), &py_kwargs(vec![(Some("encoding"), v_str("utf-8-sig"))])));
} }));
    match t38_result {
        Ok(()) => {}
        Err(t39_exc) => {
            let t39_exc = match t39_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t40_matched = false;
            if !t40_matched && py_exc_matches(&t39_exc, &py_builtin("FileNotFoundError")) {
                t40_matched = true;
                py_current_exc_push(t39_exc.clone());
                let t41_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込むファイルが見つかりません: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t41_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t40_matched && py_exc_matches(&t39_exc, &py_builtin("IsADirectoryError")) {
                t40_matched = true;
                py_current_exc_push(t39_exc.clone());
                let t42_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込めません（ディレクトリです）: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t42_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t40_matched && py_exc_matches(&t39_exc, &py_builtin("UnicodeDecodeError")) {
                t40_matched = true;
                py_current_exc_push(t39_exc.clone());
                let t43_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込むファイルの文字コードが UTF-8 ではありません: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t43_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t40_matched && py_exc_matches(&t39_exc, &py_builtin("OSError")) {
                t40_matched = true;
                py_current_exc_push(t39_exc.clone());
                cell_store(&v_error, t39_exc.clone());
                let t44_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_statement = v_statement.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 取り込むファイルを開けません: ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "path"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t44_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t40_matched {
                py_raise_value(t39_exc);
            }
        }
    }
    cell_store(&v_display, py_call(&py_attr(&cell_load(&v_self, "self"), "_display_path"), &vec![cell_load(&v_resolved, "resolved")], &Vec::new()));
    let t46_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_program = v_program.clone(); let v_source = v_source.clone(); move || {
    cell_store(&v_program, py_call(&py_attr(&py_call(&py_load_global(&g_get("evaluator.Parser"), "Parser"), &vec![py_call(&py_attr(&py_call(&py_load_global(&g_get("evaluator.Lexer"), "Lexer"), &vec![cell_load(&v_source, "source")], &Vec::new()), "tokenize"), &Vec::new(), &Vec::new())], &Vec::new()), "parse"), &Vec::new(), &Vec::new()));
} }));
    match t46_result {
        Ok(()) => {}
        Err(t47_exc) => {
            let t47_exc = match t47_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t48_matched = false;
            if !t48_matched && py_exc_matches(&t47_exc, &py_builtin("SyntaxError")) {
                t48_matched = true;
                py_current_exc_push(t47_exc.clone());
                cell_store(&v_error, t47_exc.clone());
                let t49_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_error = v_error.clone(); let v_display = v_display.clone(); move || {
    py_raise_obj(&py_call(&py_builtin("SyntaxError"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_with_source"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()), cell_load(&v_display, "display")], &Vec::new())], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t49_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t48_matched {
                py_raise_value(t47_exc);
            }
        }
    }
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_import_stack"), "append"), &vec![v_tuple(vec![cell_load(&v_resolved, "resolved"), cell_load(&v_identity, "identity")])], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_dir_stack"), "append"), &vec![py_attr(&cell_load(&v_resolved, "resolved"), "parent")], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_source_stack"), "append"), &vec![cell_load(&v_display, "display")], &Vec::new());
    cell_store(&v_saved_bindings, py_call(&py_builtin("dict"), &vec![py_attr(&cell_load(&v_env, "env"), "bindings")], &Vec::new()));
    cell_store(&v_saved_recipes, py_call(&py_builtin("dict"), &vec![py_attr(&cell_load(&v_self, "self"), "recipes")], &Vec::new()));
    cell_store(&v_saved_sources, py_call(&py_builtin("dict"), &vec![py_attr(&cell_load(&v_self, "self"), "_recipe_sources")], &Vec::new()));
    cell_store(&v_saved_imported, py_call(&py_builtin("set"), &vec![py_attr(&cell_load(&v_self, "self"), "_imported")], &Vec::new()));
    let t56_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_program = v_program.clone(); let v_env = v_env.clone(); let v_saved_bindings = v_saved_bindings.clone(); let v_saved_recipes = v_saved_recipes.clone(); let v_saved_sources = v_saved_sources.clone(); let v_saved_imported = v_saved_imported.clone(); let v_error = v_error.clone(); let v_wrapped = v_wrapped.clone(); let v_display = v_display.clone(); move || {
    let t51_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_program = v_program.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![cell_load(&v_program, "program"), cell_load(&v_env, "env")], &Vec::new());
} }));
    match t51_result {
        Ok(()) => {}
        Err(t52_exc) => {
            let t52_exc = match t52_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t53_matched = false;
            if !t53_matched && py_exc_matches(&t52_exc, &py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError")) {
                t53_matched = true;
                py_current_exc_push(t52_exc.clone());
                cell_store(&v_error, t52_exc.clone());
                let t54_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_env = v_env.clone(); let v_saved_bindings = v_saved_bindings.clone(); let v_self = v_self.clone(); let v_saved_recipes = v_saved_recipes.clone(); let v_saved_sources = v_saved_sources.clone(); let v_saved_imported = v_saved_imported.clone(); let v_error = v_error.clone(); let v_wrapped = v_wrapped.clone(); let v_display = v_display.clone(); move || {
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_env, "env"), "bindings"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_env, "env"), "bindings"), "update"), &vec![cell_load(&v_saved_bindings, "saved_bindings")], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "recipes"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "recipes"), "update"), &vec![cell_load(&v_saved_recipes, "saved_recipes")], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "update"), &vec![cell_load(&v_saved_sources, "saved_sources")], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_imported"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_imported"), "update"), &vec![cell_load(&v_saved_imported, "saved_imported")], &Vec::new());
    if py_truthy(&py_attr(&cell_load(&v_error, "error"), "source_attributed")) {
        py_reraise();
    }
    cell_store(&v_wrapped, py_call(&py_call(&py_builtin("type"), &vec![cell_load(&v_error, "error")], &Vec::new()), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_with_source"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()), cell_load(&v_display, "display")], &Vec::new())], &Vec::new()));
    py_set_attr(&cell_load(&v_wrapped, "wrapped"), "source_attributed", v_bool(true));
    py_raise_obj(&cell_load(&v_wrapped, "wrapped"));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t54_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t53_matched && py_exc_matches(&t52_exc, &py_builtin("BaseException")) {
                t53_matched = true;
                py_current_exc_push(t52_exc.clone());
                let t55_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_env = v_env.clone(); let v_saved_bindings = v_saved_bindings.clone(); let v_self = v_self.clone(); let v_saved_recipes = v_saved_recipes.clone(); let v_saved_sources = v_saved_sources.clone(); let v_saved_imported = v_saved_imported.clone(); move || {
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_env, "env"), "bindings"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_env, "env"), "bindings"), "update"), &vec![cell_load(&v_saved_bindings, "saved_bindings")], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "recipes"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "recipes"), "update"), &vec![cell_load(&v_saved_recipes, "saved_recipes")], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "update"), &vec![cell_load(&v_saved_sources, "saved_sources")], &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_imported"), "clear"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_imported"), "update"), &vec![cell_load(&v_saved_imported, "saved_imported")], &Vec::new());
    py_reraise();
} }));
                py_current_exc_pop();
                if let Err(payload) = t55_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t53_matched {
                py_raise_value(t52_exc);
            }
        }
    }
} }));
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_import_stack"), "pop"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_dir_stack"), "pop"), &Vec::new(), &Vec::new());
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_source_stack"), "pop"), &Vec::new(), &Vec::new());
    if let Err(payload) = t56_result {
        std::panic::resume_unwind(payload);
    }
    let _ = py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_imported"), "add"), &vec![cell_load(&v_identity, "identity")], &Vec::new());
} })
})), ("_file_identity", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t57_bound = py_bind("_file_identity", &["path"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t57_bound[0].clone());
let v_stat = cell(v_unbound());
py_run_func({ let v_path = v_path.clone(); let v_stat = v_stat.clone(); move || {
    let t59_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_stat = v_stat.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_stat, py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()));
} }));
    match t59_result {
        Ok(()) => {}
        Err(t60_exc) => {
            let t60_exc = match t60_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t61_matched = false;
            if !t61_matched && py_exc_matches(&t60_exc, &py_builtin("OSError")) {
                t61_matched = true;
                py_current_exc_push(t60_exc.clone());
                let t62_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(v_tuple(vec![v_str("path"), py_call(&py_builtin("str"), &vec![cell_load(&v_path, "path")], &Vec::new())]));
} }));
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
    signal_return(v_tuple(vec![v_str("inode"), py_attr(&cell_load(&v_stat, "stat"), "st_dev"), py_attr(&cell_load(&v_stat, "stat"), "st_ino")]));
} })
})), ("_display_path", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t63_bound = py_bind("_display_path", &["resolved"], vec![], &[], vec![], args, kwargs);
let v_resolved = cell(t63_bound[0].clone());
py_run_func({ let v_resolved = v_resolved.clone(); move || {
    let t65_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_resolved = v_resolved.clone(); move || {
    signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_attr(&cell_load(&v_resolved, "resolved"), "relative_to"), &vec![py_call(&py_attr(&py_load_global(&g_get("evaluator.Path"), "Path"), "cwd"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new()));
} }));
    match t65_result {
        Ok(()) => {}
        Err(t66_exc) => {
            let t66_exc = match t66_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t67_matched = false;
            if !t67_matched && py_exc_matches(&t66_exc, &py_builtin("ValueError")) {
                t67_matched = true;
                py_current_exc_push(t66_exc.clone());
                let t68_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_resolved = v_resolved.clone(); move || {
    signal_return(py_call(&py_builtin("str"), &vec![cell_load(&v_resolved, "resolved")], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t68_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t67_matched {
                py_raise_value(t66_exc);
            }
        }
    }
} })
})), ("_with_source", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t69_bound = py_bind("_with_source", &["message", "display"], vec![], &[], vec![], args, kwargs);
let v_message = cell(t69_bound[0].clone());
let v_display = cell(t69_bound[1].clone());
py_run_func({ let v_display = v_display.clone(); let v_message = v_message.clone(); move || {
    if py_truthy(&v_bool(py_is(&cell_load(&v_display, "display"), &v_none()))) {
        signal_return(cell_load(&v_message, "message"));
    }
    signal_return(py_call(&py_attr(&py_load_global(&g_get("evaluator.re"), "re"), "sub"), &vec![v_str("^line (\\d+):"), { let v_display = v_display.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t70_bound = py_bind("<lambda>", &["match"], vec![], &[], vec![], args, kwargs);
let v_match = cell(t70_bound[0].clone());
py_run_func({ let v_match = v_match.clone(); let v_display = v_display.clone(); move || {
    signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_display, "display"), 0, ""), ":", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(1)], &Vec::new()), 0, ""), ":"])));
} })
}) }, cell_load(&v_message, "message")], &py_kwargs(vec![(Some("count"), v_int(1))])));
} })
})), ("_define_recipe", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t71_bound = py_bind("_define_recipe", &["statement"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t71_bound[0].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); move || {
    if py_truthy(&v_bool(py_contains(&py_attr(&cell_load(&v_self, "self"), "recipes"), &py_attr(&cell_load(&v_statement, "statement"), "name")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "name"), 0, ""), "' はすでに定義されています"]))], &Vec::new()));
    }
    py_set_item(&py_attr(&cell_load(&v_self, "self"), "recipes"), &py_attr(&cell_load(&v_statement, "statement"), "name"), &cell_load(&v_statement, "statement"));
    py_set_item(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), &py_attr(&cell_load(&v_statement, "statement"), "name"), &py_subscript(&py_attr(&cell_load(&v_self, "self"), "_source_stack"), &py_unary("-", &v_int(1))));
} })
})), ("_call", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t72_bound = py_bind("_call", &["call", "env"], vec![], &[], vec![], args, kwargs);
let v_call = cell(t72_bound[0].clone());
let v_env = cell(t72_bound[1].clone());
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
    cell_store(&v_recipe, py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "recipes"), "get"), &vec![py_attr(&cell_load(&v_call, "call"), "name")], &Vec::new()));
    if py_truthy(&py_and(&v_bool(py_is(&cell_load(&v_recipe, "recipe"), &v_none())), { let v_call = v_call.clone(); move || v_bool(py_contains(&py_load_global(&g_get("evaluator._BUILTIN_ARITY"), "_BUILTIN_ARITY"), &py_attr(&cell_load(&v_call, "call"), "name"))) })) {
        let t74_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_call = v_call.clone(); let v_env = v_env.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_builtin"), &vec![cell_load(&v_call, "call"), cell_load(&v_env, "env")], &Vec::new()));
} }));
        match t74_result {
            Ok(()) => {}
            Err(t75_exc) => {
                let t75_exc = match t75_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t76_matched = false;
                if !t76_matched && py_exc_matches(&t75_exc, &py_builtin("OverflowError")) {
                    t76_matched = true;
                    py_current_exc_push(t75_exc.clone());
                    let t77_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_call = v_call.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t77_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t76_matched && py_exc_matches(&t75_exc, &py_builtin("ValueError")) {
                    t76_matched = true;
                    py_current_exc_push(t75_exc.clone());
                    cell_store(&v_error, t75_exc.clone());
                    let t78_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_error = v_error.clone(); let v_call = v_call.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()), &v_str("Exceeds the limit"))))) {
        py_reraise();
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": 桁数が大きすぎて表示できません（4300 桁を超える整数です）"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t78_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t76_matched {
                    py_raise_value(t75_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_is(&cell_load(&v_recipe, "recipe"), &v_none()))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), "' は定義されていません", &py_fstr_value(&py_call(&py_load_global(&g_get("evaluator._suggestion"), "_suggestion"), &vec![py_attr(&cell_load(&v_call, "call"), "name"), v_list(py_arg_list(vec![ArgPart::Star(py_attr(&cell_load(&v_self, "self"), "recipes")), ArgPart::Star(py_load_global(&g_get("evaluator._BUILTIN_ARITY"), "_BUILTIN_ARITY")), ArgPart::Star(py_load_global(&g_get("evaluator.KEYWORDS"), "KEYWORDS"))]))], &Vec::new()), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_call, "call"), "arguments")], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_recipe, "recipe"), "parameters")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_call, "call"), "name"), 0, ""), "' の引数は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_recipe, "recipe"), "parameters")], &Vec::new()), 0, ""), " 個ですが、", &py_fstr_value(&py_call(&py_builtin("len"), &vec![py_attr(&cell_load(&v_call, "call"), "arguments")], &Vec::new()), 0, ""), " 個渡されています"]))], &Vec::new()));
    }
    cell_store(&v_values, { let v_call = v_call.clone(); let v_self = v_self.clone(); let v_env = v_env.clone(); {
    let v_argument = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t79_iter = py_iterate(&py_attr(&cell_load(&v_call, "call"), "arguments"));
    loop {
        let Some(t80_item) = py_iter_next(&t79_iter) else { break; };
        cell_store(&v_argument, t80_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![cell_load(&v_argument, "argument"), cell_load(&v_env, "env")], &Vec::new()));
    }
    v_list(items)
} });
    cell_store(&v_local, py_call(&py_load_global(&g_get("evaluator.Environment"), "Environment"), &Vec::new(), &py_kwargs(vec![(Some("parent"), py_attr(&cell_load(&v_self, "self"), "env"))])));
    let t81_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![py_attr(&cell_load(&v_recipe, "recipe"), "parameters"), cell_load(&v_values, "values")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t83_item) = py_iter_next(&t81_iter) else { break; };
        let t84_unpack = py_unpack(&t83_item, 2);
        cell_store(&v_parameter, t84_unpack[0].clone());
        cell_store(&v_value, t84_unpack[1].clone());
        let t85_code = py_run_loop_body({ let v_local = v_local.clone(); let v_parameter = v_parameter.clone(); let v_value = v_value.clone(); move || {
    py_set_item(&py_attr(&cell_load(&v_local, "local"), "bindings"), &cell_load(&v_parameter, "parameter"), &cell_load(&v_value, "value"));
} });
        if t85_code == 1 { break; }
    }
    let t87_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_recipe = v_recipe.clone(); let v_local = v_local.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_recipe, "recipe"), "body"), cell_load(&v_local, "local")], &Vec::new());
} }));
    match t87_result {
        Ok(()) => {}
        Err(t88_exc) => {
            let t88_exc = match t88_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t89_matched = false;
            if !t89_matched && py_exc_matches(&t88_exc, &py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError")) {
                t89_matched = true;
                py_current_exc_push(t88_exc.clone());
                cell_store(&v_error, t88_exc.clone());
                let t90_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_wrapped = v_wrapped.clone(); let v_error = v_error.clone(); let v_self = v_self.clone(); let v_call = v_call.clone(); move || {
    cell_store(&v_wrapped, py_call(&py_call(&py_builtin("type"), &vec![cell_load(&v_error, "error")], &Vec::new()), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_with_source"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_error, "error")], &Vec::new()), py_call(&py_attr(&py_attr(&cell_load(&v_self, "self"), "_recipe_sources"), "get"), &vec![py_attr(&cell_load(&v_call, "call"), "name")], &Vec::new())], &Vec::new())], &Vec::new()));
    py_set_attr(&cell_load(&v_wrapped, "wrapped"), "source_attributed", v_bool(true));
    py_raise_obj(&cell_load(&v_wrapped, "wrapped"));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t90_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t89_matched && py_exc_matches(&t88_exc, &v_tuple(vec![py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal"), py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal")])) {
                t89_matched = true;
                py_current_exc_push(t88_exc.clone());
                cell_store(&v_signal, t88_exc.clone());
                let t91_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_signal = v_signal.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_signal, "signal"), "line"), 0, ""), ": break / continue は繰り返し（repeat / while）の中で使ってください"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_signal, v_unbound());
                if let Err(payload) = t91_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t89_matched && py_exc_matches(&t88_exc, &py_load_global(&g_get("evaluator._ServeSignal"), "_ServeSignal")) {
                t89_matched = true;
                py_current_exc_push(t88_exc.clone());
                cell_store(&v_signal, t88_exc.clone());
                let t92_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_signal = v_signal.clone(); move || {
    signal_return(py_attr(&cell_load(&v_signal, "signal"), "value"));
} }));
                py_current_exc_pop();
                cell_store(&v_signal, v_unbound());
                if let Err(payload) = t92_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t89_matched {
                py_raise_value(t88_exc);
            }
        }
    }
    signal_return(py_load_global(&g_get("evaluator._NO_VALUE"), "_NO_VALUE"));
} })
})), ("_format_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t93_bound = py_bind("_format_builtin", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t93_bound[0].clone());
let v_line = cell(t93_bound[1].clone());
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
py_run_func({ let v__ = v__.clone(); let v_arguments = v_arguments.clone(); let v_auto_index = v_auto_index.clone(); let v_char = v_char.clone(); let v_content = v_content.clone(); let v_end = v_end.clone(); let v_index = v_index.clone(); let v_index_text = v_index_text.clone(); let v_line = v_line.clone(); let v_mode = v_mode.clone(); let v_position = v_position.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_spec = v_spec.clone(); let v_template = v_template.clone(); let v_used = v_used.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_template, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_template, "template"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の書式は文字列で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_arguments, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_used, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
    cell_store(&v_mode, v_none());
    cell_store(&v_auto_index, v_int(0));
    cell_store(&v_position, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_template, "template")], &Vec::new())))) {
        let t95_code = py_run_loop_body({ let v_char = v_char.clone(); let v_template = v_template.clone(); let v_position = v_position.clone(); let v_result = v_result.clone(); let v_end = v_end.clone(); let v_line = v_line.clone(); let v_content = v_content.clone(); let v_index_text = v_index_text.clone(); let v__ = v__.clone(); let v_spec = v_spec.clone(); let v_mode = v_mode.clone(); let v_index = v_index.clone(); let v_auto_index = v_auto_index.clone(); let v_arguments = v_arguments.clone(); let v_used = v_used.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_char, py_subscript(&cell_load(&v_template, "template"), &cell_load(&v_position, "position")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("{")))) {
        if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_template, "template"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))), &v_str("{")))) {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![v_str("{")], &Vec::new());
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
            signal_continue();
        }
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_template, "template"), "find"), &vec![v_str("}"), py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_end, "end"), &py_unary("-", &v_int(1))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の波括弧が閉じていません"]))], &Vec::new()));
        }
        cell_store(&v_content, py_subscript(&cell_load(&v_template, "template"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: cell_load(&v_end, "end"), step: v_none() }))));
        let t96_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_content, "content"), "partition"), &vec![v_str(":")], &Vec::new()), 3);
        cell_store(&v_index_text, t96_unpack[0].clone());
        cell_store(&v__, t96_unpack[1].clone());
        cell_store(&v_spec, t96_unpack[2].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_index_text, "index_text"), &v_str("")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_mode, "mode"), &v_str("explicit")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format では {} と{{0}} のような位置指定を混ぜられません"]))], &Vec::new()));
            }
            cell_store(&v_mode, v_str("auto"));
            cell_store(&v_index, cell_load(&v_auto_index, "auto_index"));
            cell_store(&v_auto_index, py_aug_assign("+", &cell_load(&v_auto_index, "auto_index"), &v_int(1)));
        } else {
            if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_index_text, "index_text"), "isascii"), &Vec::new(), &Vec::new()), { let v_index_text = v_index_text.clone(); move || py_call(&py_attr(&cell_load(&v_index_text, "index_text"), "isdigit"), &Vec::new(), &Vec::new()) })) {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_mode, "mode"), &v_str("auto")))) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format では {} と{{0}} のような位置指定を混ぜられません"]))], &Vec::new()));
                }
                cell_store(&v_mode, v_str("explicit"));
                cell_store(&v_index, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_index_text, "index_text")], &Vec::new()), &v_int(9)))), { let v_index_text = v_index_text.clone(); move || py_call(&py_builtin("int"), &vec![cell_load(&v_index_text, "index_text")], &Vec::new()) }, move || py_unary("-", &v_int(1))));
            } else {
                py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の波括弧の中は空か、0 から始まる位置の数で書いてください"]))], &Vec::new()));
            }
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &v_int(0))), { let v_index = v_index.clone(); let v_arguments = v_arguments.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_arguments, "arguments")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format に渡した値が足りません"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_used, "used"), "add"), &vec![cell_load(&v_index, "index")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_format_value"), &vec![py_subscript(&cell_load(&v_arguments, "arguments"), &cell_load(&v_index, "index")), cell_load(&v_spec, "spec"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
        cell_store(&v_position, py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_char, "char"), &v_str("}")))) {
            if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_template, "template"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_position, "position"), &v_int(2)), step: v_none() }))), &v_str("}")))) {
                let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![v_str("}")], &Vec::new());
                cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(2)));
                signal_continue();
            }
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の波括弧が対応していません（}} は }} と書きます）"]))], &Vec::new()));
        } else {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_char, "char")], &Vec::new());
            cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &v_int(1)));
        }
    }
} });
        if t95_code == 1 { break; }
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_used, "used")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_arguments, "arguments")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format に渡した値が ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_arguments, "arguments")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_used, "used")], &Vec::new())), 0, ""), " 個余っています"]))], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&v_str(""), "join"), &vec![cell_load(&v_result, "result")], &Vec::new()));
} })
})), ("_format_value", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t97_bound = py_bind("_format_value", &["value", "spec", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t97_bound[0].clone());
let v_spec = cell(t97_bound[1].clone());
let v_line = cell(t97_bound[2].clone());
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
py_run_func({ let v_align = v_align.clone(); let v_context = v_context.clone(); let v_core = v_core.clone(); let v_decimal = v_decimal.clone(); let v_digits = v_digits.clone(); let v_dot = v_dot.clone(); let v_effective_align = v_effective_align.clone(); let v_fill = v_fill.clone(); let v_fill_char = v_fill_char.clone(); let v_fraction_part = v_fraction_part.clone(); let v_group = v_group.clone(); let v_grouped = v_grouped.clone(); let v_integer_part = v_integer_part.clone(); let v_kind = v_kind.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_magnitude = v_magnitude.clone(); let v_match = v_match.clone(); let v_negative = v_negative.clone(); let v_numeric = v_numeric.clone(); let v_padding = v_padding.clone(); let v_prec_text = v_prec_text.clone(); let v_precision = v_precision.clone(); let v_quantized = v_quantized.clone(); let v_self = v_self.clone(); let v_sign = v_sign.clone(); let v_sign_text = v_sign_text.clone(); let v_spec = v_spec.clone(); let v_value = v_value.clone(); let v_width = v_width.clone(); let v_width_text = v_width_text.clone(); let v_zero = v_zero.clone(); move || {
    cell_store(&v_match, py_call(&py_attr(&py_load_global(&g_get("evaluator._FORMAT_SPEC"), "_FORMAT_SPEC"), "fullmatch"), &vec![cell_load(&v_spec, "spec")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_match, "match"), &v_none())), { let v_match = v_match.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("{"), v_str("}")]), &py_call(&py_attr(&cell_load(&v_match, "match"), "group"), &vec![v_int(1)], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の書式指定 ':", &py_fstr_value(&cell_load(&v_spec, "spec"), 0, ""), "' が正しくありません"]))], &Vec::new()));
    }
    let t98_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_match, "match"), "groups"), &Vec::new(), &Vec::new()), 8);
    cell_store(&v_fill, t98_unpack[0].clone());
    cell_store(&v_align, t98_unpack[1].clone());
    cell_store(&v_sign, t98_unpack[2].clone());
    cell_store(&v_zero, t98_unpack[3].clone());
    cell_store(&v_width_text, t98_unpack[4].clone());
    cell_store(&v_group, t98_unpack[5].clone());
    cell_store(&v_prec_text, t98_unpack[6].clone());
    cell_store(&v_kind, t98_unpack[7].clone());
    cell_store(&v_width, py_cond(py_truthy(&py_and(&cell_load(&v_width_text, "width_text"), { let v_width_text = v_width_text.clone(); move || v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_width_text, "width_text")], &Vec::new()), &v_int(4))) })), { let v_width_text = v_width_text.clone(); move || py_call(&py_builtin("int"), &vec![cell_load(&v_width_text, "width_text")], &Vec::new()) }, move || v_none()));
    if py_truthy(&py_and(&cell_load(&v_width_text, "width_text"), { let v_width_text = v_width_text.clone(); let v_width = v_width.clone(); move || py_or(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_width_text, "width_text")], &Vec::new()), &v_int(4))), { let v_width = v_width.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_width, "width"), &py_load_global(&g_get("evaluator._FORMAT_WIDTH_LIMIT"), "_FORMAT_WIDTH_LIMIT"))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の幅は ", &py_fstr_value(&py_load_global(&g_get("evaluator._FORMAT_WIDTH_LIMIT"), "_FORMAT_WIDTH_LIMIT"), 0, ""), " までです"]))], &Vec::new()));
    }
    cell_store(&v_precision, py_cond(py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_prec_text, "prec_text"), &v_none()))), { let v_prec_text = v_prec_text.clone(); move || v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_prec_text, "prec_text")], &Vec::new()), &v_int(3))) })), { let v_prec_text = v_prec_text.clone(); move || py_call(&py_builtin("int"), &vec![cell_load(&v_prec_text, "prec_text")], &Vec::new()) }, move || v_none()));
    if py_truthy(&py_and(&v_bool((!py_is(&cell_load(&v_prec_text, "prec_text"), &v_none()))), { let v_prec_text = v_prec_text.clone(); let v_precision = v_precision.clone(); move || py_or(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_prec_text, "prec_text")], &Vec::new()), &v_int(3))), { let v_precision = v_precision.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_precision, "precision"), &py_load_global(&g_get("evaluator._FORMAT_PRECISION_LIMIT"), "_FORMAT_PRECISION_LIMIT"))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の小数点以下の桁数は ", &py_fstr_value(&py_load_global(&g_get("evaluator._FORMAT_PRECISION_LIMIT"), "_FORMAT_PRECISION_LIMIT"), 0, ""), " までです"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&cell_load(&v_zero, "zero"), { let v_fill = v_fill.clone(); let v_align = v_align.clone(); move || py_or(&v_bool((!py_is(&cell_load(&v_fill, "fill"), &v_none()))), { let v_align = v_align.clone(); move || v_bool((!py_is(&cell_load(&v_align, "align"), &v_none()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の 0 埋めは寄せ方や埋める文字と同時には書けません"]))], &Vec::new()));
    }
    cell_store(&v_numeric, py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("f"), v_str("%"), v_str("d")]), &cell_load(&v_kind, "kind"))), { let v_numeric = v_numeric.clone(); move || v_bool(!py_truthy(&cell_load(&v_numeric, "numeric"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の :", &py_fstr_value(&cell_load(&v_kind, "kind"), 0, ""), " は数値にだけ使えます"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("d"))), { let v_precision = v_precision.clone(); move || v_bool((!py_is(&cell_load(&v_precision, "precision"), &v_none()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の :d に小数点以下の桁数は書けません"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("s"))), { let v_sign = v_sign.clone(); let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_sign, "sign"), { let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_zero, "zero"), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の符号・0 埋め・桁区切りは数値にだけ使えます"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_numeric, "numeric"))), { let v_sign = v_sign.clone(); let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_sign, "sign"), { let v_zero = v_zero.clone(); let v_group = v_group.clone(); move || py_or(&cell_load(&v_zero, "zero"), { let v_group = v_group.clone(); move || cell_load(&v_group, "group") }) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の符号・0 埋め・桁区切りは数値にだけ使えます"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_kind = v_kind.clone(); let v_precision = v_precision.clone(); move || py_and(&v_bool(py_contains(&v_tuple(vec![v_none(), v_str("s")]), &cell_load(&v_kind, "kind"))), { let v_precision = v_precision.clone(); move || v_bool((!py_is(&cell_load(&v_precision, "precision"), &v_none()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format で数値の小数点以下の桁数を決めるときは :.2f のように f か % を付けてください"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_sign = v_sign.clone(); let v_zero = v_zero.clone(); let v_group = v_group.clone(); let v_kind = v_kind.clone(); let v_value = v_value.clone(); move || py_and(&py_or(&cell_load(&v_sign, "sign"), { let v_zero = v_zero.clone(); let v_group = v_group.clone(); let v_kind = v_kind.clone(); move || py_or(&cell_load(&v_zero, "zero"), { let v_group = v_group.clone(); let v_kind = v_kind.clone(); move || py_or(&cell_load(&v_group, "group"), { let v_kind = v_kind.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("f"), v_str("%"), v_str("d")]), &cell_load(&v_kind, "kind"))) }) }) }), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("evaluator.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format で整形できるのは有限の数値だけです"]))], &Vec::new()));
    }
    cell_store(&v_sign_text, v_str(""));
    if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_kind = v_kind.clone(); move || v_bool((!py_eq(&cell_load(&v_kind, "kind"), &v_str("s")))) })) {
        cell_store(&v_negative, py_or(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op("<", &py_call(&py_attr(&py_load_global(&g_get("evaluator.math"), "math"), "copysign"), &vec![v_float(1.0), cell_load(&v_value, "value")], &Vec::new()), &v_int(0))) }));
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
        cell_store(&v_magnitude, py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("f"), v_str("%")]), &cell_load(&v_kind, "kind")))) {
            cell_store(&v_digits, py_cond(py_truthy(&v_bool(py_is(&cell_load(&v_precision, "precision"), &v_none()))), move || v_int(2), { let v_precision = v_precision.clone(); move || cell_load(&v_precision, "precision") }));
            cell_store(&v_decimal, py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_magnitude, "magnitude"), py_builtin("float")], &Vec::new())), { let v_magnitude = v_magnitude.clone(); move || py_call(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_magnitude, "magnitude")], &Vec::new())], &Vec::new()) }, { let v_magnitude = v_magnitude.clone(); move || py_call(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &vec![cell_load(&v_magnitude, "magnitude")], &Vec::new()) }));
            let t99_mgr = py_call(&py_load_global(&g_get("evaluator.localcontext"), "localcontext"), &Vec::new(), &Vec::new());
            let t100_entered = py_with_enter(&t99_mgr);
            cell_store(&v_context, t100_entered);
            let t101_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_context = v_context.clone(); let v_decimal = v_decimal.clone(); let v_digits = v_digits.clone(); let v_kind = v_kind.clone(); let v_quantized = v_quantized.clone(); move || {
    py_set_attr(&cell_load(&v_context, "context"), "prec", py_call(&py_builtin("max"), &vec![v_int(50), py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![py_attr(&py_call(&py_attr(&cell_load(&v_decimal, "decimal"), "as_tuple"), &Vec::new(), &Vec::new()), "digits")], &Vec::new()), &cell_load(&v_digits, "digits")), &v_int(10)), py_bin_op("+", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_decimal, "decimal"), "adjusted"), &Vec::new(), &Vec::new()), &cell_load(&v_digits, "digits")), &v_int(10))], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("%")))) {
        cell_store(&v_decimal, py_aug_assign("*", &cell_load(&v_decimal, "decimal"), &v_int(100)));
    }
    cell_store(&v_quantized, py_call(&py_attr(&cell_load(&v_decimal, "decimal"), "quantize"), &vec![py_call(&py_attr(&py_call(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &vec![v_int(1)], &Vec::new()), "scaleb"), &vec![py_unary("-", &cell_load(&v_digits, "digits"))], &Vec::new())], &py_kwargs(vec![(Some("rounding"), py_load_global(&g_get("evaluator.ROUND_HALF_UP"), "ROUND_HALF_UP"))])));
} }));
            match t101_result {
                Ok(()) => { py_with_exit(&t99_mgr, None); }
                Err(t102_payload) => {
                    match t102_payload.downcast::<Value>() {
                        Ok(boxed) => {
                            if !py_with_exit(&t99_mgr, Some(&*boxed)) {
                                py_raise_value(*boxed);
                            }
                        }
                        Err(payload) => {
                            py_with_exit(&t99_mgr, None);
                            std::panic::resume_unwind(payload);
                        }
                    }
                }
            }
            cell_store(&v_core, py_call(&py_builtin("format"), &vec![cell_load(&v_quantized, "quantized"), v_str("f")], &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("d")))) {
                if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_magnitude, "magnitude"), py_builtin("float")], &Vec::new()), { let v_magnitude = v_magnitude.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_magnitude, "magnitude"), "is_integer"), &Vec::new(), &Vec::new()))) })) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": format の :d は整数の値にだけ使えます"]))], &Vec::new()));
                }
                cell_store(&v_core, py_call(&py_builtin("str"), &vec![py_call(&py_builtin("int"), &vec![cell_load(&v_magnitude, "magnitude")], &Vec::new())], &Vec::new()));
            } else {
                if py_truthy(&py_and(&cell_load(&v_group, "group"), { let v_magnitude = v_magnitude.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_magnitude, "magnitude"), py_builtin("float")], &Vec::new()) })) {
                    cell_store(&v_core, py_call(&py_builtin("format"), &vec![py_call(&py_load_global(&g_get("evaluator.Decimal"), "Decimal"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_magnitude, "magnitude")], &Vec::new())], &Vec::new()), v_str("f")], &Vec::new()));
                } else {
                    cell_store(&v_core, py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_magnitude, "magnitude")], &Vec::new()));
                }
            }
        }
        if py_truthy(&cell_load(&v_group, "group")) {
            let t103_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_core, "core"), "partition"), &vec![v_str(".")], &Vec::new()), 3);
            cell_store(&v_integer_part, t103_unpack[0].clone());
            cell_store(&v_dot, t103_unpack[1].clone());
            cell_store(&v_fraction_part, t103_unpack[2].clone());
            cell_store(&v_grouped, v_string(py_fstr(&[&py_fstr_value(&py_call(&py_builtin("int"), &vec![cell_load(&v_integer_part, "integer_part")], &Vec::new()), 0, &py_str(&v_string(py_fstr(&[","]))))])));
            cell_store(&v_core, py_bin_op("+", &py_bin_op("+", &cell_load(&v_grouped, "grouped"), &cell_load(&v_dot, "dot")), &cell_load(&v_fraction_part, "fraction_part")));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_kind, "kind"), &v_str("%")))) {
            cell_store(&v_core, py_aug_assign("+", &cell_load(&v_core, "core"), &v_str("%")));
        }
    } else {
        cell_store(&v_core, py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        if py_truthy(&v_bool((!py_is(&cell_load(&v_precision, "precision"), &v_none())))) {
            cell_store(&v_core, py_subscript(&cell_load(&v_core, "core"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_precision, "precision"), step: v_none() }))));
        }
    }
    if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_width, "width"), &v_none())), { let v_width = v_width.clone(); let v_sign_text = v_sign_text.clone(); let v_core = v_core.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_width, "width"), &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_sign_text, "sign_text")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new())))) })) {
        signal_return(py_bin_op("+", &cell_load(&v_sign_text, "sign_text"), &cell_load(&v_core, "core")));
    }
    cell_store(&v_padding, py_bin_op("-", &py_bin_op("-", &cell_load(&v_width, "width"), &py_call(&py_builtin("len"), &vec![cell_load(&v_sign_text, "sign_text")], &Vec::new())), &py_call(&py_builtin("len"), &vec![cell_load(&v_core, "core")], &Vec::new())));
    if py_truthy(&cell_load(&v_zero, "zero")) {
        signal_return(py_bin_op("+", &py_bin_op("+", &cell_load(&v_sign_text, "sign_text"), &py_bin_op("*", &v_str("0"), &cell_load(&v_padding, "padding"))), &cell_load(&v_core, "core")));
    }
    cell_store(&v_fill_char, py_cond(py_truthy(&v_bool((!py_is(&cell_load(&v_fill, "fill"), &v_none())))), { let v_fill = v_fill.clone(); move || cell_load(&v_fill, "fill") }, move || v_str(" ")));
    cell_store(&v_effective_align, cell_load(&v_align, "align"));
    if py_truthy(&v_bool(py_is(&cell_load(&v_effective_align, "effective_align"), &v_none()))) {
        cell_store(&v_effective_align, py_cond(py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_kind = v_kind.clone(); move || v_bool((!py_eq(&cell_load(&v_kind, "kind"), &v_str("s")))) })), move || v_str(">"), move || v_str("<")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_effective_align, "effective_align"), &v_str("<")))) {
        signal_return(py_bin_op("+", &py_bin_op("+", &cell_load(&v_sign_text, "sign_text"), &cell_load(&v_core, "core")), &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &cell_load(&v_padding, "padding"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_effective_align, "effective_align"), &v_str(">")))) {
        signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &cell_load(&v_padding, "padding")), &cell_load(&v_sign_text, "sign_text")), &cell_load(&v_core, "core")));
    }
    cell_store(&v_left, py_bin_op("//", &cell_load(&v_padding, "padding"), &v_int(2)));
    signal_return(py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &cell_load(&v_left, "left")), &cell_load(&v_sign_text, "sign_text")), &cell_load(&v_core, "core")), &py_bin_op("*", &cell_load(&v_fill_char, "fill_char"), &py_bin_op("-", &cell_load(&v_padding, "padding"), &cell_load(&v_left, "left")))));
} })
})), ("_type_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t104_bound = py_bind("_type_builtin", &["name", "value"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t104_bound[0].clone());
let v_value = cell(t104_bound[1].clone());
let v_self = cell(self_value.clone());
let v_integral = cell(v_unbound());
py_run_func({ let v_integral = v_integral.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("type_of")))) {
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("bool")], &Vec::new())) {
            signal_return(v_str("真偽値"));
        }
        if py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())) {
            signal_return(v_str("数値"));
        }
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
            signal_return(v_str("文字列"));
        }
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())) {
            signal_return(v_str("リスト"));
        }
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())) {
            signal_return(v_str("辞書"));
        }
        signal_return(v_str("なし"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_number")))) {
        signal_return(py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_text")))) {
        signal_return(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_boolean")))) {
        signal_return(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("bool")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_list")))) {
        signal_return(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_dict")))) {
        signal_return(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("evaluator.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
        signal_return(v_bool(false));
    }
    cell_store(&v_integral, py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_attr(&cell_load(&v_value, "value"), "is_integer"), &Vec::new(), &Vec::new()) }));
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_integer")))), { let v_integral = v_integral.clone(); move || cell_load(&v_integral, "integral") }, { let v_integral = v_integral.clone(); move || v_bool(!py_truthy(&cell_load(&v_integral, "integral"))) }));
} })
})), ("_wait_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t105_bound = py_bind("_wait_builtin", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t105_bound[0].clone());
let v_line = cell(t105_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("evaluator.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wait の秒数は数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wait の秒数は 0 以上で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_load_global(&g_get("evaluator._WAIT_LIMIT"), "_WAIT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wait で待てるのは ", &py_fstr_value(&py_load_global(&g_get("evaluator._WAIT_LIMIT"), "_WAIT_LIMIT"), 0, ""), " 秒（1 時間）までです"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_sleeper"), &vec![py_call(&py_builtin("float"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_env_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t106_bound = py_bind("_env_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t106_bound[0].clone());
let v_values = cell(t106_bound[1].clone());
let v_line = cell(t106_bound[2].clone());
let v_self = cell(self_value.clone());
let v_default = cell(v_unbound());
let v_source = cell(v_unbound());
let v_var_name = cell(v_unbound());
py_run_func({ let v_default = v_default.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_source = v_source.clone(); let v_values = v_values.clone(); let v_var_name = v_var_name.clone(); move || {
    cell_store(&v_var_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_var_name, "var_name"))), { let v_var_name = v_var_name.clone(); move || py_or(&v_bool(py_contains(&cell_load(&v_var_name, "var_name"), &v_str("="))), { let v_var_name = v_var_name.clone(); move || v_bool(py_contains(&cell_load(&v_var_name, "var_name"), &v_str("\u{0}"))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の名前は空でない文字列で書いてください（= は含められません）"]))], &Vec::new()));
    }
    cell_store(&v_source, py_cond(py_truthy(&v_bool(py_is(&py_attr(&cell_load(&v_self, "self"), "_environ"), &v_none()))), move || py_attr(&py_load_global(&g_get("evaluator.os"), "os"), "environ"), { let v_self = v_self.clone(); move || py_attr(&cell_load(&v_self, "self"), "_environ") }));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_env")))) {
        signal_return(v_bool(py_contains(&cell_load(&v_source, "source"), &cell_load(&v_var_name, "var_name"))));
    }
    cell_store(&v_default, v_str(""));
    if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))) {
        cell_store(&v_default, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_source, "source"), "get"), &vec![cell_load(&v_var_name, "var_name"), cell_load(&v_default, "default")], &Vec::new()));
} })
})), ("_parse_moment", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("_parse_moment", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t107_bound[0].clone());
let v_line = cell(t107_bound[1].clone());
let v_name = cell(t107_bound[2].clone());
let v_groups = cell(v_unbound());
let v_has_time = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_moment = cell(v_unbound());
let v_parts = cell(v_unbound());
py_run_func({ let v_groups = v_groups.clone(); let v_has_time = v_has_time.clone(); let v_line = v_line.clone(); let v_matched = v_matched.clone(); let v_moment = v_moment.clone(); let v_name = v_name.clone(); let v_parts = v_parts.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは日付・日時の文字列だけです"]))], &Vec::new()));
    }
    cell_store(&v_matched, py_call(&py_attr(&py_load_global(&g_get("evaluator._DATE_TEXT"), "_DATE_TEXT"), "fullmatch"), &vec![py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new())], &Vec::new()));
    if py_truthy(&v_bool(py_is(&cell_load(&v_matched, "matched"), &v_none()))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": '", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "' は日付・日時の形ではありません（例: \"2026-12-23\"、\"2026-12-23 13:05:09\"）"]))], &Vec::new()));
    }
    cell_store(&v_groups, py_call(&py_attr(&cell_load(&v_matched, "matched"), "groups"), &Vec::new(), &Vec::new()));
    cell_store(&v_has_time, v_bool((!py_is(&py_subscript(&cell_load(&v_groups, "groups"), &v_int(3)), &v_none()))));
    cell_store(&v_parts, { let v_groups = v_groups.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t108_iter = py_iterate(&cell_load(&v_groups, "groups"));
    loop {
        let Some(t109_item) = py_iter_next(&t108_iter) else { break; };
        cell_store(&v_group, t109_item);
        if py_truthy(&v_bool((!py_is(&cell_load(&v_group, "group"), &v_none())))) {
            items.push(py_call(&py_builtin("int"), &vec![cell_load(&v_group, "group")], &Vec::new()));
        }
    }
    v_list(items)
} });
    cell_store(&v_moment, py_call(&py_attr(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_make_moment"), &vec![cell_load(&v_parts, "parts"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    signal_return(v_tuple(vec![cell_load(&v_moment, "moment"), cell_load(&v_has_time, "has_time")]));
} })
})), ("_days_in_month", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t110_bound = py_bind("_days_in_month", &["year", "month"], vec![], &[], vec![], args, kwargs);
let v_year = cell(t110_bound[0].clone());
let v_month = cell(t110_bound[1].clone());
py_run_func({ let v_month = v_month.clone(); let v_year = v_year.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_month, "month"), &v_int(2)))) {
        signal_return(py_cond(py_truthy(&py_call(&py_attr(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_is_leap_year"), &vec![cell_load(&v_year, "year")], &Vec::new())), move || v_int(29), move || v_int(28)));
    }
    signal_return(py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_int(4), v_int(6), v_int(9), v_int(11)]), &cell_load(&v_month, "month")))), move || v_int(30), move || v_int(31)));
} })
})), ("_shift_months", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t111_bound = py_bind("_shift_months", &["moment", "months"], vec![], &[], vec![], args, kwargs);
let v_moment = cell(t111_bound[0].clone());
let v_months = cell(t111_bound[1].clone());
let v_day = cell(v_unbound());
let v_index = cell(v_unbound());
let v_month = cell(v_unbound());
let v_month_zero = cell(v_unbound());
let v_year = cell(v_unbound());
py_run_func({ let v_day = v_day.clone(); let v_index = v_index.clone(); let v_moment = v_moment.clone(); let v_month = v_month.clone(); let v_month_zero = v_month_zero.clone(); let v_months = v_months.clone(); let v_year = v_year.clone(); move || {
    cell_store(&v_index, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &py_attr(&cell_load(&v_moment, "moment"), "year"), &v_int(12)), &py_bin_op("-", &py_attr(&cell_load(&v_moment, "moment"), "month"), &v_int(1))), &cell_load(&v_months, "months")));
    let t112_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_index, "index"), v_int(12)], &Vec::new()), 2);
    cell_store(&v_year, t112_unpack[0].clone());
    cell_store(&v_month_zero, t112_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&{
    let t113_cmp = v_int(1);
    let mut t114_cmp_result = true;
    let t115_cmp = if t114_cmp_result { cell_load(&v_year, "year") } else { v_none() };
    if t114_cmp_result && !py_compare_op("<=", &t113_cmp, &t115_cmp) { t114_cmp_result = false; }
    let t116_cmp = if t114_cmp_result { v_int(9999) } else { v_none() };
    if t114_cmp_result && !py_compare_op("<=", &t115_cmp, &t116_cmp) { t114_cmp_result = false; }
    v_bool(t114_cmp_result)
}))) {
        signal_return(v_none());
    }
    cell_store(&v_month, py_bin_op("+", &cell_load(&v_month_zero, "month_zero"), &v_int(1)));
    cell_store(&v_day, py_call(&py_builtin("min"), &vec![py_attr(&cell_load(&v_moment, "moment"), "day"), py_call(&py_attr(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_days_in_month"), &vec![cell_load(&v_year, "year"), cell_load(&v_month, "month")], &Vec::new())], &Vec::new()));
    signal_return(py_call(&py_attr(&cell_load(&v_moment, "moment"), "replace"), &Vec::new(), &py_kwargs(vec![(Some("year"), cell_load(&v_year, "year")), (Some("month"), cell_load(&v_month, "month")), (Some("day"), cell_load(&v_day, "day"))])));
} })
})), ("_complete_months", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t117_bound = py_bind("_complete_months", &["start", "end"], vec![], &[], vec![], args, kwargs);
let v_start = cell(t117_bound[0].clone());
let v_end = cell(t117_bound[1].clone());
let v_anchor = cell(v_unbound());
let v_months = cell(v_unbound());
py_run_func({ let v_anchor = v_anchor.clone(); let v_end = v_end.clone(); let v_months = v_months.clone(); let v_start = v_start.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")))) {
        signal_return(py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_complete_months"), &vec![cell_load(&v_end, "end"), cell_load(&v_start, "start")], &Vec::new())));
    }
    cell_store(&v_months, py_bin_op("+", &py_bin_op("*", &py_bin_op("-", &py_attr(&cell_load(&v_end, "end"), "year"), &py_attr(&cell_load(&v_start, "start"), "year")), &v_int(12)), &py_bin_op("-", &py_attr(&cell_load(&v_end, "end"), "month"), &py_attr(&cell_load(&v_start, "start"), "month"))));
    cell_store(&v_anchor, py_call(&py_attr(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_shift_months"), &vec![py_call(&py_attr(&py_load_global(&g_get("evaluator.datetime"), "datetime"), "datetime"), &vec![py_attr(&cell_load(&v_start, "start"), "year"), py_attr(&cell_load(&v_start, "start"), "month"), py_attr(&cell_load(&v_start, "start"), "day")], &Vec::new()), cell_load(&v_months, "months")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_is(&cell_load(&v_anchor, "anchor"), &v_none())), { let v_anchor = v_anchor.clone(); let v_end = v_end.clone(); move || v_bool(py_compare_op(">", &py_call(&py_attr(&cell_load(&v_anchor, "anchor"), "date"), &Vec::new(), &Vec::new()), &cell_load(&v_end, "end"))) })) {
        cell_store(&v_months, py_aug_assign("-", &cell_load(&v_months, "months"), &v_int(1)));
    }
    signal_return(cell_load(&v_months, "months"));
} })
})), ("_business_days_between", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t118_bound = py_bind("_business_days_between", &["start", "end"], vec![], &[], vec![], args, kwargs);
let v_start = cell(t118_bound[0].clone());
let v_end = cell(t118_bound[1].clone());
let v_count = cell(v_unbound());
let v_days = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_weeks = cell(v_unbound());
py_run_func({ let v_count = v_count.clone(); let v_days = v_days.clone(); let v_end = v_end.clone(); let v_offset = v_offset.clone(); let v_rest = v_rest.clone(); let v_start = v_start.clone(); let v_weeks = v_weeks.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")))) {
        signal_return(py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_business_days_between"), &vec![cell_load(&v_end, "end"), cell_load(&v_start, "start")], &Vec::new())));
    }
    cell_store(&v_days, py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")), "days"));
    let t119_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_days, "days"), v_int(7)], &Vec::new()), 2);
    cell_store(&v_weeks, t119_unpack[0].clone());
    cell_store(&v_rest, t119_unpack[1].clone());
    cell_store(&v_count, py_bin_op("*", &cell_load(&v_weeks, "weeks"), &v_int(5)));
    let t120_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_rest, "rest")], &Vec::new()));
    loop {
        let Some(t122_item) = py_iter_next(&t120_iter) else { break; };
        cell_store(&v_offset, t122_item);
        let t123_code = py_run_loop_body({ let v_end = v_end.clone(); let v_offset = v_offset.clone(); let v_count = v_count.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&py_bin_op("-", &cell_load(&v_end, "end"), &py_call(&py_attr(&py_load_global(&g_get("evaluator.datetime"), "datetime"), "timedelta"), &Vec::new(), &py_kwargs(vec![(Some("days"), cell_load(&v_offset, "offset"))]))), "weekday"), &Vec::new(), &Vec::new()), &v_int(5)))) {
        cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
    }
} });
        if t123_code == 1 { break; }
    }
    signal_return(cell_load(&v_count, "count"));
} })
})), ("_require_candidates", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t124_bound = py_bind("_require_candidates", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t124_bound[0].clone());
let v_line = cell(t124_bound[1].clone());
let v_name = cell(t124_bound[2].clone());
let v_candidates = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
py_run_func({ let v_candidates = v_candidates.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_parts, py_call(&py_attr(&py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"), "_require_list"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_candidates, v_list(vec![]));
    let t125_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t127_item) = py_iter_next(&t125_iter) else { break; };
        cell_store(&v_part, t127_item);
        let t128_code = py_run_loop_body({ let v_part = v_part.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_candidates = v_candidates.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_part, "part"), py_builtin("str")], &Vec::new()))), { let v_part = v_part.clone(); move || v_bool(!py_truthy(&cell_load(&v_part, "part"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の候補は空でない文字列のリストで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_candidates, "candidates"), &cell_load(&v_part, "part"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_candidates, "candidates"), "append"), &vec![cell_load(&v_part, "part")], &Vec::new());
    }
} });
        if t128_code == 1 { break; }
    }
    signal_return(cell_load(&v_candidates, "candidates"));
} })
})), ("_require_number", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t129_bound = py_bind("_require_number", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t129_bound[0].clone());
let v_line = cell(t129_bound[1].clone());
let v_name = cell(t129_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは数値だけです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_require_integer", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t130_bound = py_bind("_require_integer", &["value", "line", "name", "label"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t130_bound[0].clone());
let v_line = cell(t130_bound[1].clone());
let v_name = cell(t130_bound[2].clone());
let v_label = cell(t130_bound[3].clone());
py_run_func({ let v_label = v_label.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_value, "value"), "is_integer"), &Vec::new(), &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は整数で書いてください"]))], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} })
})), ("_slice_position", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t131_bound = py_bind("_slice_position", &["value", "line", "label"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t131_bound[0].clone());
let v_line = cell(t131_bound[1].clone());
let v_label = cell(t131_bound[2].clone());
let v_position = cell(v_unbound());
py_run_func({ let v_label = v_label.clone(); let v_line = v_line.clone(); let v_position = v_position.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_value, "value"), "is_integer"), &Vec::new(), &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は整数で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_position, py_call(&py_builtin("int"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は 0 以上で書いてください"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_position, "position"));
} })
})), ("_require_list", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t132_bound = py_bind("_require_list", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t132_bound[0].clone());
let v_line = cell(t132_bound[1].clone());
let v_name = cell(t132_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのはリストだけです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_require_dict", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t133_bound = py_bind("_require_dict", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t133_bound[0].clone());
let v_line = cell(t133_bound[1].clone());
let v_name = cell(t133_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは辞書だけです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_require_key", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t134_bound = py_bind("_require_key", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t134_bound[0].clone());
let v_line = cell(t134_bound[1].clone());
let v_name = cell(t134_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは文字列で書いてください"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_require_string", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t135_bound = py_bind("_require_string", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t135_bound[0].clone());
let v_line = cell(t135_bound[1].clone());
let v_name = cell(t135_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは文字列だけです"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_checked_index", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t136_bound = py_bind("_checked_index", &["target", "index_expr", "env", "line"], vec![], &["for_assign"], vec![v_bool(false)], args, kwargs);
let v_target = cell(t136_bound[0].clone());
let v_index_expr = cell(t136_bound[1].clone());
let v_env = cell(t136_bound[2].clone());
let v_line = cell(t136_bound[3].clone());
let v_for_assign = cell(t136_bound[4].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_noun = cell(v_unbound());
let v_position = cell(v_unbound());
let v_shown = cell(v_unbound());
let v_unit = cell(v_unbound());
py_run_func({ let v_env = v_env.clone(); let v_for_assign = v_for_assign.clone(); let v_index = v_index.clone(); let v_index_expr = v_index_expr.clone(); let v_line = v_line.clone(); let v_noun = v_noun.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_shown = v_shown.clone(); let v_target = v_target.clone(); let v_unit = v_unit.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), v_tuple(vec![py_builtin("list"), py_builtin("str"), py_builtin("dict")])], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字で取り出せるのはリストか文字列か辞書だけです"]))], &Vec::new()));
    }
    cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![cell_load(&v_index_expr, "index_expr"), cell_load(&v_env, "env")], &Vec::new()));
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), py_builtin("dict")], &Vec::new())) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_index, "index"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 辞書のキーは文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_for_assign, "for_assign"))), { let v_index = v_index.clone(); let v_target = v_target.clone(); move || v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("evaluator._suggestion"), "_suggestion"), &vec![cell_load(&v_index, "index"), cell_load(&v_target, "target")], &Vec::new()), 0, "")]))], &Vec::new()));
        }
        signal_return(cell_load(&v_index, "index"));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_index, "index")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字は数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_index, "index"), py_builtin("float")], &Vec::new()), { let v_index = v_index.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_index, "index"), "is_integer"), &Vec::new(), &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字は整数で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_position, py_call(&py_builtin("int"), &vec![cell_load(&v_index, "index")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
        cell_store(&v_unit, py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), py_builtin("str")], &Vec::new())), move || v_str("文字"), move || v_str("個")));
        cell_store(&v_noun, py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), py_builtin("str")], &Vec::new())), move || v_str("文字"), move || v_str("要素")));
        cell_store(&v_shown, py_cond(py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_attr(&cell_load(&v_position, "position"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(200)))), { let v_position = v_position.clone(); move || cell_load(&v_position, "position") }, move || v_str("大きすぎる数")));
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 添字 ", &py_fstr_value(&cell_load(&v_shown, "shown"), 0, ""), " は範囲外です（", &py_fstr_value(&cell_load(&v_noun, "noun"), 0, ""), "は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " ", &py_fstr_value(&cell_load(&v_unit, "unit"), 0, ""), "です）"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_position, "position"));
} })
})), ("_execute_if", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t137_bound = py_bind("_execute_if", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t137_bound[0].clone());
let v_env = cell(t137_bound[1].clone());
let v_self = cell(self_value.clone());
let v_condition = cell(v_unbound());
py_run_func({ let v_condition = v_condition.clone(); let v_env = v_env.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); move || {
    cell_store(&v_condition, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "condition"), cell_load(&v_env, "env")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_condition, "condition"), py_builtin("bool")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_statement, "statement"), "line"), 0, ""), ": if の条件は true か false で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&cell_load(&v_condition, "condition")) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_statement, "statement"), "then_branch"), cell_load(&v_env, "env")], &Vec::new());
    } else {
        if py_truthy(&v_bool((!py_is(&py_attr(&cell_load(&v_statement, "statement"), "else_branch"), &v_none())))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_statement, "statement"), "else_branch"), cell_load(&v_env, "env")], &Vec::new());
        }
    }
} })
})), ("_execute_repeat", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t138_bound = py_bind("_execute_repeat", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t138_bound[0].clone());
let v_env = cell(t138_bound[1].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_count = cell(v_unbound());
let v_line = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_count = v_count.clone(); let v_env = v_env.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); move || {
    cell_store(&v_line, py_attr(&cell_load(&v_statement, "statement"), "line"));
    cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "count"), cell_load(&v_env, "env")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_count, "count")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat の回数は数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_count, "count"), py_builtin("float")], &Vec::new()), { let v_count = v_count.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_count, "count"), "is_integer"), &Vec::new(), &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat の回数は整数で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": repeat の回数は 0 以上で書いてください"]))], &Vec::new()));
    }
    let t139_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("int"), &vec![cell_load(&v_count, "count")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t141_item) = py_iter_next(&t139_iter) else { break; };
        cell_store(&v__, t141_item);
        let t142_code = py_run_loop_body({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let t144_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_statement, "statement"), "body"), cell_load(&v_env, "env")], &Vec::new());
} }));
    match t144_result {
        Ok(()) => {}
        Err(t145_exc) => {
            let t145_exc = match t145_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t146_matched = false;
            if !t146_matched && py_exc_matches(&t145_exc, &py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal")) {
                t146_matched = true;
                py_current_exc_push(t145_exc.clone());
                let t147_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_continue();
}));
                py_current_exc_pop();
                if let Err(payload) = t147_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t146_matched && py_exc_matches(&t145_exc, &py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal")) {
                t146_matched = true;
                py_current_exc_push(t145_exc.clone());
                let t148_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_break();
}));
                py_current_exc_pop();
                if let Err(payload) = t148_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t146_matched {
                py_raise_value(t145_exc);
            }
        }
    }
} });
        if t142_code == 1 { break; }
    }
} })
})), ("_execute_while", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t149_bound = py_bind("_execute_while", &["statement", "env"], vec![], &[], vec![], args, kwargs);
let v_statement = cell(t149_bound[0].clone());
let v_env = cell(t149_bound[1].clone());
let v_self = cell(self_value.clone());
let v_condition = cell(v_unbound());
let v_iterations = cell(v_unbound());
let v_line = cell(v_unbound());
py_run_func({ let v_condition = v_condition.clone(); let v_env = v_env.clone(); let v_iterations = v_iterations.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); move || {
    cell_store(&v_line, py_attr(&cell_load(&v_statement, "statement"), "line"));
    cell_store(&v_iterations, v_int(0));
    while py_truthy(&v_bool(true)) {
        let t151_code = py_run_loop_body({ let v_condition = v_condition.clone(); let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); let v_line = v_line.clone(); let v_iterations = v_iterations.clone(); move || {
    cell_store(&v_condition, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_statement, "statement"), "condition"), cell_load(&v_env, "env")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_condition, "condition"), py_builtin("bool")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": while の条件は true か false で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_condition, "condition")))) {
        signal_return(v_none());
    }
    cell_store(&v_iterations, py_aug_assign("+", &cell_load(&v_iterations, "iterations"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_iterations, "iterations"), &py_load_global(&g_get("evaluator._WHILE_LIMIT"), "_WHILE_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": while の繰り返しが ", &py_fstr_value(&py_load_global(&g_get("evaluator._WHILE_LIMIT"), "_WHILE_LIMIT"), 0, ""), " 回を超えました（条件が変わらず、終わらなくなっていないか確かめてください）"]))], &Vec::new()));
    }
    let t153_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_statement = v_statement.clone(); let v_env = v_env.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_execute_all"), &vec![py_attr(&cell_load(&v_statement, "statement"), "body"), cell_load(&v_env, "env")], &Vec::new());
} }));
    match t153_result {
        Ok(()) => {}
        Err(t154_exc) => {
            let t154_exc = match t154_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t155_matched = false;
            if !t155_matched && py_exc_matches(&t154_exc, &py_load_global(&g_get("evaluator._ContinueSignal"), "_ContinueSignal")) {
                t155_matched = true;
                py_current_exc_push(t154_exc.clone());
                let t156_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_continue();
}));
                py_current_exc_pop();
                if let Err(payload) = t156_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t155_matched && py_exc_matches(&t154_exc, &py_load_global(&g_get("evaluator._BreakSignal"), "_BreakSignal")) {
                t155_matched = true;
                py_current_exc_push(t154_exc.clone());
                let t157_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_none());
}));
                py_current_exc_pop();
                if let Err(payload) = t157_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t155_matched {
                py_raise_value(t154_exc);
            }
        }
    }
} });
        if t151_code == 1 { break; }
    }
} })
})), ("_value", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t158_bound = py_bind("_value", &["expression", "env"], vec![], &[], vec![], args, kwargs);
let v_expression = cell(t158_bound[0].clone());
let v_env = cell(t158_bound[1].clone());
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
py_run_func({ let v_binary = v_binary.clone(); let v_env = v_env.clone(); let v_expression = v_expression.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_key_expr = v_key_expr.clone(); let v_node = v_node.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_spine = v_spine.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_value_expr = v_value_expr.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.StringLiteral"), "StringLiteral")], &Vec::new())) {
        signal_return(py_attr(&cell_load(&v_expression, "expression"), "value"));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.NumberLiteral"), "NumberLiteral")], &Vec::new())) {
        signal_return(py_attr(&cell_load(&v_expression, "expression"), "value"));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.BoolLiteral"), "BoolLiteral")], &Vec::new())) {
        signal_return(py_attr(&cell_load(&v_expression, "expression"), "value"));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.Identifier"), "Identifier")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_env, "env"), "lookup"), &vec![py_attr(&cell_load(&v_expression, "expression"), "name"), py_attr(&cell_load(&v_expression, "expression"), "line")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.ListLiteral"), "ListLiteral")], &Vec::new())) {
        signal_return({ let v_expression = v_expression.clone(); let v_self = v_self.clone(); let v_env = v_env.clone(); {
    let v_element = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t159_iter = py_iterate(&py_attr(&cell_load(&v_expression, "expression"), "elements"));
    loop {
        let Some(t160_item) = py_iter_next(&t159_iter) else { break; };
        cell_store(&v_element, t160_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![cell_load(&v_element, "element"), cell_load(&v_env, "env")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.DictLiteral"), "DictLiteral")], &Vec::new())) {
        cell_store(&v_result, py_dict_literal(vec![]));
        let t161_iter = py_iterate(&py_attr(&cell_load(&v_expression, "expression"), "entries"));
        loop {
            let Some(t163_item) = py_iter_next(&t161_iter) else { break; };
            let t164_unpack = py_unpack(&t163_item, 2);
            cell_store(&v_key_expr, t164_unpack[0].clone());
            cell_store(&v_value_expr, t164_unpack[1].clone());
            let t165_code = py_run_loop_body({ let v_key = v_key.clone(); let v_self = v_self.clone(); let v_key_expr = v_key_expr.clone(); let v_env = v_env.clone(); let v_expression = v_expression.clone(); let v_result = v_result.clone(); let v_value_expr = v_value_expr.clone(); move || {
    cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![cell_load(&v_key_expr, "key_expr"), cell_load(&v_env, "env")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "line"), 0, ""), ": 辞書のキーは文字列で書いてください"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![cell_load(&v_value_expr, "value_expr"), cell_load(&v_env, "env")], &Vec::new()));
} });
            if t165_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.IndexExpr"), "IndexExpr")], &Vec::new())) {
        cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_expression, "expression"), "target"), cell_load(&v_env, "env")], &Vec::new()));
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_checked_index"), &vec![cell_load(&v_target, "target"), py_attr(&cell_load(&v_expression, "expression"), "index"), cell_load(&v_env, "env"), py_attr(&cell_load(&v_expression, "expression"), "line")], &Vec::new()));
        py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_target, "target"), v_tuple(vec![py_builtin("list"), py_builtin("str"), py_builtin("dict")])], &Vec::new())), &v_none());
        signal_return(py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.AskExpr"), "AskExpr")], &Vec::new())) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_ask"), &vec![cell_load(&v_expression, "expression"), cell_load(&v_env, "env")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.CallExpr"), "CallExpr")], &Vec::new())) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_call"), &vec![cell_load(&v_expression, "expression"), cell_load(&v_env, "env")], &Vec::new()));
        if py_truthy(&v_bool(py_is(&cell_load(&v_value, "value"), &py_load_global(&g_get("evaluator._NO_VALUE"), "_NO_VALUE")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "line"), 0, ""), ": レシピ '", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "name"), 0, ""), "' は値を返しません（serve がありません）"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_expression, "expression"), py_load_global(&g_get("evaluator.BinaryExpr"), "BinaryExpr")], &Vec::new())) {
        cell_store(&v_spine, v_list(vec![]));
        cell_store(&v_node, cell_load(&v_expression, "expression"));
        while py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_node, "node"), py_load_global(&g_get("evaluator.BinaryExpr"), "BinaryExpr")], &Vec::new())) {
            let t167_code = py_run_loop_body({ let v_spine = v_spine.clone(); let v_node = v_node.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_spine, "spine"), "append"), &vec![cell_load(&v_node, "node")], &Vec::new());
    cell_store(&v_node, py_attr(&cell_load(&v_node, "node"), "left"));
} });
            if t167_code == 1 { break; }
        }
        cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![cell_load(&v_node, "node"), cell_load(&v_env, "env")], &Vec::new()));
        let t168_iter = py_iterate(&py_call(&py_builtin("reversed"), &vec![cell_load(&v_spine, "spine")], &Vec::new()));
        loop {
            let Some(t170_item) = py_iter_next(&t168_iter) else { break; };
            cell_store(&v_binary, t170_item);
            let t171_code = py_run_loop_body({ let v_right = v_right.clone(); let v_self = v_self.clone(); let v_binary = v_binary.clone(); let v_env = v_env.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_binary, "binary"), "right"), cell_load(&v_env, "env")], &Vec::new()));
    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_binary_values"), &vec![cell_load(&v_result, "result"), cell_load(&v_right, "right"), py_attr(&cell_load(&v_binary, "binary"), "operator"), py_attr(&cell_load(&v_binary, "binary"), "line")], &Vec::new()));
} });
            if t171_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    py_raise_obj(&py_call(&py_builtin("RuntimeError"), &vec![v_str("unknown AST node")], &Vec::new()));
} })
})), ("_ask", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t172_bound = py_bind("_ask", &["expression", "env"], vec![], &[], vec![], args, kwargs);
let v_expression = cell(t172_bound[0].clone());
let v_env = cell(t172_bound[1].clone());
let v_self = cell(self_value.clone());
let v_answer = cell(v_unbound());
let v_prompt = cell(v_unbound());
py_run_func({ let v_answer = v_answer.clone(); let v_env = v_env.clone(); let v_expression = v_expression.clone(); let v_prompt = v_prompt.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_prompt, py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_value"), &vec![py_attr(&cell_load(&v_expression, "expression"), "prompt"), cell_load(&v_env, "env")], &Vec::new())], &Vec::new()));
    let t174_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_answer = v_answer.clone(); let v_self = v_self.clone(); let v_prompt = v_prompt.clone(); move || {
    cell_store(&v_answer, py_call(&py_attr(&cell_load(&v_self, "self"), "_input"), &vec![cell_load(&v_prompt, "prompt")], &Vec::new()));
} }));
    match t174_result {
        Ok(()) => {}
        Err(t175_exc) => {
            let t175_exc = match t175_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t176_matched = false;
            if !t176_matched && py_exc_matches(&t175_exc, &py_builtin("EOFError")) {
                t176_matched = true;
                py_current_exc_push(t175_exc.clone());
                let t177_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_expression = v_expression.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.InputEndedError"), "InputEndedError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&py_attr(&cell_load(&v_expression, "expression"), "line"), 0, ""), ": 入力が終わりました（ask に答える入力がありません）"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t177_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t176_matched {
                py_raise_value(t175_exc);
            }
        }
    }
    signal_return(py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_answer, "answer"), py_builtin("str")], &Vec::new())), { let v_answer = v_answer.clone(); move || cell_load(&v_answer, "answer") }, { let v_answer = v_answer.clone(); move || py_call(&py_builtin("str"), &vec![cell_load(&v_answer, "answer")], &Vec::new()) }));
} })
})), ("_binary_values", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t178_bound = py_bind("_binary_values", &["left", "right", "operator", "line"], vec![], &[], vec![], args, kwargs);
let v_left = cell(t178_bound[0].clone());
let v_right = cell(t178_bound[1].clone());
let v_operator = cell(t178_bound[2].clone());
let v_line = cell(t178_bound[3].clone());
let v_self = cell(self_value.clone());
let v_equal = cell(v_unbound());
py_run_func({ let v_equal = v_equal.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_operator = v_operator.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("+")))) {
        if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("str")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("str")], &Vec::new()) })) {
            signal_return(py_bin_op("+", &py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_left, "left")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_right, "right")], &Vec::new())));
        }
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("list")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("list")], &Vec::new()) })) {
            signal_return(v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_left, "left")), ArgPart::Star(cell_load(&v_right, "right"))])));
        }
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("dict")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("dict")], &Vec::new()) })) {
            signal_return(py_dict_literal(vec![(None, cell_load(&v_left, "left")), (None, cell_load(&v_right, "right"))]));
        }
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("dict")], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 辞書に足せるのは辞書か文字列だけです"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("list")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("list")], &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": リストに足せるのはリストか文字列だけです"]))], &Vec::new()));
        }
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("dict")], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 辞書に足せるのは辞書か文字列だけです"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_arithmetic"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right"), cell_load(&v_operator, "operator"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("=="), v_str("!=")]), &cell_load(&v_operator, "operator")))) {
        cell_store(&v_equal, py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("==")))), { let v_equal = v_equal.clone(); move || cell_load(&v_equal, "equal") }, { let v_equal = v_equal.clone(); move || v_bool(!py_truthy(&cell_load(&v_equal, "equal"))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("<"), v_str("<="), v_str(">"), v_str(">=")]), &cell_load(&v_operator, "operator")))) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_left, "left")], &Vec::new()))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_right, "right")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 比べられるのは数値だけです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("<")))) {
            signal_return(v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("<=")))) {
            signal_return(v_bool(py_compare_op("<=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str(">")))) {
            signal_return(v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
        }
        signal_return(v_bool(py_compare_op(">=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_arithmetic"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right"), cell_load(&v_operator, "operator"), cell_load(&v_line, "line")], &Vec::new()));
} })
})), ("_arithmetic", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t179_bound = py_bind("_arithmetic", &["left", "right", "operator", "line"], vec![], &[], vec![], args, kwargs);
let v_left = cell(t179_bound[0].clone());
let v_right = cell(t179_bound[1].clone());
let v_operator = cell(t179_bound[2].clone());
let v_line = cell(t179_bound[3].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_left = v_left.clone(); let v_line = v_line.clone(); let v_operator = v_operator.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_left, "left")], &Vec::new()))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call(&py_load_global(&g_get("evaluator._is_number"), "_is_number"), &vec![cell_load(&v_right, "right")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算できるのは数値だけです"]))], &Vec::new()));
    }
    let t181_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_operator = v_operator.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let v_line = v_line.clone(); move || {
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
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 で割ることはできません"]))], &Vec::new()));
        }
        signal_return(py_bin_op("/", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operator, "operator"), &v_str("%")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 で割った余りは求められません"]))], &Vec::new()));
        }
        signal_return(py_bin_op("%", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
} }));
    match t181_result {
        Ok(()) => {}
        Err(t182_exc) => {
            let t182_exc = match t182_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t183_matched = false;
            if !t183_matched && py_exc_matches(&t182_exc, &py_builtin("OverflowError")) {
                t183_matched = true;
                py_current_exc_push(t182_exc.clone());
                let t184_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t184_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t183_matched {
                py_raise_value(t182_exc);
            }
        }
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 知らない演算子 '", &py_fstr_value(&cell_load(&v_operator, "operator"), 0, ""), "' です"]))], &Vec::new()));
} })
})), ("_equal", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t185_bound = py_bind("_equal", &["left", "right", "seen"], vec![], &[], vec![], args, kwargs);
let v_left = cell(t185_bound[0].clone());
let v_right = cell(t185_bound[1].clone());
let v_seen = cell(t185_bound[2].clone());
let v_cls = cell(self_value.clone());
let v_pair = cell(v_unbound());
py_run_func({ let v_cls = v_cls.clone(); let v_left = v_left.clone(); let v_pair = v_pair.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); move || {
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("bool")], &Vec::new()), &py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("bool")], &Vec::new()))))) {
        signal_return(v_bool(false));
    }
    if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("dict")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("dict")], &Vec::new()) })) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("dict")], &Vec::new()))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("dict")], &Vec::new()))) })) {
            signal_return(v_bool(false));
        }
        cell_store(&v_pair, v_tuple(vec![py_call(&py_builtin("id"), &vec![cell_load(&v_left, "left")], &Vec::new()), py_call(&py_builtin("id"), &vec![cell_load(&v_right, "right")], &Vec::new())]));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_pair, "pair")))) {
            signal_return(v_bool(true));
        }
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_pair, "pair")], &Vec::new());
        signal_return(py_and(&v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_left, "left"), "keys"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_right, "right"), "keys"), &Vec::new(), &Vec::new()))), { let v_left = v_left.clone(); let v_cls = v_cls.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_left = v_left.clone(); let v_cls = v_cls.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); {
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_left, "left")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t186_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t186_pull = t186_pull.clone(); let v_left = v_left.clone(); let v_cls = v_cls.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t187_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t187_item) = t187_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_key, t187_item);
                return Some(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_equal"), &vec![py_subscript(&cell_load(&v_left, "left"), &cell_load(&v_key, "key")), py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key")), cell_load(&v_seen, "seen")], &Vec::new()));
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
    if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("list")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("list")], &Vec::new()) })) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("list")], &Vec::new()))), { let v_right = v_right.clone(); move || v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("list")], &Vec::new()))) })) {
            signal_return(v_bool(false));
        }
        cell_store(&v_pair, v_tuple(vec![py_call(&py_builtin("id"), &vec![cell_load(&v_left, "left")], &Vec::new()), py_call(&py_builtin("id"), &vec![cell_load(&v_right, "right")], &Vec::new())]));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_pair, "pair")))) {
            signal_return(v_bool(true));
        }
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_pair, "pair")], &Vec::new());
        signal_return(py_and(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_left, "left")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_right, "right")], &Vec::new()))), { let v_left = v_left.clone(); let v_right = v_right.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_left = v_left.clone(); let v_right = v_right.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); {
    let v_item_left = cell(v_unbound());
    let v_item_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t188_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item_left = v_item_left.clone(); let v_item_right = v_item_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t188_pull = t188_pull.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t189_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t189_item) = t189_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t190_unpack = py_unpack(&t189_item, 2);
                cell_store(&v_item_left, t190_unpack[0].clone());
                cell_store(&v_item_right, t190_unpack[1].clone());
                return Some(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_equal"), &vec![cell_load(&v_item_left, "item_left"), cell_load(&v_item_right, "item_right"), cell_load(&v_seen, "seen")], &Vec::new()));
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
    signal_return(v_bool(py_eq(&cell_load(&v_left, "left"), &cell_load(&v_right, "right"))));
} })
})), ("_display", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t191_bound = py_bind("_display", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t191_bound[0].clone());
let v_cls = cell(self_value.clone());
py_run_func({ let v_cls = v_cls.clone(); let v_value = v_value.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_display_inner"), &vec![cell_load(&v_value, "value"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
} })
})), ("_display_inner", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t192_bound = py_bind("_display_inner", &["value", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t192_bound[0].clone());
let v_seen = cell(t192_bound[1].clone());
let v_cls = cell(self_value.clone());
let v_items = cell(v_unbound());
py_run_func({ let v_cls = v_cls.clone(); let v_items = v_items.clone(); let v_seen = v_seen.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("bool")], &Vec::new())) {
        signal_return(py_cond(py_truthy(&cell_load(&v_value, "value")), move || v_str("true"), move || v_str("false")));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new())) {
        if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
            signal_return(v_str("{...}"));
        }
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        let t199_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    let t194_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    cell_store(&v_items, py_call(&py_attr(&v_str(", "), "join"), &vec![{ let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let v_key = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_value, "value"), "items"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t196_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_key = v_key.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t196_pull = t196_pull.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t197_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t197_item) = t197_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t198_unpack = py_unpack(&t197_item, 2);
                cell_store(&v_key, t198_unpack[0].clone());
                cell_store(&v_item, t198_unpack[1].clone());
                return Some(v_string(py_fstr(&["\"", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "\": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_cls, "cls"), "_display_element"), &vec![cell_load(&v_item, "item"), cell_load(&v_seen, "seen")], &Vec::new()), 0, "")])));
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
} }));
    match t194_result {
        Ok(()) => {}
        Err(t195_exc) => {
            std::panic::resume_unwind(t195_exc);
        }
    }
} }));
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "discard"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        if let Err(payload) = t199_result {
            std::panic::resume_unwind(payload);
        }
        signal_return(v_string(py_fstr(&["{", &py_fstr_value(&cell_load(&v_items, "items"), 0, ""), "}"])));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())) {
        if py_truthy(&v_bool(py_contains(&cell_load(&v_seen, "seen"), &py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
            signal_return(v_str("[...]"));
        }
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        let t205_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    let t201_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move || {
    cell_store(&v_items, py_call(&py_attr(&v_str(", "), "join"), &vec![{ let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t203_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t203_pull = t203_pull.clone(); let v_value = v_value.clone(); let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t204_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t204_item) = t204_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t204_item);
                return Some(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_display_element"), &vec![cell_load(&v_item, "item"), cell_load(&v_seen, "seen")], &Vec::new()));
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
} }));
    match t201_result {
        Ok(()) => {}
        Err(t202_exc) => {
            std::panic::resume_unwind(t202_exc);
        }
    }
} }));
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "discard"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new());
        if let Err(payload) = t205_result {
            std::panic::resume_unwind(payload);
        }
        signal_return(v_string(py_fstr(&["[", &py_fstr_value(&cell_load(&v_items, "items"), 0, ""), "]"])));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call(&py_attr(&cell_load(&v_value, "value"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(14000))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("evaluator.AslRuntimeError"), "AslRuntimeError"), &vec![v_str("桁数が大きすぎて表示できません（4300 桁を超える整数です）")], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} })
})), ("_display_element", py_method("class", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t206_bound = py_bind("_display_element", &["value", "seen"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t206_bound[0].clone());
let v_seen = cell(t206_bound[1].clone());
let v_cls = cell(self_value.clone());
py_run_func({ let v_cls = v_cls.clone(); let v_seen = v_seen.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
        signal_return(v_string(py_fstr(&["\"", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "\""])));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_cls, "cls"), "_display_inner"), &vec![cell_load(&v_value, "value"), cell_load(&v_seen, "seen")], &Vec::new()));
} })
}))], t1_class_vars.clone());
    g_set("evaluator.Evaluator", t207_class);
}
