// 📌 生成コード: src/asl/evaluator.py から gen.py で変換（手編集しない）
package main

var asl_evaluator_AddStatement any = pyUnbound
var asl_evaluator_AskExpr any = pyUnbound
var asl_evaluator_AslRuntimeError any = pyUnbound
var asl_evaluator_AssignStatement any = pyUnbound
var asl_evaluator_BinaryExpr any = pyUnbound
var asl_evaluator_BoolLiteral any = pyUnbound
var asl_evaluator_BreakStatement any = pyUnbound
var asl_evaluator_CallExpr any = pyUnbound
var asl_evaluator_CallStatement any = pyUnbound
var asl_evaluator_Callable any = pyUnbound
var asl_evaluator_ContinueStatement any = pyUnbound
var asl_evaluator_Decimal any = pyUnbound
var asl_evaluator_DictLiteral any = pyUnbound
var asl_evaluator_Environment any = pyUnbound
var asl_evaluator_Evaluator any = pyUnbound
var asl_evaluator_ExprStatement any = pyUnbound
var asl_evaluator_Identifier any = pyUnbound
var asl_evaluator_IfStatement any = pyUnbound
var asl_evaluator_ImportStatement any = pyUnbound
var asl_evaluator_IndexAssignStatement any = pyUnbound
var asl_evaluator_IndexExpr any = pyUnbound
var asl_evaluator_InputEndedError any = pyUnbound
var asl_evaluator_Iterable any = pyUnbound
var asl_evaluator_KEYWORDS any = pyUnbound
var asl_evaluator_Lexer any = pyUnbound
var asl_evaluator_ListLiteral any = pyUnbound
var asl_evaluator_Mapping any = pyUnbound
var asl_evaluator_NumberLiteral any = pyUnbound
var asl_evaluator_Parser any = pyUnbound
var asl_evaluator_Path any = pyUnbound
var asl_evaluator_ROUND_HALF_UP any = pyUnbound
var asl_evaluator_RecipeDef any = pyUnbound
var asl_evaluator_RepeatStatement any = pyUnbound
var asl_evaluator_SayStatement any = pyUnbound
var asl_evaluator_ServeStatement any = pyUnbound
var asl_evaluator_StringLiteral any = pyUnbound
var asl_evaluator_TryStatement any = pyUnbound
var asl_evaluator_WhileStatement any = pyUnbound
var asl_evaluator__BASE32_CROCKFORD_ALPHABET any = pyUnbound
var asl_evaluator__BASE36_ALPHABET any = pyUnbound
var asl_evaluator__BASE45_ALPHABET any = pyUnbound
var asl_evaluator__BASE58_ALPHABET any = pyUnbound
var asl_evaluator__BASE58_LIMIT any = pyUnbound
var asl_evaluator__BASE62_ALPHABET any = pyUnbound
var asl_evaluator__BASE91_ALPHABET any = pyUnbound
var asl_evaluator__BUILTIN_ARITY any = pyUnbound
var asl_evaluator__BreakSignal any = pyUnbound
var asl_evaluator__BuiltinMixin any = pyUnbound
var asl_evaluator__COLLECTION_BUILTINS any = pyUnbound
var asl_evaluator__CollectionMixin any = pyUnbound
var asl_evaluator__ContinueSignal any = pyUnbound
var asl_evaluator__DATE_BUILTINS any = pyUnbound
var asl_evaluator__DATE_TEXT any = pyUnbound
var asl_evaluator__DataFormatMixin any = pyUnbound
var asl_evaluator__DateMixin any = pyUnbound
var asl_evaluator__DictExpansionMixin any = pyUnbound
var asl_evaluator__DictMixin any = pyUnbound
var asl_evaluator__ENCODING_BUILTINS any = pyUnbound
var asl_evaluator__ENCODING_LIMIT any = pyUnbound
var asl_evaluator__EncodingMixin any = pyUnbound
var asl_evaluator__FILE_BUILTINS any = pyUnbound
var asl_evaluator__FORMAT_PRECISION_LIMIT any = pyUnbound
var asl_evaluator__FORMAT_SPEC any = pyUnbound
var asl_evaluator__FORMAT_WIDTH_LIMIT any = pyUnbound
var asl_evaluator__FileExpansionMixin any = pyUnbound
var asl_evaluator__FileMixin any = pyUnbound
var asl_evaluator__JsonCsvMixin any = pyUnbound
var asl_evaluator__LIST_BUILTINS any = pyUnbound
var asl_evaluator__LIST_RESULT_LIMIT any = pyUnbound
var asl_evaluator__ListExpansionMixin any = pyUnbound
var asl_evaluator__ListMixin any = pyUnbound
var asl_evaluator__MASK64 any = pyUnbound
var asl_evaluator__NO_VALUE any = pyUnbound
var asl_evaluator__NUMBER_TEXT any = pyUnbound
var asl_evaluator__NumericExpansionMixin any = pyUnbound
var asl_evaluator__NumericMixin any = pyUnbound
var asl_evaluator__PATTERN_BUILTINS any = pyUnbound
var asl_evaluator__PATTERN_LIMIT any = pyUnbound
var asl_evaluator__PATTERN_REPEAT_LIMIT any = pyUnbound
var asl_evaluator__PATTERN_RESULT_LIMIT any = pyUnbound
var asl_evaluator__PATTERN_TEXT_LIMIT any = pyUnbound
var asl_evaluator__PatternMixin any = pyUnbound
var asl_evaluator__RANDOM_BUILTINS any = pyUnbound
var asl_evaluator__RandomDistributionMixin any = pyUnbound
var asl_evaluator__RandomMixin any = pyUnbound
var asl_evaluator__STATISTICS_BUILTINS any = pyUnbound
var asl_evaluator__ServeSignal any = pyUnbound
var asl_evaluator__StatisticsCalcMixin any = pyUnbound
var asl_evaluator__StatisticsMixin any = pyUnbound
var asl_evaluator__StringMixin any = pyUnbound
var asl_evaluator__TEXT_RESULT_LIMIT any = pyUnbound
var asl_evaluator__TIME_TEXT any = pyUnbound
var asl_evaluator__TYPE_BUILTINS any = pyUnbound
var asl_evaluator__URL_SAFE any = pyUnbound
var asl_evaluator__WAIT_LIMIT any = pyUnbound
var asl_evaluator__WEEKDAY_NAMES any = pyUnbound
var asl_evaluator__WHILE_LIMIT any = pyUnbound
var asl_evaluator__XX_ALPHABET any = pyUnbound
var asl_evaluator__Z85_ALPHABET any = pyUnbound
var asl_evaluator__is_number any = pyUnbound
var asl_evaluator__path_suffix any = pyUnbound
var asl_evaluator__suggestion any = pyUnbound
var asl_evaluator_datetime any = pyUnbound
var asl_evaluator_localcontext any = pyUnbound
var asl_evaluator_math any = pyUnbound
var asl_evaluator_os any = pyUnbound
var asl_evaluator_re any = pyUnbound
var asl_evaluator_secrets any = pyUnbound
var asl_evaluator_time any = pyUnbound

func aslInit_evaluator() {
	__name__ := "asl.evaluator"
	_ = __name__
	asl_evaluator_datetime = pyModuleOf("datetime")
	asl_evaluator_math = pyModuleOf("math")
	asl_evaluator_os = pyModuleOf("os")
	asl_evaluator_re = pyModuleOf("re")
	asl_evaluator_secrets = pyModuleOf("secrets")
	asl_evaluator_time = pyModuleOf("time")
	asl_evaluator_Callable = nil
	asl_evaluator_Iterable = nil
	asl_evaluator_Mapping = nil
	asl_evaluator_ROUND_HALF_UP = pyAttr(pyModuleOf("decimal"), "ROUND_HALF_UP")
	asl_evaluator_Decimal = pyAttr(pyModuleOf("decimal"), "Decimal")
	asl_evaluator_localcontext = pyAttr(pyModuleOf("decimal"), "localcontext")
	asl_evaluator_Path = pyAttr(pyModuleOf("pathlib"), "Path")
	asl_evaluator__BUILTIN_ARITY = pyLoadGlobal(asl__evaluator_arity__BUILTIN_ARITY, "_BUILTIN_ARITY")
	asl_evaluator__BuiltinMixin = pyLoadGlobal(asl__evaluator_builtin__BuiltinMixin, "_BuiltinMixin")
	asl_evaluator__COLLECTION_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__COLLECTION_BUILTINS, "_COLLECTION_BUILTINS")
	asl_evaluator__DATE_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__DATE_BUILTINS, "_DATE_BUILTINS")
	asl_evaluator__ENCODING_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__ENCODING_BUILTINS, "_ENCODING_BUILTINS")
	asl_evaluator__FILE_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__FILE_BUILTINS, "_FILE_BUILTINS")
	asl_evaluator__LIST_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__LIST_BUILTINS, "_LIST_BUILTINS")
	asl_evaluator__PATTERN_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__PATTERN_BUILTINS, "_PATTERN_BUILTINS")
	asl_evaluator__RANDOM_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__RANDOM_BUILTINS, "_RANDOM_BUILTINS")
	asl_evaluator__STATISTICS_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__STATISTICS_BUILTINS, "_STATISTICS_BUILTINS")
	asl_evaluator__TYPE_BUILTINS = pyLoadGlobal(asl__evaluator_builtin_groups__TYPE_BUILTINS, "_TYPE_BUILTINS")
	asl_evaluator__CollectionMixin = pyLoadGlobal(asl__evaluator_collection__CollectionMixin, "_CollectionMixin")
	asl_evaluator__BASE32_CROCKFORD_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE32_CROCKFORD_ALPHABET, "_BASE32_CROCKFORD_ALPHABET")
	asl_evaluator__BASE36_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE36_ALPHABET, "_BASE36_ALPHABET")
	asl_evaluator__BASE45_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE45_ALPHABET, "_BASE45_ALPHABET")
	asl_evaluator__BASE58_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE58_ALPHABET, "_BASE58_ALPHABET")
	asl_evaluator__BASE58_LIMIT = pyLoadGlobal(asl__evaluator_common__BASE58_LIMIT, "_BASE58_LIMIT")
	asl_evaluator__BASE62_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE62_ALPHABET, "_BASE62_ALPHABET")
	asl_evaluator__BASE91_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE91_ALPHABET, "_BASE91_ALPHABET")
	asl_evaluator__DATE_TEXT = pyLoadGlobal(asl__evaluator_common__DATE_TEXT, "_DATE_TEXT")
	asl_evaluator__ENCODING_LIMIT = pyLoadGlobal(asl__evaluator_common__ENCODING_LIMIT, "_ENCODING_LIMIT")
	asl_evaluator__FORMAT_PRECISION_LIMIT = pyLoadGlobal(asl__evaluator_common__FORMAT_PRECISION_LIMIT, "_FORMAT_PRECISION_LIMIT")
	asl_evaluator__FORMAT_SPEC = pyLoadGlobal(asl__evaluator_common__FORMAT_SPEC, "_FORMAT_SPEC")
	asl_evaluator__FORMAT_WIDTH_LIMIT = pyLoadGlobal(asl__evaluator_common__FORMAT_WIDTH_LIMIT, "_FORMAT_WIDTH_LIMIT")
	asl_evaluator__LIST_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__LIST_RESULT_LIMIT, "_LIST_RESULT_LIMIT")
	asl_evaluator__MASK64 = pyLoadGlobal(asl__evaluator_common__MASK64, "_MASK64")
	asl_evaluator__NO_VALUE = pyLoadGlobal(asl__evaluator_common__NO_VALUE, "_NO_VALUE")
	asl_evaluator__NUMBER_TEXT = pyLoadGlobal(asl__evaluator_common__NUMBER_TEXT, "_NUMBER_TEXT")
	asl_evaluator__PATTERN_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_LIMIT, "_PATTERN_LIMIT")
	asl_evaluator__PATTERN_REPEAT_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_REPEAT_LIMIT, "_PATTERN_REPEAT_LIMIT")
	asl_evaluator__PATTERN_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_RESULT_LIMIT, "_PATTERN_RESULT_LIMIT")
	asl_evaluator__PATTERN_TEXT_LIMIT = pyLoadGlobal(asl__evaluator_common__PATTERN_TEXT_LIMIT, "_PATTERN_TEXT_LIMIT")
	asl_evaluator__TEXT_RESULT_LIMIT = pyLoadGlobal(asl__evaluator_common__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT")
	asl_evaluator__TIME_TEXT = pyLoadGlobal(asl__evaluator_common__TIME_TEXT, "_TIME_TEXT")
	asl_evaluator__URL_SAFE = pyLoadGlobal(asl__evaluator_common__URL_SAFE, "_URL_SAFE")
	asl_evaluator__WAIT_LIMIT = pyLoadGlobal(asl__evaluator_common__WAIT_LIMIT, "_WAIT_LIMIT")
	asl_evaluator__WEEKDAY_NAMES = pyLoadGlobal(asl__evaluator_common__WEEKDAY_NAMES, "_WEEKDAY_NAMES")
	asl_evaluator__WHILE_LIMIT = pyLoadGlobal(asl__evaluator_common__WHILE_LIMIT, "_WHILE_LIMIT")
	asl_evaluator__XX_ALPHABET = pyLoadGlobal(asl__evaluator_common__XX_ALPHABET, "_XX_ALPHABET")
	asl_evaluator__Z85_ALPHABET = pyLoadGlobal(asl__evaluator_common__Z85_ALPHABET, "_Z85_ALPHABET")
	asl_evaluator_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl_evaluator_Environment = pyLoadGlobal(asl__evaluator_common_Environment, "Environment")
	asl_evaluator_InputEndedError = pyLoadGlobal(asl__evaluator_common_InputEndedError, "InputEndedError")
	asl_evaluator__BreakSignal = pyLoadGlobal(asl__evaluator_common__BreakSignal, "_BreakSignal")
	asl_evaluator__ContinueSignal = pyLoadGlobal(asl__evaluator_common__ContinueSignal, "_ContinueSignal")
	asl_evaluator__is_number = pyLoadGlobal(asl__evaluator_common__is_number, "_is_number")
	asl_evaluator__path_suffix = pyLoadGlobal(asl__evaluator_common__path_suffix, "_path_suffix")
	asl_evaluator__ServeSignal = pyLoadGlobal(asl__evaluator_common__ServeSignal, "_ServeSignal")
	asl_evaluator__DataFormatMixin = pyLoadGlobal(asl__evaluator_data_format__DataFormatMixin, "_DataFormatMixin")
	asl_evaluator__DateMixin = pyLoadGlobal(asl__evaluator_date__DateMixin, "_DateMixin")
	asl_evaluator__DictMixin = pyLoadGlobal(asl__evaluator_dict__DictMixin, "_DictMixin")
	asl_evaluator__DictExpansionMixin = pyLoadGlobal(asl__evaluator_dict_expansion__DictExpansionMixin, "_DictExpansionMixin")
	asl_evaluator__EncodingMixin = pyLoadGlobal(asl__evaluator_encoding__EncodingMixin, "_EncodingMixin")
	asl_evaluator__FileMixin = pyLoadGlobal(asl__evaluator_file__FileMixin, "_FileMixin")
	asl_evaluator__FileExpansionMixin = pyLoadGlobal(asl__evaluator_file_expansion__FileExpansionMixin, "_FileExpansionMixin")
	asl_evaluator__JsonCsvMixin = pyLoadGlobal(asl__evaluator_json_csv__JsonCsvMixin, "_JsonCsvMixin")
	asl_evaluator__ListMixin = pyLoadGlobal(asl__evaluator_list__ListMixin, "_ListMixin")
	asl_evaluator__ListExpansionMixin = pyLoadGlobal(asl__evaluator_list_expansion__ListExpansionMixin, "_ListExpansionMixin")
	asl_evaluator__NumericMixin = pyLoadGlobal(asl__evaluator_numeric__NumericMixin, "_NumericMixin")
	asl_evaluator__NumericExpansionMixin = pyLoadGlobal(asl__evaluator_numeric_expansion__NumericExpansionMixin, "_NumericExpansionMixin")
	asl_evaluator__PatternMixin = pyLoadGlobal(asl__evaluator_pattern__PatternMixin, "_PatternMixin")
	asl_evaluator__RandomMixin = pyLoadGlobal(asl__evaluator_random__RandomMixin, "_RandomMixin")
	asl_evaluator__RandomDistributionMixin = pyLoadGlobal(asl__evaluator_random_distribution__RandomDistributionMixin, "_RandomDistributionMixin")
	asl_evaluator__StatisticsMixin = pyLoadGlobal(asl__evaluator_statistics__StatisticsMixin, "_StatisticsMixin")
	asl_evaluator__StatisticsCalcMixin = pyLoadGlobal(asl__evaluator_statistics_calc__StatisticsCalcMixin, "_StatisticsCalcMixin")
	asl_evaluator__StringMixin = pyLoadGlobal(asl__evaluator_string__StringMixin, "_StringMixin")
	asl_evaluator_AddStatement = pyLoadGlobal(asl_ast_AddStatement, "AddStatement")
	asl_evaluator_AskExpr = pyLoadGlobal(asl_ast_AskExpr, "AskExpr")
	asl_evaluator_AssignStatement = pyLoadGlobal(asl_ast_AssignStatement, "AssignStatement")
	asl_evaluator_BinaryExpr = pyLoadGlobal(asl_ast_BinaryExpr, "BinaryExpr")
	asl_evaluator_BoolLiteral = pyLoadGlobal(asl_ast_BoolLiteral, "BoolLiteral")
	asl_evaluator_BreakStatement = pyLoadGlobal(asl_ast_BreakStatement, "BreakStatement")
	asl_evaluator_CallExpr = pyLoadGlobal(asl_ast_CallExpr, "CallExpr")
	asl_evaluator_CallStatement = pyLoadGlobal(asl_ast_CallStatement, "CallStatement")
	asl_evaluator_ContinueStatement = pyLoadGlobal(asl_ast_ContinueStatement, "ContinueStatement")
	asl_evaluator_DictLiteral = pyLoadGlobal(asl_ast_DictLiteral, "DictLiteral")
	asl_evaluator_ExprStatement = pyLoadGlobal(asl_ast_ExprStatement, "ExprStatement")
	asl_evaluator_Identifier = pyLoadGlobal(asl_ast_Identifier, "Identifier")
	asl_evaluator_IfStatement = pyLoadGlobal(asl_ast_IfStatement, "IfStatement")
	asl_evaluator_ImportStatement = pyLoadGlobal(asl_ast_ImportStatement, "ImportStatement")
	asl_evaluator_IndexAssignStatement = pyLoadGlobal(asl_ast_IndexAssignStatement, "IndexAssignStatement")
	asl_evaluator_IndexExpr = pyLoadGlobal(asl_ast_IndexExpr, "IndexExpr")
	asl_evaluator_ListLiteral = pyLoadGlobal(asl_ast_ListLiteral, "ListLiteral")
	asl_evaluator_NumberLiteral = pyLoadGlobal(asl_ast_NumberLiteral, "NumberLiteral")
	asl_evaluator_RecipeDef = pyLoadGlobal(asl_ast_RecipeDef, "RecipeDef")
	asl_evaluator_RepeatStatement = pyLoadGlobal(asl_ast_RepeatStatement, "RepeatStatement")
	asl_evaluator_SayStatement = pyLoadGlobal(asl_ast_SayStatement, "SayStatement")
	asl_evaluator_ServeStatement = pyLoadGlobal(asl_ast_ServeStatement, "ServeStatement")
	asl_evaluator_StringLiteral = pyLoadGlobal(asl_ast_StringLiteral, "StringLiteral")
	asl_evaluator_TryStatement = pyLoadGlobal(asl_ast_TryStatement, "TryStatement")
	asl_evaluator_WhileStatement = pyLoadGlobal(asl_ast_WhileStatement, "WhileStatement")
	asl_evaluator_Lexer = pyLoadGlobal(asl_lexer_Lexer, "Lexer")
	asl_evaluator_Parser = pyLoadGlobal(asl_parser_Parser, "Parser")
	asl_evaluator_KEYWORDS = pyLoadGlobal(asl_suggestions_KEYWORDS, "KEYWORDS")
	asl_evaluator__suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	t1_classVars := map[string]any{}
	t157_class := pyMakeClass("Evaluator", []any{pyLoadGlobal(asl_evaluator__BuiltinMixin, "_BuiltinMixin"), pyLoadGlobal(asl_evaluator__ListMixin, "_ListMixin"), pyLoadGlobal(asl_evaluator__StatisticsMixin, "_StatisticsMixin"), pyLoadGlobal(asl_evaluator__StatisticsCalcMixin, "_StatisticsCalcMixin"), pyLoadGlobal(asl_evaluator__CollectionMixin, "_CollectionMixin"), pyLoadGlobal(asl_evaluator__ListExpansionMixin, "_ListExpansionMixin"), pyLoadGlobal(asl_evaluator__DictMixin, "_DictMixin"), pyLoadGlobal(asl_evaluator__DictExpansionMixin, "_DictExpansionMixin"), pyLoadGlobal(asl_evaluator__JsonCsvMixin, "_JsonCsvMixin"), pyLoadGlobal(asl_evaluator__DataFormatMixin, "_DataFormatMixin"), pyLoadGlobal(asl_evaluator__PatternMixin, "_PatternMixin"), pyLoadGlobal(asl_evaluator__EncodingMixin, "_EncodingMixin"), pyLoadGlobal(asl_evaluator__FileMixin, "_FileMixin"), pyLoadGlobal(asl_evaluator__FileExpansionMixin, "_FileExpansionMixin"), pyLoadGlobal(asl_evaluator__DateMixin, "_DateMixin"), pyLoadGlobal(asl_evaluator__RandomMixin, "_RandomMixin"), pyLoadGlobal(asl_evaluator__RandomDistributionMixin, "_RandomDistributionMixin"), pyLoadGlobal(asl_evaluator__NumericMixin, "_NumericMixin"), pyLoadGlobal(asl_evaluator__NumericExpansionMixin, "_NumericExpansionMixin"), pyLoadGlobal(asl_evaluator__StringMixin, "_StringMixin")}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("__init__", []string{"input_fn", "seed", "source_path", "clock", "arguments", "environ", "sleeper"}, []any{nil, nil, nil, nil, nil, nil, nil}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_input_fn := t2_bound[0]
		v_seed := t2_bound[1]
		v_source_path := t2_bound[2]
		v_clock := t2_bound[3]
		v_arguments := t2_bound[4]
		v_environ := t2_bound[5]
		v_sleeper := t2_bound[6]
		var v_main_path any = pyUnbound
		_ = v_arguments
		_ = v_clock
		_ = v_environ
		_ = v_input_fn
		_ = v_main_path
		_ = v_seed
		_ = v_self
		_ = v_sleeper
		_ = v_source_path
		return pyRunFunc(func() {
			pySetAttr(v_self, "_input", pyCond(pyTruthy(pyIs(v_input_fn, nil)), func() any { return pyBuiltin("input") }, func() any { return v_input_fn }))
			pySetAttr(v_self, "_clock", pyCond(pyTruthy(pyIs(v_clock, nil)), func() any { return pyAttr(pyAttr(pyLoadGlobal(asl_evaluator_datetime, "datetime"), "datetime"), "now") }, func() any { return v_clock }))
			pySetAttr(v_self, "_arguments", pyCond(pyTruthy(pyIs(v_arguments, nil)), func() any { return &pyList{items: []any{}} }, func() any { return pyCall(pyBuiltin("list"), []any{v_arguments}, nil) }))
			pySetAttr(v_self, "_environ", pyCond(pyTruthy(pyIs(v_environ, nil)), func() any { return nil }, func() any { return pyCall(pyBuiltin("dict"), []any{v_environ}, nil) }))
			pySetAttr(v_self, "_sleeper", pyCond(pyTruthy(pyIs(v_sleeper, nil)), func() any { return pyAttr(pyLoadGlobal(asl_evaluator_time, "time"), "sleep") }, func() any { return v_sleeper }))
			pySetAttr(v_self, "_random_state", pyCond(pyTruthy(pyIs(v_seed, nil)), func() any {
				return pyCall(pyAttr(pyLoadGlobal(asl_evaluator_secrets, "secrets"), "randbits"), []any{pyInt(64)}, nil)
			}, func() any { return pyBinOp("&", v_seed, pyLoadGlobal(asl_evaluator__MASK64, "_MASK64")) }))
			pySetAttr(v_self, "env", pyCall(pyLoadGlobal(asl_evaluator_Environment, "Environment"), nil, nil))
			pySetAttr(v_self, "recipes", pyDictLiteral())
			v_main_path = pyCond(pyTruthy(pyIs(v_source_path, nil)), func() any { return nil }, func() any {
				return pyCall(pyAttr(pyCall(pyLoadGlobal(asl_evaluator_Path, "Path"), []any{v_source_path}, nil), "resolve"), nil, nil)
			})
			pySetAttr(v_self, "_import_stack", pyCond(pyTruthy(pyIs(pyLoadLocal(v_main_path, "main_path"), nil)), func() any { return &pyList{items: []any{}} }, func() any {
				return &pyList{items: []any{&pyTuple{items: []any{pyLoadLocal(v_main_path, "main_path"), pyCall(pyAttr(v_self, "_file_identity"), []any{pyLoadLocal(v_main_path, "main_path")}, nil)}}}}
			}))
			pySetAttr(v_self, "_imported", pyCall(pyBuiltin("set"), nil, nil))
			pySetAttr(v_self, "_dir_stack", pyCond(pyTruthy(pyIs(pyLoadLocal(v_main_path, "main_path"), nil)), func() any { return &pyList{items: []any{}} }, func() any { return &pyList{items: []any{pyAttr(pyLoadLocal(v_main_path, "main_path"), "parent")}} }))
			pySetAttr(v_self, "_source_stack", &pyList{items: []any{nil}})
			pySetAttr(v_self, "_recipe_sources", pyDictLiteral())
		})
	}}, "evaluate": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t3_bound := pyBind("evaluate", []string{"statements"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t3_bound
		v_statements := t3_bound[0]
		var v_signal any = pyUnbound
		_ = v_self
		_ = v_signal
		_ = v_statements
		return pyRunFunc(func() {
			func() {
				defer func() {
					t5_exc := recover()
					if t5_exc == nil {
						return
					}
					if pyExcMatches(t5_exc, &pyTuple{items: []any{pyLoadGlobal(asl_evaluator__BreakSignal, "_BreakSignal"), pyLoadGlobal(asl_evaluator__ContinueSignal, "_ContinueSignal")}}) {
						pyCurrentExc = append(pyCurrentExc, t5_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_signal = t5_exc
						defer func() {
							v_signal = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_signal, "signal"), "line"), 0, ""), ": break / continue は繰り返し（repeat / while）の中で使ってください")}, nil))
						return
					}
					if pyExcMatches(t5_exc, pyLoadGlobal(asl_evaluator__ServeSignal, "_ServeSignal")) {
						pyCurrentExc = append(pyCurrentExc, t5_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_signal = t5_exc
						defer func() {
							v_signal = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_signal, "signal"), "line"), 0, ""), ": serve はレシピの中で使ってください")}, nil))
						return
					}
					panic(t5_exc)
				}()
				_ = pyCall(pyAttr(v_self, "_execute_all"), []any{v_statements, pyAttr(v_self, "env")}, nil)
			}()
		})
	}}, "_execute_all": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t6_bound := pyBind("_execute_all", []string{"statements", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t6_bound
		v_statements := t6_bound[0]
		v_env := t6_bound[1]
		var v_statement any = pyUnbound
		_ = v_env
		_ = v_self
		_ = v_statement
		_ = v_statements
		return pyRunFunc(func() {
			t7_iter := pyIterate(v_statements)
			for {
				t9_item, t10_ok := t7_iter.next()
				if !t10_ok {
					break
				}
				v_statement = t9_item
				t11_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(v_self, "_execute"), []any{pyLoadLocal(v_statement, "statement"), v_env}, nil)
				})
				if t11_code == 1 {
					break
				}
			}
		})
	}}, "_execute": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t12_bound := pyBind("_execute", []string{"statement", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t12_bound
		v_statement := t12_bound[0]
		v_env := t12_bound[1]
		var v_index any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		_ = v_env
		_ = v_index
		_ = v_self
		_ = v_statement
		_ = v_target
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_SayStatement, "SayStatement")}, nil)) {
				v_value = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "expression"), v_env}, nil)
				_ = pyCall(pyBuiltin("print"), []any{pyFStr("AURORA: ", pyFStrValue(pyCall(pyAttr(v_self, "_display"), []any{pyLoadLocal(v_value, "value")}, nil), 0, ""))}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_AddStatement, "AddStatement")}, nil)) {
				_ = pyCall(pyAttr(v_env, "check_define"), []any{pyAttr(v_statement, "name"), pyAttr(v_statement, "line")}, nil)
				_ = pyCall(pyAttr(v_env, "define"), []any{pyAttr(v_statement, "name"), pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "expression"), v_env}, nil), pyAttr(v_statement, "line")}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_AssignStatement, "AssignStatement")}, nil)) {
				_ = pyCall(pyAttr(v_env, "check_assign"), []any{pyAttr(v_statement, "name"), pyAttr(v_statement, "line")}, nil)
				_ = pyCall(pyAttr(v_env, "assign"), []any{pyAttr(v_statement, "name"), pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "expression"), v_env}, nil), pyAttr(v_statement, "line")}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_IndexAssignStatement, "IndexAssignStatement")}, nil)) {
				v_target = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "target"), v_env}, nil)
				v_index = pyCall(pyAttr(v_self, "_checked_index"), []any{pyLoadLocal(v_target, "target"), pyAttr(v_statement, "index"), v_env, pyAttr(v_statement, "line")}, pyKwargs("for_assign", true))
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_target, "target"), pyBuiltin("str")}, nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_statement, "line"), 0, ""), ": 文字列の文字は書き換えられません（replace で新しい文字列を作ってください）")}, nil))
				}
				pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_target, "target"), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("dict")}}}, nil)), nil)
				v_value = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "expression"), v_env}, nil)
				if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_target, "target"), pyBuiltin("list")}, nil), func() any {
					return (!pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_index, "index"), pyBuiltin("int")}, nil), func() any {
						return func() bool {
							t13_cmp := pyInt(0)
							t14_cmp := pyLoadLocal(v_index, "index")
							if !pyCompareOp("<=", t13_cmp, t14_cmp) {
								return false
							}
							t15_cmp := pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil)
							if !pyCompareOp("<", t14_cmp, t15_cmp) {
								return false
							}
							return true
						}()
					})))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_statement, "line"), 0, ""), ": 添字 ", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), " は範囲外です（要素は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_target, "target")}, nil), 0, ""), " 個です）")}, nil))
				}
				pySetItem(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index"), pyLoadLocal(v_value, "value"))
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_IfStatement, "IfStatement")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_execute_if"), []any{v_statement, v_env}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_RepeatStatement, "RepeatStatement")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_execute_repeat"), []any{v_statement, v_env}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_RecipeDef, "RecipeDef")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_define_recipe"), []any{v_statement}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_ImportStatement, "ImportStatement")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_execute_import"), []any{v_statement, v_env}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_CallStatement, "CallStatement")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_call"), []any{pyAttr(v_statement, "call"), v_env}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_ExprStatement, "ExprStatement")}, nil)) {
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyAttr(v_statement, "expression"), pyLoadGlobal(asl_evaluator_CallExpr, "CallExpr")}, nil)) {
					v_value = pyCall(pyAttr(v_self, "_call"), []any{pyAttr(v_statement, "expression"), v_env}, nil)
					if pyTruthy((!pyIs(pyLoadLocal(v_value, "value"), pyLoadGlobal(asl_evaluator__NO_VALUE, "_NO_VALUE")))) {
						_ = pyCall(pyBuiltin("print"), []any{pyCall(pyAttr(v_self, "_display"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil)
					}
					panic(pyReturnSignal{value: nil})
				}
				v_value = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "expression"), v_env}, nil)
				_ = pyCall(pyBuiltin("print"), []any{pyCall(pyAttr(v_self, "_display"), []any{pyLoadLocal(v_value, "value")}, nil)}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_TryStatement, "TryStatement")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_execute_try"), []any{v_statement, v_env}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_WhileStatement, "WhileStatement")}, nil)) {
				_ = pyCall(pyAttr(v_self, "_execute_while"), []any{v_statement, v_env}, nil)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_BreakStatement, "BreakStatement")}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator__BreakSignal, "_BreakSignal"), []any{pyAttr(v_statement, "line")}, nil))
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_ContinueStatement, "ContinueStatement")}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator__ContinueSignal, "_ContinueSignal"), []any{pyAttr(v_statement, "line")}, nil))
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_statement, pyLoadGlobal(asl_evaluator_ServeStatement, "ServeStatement")}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator__ServeSignal, "_ServeSignal"), []any{pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "expression"), v_env}, nil), pyAttr(v_statement, "line")}, nil))
			}
			pyRaise(pyCall(pyBuiltin("RuntimeError"), []any{"unknown AST node"}, nil))
		})
	}}, "_execute_try": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t16_bound := pyBind("_execute_try", []string{"statement", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t16_bound
		v_statement := t16_bound[0]
		v_env := t16_bound[1]
		var v_error any = pyUnbound
		_ = v_env
		_ = v_error
		_ = v_self
		_ = v_statement
		return pyRunFunc(func() {
			func() {
				defer func() {
					t18_exc := recover()
					if t18_exc == nil {
						return
					}
					if pyExcMatches(t18_exc, pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError")) {
						pyCurrentExc = append(pyCurrentExc, t18_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t18_exc
						defer func() {
							v_error = pyUnbound
						}()
						_ = pyCall(pyAttr(v_self, "_execute_rescue"), []any{v_statement, v_env, pyLoadLocal(v_error, "error")}, nil)
						return
					}
					panic(t18_exc)
				}()
				_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(v_statement, "body"), v_env}, nil)
			}()
		})
	}}, "_execute_rescue": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t19_bound := pyBind("_execute_rescue", []string{"statement", "env", "error"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t19_bound
		v_statement := t19_bound[0]
		v_env := t19_bound[1]
		v_error := t19_bound[2]
		var v_had_value any = pyUnbound
		var v_name any = pyUnbound
		var v_previous any = pyUnbound
		_ = v_env
		_ = v_error
		_ = v_had_value
		_ = v_name
		_ = v_previous
		_ = v_self
		_ = v_statement
		return pyRunFunc(func() {
			v_name = pyAttr(v_statement, "error_name")
			if pyTruthy(pyIs(pyLoadLocal(v_name, "name"), nil)) {
				_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(v_statement, "rescue_body"), v_env}, nil)
				panic(pyReturnSignal{value: nil})
			}
			v_had_value = pyContains(pyAttr(v_env, "bindings"), pyLoadLocal(v_name, "name"))
			v_previous = pyCall(pyAttr(pyAttr(v_env, "bindings"), "get"), []any{pyLoadLocal(v_name, "name")}, nil)
			pySetItem(pyAttr(v_env, "bindings"), pyLoadLocal(v_name, "name"), pyCall(pyBuiltin("str"), []any{v_error}, nil))
			func() {
				defer func() {
					if pyTruthy(pyLoadLocal(v_had_value, "had_value")) {
						pySetItem(pyAttr(v_env, "bindings"), pyLoadLocal(v_name, "name"), pyLoadLocal(v_previous, "previous"))
					} else {
						_ = pyCall(pyAttr(pyAttr(v_env, "bindings"), "pop"), []any{pyLoadLocal(v_name, "name"), nil}, nil)
					}
				}()
				_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(v_statement, "rescue_body"), v_env}, nil)
			}()
		})
	}}, "_execute_import": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t21_bound := pyBind("_execute_import", []string{"statement", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t21_bound
		v_statement := t21_bound[0]
		v_env := t21_bound[1]
		var v_base any = pyUnbound
		var v_candidate any = pyUnbound
		var v_chain any = pyUnbound
		var v_display any = pyUnbound
		var v_error any = pyUnbound
		var v_identity any = pyUnbound
		var v_line any = pyUnbound
		var v_program any = pyUnbound
		var v_resolved any = pyUnbound
		var v_saved_bindings any = pyUnbound
		var v_saved_imported any = pyUnbound
		var v_saved_recipes any = pyUnbound
		var v_saved_sources any = pyUnbound
		var v_source any = pyUnbound
		var v_wrapped any = pyUnbound
		_ = v_base
		_ = v_candidate
		_ = v_chain
		_ = v_display
		_ = v_env
		_ = v_error
		_ = v_identity
		_ = v_line
		_ = v_program
		_ = v_resolved
		_ = v_saved_bindings
		_ = v_saved_imported
		_ = v_saved_recipes
		_ = v_saved_sources
		_ = v_self
		_ = v_source
		_ = v_statement
		_ = v_wrapped
		return pyRunFunc(func() {
			v_line = pyAttr(v_statement, "line")
			if pyTruthy((!pyTruthy(pyCall(pyAttr(pyAttr(v_statement, "path"), "strip"), nil, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": import のファイル名は空にできません")}, nil))
			}
			if pyTruthy(pyContains(pyAttr(v_statement, "path"), "\x00")) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": import のパスに使えない文字が含まれています")}, nil))
			}
			v_candidate = pyCall(pyLoadGlobal(asl_evaluator_Path, "Path"), []any{pyAttr(v_statement, "path")}, nil)
			if pyTruthy(pyAnd((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_candidate, "candidate")}, nil))), func() any {
				return (!pyContains(&pyTuple{items: []any{"", ".", ".."}}, pyAttr(pyLoadLocal(v_candidate, "candidate"), "name")))
			})) {
				v_candidate = pyCall(pyAttr(pyLoadLocal(v_candidate, "candidate"), "with_suffix"), []any{".asl"}, nil)
			}
			v_base = pyCond(pyTruthy(pyAttr(v_self, "_dir_stack")), func() any { return pySubscript(pyAttr(v_self, "_dir_stack"), pyUnary("-", pyInt(1))) }, func() any { return pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Path, "Path"), "cwd"), nil, nil) })
			v_resolved = pyCall(pyAttr(pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_candidate, "candidate"), "is_absolute"), nil, nil)), func() any { return pyLoadLocal(v_candidate, "candidate") }, func() any { return pyBinOp("/", pyLoadLocal(v_base, "base"), pyLoadLocal(v_candidate, "candidate")) }), "resolve"), nil, nil)
			v_identity = pyCall(pyAttr(v_self, "_file_identity"), []any{pyLoadLocal(v_resolved, "resolved")}, nil)
			if pyTruthy(pyContains(pyAttr(v_self, "_imported"), pyLoadLocal(v_identity, "identity"))) {
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyContains(func() any {
				var v_item any = pyUnbound
				_ = v_item
				var items []any
				t22_iter := pyIterate(pyAttr(v_self, "_import_stack"))
				for {
					t23_item, t24_ok := t22_iter.next()
					if !t24_ok {
						break
					}
					v_item = t23_item
					items = append(items, pySubscript(pyLoadLocal(v_item, "item"), pyInt(1)))
				}
				return &pyList{items: items}
			}(), pyLoadLocal(v_identity, "identity"))) {
				v_chain = pyCall(pyAttr(" → ", "join"), []any{pyBinOp("+", func() any {
					var v__ any = pyUnbound
					_ = v__
					var v_path any = pyUnbound
					_ = v_path
					var items []any
					t25_iter := pyIterate(pyAttr(v_self, "_import_stack"))
					for {
						t26_item, t27_ok := t25_iter.next()
						if !t27_ok {
							break
						}
						t28_unpack := pyUnpack(t26_item, 2)
						v_path = t28_unpack[0]
						v__ = t28_unpack[1]
						items = append(items, pyAttr(pyLoadLocal(v_path, "path"), "name"))
					}
					return &pyList{items: items}
				}(), &pyList{items: []any{pyAttr(pyLoadLocal(v_resolved, "resolved"), "name")}})}, nil)
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": ファイルの取り込みが循環しています（", pyFStrValue(pyLoadLocal(v_chain, "chain"), 0, ""), "）")}, nil))
			}
			if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_resolved, "resolved"), "is_dir"), nil, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 取り込めません（ディレクトリです）: ", pyFStrValue(pyAttr(v_statement, "path"), 0, ""))}, nil))
			}
			func() {
				defer func() {
					t30_exc := recover()
					if t30_exc == nil {
						return
					}
					if pyExcMatches(t30_exc, pyBuiltin("FileNotFoundError")) {
						pyCurrentExc = append(pyCurrentExc, t30_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 取り込むファイルが見つかりません: ", pyFStrValue(pyAttr(v_statement, "path"), 0, ""))}, nil))
						return
					}
					if pyExcMatches(t30_exc, pyBuiltin("IsADirectoryError")) {
						pyCurrentExc = append(pyCurrentExc, t30_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 取り込めません（ディレクトリです）: ", pyFStrValue(pyAttr(v_statement, "path"), 0, ""))}, nil))
						return
					}
					if pyExcMatches(t30_exc, pyBuiltin("UnicodeDecodeError")) {
						pyCurrentExc = append(pyCurrentExc, t30_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 取り込むファイルの文字コードが UTF-8 ではありません: ", pyFStrValue(pyAttr(v_statement, "path"), 0, ""))}, nil))
						return
					}
					if pyExcMatches(t30_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t30_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t30_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": 取り込むファイルを開けません: ", pyFStrValue(pyAttr(v_statement, "path"), 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t30_exc)
				}()
				v_source = pyCall(pyAttr(pyLoadLocal(v_resolved, "resolved"), "read_text"), nil, pyKwargs("encoding", "utf-8-sig"))
			}()
			v_display = pyCall(pyAttr(v_self, "_display_path"), []any{pyLoadLocal(v_resolved, "resolved")}, nil)
			func() {
				defer func() {
					t32_exc := recover()
					if t32_exc == nil {
						return
					}
					if pyExcMatches(t32_exc, pyBuiltin("SyntaxError")) {
						pyCurrentExc = append(pyCurrentExc, t32_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t32_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyBuiltin("SyntaxError"), []any{pyCall(pyAttr(v_self, "_with_source"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil), pyLoadLocal(v_display, "display")}, nil)}, nil))
						return
					}
					panic(t32_exc)
				}()
				v_program = pyCall(pyAttr(pyCall(pyLoadGlobal(asl_evaluator_Parser, "Parser"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl_evaluator_Lexer, "Lexer"), []any{pyLoadLocal(v_source, "source")}, nil), "tokenize"), nil, nil)}, nil), "parse"), nil, nil)
			}()
			_ = pyCall(pyAttr(pyAttr(v_self, "_import_stack"), "append"), []any{&pyTuple{items: []any{pyLoadLocal(v_resolved, "resolved"), pyLoadLocal(v_identity, "identity")}}}, nil)
			_ = pyCall(pyAttr(pyAttr(v_self, "_dir_stack"), "append"), []any{pyAttr(pyLoadLocal(v_resolved, "resolved"), "parent")}, nil)
			_ = pyCall(pyAttr(pyAttr(v_self, "_source_stack"), "append"), []any{pyLoadLocal(v_display, "display")}, nil)
			v_saved_bindings = pyCall(pyBuiltin("dict"), []any{pyAttr(v_env, "bindings")}, nil)
			v_saved_recipes = pyCall(pyBuiltin("dict"), []any{pyAttr(v_self, "recipes")}, nil)
			v_saved_sources = pyCall(pyBuiltin("dict"), []any{pyAttr(v_self, "_recipe_sources")}, nil)
			v_saved_imported = pyCall(pyBuiltin("set"), []any{pyAttr(v_self, "_imported")}, nil)
			func() {
				defer func() {
					_ = pyCall(pyAttr(pyAttr(v_self, "_import_stack"), "pop"), nil, nil)
					_ = pyCall(pyAttr(pyAttr(v_self, "_dir_stack"), "pop"), nil, nil)
					_ = pyCall(pyAttr(pyAttr(v_self, "_source_stack"), "pop"), nil, nil)
				}()
				defer func() {
					t34_exc := recover()
					if t34_exc == nil {
						return
					}
					if pyExcMatches(t34_exc, pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError")) {
						pyCurrentExc = append(pyCurrentExc, t34_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t34_exc
						defer func() {
							v_error = pyUnbound
						}()
						_ = pyCall(pyAttr(pyAttr(v_env, "bindings"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_env, "bindings"), "update"), []any{pyLoadLocal(v_saved_bindings, "saved_bindings")}, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "recipes"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "recipes"), "update"), []any{pyLoadLocal(v_saved_recipes, "saved_recipes")}, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_recipe_sources"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_recipe_sources"), "update"), []any{pyLoadLocal(v_saved_sources, "saved_sources")}, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_imported"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_imported"), "update"), []any{pyLoadLocal(v_saved_imported, "saved_imported")}, nil)
						if pyTruthy(pyAttr(pyLoadLocal(v_error, "error"), "source_attributed")) {
							pyReraise()
						}
						v_wrapped = pyCall(pyCall(pyBuiltin("type"), []any{pyLoadLocal(v_error, "error")}, nil), []any{pyCall(pyAttr(v_self, "_with_source"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil), pyLoadLocal(v_display, "display")}, nil)}, nil)
						pySetAttr(pyLoadLocal(v_wrapped, "wrapped"), "source_attributed", true)
						pyRaise(pyLoadLocal(v_wrapped, "wrapped"))
						return
					}
					if pyExcMatches(t34_exc, pyBuiltin("BaseException")) {
						pyCurrentExc = append(pyCurrentExc, t34_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						_ = pyCall(pyAttr(pyAttr(v_env, "bindings"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_env, "bindings"), "update"), []any{pyLoadLocal(v_saved_bindings, "saved_bindings")}, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "recipes"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "recipes"), "update"), []any{pyLoadLocal(v_saved_recipes, "saved_recipes")}, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_recipe_sources"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_recipe_sources"), "update"), []any{pyLoadLocal(v_saved_sources, "saved_sources")}, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_imported"), "clear"), nil, nil)
						_ = pyCall(pyAttr(pyAttr(v_self, "_imported"), "update"), []any{pyLoadLocal(v_saved_imported, "saved_imported")}, nil)
						pyReraise()
						return
					}
					panic(t34_exc)
				}()
				_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyLoadLocal(v_program, "program"), v_env}, nil)
			}()
			_ = pyCall(pyAttr(pyAttr(v_self, "_imported"), "add"), []any{pyLoadLocal(v_identity, "identity")}, nil)
		})
	}}, "_file_identity": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t35_bound := pyBind("_file_identity", []string{"path"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t35_bound
		v_path := t35_bound[0]
		var v_stat any = pyUnbound
		_ = v_path
		_ = v_stat
		return pyRunFunc(func() {
			func() {
				defer func() {
					t37_exc := recover()
					if t37_exc == nil {
						return
					}
					if pyExcMatches(t37_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t37_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: &pyTuple{items: []any{"path", pyCall(pyBuiltin("str"), []any{v_path}, nil)}}})
					}
					panic(t37_exc)
				}()
				v_stat = pyCall(pyAttr(v_path, "stat"), nil, nil)
			}()
			panic(pyReturnSignal{value: &pyTuple{items: []any{"inode", pyAttr(pyLoadLocal(v_stat, "stat"), "st_dev"), pyAttr(pyLoadLocal(v_stat, "stat"), "st_ino")}}})
		})
	}}, "_display_path": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t38_bound := pyBind("_display_path", []string{"resolved"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t38_bound
		v_resolved := t38_bound[0]
		_ = v_resolved
		return pyRunFunc(func() {
			func() {
				defer func() {
					t40_exc := recover()
					if t40_exc == nil {
						return
					}
					if pyExcMatches(t40_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t40_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{v_resolved}, nil)})
					}
					panic(t40_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyAttr(v_resolved, "relative_to"), []any{pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Path, "Path"), "cwd"), nil, nil)}, nil)}, nil)})
			}()
		})
	}}, "_with_source": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t41_bound := pyBind("_with_source", []string{"message", "display"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t41_bound
		v_message := t41_bound[0]
		v_display := t41_bound[1]
		_ = v_display
		_ = v_message
		return pyRunFunc(func() {
			if pyTruthy(pyIs(v_display, nil)) {
				panic(pyReturnSignal{value: v_message})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl_evaluator_re, "re"), "sub"), []any{"^line (\\d+):", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t42_bound := pyBind("<lambda>", []string{"match"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t42_bound
				v_match := t42_bound[0]
				_ = v_match
				return pyRunFunc(func() {
					panic(pyReturnSignal{value: pyFStr(pyFStrValue(v_display, 0, ""), ":", pyFStrValue(pyCall(pyAttr(v_match, "group"), []any{pyInt(1)}, nil), 0, ""), ":")})
				})
			}}, v_message}, pyKwargs("count", pyInt(1)))})
		})
	}}, "_define_recipe": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t43_bound := pyBind("_define_recipe", []string{"statement"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t43_bound
		v_statement := t43_bound[0]
		_ = v_self
		_ = v_statement
		return pyRunFunc(func() {
			if pyTruthy(pyContains(pyAttr(v_self, "recipes"), pyAttr(v_statement, "name"))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_statement, "line"), 0, ""), ": レシピ '", pyFStrValue(pyAttr(v_statement, "name"), 0, ""), "' はすでに定義されています")}, nil))
			}
			pySetItem(pyAttr(v_self, "recipes"), pyAttr(v_statement, "name"), v_statement)
			pySetItem(pyAttr(v_self, "_recipe_sources"), pyAttr(v_statement, "name"), pySubscript(pyAttr(v_self, "_source_stack"), pyUnary("-", pyInt(1))))
		})
	}}, "_call": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t44_bound := pyBind("_call", []string{"call", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t44_bound
		v_call := t44_bound[0]
		v_env := t44_bound[1]
		var v_error any = pyUnbound
		var v_local any = pyUnbound
		var v_parameter any = pyUnbound
		var v_recipe any = pyUnbound
		var v_signal any = pyUnbound
		var v_value any = pyUnbound
		var v_values any = pyUnbound
		var v_wrapped any = pyUnbound
		_ = v_call
		_ = v_env
		_ = v_error
		_ = v_local
		_ = v_parameter
		_ = v_recipe
		_ = v_self
		_ = v_signal
		_ = v_value
		_ = v_values
		_ = v_wrapped
		return pyRunFunc(func() {
			v_recipe = pyCall(pyAttr(pyAttr(v_self, "recipes"), "get"), []any{pyAttr(v_call, "name")}, nil)
			if pyTruthy(pyAnd(pyIs(pyLoadLocal(v_recipe, "recipe"), nil), func() any {
				return pyContains(pyLoadGlobal(asl_evaluator__BUILTIN_ARITY, "_BUILTIN_ARITY"), pyAttr(v_call, "name"))
			})) {
				func() {
					defer func() {
						t46_exc := recover()
						if t46_exc == nil {
							return
						}
						if pyExcMatches(t46_exc, pyBuiltin("OverflowError")) {
							pyCurrentExc = append(pyCurrentExc, t46_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_call, "line"), 0, ""), ": 計算結果が大きすぎます")}, nil))
							return
						}
						if pyExcMatches(t46_exc, pyBuiltin("ValueError")) {
							pyCurrentExc = append(pyCurrentExc, t46_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t46_exc
							defer func() {
								v_error = pyUnbound
							}()
							if pyTruthy((!pyContains(pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil), "Exceeds the limit"))) {
								pyReraise()
							}
							pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_call, "line"), 0, ""), ": 桁数が大きすぎて表示できません（4300 桁を超える整数です）")}, nil))
							return
						}
						panic(t46_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_builtin"), []any{v_call, v_env}, nil)})
				}()
			}
			if pyTruthy(pyIs(pyLoadLocal(v_recipe, "recipe"), nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_call, "line"), 0, ""), ": レシピ '", pyFStrValue(pyAttr(v_call, "name"), 0, ""), "' は定義されていません", pyFStrValue(pyCall(pyLoadGlobal(asl_evaluator__suggestion, "_suggestion"), []any{pyAttr(v_call, "name"), &pyList{items: pyArgList(pyStarArg(pyAttr(v_self, "recipes")), pyStarArg(pyLoadGlobal(asl_evaluator__BUILTIN_ARITY, "_BUILTIN_ARITY")), pyStarArg(pyLoadGlobal(asl_evaluator_KEYWORDS, "KEYWORDS")))}}, nil), 0, ""))}, nil))
			}
			if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyAttr(v_call, "arguments")}, nil), pyCall(pyBuiltin("len"), []any{pyAttr(pyLoadLocal(v_recipe, "recipe"), "parameters")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_call, "line"), 0, ""), ": レシピ '", pyFStrValue(pyAttr(v_call, "name"), 0, ""), "' の引数は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyAttr(pyLoadLocal(v_recipe, "recipe"), "parameters")}, nil), 0, ""), " 個ですが、", pyFStrValue(pyCall(pyBuiltin("len"), []any{pyAttr(v_call, "arguments")}, nil), 0, ""), " 個渡されています")}, nil))
			}
			v_values = func() any {
				var v_argument any = pyUnbound
				_ = v_argument
				var items []any
				t47_iter := pyIterate(pyAttr(v_call, "arguments"))
				for {
					t48_item, t49_ok := t47_iter.next()
					if !t49_ok {
						break
					}
					v_argument = t48_item
					items = append(items, pyCall(pyAttr(v_self, "_value"), []any{pyLoadLocal(v_argument, "argument"), v_env}, nil))
				}
				return &pyList{items: items}
			}()
			v_local = pyCall(pyLoadGlobal(asl_evaluator_Environment, "Environment"), nil, pyKwargs("parent", pyAttr(v_self, "env")))
			t50_iter := pyIterate(pyCall(pyBuiltin("zip"), []any{pyAttr(pyLoadLocal(v_recipe, "recipe"), "parameters"), pyLoadLocal(v_values, "values")}, pyKwargs("strict", true)))
			for {
				t52_item, t53_ok := t50_iter.next()
				if !t53_ok {
					break
				}
				t54_unpack := pyUnpack(t52_item, 2)
				v_parameter = t54_unpack[0]
				v_value = t54_unpack[1]
				t55_code := pyRunLoopBody(func() {
					pySetItem(pyAttr(pyLoadLocal(v_local, "local"), "bindings"), pyLoadLocal(v_parameter, "parameter"), pyLoadLocal(v_value, "value"))
				})
				if t55_code == 1 {
					break
				}
			}
			func() {
				defer func() {
					t57_exc := recover()
					if t57_exc == nil {
						return
					}
					if pyExcMatches(t57_exc, pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError")) {
						pyCurrentExc = append(pyCurrentExc, t57_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t57_exc
						defer func() {
							v_error = pyUnbound
						}()
						v_wrapped = pyCall(pyCall(pyBuiltin("type"), []any{pyLoadLocal(v_error, "error")}, nil), []any{pyCall(pyAttr(v_self, "_with_source"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_error, "error")}, nil), pyCall(pyAttr(pyAttr(v_self, "_recipe_sources"), "get"), []any{pyAttr(v_call, "name")}, nil)}, nil)}, nil)
						pySetAttr(pyLoadLocal(v_wrapped, "wrapped"), "source_attributed", true)
						pyRaise(pyLoadLocal(v_wrapped, "wrapped"))
						return
					}
					if pyExcMatches(t57_exc, &pyTuple{items: []any{pyLoadGlobal(asl_evaluator__BreakSignal, "_BreakSignal"), pyLoadGlobal(asl_evaluator__ContinueSignal, "_ContinueSignal")}}) {
						pyCurrentExc = append(pyCurrentExc, t57_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_signal = t57_exc
						defer func() {
							v_signal = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(pyLoadLocal(v_signal, "signal"), "line"), 0, ""), ": break / continue は繰り返し（repeat / while）の中で使ってください")}, nil))
						return
					}
					if pyExcMatches(t57_exc, pyLoadGlobal(asl_evaluator__ServeSignal, "_ServeSignal")) {
						pyCurrentExc = append(pyCurrentExc, t57_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_signal = t57_exc
						defer func() {
							v_signal = pyUnbound
						}()
						panic(pyReturnSignal{value: pyAttr(pyLoadLocal(v_signal, "signal"), "value")})
					}
					panic(t57_exc)
				}()
				_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(pyLoadLocal(v_recipe, "recipe"), "body"), pyLoadLocal(v_local, "local")}, nil)
			}()
			panic(pyReturnSignal{value: pyLoadGlobal(asl_evaluator__NO_VALUE, "_NO_VALUE")})
		})
	}}, "_format_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t58_bound := pyBind("_format_builtin", []string{"values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t58_bound
		v_values := t58_bound[0]
		v_line := t58_bound[1]
		var v__ any = pyUnbound
		var v_arguments any = pyUnbound
		var v_auto_index any = pyUnbound
		var v_char any = pyUnbound
		var v_content any = pyUnbound
		var v_end any = pyUnbound
		var v_index any = pyUnbound
		var v_index_text any = pyUnbound
		var v_mode any = pyUnbound
		var v_position any = pyUnbound
		var v_result any = pyUnbound
		var v_spec any = pyUnbound
		var v_template any = pyUnbound
		var v_used any = pyUnbound
		_ = v__
		_ = v_arguments
		_ = v_auto_index
		_ = v_char
		_ = v_content
		_ = v_end
		_ = v_index
		_ = v_index_text
		_ = v_line
		_ = v_mode
		_ = v_position
		_ = v_result
		_ = v_self
		_ = v_spec
		_ = v_template
		_ = v_used
		_ = v_values
		return pyRunFunc(func() {
			v_template = pySubscript(v_values, pyInt(0))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_template, "template"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の書式は文字列で書いてください")}, nil))
			}
			v_arguments = pySubscript(v_values, &pySlice{start: pyInt(1), stop: nil, step: nil})
			v_result = &pyList{items: []any{}}
			v_used = pyCall(pyBuiltin("set"), nil, nil)
			v_mode = nil
			v_auto_index = pyInt(0)
			v_position = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_template, "template")}, nil))) {
				t60_code := pyRunLoopBody(func() {
					v_char = pySubscript(pyLoadLocal(v_template, "template"), pyLoadLocal(v_position, "position"))
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "{")) {
						if pyTruthy(pyEq(pySubscript(pyLoadLocal(v_template, "template"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(2)), step: nil}), "{")) {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{"{"}, nil)
							v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(2))
							panic(pyContinueSignal{})
						}
						v_end = pyCall(pyAttr(pyLoadLocal(v_template, "template"), "find"), []any{"}", pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1))}, nil)
						if pyTruthy(pyEq(pyLoadLocal(v_end, "end"), pyUnary("-", pyInt(1)))) {
							pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の波括弧が閉じていません")}, nil))
						}
						v_content = pySubscript(pyLoadLocal(v_template, "template"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), stop: pyLoadLocal(v_end, "end"), step: nil})
						t61_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_content, "content"), "partition"), []any{":"}, nil), 3)
						v_index_text = t61_unpack[0]
						v__ = t61_unpack[1]
						v_spec = t61_unpack[2]
						if pyTruthy(pyEq(pyLoadLocal(v_index_text, "index_text"), "")) {
							if pyTruthy(pyEq(pyLoadLocal(v_mode, "mode"), "explicit")) {
								pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format では {} と{{0}} のような位置指定を混ぜられません")}, nil))
							}
							v_mode = "auto"
							v_index = pyLoadLocal(v_auto_index, "auto_index")
							v_auto_index = pyAugAssign("+", pyLoadLocal(v_auto_index, "auto_index"), pyInt(1))
						} else {
							if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_index_text, "index_text"), "isascii"), nil, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_index_text, "index_text"), "isdigit"), nil, nil) })) {
								if pyTruthy(pyEq(pyLoadLocal(v_mode, "mode"), "auto")) {
									pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format では {} と{{0}} のような位置指定を混ぜられません")}, nil))
								}
								v_mode = "explicit"
								v_index = pyCond(pyTruthy(pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_index_text, "index_text")}, nil), pyInt(9))), func() any { return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_index_text, "index_text")}, nil) }, func() any { return pyUnary("-", pyInt(1)) })
							} else {
								pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の波括弧の中は空か、0 から始まる位置の数で書いてください")}, nil))
							}
						}
						if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyInt(0)), func() any {
							return pyCompareOp(">=", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_arguments, "arguments")}, nil))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format に渡した値が足りません")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_used, "used"), "add"), []any{pyLoadLocal(v_index, "index")}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyCall(pyAttr(v_self, "_format_value"), []any{pySubscript(pyLoadLocal(v_arguments, "arguments"), pyLoadLocal(v_index, "index")), pyLoadLocal(v_spec, "spec"), v_line}, nil)}, nil)
						v_position = pyBinOp("+", pyLoadLocal(v_end, "end"), pyInt(1))
					} else {
						if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "}")) {
							if pyTruthy(pyEq(pySubscript(pyLoadLocal(v_template, "template"), &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(2)), step: nil}), "}")) {
								_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{"}"}, nil)
								v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(2))
								panic(pyContinueSignal{})
							}
							pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の波括弧が対応していません（}} は }} と書きます）")}, nil))
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
							v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						}
					}
				})
				if t60_code == 1 {
					break
				}
			}
			if pyTruthy((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_used, "used")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_arguments, "arguments")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format に渡した値が ", pyFStrValue(pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_arguments, "arguments")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_used, "used")}, nil)), 0, ""), " 個余っています")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
		})
	}}, "_format_value": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t62_bound := pyBind("_format_value", []string{"value", "spec", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t62_bound
		v_value := t62_bound[0]
		v_spec := t62_bound[1]
		v_line := t62_bound[2]
		var v_align any = pyUnbound
		var v_context any = pyUnbound
		var v_core any = pyUnbound
		var v_decimal any = pyUnbound
		var v_digits any = pyUnbound
		var v_dot any = pyUnbound
		var v_effective_align any = pyUnbound
		var v_fill any = pyUnbound
		var v_fill_char any = pyUnbound
		var v_fraction_part any = pyUnbound
		var v_group any = pyUnbound
		var v_grouped any = pyUnbound
		var v_integer_part any = pyUnbound
		var v_kind any = pyUnbound
		var v_left any = pyUnbound
		var v_magnitude any = pyUnbound
		var v_match any = pyUnbound
		var v_negative any = pyUnbound
		var v_numeric any = pyUnbound
		var v_padding any = pyUnbound
		var v_prec_text any = pyUnbound
		var v_precision any = pyUnbound
		var v_quantized any = pyUnbound
		var v_sign any = pyUnbound
		var v_sign_text any = pyUnbound
		var v_width any = pyUnbound
		var v_width_text any = pyUnbound
		var v_zero any = pyUnbound
		_ = v_align
		_ = v_context
		_ = v_core
		_ = v_decimal
		_ = v_digits
		_ = v_dot
		_ = v_effective_align
		_ = v_fill
		_ = v_fill_char
		_ = v_fraction_part
		_ = v_group
		_ = v_grouped
		_ = v_integer_part
		_ = v_kind
		_ = v_left
		_ = v_line
		_ = v_magnitude
		_ = v_match
		_ = v_negative
		_ = v_numeric
		_ = v_padding
		_ = v_prec_text
		_ = v_precision
		_ = v_quantized
		_ = v_self
		_ = v_sign
		_ = v_sign_text
		_ = v_spec
		_ = v_value
		_ = v_width
		_ = v_width_text
		_ = v_zero
		return pyRunFunc(func() {
			v_match = pyCall(pyAttr(pyLoadGlobal(asl_evaluator__FORMAT_SPEC, "_FORMAT_SPEC"), "fullmatch"), []any{v_spec}, nil)
			if pyTruthy(pyOr(pyIs(pyLoadLocal(v_match, "match"), nil), func() any {
				return pyContains(&pyTuple{items: []any{"{", "}"}}, pyCall(pyAttr(pyLoadLocal(v_match, "match"), "group"), []any{pyInt(1)}, nil))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の書式指定 ':", pyFStrValue(v_spec, 0, ""), "' が正しくありません")}, nil))
			}
			t63_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_match, "match"), "groups"), nil, nil), 8)
			v_fill = t63_unpack[0]
			v_align = t63_unpack[1]
			v_sign = t63_unpack[2]
			v_zero = t63_unpack[3]
			v_width_text = t63_unpack[4]
			v_group = t63_unpack[5]
			v_prec_text = t63_unpack[6]
			v_kind = t63_unpack[7]
			v_width = pyCond(pyTruthy(pyAnd(pyLoadLocal(v_width_text, "width_text"), func() any {
				return pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_width_text, "width_text")}, nil), pyInt(4))
			})), func() any { return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_width_text, "width_text")}, nil) }, func() any { return nil })
			if pyTruthy(pyAnd(pyLoadLocal(v_width_text, "width_text"), func() any {
				return pyOr(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_width_text, "width_text")}, nil), pyInt(4)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_width, "width"), pyLoadGlobal(asl_evaluator__FORMAT_WIDTH_LIMIT, "_FORMAT_WIDTH_LIMIT"))
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の幅は ", pyFStrValue(pyLoadGlobal(asl_evaluator__FORMAT_WIDTH_LIMIT, "_FORMAT_WIDTH_LIMIT"), 0, ""), " までです")}, nil))
			}
			v_precision = pyCond(pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_prec_text, "prec_text"), nil)), func() any {
				return pyCompareOp("<=", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_prec_text, "prec_text")}, nil), pyInt(3))
			})), func() any { return pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_prec_text, "prec_text")}, nil) }, func() any { return nil })
			if pyTruthy(pyAnd((!pyIs(pyLoadLocal(v_prec_text, "prec_text"), nil)), func() any {
				return pyOr(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_prec_text, "prec_text")}, nil), pyInt(3)), func() any {
					return pyCompareOp(">", pyLoadLocal(v_precision, "precision"), pyLoadGlobal(asl_evaluator__FORMAT_PRECISION_LIMIT, "_FORMAT_PRECISION_LIMIT"))
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の小数点以下の桁数は ", pyFStrValue(pyLoadGlobal(asl_evaluator__FORMAT_PRECISION_LIMIT, "_FORMAT_PRECISION_LIMIT"), 0, ""), " までです")}, nil))
			}
			if pyTruthy(pyAnd(pyLoadLocal(v_zero, "zero"), func() any {
				return pyOr((!pyIs(pyLoadLocal(v_fill, "fill"), nil)), func() any { return (!pyIs(pyLoadLocal(v_align, "align"), nil)) })
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の 0 埋めは寄せ方や埋める文字と同時には書けません")}, nil))
			}
			v_numeric = pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil)
			if pyTruthy(pyAnd(pyContains(&pyTuple{items: []any{"f", "%", "d"}}, pyLoadLocal(v_kind, "kind")), func() any { return (!pyTruthy(pyLoadLocal(v_numeric, "numeric"))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の :", pyFStrValue(pyLoadLocal(v_kind, "kind"), 0, ""), " は数値にだけ使えます")}, nil))
			}
			if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_kind, "kind"), "d"), func() any { return (!pyIs(pyLoadLocal(v_precision, "precision"), nil)) })) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の :d に小数点以下の桁数は書けません")}, nil))
			}
			if pyTruthy(pyAnd(pyEq(pyLoadLocal(v_kind, "kind"), "s"), func() any {
				return pyOr(pyLoadLocal(v_sign, "sign"), func() any {
					return pyOr(pyLoadLocal(v_zero, "zero"), func() any { return pyLoadLocal(v_group, "group") })
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の符号・0 埋め・桁区切りは数値にだけ使えます")}, nil))
			}
			if pyTruthy(pyAnd((!pyTruthy(pyLoadLocal(v_numeric, "numeric"))), func() any {
				return pyOr(pyLoadLocal(v_sign, "sign"), func() any {
					return pyOr(pyLoadLocal(v_zero, "zero"), func() any { return pyLoadLocal(v_group, "group") })
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の符号・0 埋め・桁区切りは数値にだけ使えます")}, nil))
			}
			if pyTruthy(pyAnd(pyLoadLocal(v_numeric, "numeric"), func() any {
				return pyAnd(pyContains(&pyTuple{items: []any{nil, "s"}}, pyLoadLocal(v_kind, "kind")), func() any { return (!pyIs(pyLoadLocal(v_precision, "precision"), nil)) })
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format で数値の小数点以下の桁数を決めるときは :.2f のように f か % を付けてください")}, nil))
			}
			if pyTruthy(pyAnd(pyLoadLocal(v_numeric, "numeric"), func() any {
				return pyAnd(pyOr(pyLoadLocal(v_sign, "sign"), func() any {
					return pyOr(pyLoadLocal(v_zero, "zero"), func() any {
						return pyOr(pyLoadLocal(v_group, "group"), func() any { return pyContains(&pyTuple{items: []any{"f", "%", "d"}}, pyLoadLocal(v_kind, "kind")) })
					})
				}), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl_evaluator_math, "math"), "isfinite"), []any{v_value}, nil)))
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format で整形できるのは有限の数値だけです")}, nil))
			}
			v_sign_text = ""
			if pyTruthy(pyAnd(pyLoadLocal(v_numeric, "numeric"), func() any { return (!pyEq(pyLoadLocal(v_kind, "kind"), "s")) })) {
				v_negative = pyOr(pyCompareOp("<", v_value, pyInt(0)), func() any {
					return pyCompareOp("<", pyCall(pyAttr(pyLoadGlobal(asl_evaluator_math, "math"), "copysign"), []any{1.0, v_value}, nil), pyInt(0))
				})
				if pyTruthy(pyLoadLocal(v_negative, "negative")) {
					v_sign_text = "-"
				} else {
					if pyTruthy(pyEq(pyLoadLocal(v_sign, "sign"), "+")) {
						v_sign_text = "+"
					} else {
						if pyTruthy(pyEq(pyLoadLocal(v_sign, "sign"), " ")) {
							v_sign_text = " "
						}
					}
				}
				v_magnitude = pyCall(pyBuiltin("abs"), []any{v_value}, nil)
				if pyTruthy(pyContains(&pyTuple{items: []any{"f", "%"}}, pyLoadLocal(v_kind, "kind"))) {
					v_digits = pyCond(pyTruthy(pyIs(pyLoadLocal(v_precision, "precision"), nil)), func() any { return pyInt(2) }, func() any { return pyLoadLocal(v_precision, "precision") })
					v_decimal = pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_magnitude, "magnitude"), pyBuiltin("float")}, nil)), func() any {
						return pyCall(pyLoadGlobal(asl_evaluator_Decimal, "Decimal"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_magnitude, "magnitude")}, nil)}, nil)
					}, func() any {
						return pyCall(pyLoadGlobal(asl_evaluator_Decimal, "Decimal"), []any{pyLoadLocal(v_magnitude, "magnitude")}, nil)
					})
					t64_mgr := pyCall(pyLoadGlobal(asl_evaluator_localcontext, "localcontext"), nil, nil)
					t65_entered := pyWithEnter(t64_mgr)
					_ = t65_entered
					v_context = t65_entered
					func() {
						defer func() {
							t66_exc := recover()
							if t66_exc == nil {
								pyWithExit(t64_mgr, nil)
								return
							}
							if pyIsExc(t66_exc) && pyWithExit(t64_mgr, t66_exc) {
								return
							}
							if !pyIsExc(t66_exc) {
								pyWithExit(t64_mgr, nil)
							}
							panic(t66_exc)
						}()
						pySetAttr(pyLoadLocal(v_context, "context"), "prec", pyCall(pyBuiltin("max"), []any{pyInt(50), pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyAttr(pyCall(pyAttr(pyLoadLocal(v_decimal, "decimal"), "as_tuple"), nil, nil), "digits")}, nil), pyLoadLocal(v_digits, "digits")), pyInt(10)), pyBinOp("+", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_decimal, "decimal"), "adjusted"), nil, nil), pyLoadLocal(v_digits, "digits")), pyInt(10))}, nil))
						if pyTruthy(pyEq(pyLoadLocal(v_kind, "kind"), "%")) {
							v_decimal = pyAugAssign("*", pyLoadLocal(v_decimal, "decimal"), pyInt(100))
						}
						v_quantized = pyCall(pyAttr(pyLoadLocal(v_decimal, "decimal"), "quantize"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl_evaluator_Decimal, "Decimal"), []any{pyInt(1)}, nil), "scaleb"), []any{pyUnary("-", pyLoadLocal(v_digits, "digits"))}, nil)}, pyKwargs("rounding", pyLoadGlobal(asl_evaluator_ROUND_HALF_UP, "ROUND_HALF_UP")))
					}()
					v_core = pyCall(pyBuiltin("format"), []any{pyLoadLocal(v_quantized, "quantized"), "f"}, nil)
				} else {
					if pyTruthy(pyEq(pyLoadLocal(v_kind, "kind"), "d")) {
						if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_magnitude, "magnitude"), pyBuiltin("float")}, nil), func() any {
							return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_magnitude, "magnitude"), "is_integer"), nil, nil)))
						})) {
							pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": format の :d は整数の値にだけ使えます")}, nil))
						}
						v_core = pyCall(pyBuiltin("str"), []any{pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_magnitude, "magnitude")}, nil)}, nil)
					} else {
						if pyTruthy(pyAnd(pyLoadLocal(v_group, "group"), func() any {
							return pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_magnitude, "magnitude"), pyBuiltin("float")}, nil)
						})) {
							v_core = pyCall(pyBuiltin("format"), []any{pyCall(pyLoadGlobal(asl_evaluator_Decimal, "Decimal"), []any{pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_magnitude, "magnitude")}, nil)}, nil), "f"}, nil)
						} else {
							v_core = pyCall(pyAttr(v_self, "_display"), []any{pyLoadLocal(v_magnitude, "magnitude")}, nil)
						}
					}
				}
				if pyTruthy(pyLoadLocal(v_group, "group")) {
					t67_unpack := pyUnpack(pyCall(pyAttr(pyLoadLocal(v_core, "core"), "partition"), []any{"."}, nil), 3)
					v_integer_part = t67_unpack[0]
					v_dot = t67_unpack[1]
					v_fraction_part = t67_unpack[2]
					v_grouped = pyFStrValue(pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_integer_part, "integer_part")}, nil), 0, ",")
					v_core = pyBinOp("+", pyBinOp("+", pyLoadLocal(v_grouped, "grouped"), pyLoadLocal(v_dot, "dot")), pyLoadLocal(v_fraction_part, "fraction_part"))
				}
				if pyTruthy(pyEq(pyLoadLocal(v_kind, "kind"), "%")) {
					v_core = pyAugAssign("+", pyLoadLocal(v_core, "core"), "%")
				}
			} else {
				v_core = pyCall(pyAttr(v_self, "_display"), []any{v_value}, nil)
				if pyTruthy((!pyIs(pyLoadLocal(v_precision, "precision"), nil))) {
					v_core = pySubscript(pyLoadLocal(v_core, "core"), &pySlice{start: nil, stop: pyLoadLocal(v_precision, "precision"), step: nil})
				}
			}
			if pyTruthy(pyOr(pyIs(pyLoadLocal(v_width, "width"), nil), func() any {
				return pyCompareOp("<=", pyLoadLocal(v_width, "width"), pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_sign_text, "sign_text")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil)))
			})) {
				panic(pyReturnSignal{value: pyBinOp("+", pyLoadLocal(v_sign_text, "sign_text"), pyLoadLocal(v_core, "core"))})
			}
			v_padding = pyBinOp("-", pyBinOp("-", pyLoadLocal(v_width, "width"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_sign_text, "sign_text")}, nil)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil))
			if pyTruthy(pyLoadLocal(v_zero, "zero")) {
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyLoadLocal(v_sign_text, "sign_text"), pyBinOp("*", "0", pyLoadLocal(v_padding, "padding"))), pyLoadLocal(v_core, "core"))})
			}
			v_fill_char = pyCond(pyTruthy((!pyIs(pyLoadLocal(v_fill, "fill"), nil))), func() any { return pyLoadLocal(v_fill, "fill") }, func() any { return " " })
			v_effective_align = pyLoadLocal(v_align, "align")
			if pyTruthy(pyIs(pyLoadLocal(v_effective_align, "effective_align"), nil)) {
				v_effective_align = pyCond(pyTruthy(pyAnd(pyLoadLocal(v_numeric, "numeric"), func() any { return (!pyEq(pyLoadLocal(v_kind, "kind"), "s")) })), func() any { return ">" }, func() any { return "<" })
			}
			if pyTruthy(pyEq(pyLoadLocal(v_effective_align, "effective_align"), "<")) {
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyLoadLocal(v_sign_text, "sign_text"), pyLoadLocal(v_core, "core")), pyBinOp("*", pyLoadLocal(v_fill_char, "fill_char"), pyLoadLocal(v_padding, "padding")))})
			}
			if pyTruthy(pyEq(pyLoadLocal(v_effective_align, "effective_align"), ">")) {
				panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fill_char, "fill_char"), pyLoadLocal(v_padding, "padding")), pyLoadLocal(v_sign_text, "sign_text")), pyLoadLocal(v_core, "core"))})
			}
			v_left = pyBinOp("//", pyLoadLocal(v_padding, "padding"), pyInt(2))
			panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("+", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_fill_char, "fill_char"), pyLoadLocal(v_left, "left")), pyLoadLocal(v_sign_text, "sign_text")), pyLoadLocal(v_core, "core")), pyBinOp("*", pyLoadLocal(v_fill_char, "fill_char"), pyBinOp("-", pyLoadLocal(v_padding, "padding"), pyLoadLocal(v_left, "left"))))})
		})
	}}, "_type_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t68_bound := pyBind("_type_builtin", []string{"name", "value"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t68_bound
		v_name := t68_bound[0]
		v_value := t68_bound[1]
		var v_integral any = pyUnbound
		_ = v_integral
		_ = v_name
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "type_of")) {
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("bool")}, nil)) {
					panic(pyReturnSignal{value: "真偽値"})
				}
				if pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil)) {
					panic(pyReturnSignal{value: "数値"})
				}
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)) {
					panic(pyReturnSignal{value: "文字列"})
				}
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)) {
					panic(pyReturnSignal{value: "リスト"})
				}
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)) {
					panic(pyReturnSignal{value: "辞書"})
				}
				panic(pyReturnSignal{value: "なし"})
			}
			if pyTruthy(pyEq(v_name, "is_number")) {
				panic(pyReturnSignal{value: pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_text")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_boolean")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("bool")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_list")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_dict")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)})
			}
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil))), func() any {
				return pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl_evaluator_math, "math"), "isfinite"), []any{v_value}, nil)))
				})
			})) {
				panic(pyReturnSignal{value: false})
			}
			v_integral = pyOr(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("int")}, nil), func() any { return pyCall(pyAttr(v_value, "is_integer"), nil, nil) })
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "is_integer")), func() any { return pyLoadLocal(v_integral, "integral") }, func() any { return (!pyTruthy(pyLoadLocal(v_integral, "integral"))) })})
		})
	}}, "_wait_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t69_bound := pyBind("_wait_builtin", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t69_bound
		v_value := t69_bound[0]
		v_line := t69_bound[1]
		_ = v_line
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil))), func() any {
				return pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl_evaluator_math, "math"), "isfinite"), []any{v_value}, nil)))
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": wait の秒数は数値で書いてください")}, nil))
			}
			if pyTruthy(pyCompareOp("<", v_value, pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": wait の秒数は 0 以上で書いてください")}, nil))
			}
			if pyTruthy(pyCompareOp(">", v_value, pyLoadGlobal(asl_evaluator__WAIT_LIMIT, "_WAIT_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": wait で待てるのは ", pyFStrValue(pyLoadGlobal(asl_evaluator__WAIT_LIMIT, "_WAIT_LIMIT"), 0, ""), " 秒（1 時間）までです")}, nil))
			}
			_ = pyCall(pyAttr(v_self, "_sleeper"), []any{pyCall(pyBuiltin("float"), []any{v_value}, nil)}, nil)
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_env_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t70_bound := pyBind("_env_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t70_bound
		v_name := t70_bound[0]
		v_values := t70_bound[1]
		v_line := t70_bound[2]
		var v_default any = pyUnbound
		var v_source any = pyUnbound
		var v_var_name any = pyUnbound
		_ = v_default
		_ = v_line
		_ = v_name
		_ = v_self
		_ = v_source
		_ = v_values
		_ = v_var_name
		return pyRunFunc(func() {
			v_var_name = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_var_name, "var_name"))), func() any {
				return pyOr(pyContains(pyLoadLocal(v_var_name, "var_name"), "="), func() any { return pyContains(pyLoadLocal(v_var_name, "var_name"), "\x00") })
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の名前は空でない文字列で書いてください（= は含められません）")}, nil))
			}
			v_source = pyCond(pyTruthy(pyIs(pyAttr(v_self, "_environ"), nil)), func() any { return pyAttr(pyLoadGlobal(asl_evaluator_os, "os"), "environ") }, func() any { return pyAttr(v_self, "_environ") })
			if pyTruthy(pyEq(v_name, "has_env")) {
				panic(pyReturnSignal{value: pyContains(pyLoadLocal(v_source, "source"), pyLoadLocal(v_var_name, "var_name"))})
			}
			v_default = ""
			if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))) {
				v_default = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_source, "source"), "get"), []any{pyLoadLocal(v_var_name, "var_name"), pyLoadLocal(v_default, "default")}, nil)})
		})
	}}, "_parse_moment": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t71_bound := pyBind("_parse_moment", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t71_bound
		v_value := t71_bound[0]
		v_line := t71_bound[1]
		v_name := t71_bound[2]
		var v_groups any = pyUnbound
		var v_has_time any = pyUnbound
		var v_matched any = pyUnbound
		var v_moment any = pyUnbound
		var v_parts any = pyUnbound
		_ = v_groups
		_ = v_has_time
		_ = v_line
		_ = v_matched
		_ = v_moment
		_ = v_name
		_ = v_parts
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは日付・日時の文字列だけです")}, nil))
			}
			v_matched = pyCall(pyAttr(pyLoadGlobal(asl_evaluator__DATE_TEXT, "_DATE_TEXT"), "fullmatch"), []any{pyCall(pyAttr(v_value, "strip"), nil, nil)}, nil)
			if pyTruthy(pyIs(pyLoadLocal(v_matched, "matched"), nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": '", pyFStrValue(v_value, 0, ""), "' は日付・日時の形ではありません（例: \"2026-12-23\"、\"2026-12-23 13:05:09\"）")}, nil))
			}
			v_groups = pyCall(pyAttr(pyLoadLocal(v_matched, "matched"), "groups"), nil, nil)
			v_has_time = (!pyIs(pySubscript(pyLoadLocal(v_groups, "groups"), pyInt(3)), nil))
			v_parts = func() any {
				var v_group any = pyUnbound
				_ = v_group
				var items []any
				t72_iter := pyIterate(pyLoadLocal(v_groups, "groups"))
				for {
					t73_item, t74_ok := t72_iter.next()
					if !t74_ok {
						break
					}
					v_group = t73_item
					if pyTruthy((!pyIs(pyLoadLocal(v_group, "group"), nil))) {
						items = append(items, pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_group, "group")}, nil))
					}
				}
				return &pyList{items: items}
			}()
			v_moment = pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator"), "_make_moment"), []any{pyLoadLocal(v_parts, "parts"), v_line, v_name}, nil)
			panic(pyReturnSignal{value: &pyTuple{items: []any{pyLoadLocal(v_moment, "moment"), pyLoadLocal(v_has_time, "has_time")}}})
		})
	}}, "_days_in_month": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t75_bound := pyBind("_days_in_month", []string{"year", "month"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t75_bound
		v_year := t75_bound[0]
		v_month := t75_bound[1]
		_ = v_month
		_ = v_year
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_month, pyInt(2))) {
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator"), "_is_leap_year"), []any{v_year}, nil)), func() any { return pyInt(29) }, func() any { return pyInt(28) })})
			}
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyContains(&pyTuple{items: []any{pyInt(4), pyInt(6), pyInt(9), pyInt(11)}}, v_month)), func() any { return pyInt(30) }, func() any { return pyInt(31) })})
		})
	}}, "_shift_months": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t76_bound := pyBind("_shift_months", []string{"moment", "months"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t76_bound
		v_moment := t76_bound[0]
		v_months := t76_bound[1]
		var v_day any = pyUnbound
		var v_index any = pyUnbound
		var v_month any = pyUnbound
		var v_month_zero any = pyUnbound
		var v_year any = pyUnbound
		_ = v_day
		_ = v_index
		_ = v_moment
		_ = v_month
		_ = v_month_zero
		_ = v_months
		_ = v_year
		return pyRunFunc(func() {
			v_index = pyBinOp("+", pyBinOp("+", pyBinOp("*", pyAttr(v_moment, "year"), pyInt(12)), pyBinOp("-", pyAttr(v_moment, "month"), pyInt(1))), v_months)
			t77_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_index, "index"), pyInt(12)}, nil), 2)
			v_year = t77_unpack[0]
			v_month_zero = t77_unpack[1]
			if pyTruthy((!pyTruthy(func() bool {
				t78_cmp := pyInt(1)
				t79_cmp := pyLoadLocal(v_year, "year")
				if !pyCompareOp("<=", t78_cmp, t79_cmp) {
					return false
				}
				t80_cmp := pyInt(9999)
				if !pyCompareOp("<=", t79_cmp, t80_cmp) {
					return false
				}
				return true
			}()))) {
				panic(pyReturnSignal{value: nil})
			}
			v_month = pyBinOp("+", pyLoadLocal(v_month_zero, "month_zero"), pyInt(1))
			v_day = pyCall(pyBuiltin("min"), []any{pyAttr(v_moment, "day"), pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator"), "_days_in_month"), []any{pyLoadLocal(v_year, "year"), pyLoadLocal(v_month, "month")}, nil)}, nil)
			panic(pyReturnSignal{value: pyCall(pyAttr(v_moment, "replace"), nil, pyKwargs("year", pyLoadLocal(v_year, "year"), "month", pyLoadLocal(v_month, "month"), "day", pyLoadLocal(v_day, "day")))})
		})
	}}, "_complete_months": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t81_bound := pyBind("_complete_months", []string{"start", "end"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t81_bound
		v_start := t81_bound[0]
		v_end := t81_bound[1]
		var v_anchor any = pyUnbound
		var v_months any = pyUnbound
		_ = v_anchor
		_ = v_end
		_ = v_months
		_ = v_start
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", v_end, v_start)) {
				panic(pyReturnSignal{value: pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator"), "_complete_months"), []any{v_end, v_start}, nil))})
			}
			v_months = pyBinOp("+", pyBinOp("*", pyBinOp("-", pyAttr(v_end, "year"), pyAttr(v_start, "year")), pyInt(12)), pyBinOp("-", pyAttr(v_end, "month"), pyAttr(v_start, "month")))
			v_anchor = pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator"), "_shift_months"), []any{pyCall(pyAttr(pyLoadGlobal(asl_evaluator_datetime, "datetime"), "datetime"), []any{pyAttr(v_start, "year"), pyAttr(v_start, "month"), pyAttr(v_start, "day")}, nil), pyLoadLocal(v_months, "months")}, nil)
			if pyTruthy(pyOr(pyIs(pyLoadLocal(v_anchor, "anchor"), nil), func() any {
				return pyCompareOp(">", pyCall(pyAttr(pyLoadLocal(v_anchor, "anchor"), "date"), nil, nil), v_end)
			})) {
				v_months = pyAugAssign("-", pyLoadLocal(v_months, "months"), pyInt(1))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_months, "months")})
		})
	}}, "_business_days_between": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t82_bound := pyBind("_business_days_between", []string{"start", "end"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t82_bound
		v_start := t82_bound[0]
		v_end := t82_bound[1]
		var v_count any = pyUnbound
		var v_days any = pyUnbound
		var v_offset any = pyUnbound
		var v_rest any = pyUnbound
		var v_weeks any = pyUnbound
		_ = v_count
		_ = v_days
		_ = v_end
		_ = v_offset
		_ = v_rest
		_ = v_start
		_ = v_weeks
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp("<", v_end, v_start)) {
				panic(pyReturnSignal{value: pyUnary("-", pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator"), "_business_days_between"), []any{v_end, v_start}, nil))})
			}
			v_days = pyAttr(pyBinOp("-", v_end, v_start), "days")
			t83_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_days, "days"), pyInt(7)}, nil), 2)
			v_weeks = t83_unpack[0]
			v_rest = t83_unpack[1]
			v_count = pyBinOp("*", pyLoadLocal(v_weeks, "weeks"), pyInt(5))
			t84_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyLoadLocal(v_rest, "rest")}, nil))
			for {
				t86_item, t87_ok := t84_iter.next()
				if !t87_ok {
					break
				}
				v_offset = t86_item
				t88_code := pyRunLoopBody(func() {
					if pyTruthy(pyCompareOp("<", pyCall(pyAttr(pyBinOp("-", v_end, pyCall(pyAttr(pyLoadGlobal(asl_evaluator_datetime, "datetime"), "timedelta"), nil, pyKwargs("days", pyLoadLocal(v_offset, "offset")))), "weekday"), nil, nil), pyInt(5))) {
						v_count = pyAugAssign("+", pyLoadLocal(v_count, "count"), pyInt(1))
					}
				})
				if t88_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_count, "count")})
		})
	}}, "_require_candidates": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t89_bound := pyBind("_require_candidates", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t89_bound
		v_value := t89_bound[0]
		v_line := t89_bound[1]
		v_name := t89_bound[2]
		var v_candidates any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		_ = v_candidates
		_ = v_line
		_ = v_name
		_ = v_part
		_ = v_parts
		_ = v_value
		return pyRunFunc(func() {
			v_parts = pyCall(pyAttr(pyLoadGlobal(asl_evaluator_Evaluator, "Evaluator"), "_require_list"), []any{v_value, v_line, v_name}, nil)
			v_candidates = &pyList{items: []any{}}
			t90_iter := pyIterate(pyLoadLocal(v_parts, "parts"))
			for {
				t92_item, t93_ok := t90_iter.next()
				if !t93_ok {
					break
				}
				v_part = t92_item
				t94_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_part, "part"), pyBuiltin("str")}, nil))), func() any { return (!pyTruthy(pyLoadLocal(v_part, "part"))) })) {
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の候補は空でない文字列のリストで書いてください")}, nil))
					}
					if pyTruthy((!pyContains(pyLoadLocal(v_candidates, "candidates"), pyLoadLocal(v_part, "part")))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_candidates, "candidates"), "append"), []any{pyLoadLocal(v_part, "part")}, nil)
					}
				})
				if t94_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_candidates, "candidates")})
		})
	}}, "_require_number": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t95_bound := pyBind("_require_number", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t95_bound
		v_value := t95_bound[0]
		v_line := t95_bound[1]
		v_name := t95_bound[2]
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは数値だけです")}, nil))
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_require_integer": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t96_bound := pyBind("_require_integer", []string{"value", "line", "name", "label"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t96_bound
		v_value := t96_bound[0]
		v_line := t96_bound[1]
		v_name := t96_bound[2]
		v_label := t96_bound[3]
		_ = v_label
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_label, 0, ""), "は数値で書いてください")}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_value, "is_integer"), nil, nil))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(v_label, 0, ""), "は整数で書いてください")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("int"), []any{v_value}, nil)})
		})
	}}, "_slice_position": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t97_bound := pyBind("_slice_position", []string{"value", "line", "label"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t97_bound
		v_value := t97_bound[0]
		v_line := t97_bound[1]
		v_label := t97_bound[2]
		var v_position any = pyUnbound
		_ = v_label
		_ = v_line
		_ = v_position
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_value}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice の", pyFStrValue(v_label, 0, ""), "は数値で書いてください")}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("float")}, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_value, "is_integer"), nil, nil))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice の", pyFStrValue(v_label, 0, ""), "は整数で書いてください")}, nil))
			}
			v_position = pyCall(pyBuiltin("int"), []any{v_value}, nil)
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": slice の", pyFStrValue(v_label, 0, ""), "は 0 以上で書いてください")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_position, "position")})
		})
	}}, "_require_list": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t98_bound := pyBind("_require_list", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t98_bound
		v_value := t98_bound[0]
		v_line := t98_bound[1]
		v_name := t98_bound[2]
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのはリストだけです")}, nil))
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_require_dict": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t99_bound := pyBind("_require_dict", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t99_bound
		v_value := t99_bound[0]
		v_line := t99_bound[1]
		v_name := t99_bound[2]
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは辞書だけです")}, nil))
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_require_key": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t100_bound := pyBind("_require_key", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t100_bound
		v_value := t100_bound[0]
		v_line := t100_bound[1]
		v_name := t100_bound[2]
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のキーは文字列で書いてください")}, nil))
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_require_string": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t101_bound := pyBind("_require_string", []string{"value", "line", "name"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t101_bound
		v_value := t101_bound[0]
		v_line := t101_bound[1]
		v_name := t101_bound[2]
		_ = v_line
		_ = v_name
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " に渡せるのは文字列だけです")}, nil))
			}
			panic(pyReturnSignal{value: v_value})
		})
	}}, "_checked_index": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t102_bound := pyBind("_checked_index", []string{"target", "index_expr", "env", "line"}, []any{}, []string{"for_assign"}, []any{false}, args, kwargs)
		_ = t102_bound
		v_target := t102_bound[0]
		v_index_expr := t102_bound[1]
		v_env := t102_bound[2]
		v_line := t102_bound[3]
		v_for_assign := t102_bound[4]
		var v_index any = pyUnbound
		var v_noun any = pyUnbound
		var v_position any = pyUnbound
		var v_shown any = pyUnbound
		var v_unit any = pyUnbound
		_ = v_env
		_ = v_for_assign
		_ = v_index
		_ = v_index_expr
		_ = v_line
		_ = v_noun
		_ = v_position
		_ = v_self
		_ = v_shown
		_ = v_target
		_ = v_unit
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_target, &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("str"), pyBuiltin("dict")}}}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 添字で取り出せるのはリストか文字列か辞書だけです")}, nil))
			}
			v_index = pyCall(pyAttr(v_self, "_value"), []any{v_index_expr, v_env}, nil)
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_target, pyBuiltin("dict")}, nil)) {
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_index, "index"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 辞書のキーは文字列で書いてください")}, nil))
				}
				if pyTruthy(pyAnd((!pyTruthy(v_for_assign)), func() any { return (!pyContains(v_target, pyLoadLocal(v_index, "index"))) })) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": キー '", pyFStrValue(pyLoadLocal(v_index, "index"), 0, ""), "' は辞書にありません", pyFStrValue(pyCall(pyLoadGlobal(asl_evaluator__suggestion, "_suggestion"), []any{pyLoadLocal(v_index, "index"), v_target}, nil), 0, ""))}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_index, "index")})
			}
			if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{pyLoadLocal(v_index, "index")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 添字は数値で書いてください")}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_index, "index"), pyBuiltin("float")}, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_index, "index"), "is_integer"), nil, nil))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 添字は整数で書いてください")}, nil))
			}
			v_position = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_index, "index")}, nil)
			if pyTruthy(pyOr(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyInt(0)), func() any {
				return pyCompareOp(">=", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{v_target}, nil))
			})) {
				v_unit = pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_target, pyBuiltin("str")}, nil)), func() any { return "文字" }, func() any { return "個" })
				v_noun = pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_target, pyBuiltin("str")}, nil)), func() any { return "文字" }, func() any { return "要素" })
				v_shown = pyCond(pyTruthy(pyCompareOp("<=", pyCall(pyAttr(pyLoadLocal(v_position, "position"), "bit_length"), nil, nil), pyInt(200))), func() any { return pyLoadLocal(v_position, "position") }, func() any { return "大きすぎる数" })
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 添字 ", pyFStrValue(pyLoadLocal(v_shown, "shown"), 0, ""), " は範囲外です（", pyFStrValue(pyLoadLocal(v_noun, "noun"), 0, ""), "は ", pyFStrValue(pyCall(pyBuiltin("len"), []any{v_target}, nil), 0, ""), " ", pyFStrValue(pyLoadLocal(v_unit, "unit"), 0, ""), "です）")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_position, "position")})
		})
	}}, "_execute_if": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t103_bound := pyBind("_execute_if", []string{"statement", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t103_bound
		v_statement := t103_bound[0]
		v_env := t103_bound[1]
		var v_condition any = pyUnbound
		_ = v_condition
		_ = v_env
		_ = v_self
		_ = v_statement
		return pyRunFunc(func() {
			v_condition = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "condition"), v_env}, nil)
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_condition, "condition"), pyBuiltin("bool")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_statement, "line"), 0, ""), ": if の条件は true か false で書いてください")}, nil))
			}
			if pyTruthy(pyLoadLocal(v_condition, "condition")) {
				_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(v_statement, "then_branch"), v_env}, nil)
			} else {
				if pyTruthy((!pyIs(pyAttr(v_statement, "else_branch"), nil))) {
					_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(v_statement, "else_branch"), v_env}, nil)
				}
			}
		})
	}}, "_execute_repeat": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t104_bound := pyBind("_execute_repeat", []string{"statement", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t104_bound
		v_statement := t104_bound[0]
		v_env := t104_bound[1]
		var v__ any = pyUnbound
		var v_count any = pyUnbound
		var v_line any = pyUnbound
		_ = v__
		_ = v_count
		_ = v_env
		_ = v_line
		_ = v_self
		_ = v_statement
		return pyRunFunc(func() {
			v_line = pyAttr(v_statement, "line")
			v_count = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "count"), v_env}, nil)
			if pyTruthy((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{pyLoadLocal(v_count, "count")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": repeat の回数は数値で書いてください")}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_count, "count"), pyBuiltin("float")}, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_count, "count"), "is_integer"), nil, nil))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": repeat の回数は整数で書いてください")}, nil))
			}
			if pyTruthy(pyCompareOp("<", pyLoadLocal(v_count, "count"), pyInt(0))) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": repeat の回数は 0 以上で書いてください")}, nil))
			}
			t105_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_count, "count")}, nil)}, nil))
			for {
				t107_item, t108_ok := t105_iter.next()
				if !t108_ok {
					break
				}
				v__ = t107_item
				t109_code := pyRunLoopBody(func() {
					func() {
						defer func() {
							t111_exc := recover()
							if t111_exc == nil {
								return
							}
							if pyExcMatches(t111_exc, pyLoadGlobal(asl_evaluator__ContinueSignal, "_ContinueSignal")) {
								pyCurrentExc = append(pyCurrentExc, t111_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								panic(pyContinueSignal{})
							}
							if pyExcMatches(t111_exc, pyLoadGlobal(asl_evaluator__BreakSignal, "_BreakSignal")) {
								pyCurrentExc = append(pyCurrentExc, t111_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								panic(pyBreakSignal{})
							}
							panic(t111_exc)
						}()
						_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(v_statement, "body"), v_env}, nil)
					}()
				})
				if t109_code == 1 {
					break
				}
			}
		})
	}}, "_execute_while": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t112_bound := pyBind("_execute_while", []string{"statement", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t112_bound
		v_statement := t112_bound[0]
		v_env := t112_bound[1]
		var v_condition any = pyUnbound
		var v_iterations any = pyUnbound
		var v_line any = pyUnbound
		_ = v_condition
		_ = v_env
		_ = v_iterations
		_ = v_line
		_ = v_self
		_ = v_statement
		return pyRunFunc(func() {
			v_line = pyAttr(v_statement, "line")
			v_iterations = pyInt(0)
			for pyTruthy(true) {
				t114_code := pyRunLoopBody(func() {
					v_condition = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_statement, "condition"), v_env}, nil)
					if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_condition, "condition"), pyBuiltin("bool")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": while の条件は true か false で書いてください")}, nil))
					}
					if pyTruthy((!pyTruthy(pyLoadLocal(v_condition, "condition")))) {
						panic(pyReturnSignal{value: nil})
					}
					v_iterations = pyAugAssign("+", pyLoadLocal(v_iterations, "iterations"), pyInt(1))
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_iterations, "iterations"), pyLoadGlobal(asl_evaluator__WHILE_LIMIT, "_WHILE_LIMIT"))) {
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyLoadLocal(v_line, "line"), 0, ""), ": while の繰り返しが ", pyFStrValue(pyLoadGlobal(asl_evaluator__WHILE_LIMIT, "_WHILE_LIMIT"), 0, ""), " 回を超えました（条件が変わらず、終わらなくなっていないか確かめてください）")}, nil))
					}
					func() {
						defer func() {
							t116_exc := recover()
							if t116_exc == nil {
								return
							}
							if pyExcMatches(t116_exc, pyLoadGlobal(asl_evaluator__ContinueSignal, "_ContinueSignal")) {
								pyCurrentExc = append(pyCurrentExc, t116_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								panic(pyContinueSignal{})
							}
							if pyExcMatches(t116_exc, pyLoadGlobal(asl_evaluator__BreakSignal, "_BreakSignal")) {
								pyCurrentExc = append(pyCurrentExc, t116_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								panic(pyReturnSignal{value: nil})
							}
							panic(t116_exc)
						}()
						_ = pyCall(pyAttr(v_self, "_execute_all"), []any{pyAttr(v_statement, "body"), v_env}, nil)
					}()
				})
				if t114_code == 1 {
					break
				}
			}
		})
	}}, "_value": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t117_bound := pyBind("_value", []string{"expression", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t117_bound
		v_expression := t117_bound[0]
		v_env := t117_bound[1]
		var v_binary any = pyUnbound
		var v_index any = pyUnbound
		var v_key any = pyUnbound
		var v_key_expr any = pyUnbound
		var v_node any = pyUnbound
		var v_result any = pyUnbound
		var v_right any = pyUnbound
		var v_spine any = pyUnbound
		var v_target any = pyUnbound
		var v_value any = pyUnbound
		var v_value_expr any = pyUnbound
		_ = v_binary
		_ = v_env
		_ = v_expression
		_ = v_index
		_ = v_key
		_ = v_key_expr
		_ = v_node
		_ = v_result
		_ = v_right
		_ = v_self
		_ = v_spine
		_ = v_target
		_ = v_value
		_ = v_value_expr
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_StringLiteral, "StringLiteral")}, nil)) {
				panic(pyReturnSignal{value: pyAttr(v_expression, "value")})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_NumberLiteral, "NumberLiteral")}, nil)) {
				panic(pyReturnSignal{value: pyAttr(v_expression, "value")})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_BoolLiteral, "BoolLiteral")}, nil)) {
				panic(pyReturnSignal{value: pyAttr(v_expression, "value")})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_Identifier, "Identifier")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_env, "lookup"), []any{pyAttr(v_expression, "name"), pyAttr(v_expression, "line")}, nil)})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_ListLiteral, "ListLiteral")}, nil)) {
				panic(pyReturnSignal{value: func() any {
					var v_element any = pyUnbound
					_ = v_element
					var items []any
					t118_iter := pyIterate(pyAttr(v_expression, "elements"))
					for {
						t119_item, t120_ok := t118_iter.next()
						if !t120_ok {
							break
						}
						v_element = t119_item
						items = append(items, pyCall(pyAttr(v_self, "_value"), []any{pyLoadLocal(v_element, "element"), v_env}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_DictLiteral, "DictLiteral")}, nil)) {
				v_result = pyDictLiteral()
				t121_iter := pyIterate(pyAttr(v_expression, "entries"))
				for {
					t123_item, t124_ok := t121_iter.next()
					if !t124_ok {
						break
					}
					t125_unpack := pyUnpack(t123_item, 2)
					v_key_expr = t125_unpack[0]
					v_value_expr = t125_unpack[1]
					t126_code := pyRunLoopBody(func() {
						v_key = pyCall(pyAttr(v_self, "_value"), []any{pyLoadLocal(v_key_expr, "key_expr"), v_env}, nil)
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_key, "key"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_expression, "line"), 0, ""), ": 辞書のキーは文字列で書いてください")}, nil))
						}
						pySetItem(pyLoadLocal(v_result, "result"), pyLoadLocal(v_key, "key"), pyCall(pyAttr(v_self, "_value"), []any{pyLoadLocal(v_value_expr, "value_expr"), v_env}, nil))
					})
					if t126_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_IndexExpr, "IndexExpr")}, nil)) {
				v_target = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_expression, "target"), v_env}, nil)
				v_index = pyCall(pyAttr(v_self, "_checked_index"), []any{pyLoadLocal(v_target, "target"), pyAttr(v_expression, "index"), v_env, pyAttr(v_expression, "line")}, nil)
				pyAssert(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_target, "target"), &pyTuple{items: []any{pyBuiltin("list"), pyBuiltin("str"), pyBuiltin("dict")}}}, nil)), nil)
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_target, "target"), pyLoadLocal(v_index, "index"))})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_AskExpr, "AskExpr")}, nil)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_ask"), []any{v_expression, v_env}, nil)})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_CallExpr, "CallExpr")}, nil)) {
				v_value = pyCall(pyAttr(v_self, "_call"), []any{v_expression, v_env}, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_value, "value"), pyLoadGlobal(asl_evaluator__NO_VALUE, "_NO_VALUE"))) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_expression, "line"), 0, ""), ": レシピ '", pyFStrValue(pyAttr(v_expression, "name"), 0, ""), "' は値を返しません（serve がありません）")}, nil))
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_expression, pyLoadGlobal(asl_evaluator_BinaryExpr, "BinaryExpr")}, nil)) {
				v_spine = &pyList{items: []any{}}
				v_node = v_expression
				for pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_node, "node"), pyLoadGlobal(asl_evaluator_BinaryExpr, "BinaryExpr")}, nil)) {
					t128_code := pyRunLoopBody(func() {
						_ = pyCall(pyAttr(pyLoadLocal(v_spine, "spine"), "append"), []any{pyLoadLocal(v_node, "node")}, nil)
						v_node = pyAttr(pyLoadLocal(v_node, "node"), "left")
					})
					if t128_code == 1 {
						break
					}
				}
				v_result = pyCall(pyAttr(v_self, "_value"), []any{pyLoadLocal(v_node, "node"), v_env}, nil)
				t129_iter := pyIterate(pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_spine, "spine")}, nil))
				for {
					t131_item, t132_ok := t129_iter.next()
					if !t132_ok {
						break
					}
					v_binary = t131_item
					t133_code := pyRunLoopBody(func() {
						v_right = pyCall(pyAttr(v_self, "_value"), []any{pyAttr(pyLoadLocal(v_binary, "binary"), "right"), v_env}, nil)
						v_result = pyCall(pyAttr(v_self, "_binary_values"), []any{pyLoadLocal(v_result, "result"), pyLoadLocal(v_right, "right"), pyAttr(pyLoadLocal(v_binary, "binary"), "operator"), pyAttr(pyLoadLocal(v_binary, "binary"), "line")}, nil)
					})
					if t133_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
			}
			pyRaise(pyCall(pyBuiltin("RuntimeError"), []any{"unknown AST node"}, nil))
		})
	}}, "_ask": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t134_bound := pyBind("_ask", []string{"expression", "env"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t134_bound
		v_expression := t134_bound[0]
		v_env := t134_bound[1]
		var v_answer any = pyUnbound
		var v_prompt any = pyUnbound
		_ = v_answer
		_ = v_env
		_ = v_expression
		_ = v_prompt
		_ = v_self
		return pyRunFunc(func() {
			v_prompt = pyCall(pyAttr(v_self, "_display"), []any{pyCall(pyAttr(v_self, "_value"), []any{pyAttr(v_expression, "prompt"), v_env}, nil)}, nil)
			func() {
				defer func() {
					t136_exc := recover()
					if t136_exc == nil {
						return
					}
					if pyExcMatches(t136_exc, pyBuiltin("EOFError")) {
						pyCurrentExc = append(pyCurrentExc, t136_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_InputEndedError, "InputEndedError"), []any{pyFStr("line ", pyFStrValue(pyAttr(v_expression, "line"), 0, ""), ": 入力が終わりました（ask に答える入力がありません）")}, nil))
						return
					}
					panic(t136_exc)
				}()
				v_answer = pyCall(pyAttr(v_self, "_input"), []any{pyLoadLocal(v_prompt, "prompt")}, nil)
			}()
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_answer, "answer"), pyBuiltin("str")}, nil)), func() any { return pyLoadLocal(v_answer, "answer") }, func() any { return pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_answer, "answer")}, nil) })})
		})
	}}, "_binary_values": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t137_bound := pyBind("_binary_values", []string{"left", "right", "operator", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t137_bound
		v_left := t137_bound[0]
		v_right := t137_bound[1]
		v_operator := t137_bound[2]
		v_line := t137_bound[3]
		var v_equal any = pyUnbound
		_ = v_equal
		_ = v_left
		_ = v_line
		_ = v_operator
		_ = v_right
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_operator, "+")) {
				if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("str")}, nil), func() any { return pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("str")}, nil) })) {
					panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyAttr(v_self, "_display"), []any{v_left}, nil), pyCall(pyAttr(v_self, "_display"), []any{v_right}, nil))})
				}
				if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("list")}, nil), func() any { return pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("list")}, nil) })) {
					panic(pyReturnSignal{value: &pyList{items: pyArgList(pyStarArg(v_left), pyStarArg(v_right))}})
				}
				if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("dict")}, nil), func() any { return pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("dict")}, nil) })) {
					panic(pyReturnSignal{value: pyDictLiteral(nil, v_left, nil, v_right)})
				}
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("dict")}, nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 辞書に足せるのは辞書か文字列だけです")}, nil))
				}
				if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("list")}, nil), func() any { return pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("list")}, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": リストに足せるのはリストか文字列だけです")}, nil))
				}
				if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("dict")}, nil)) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 辞書に足せるのは辞書か文字列だけです")}, nil))
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_arithmetic"), []any{v_left, v_right, v_operator, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"==", "!="}}, v_operator)) {
				v_equal = pyCall(pyAttr(v_self, "_equal"), []any{v_left, v_right, pyCall(pyBuiltin("set"), nil, nil)}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_operator, "==")), func() any { return pyLoadLocal(v_equal, "equal") }, func() any { return (!pyTruthy(pyLoadLocal(v_equal, "equal"))) })})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"<", "<=", ">", ">="}}, v_operator)) {
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_left}, nil))), func() any {
					return (!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_right}, nil)))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 比べられるのは数値だけです")}, nil))
				}
				if pyTruthy(pyEq(v_operator, "<")) {
					panic(pyReturnSignal{value: pyCompareOp("<", v_left, v_right)})
				}
				if pyTruthy(pyEq(v_operator, "<=")) {
					panic(pyReturnSignal{value: pyCompareOp("<=", v_left, v_right)})
				}
				if pyTruthy(pyEq(v_operator, ">")) {
					panic(pyReturnSignal{value: pyCompareOp(">", v_left, v_right)})
				}
				panic(pyReturnSignal{value: pyCompareOp(">=", v_left, v_right)})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_arithmetic"), []any{v_left, v_right, v_operator, v_line}, nil)})
		})
	}}, "_arithmetic": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t138_bound := pyBind("_arithmetic", []string{"left", "right", "operator", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t138_bound
		v_left := t138_bound[0]
		v_right := t138_bound[1]
		v_operator := t138_bound[2]
		v_line := t138_bound[3]
		_ = v_left
		_ = v_line
		_ = v_operator
		_ = v_right
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyOr((!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_left}, nil))), func() any {
				return (!pyTruthy(pyCall(pyLoadGlobal(asl_evaluator__is_number, "_is_number"), []any{v_right}, nil)))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算できるのは数値だけです")}, nil))
			}
			func() {
				defer func() {
					t140_exc := recover()
					if t140_exc == nil {
						return
					}
					if pyExcMatches(t140_exc, pyBuiltin("OverflowError")) {
						pyCurrentExc = append(pyCurrentExc, t140_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 計算結果が大きすぎます")}, nil))
						return
					}
					panic(t140_exc)
				}()
				if pyTruthy(pyEq(v_operator, "+")) {
					panic(pyReturnSignal{value: pyBinOp("+", v_left, v_right)})
				}
				if pyTruthy(pyEq(v_operator, "-")) {
					panic(pyReturnSignal{value: pyBinOp("-", v_left, v_right)})
				}
				if pyTruthy(pyEq(v_operator, "*")) {
					panic(pyReturnSignal{value: pyBinOp("*", v_left, v_right)})
				}
				if pyTruthy(pyEq(v_operator, "/")) {
					if pyTruthy(pyEq(v_right, pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 0 で割ることはできません")}, nil))
					}
					panic(pyReturnSignal{value: pyBinOp("/", v_left, v_right)})
				}
				if pyTruthy(pyEq(v_operator, "%")) {
					if pyTruthy(pyEq(v_right, pyInt(0))) {
						pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 0 で割った余りは求められません")}, nil))
					}
					panic(pyReturnSignal{value: pyBinOp("%", v_left, v_right)})
				}
			}()
			pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 知らない演算子 '", pyFStrValue(v_operator, 0, ""), "' です")}, nil))
		})
	}}, "_equal": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t141_bound := pyBind("_equal", []string{"left", "right", "seen"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t141_bound
		v_left := t141_bound[0]
		v_right := t141_bound[1]
		v_seen := t141_bound[2]
		var v_pair any = pyUnbound
		_ = v_cls
		_ = v_left
		_ = v_pair
		_ = v_right
		_ = v_seen
		return pyRunFunc(func() {
			if pyTruthy((!pyEq(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("bool")}, nil), pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("bool")}, nil)))) {
				panic(pyReturnSignal{value: false})
			}
			if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("dict")}, nil), func() any { return pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("dict")}, nil) })) {
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("dict")}, nil))), func() any {
					return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("dict")}, nil)))
				})) {
					panic(pyReturnSignal{value: false})
				}
				v_pair = &pyTuple{items: []any{pyCall(pyBuiltin("id"), []any{v_left}, nil), pyCall(pyBuiltin("id"), []any{v_right}, nil)}}
				if pyTruthy(pyContains(v_seen, pyLoadLocal(v_pair, "pair"))) {
					panic(pyReturnSignal{value: true})
				}
				_ = pyCall(pyAttr(v_seen, "add"), []any{pyLoadLocal(v_pair, "pair")}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyCall(pyAttr(v_left, "keys"), nil, nil), pyCall(pyAttr(v_right, "keys"), nil, nil)), func() any {
					return pyCall(pyBuiltin("all"), []any{func() any {
						var v_key any = pyUnbound
						_ = v_key
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(v_left)
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t142_item, t143_ok := it0.next()
									if !t143_ok {
										it0 = nil
										return nil, false
									}
									v_key = t142_item
									return pyCall(pyAttr(v_cls, "_equal"), []any{pySubscript(v_left, pyLoadLocal(v_key, "key")), pySubscript(v_right, pyLoadLocal(v_key, "key")), v_seen}, nil), true
								}
							}
							return nil, false
						}
						return &pyIter{next: func() (any, bool) {
							if done {
								return nil, false
							}
							value, ok := pull(0)
							if !ok {
								done = true
							}
							return value, ok
						}}
					}()}, nil)
				})})
			}
			if pyTruthy(pyOr(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("list")}, nil), func() any { return pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("list")}, nil) })) {
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_left, pyBuiltin("list")}, nil))), func() any {
					return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_right, pyBuiltin("list")}, nil)))
				})) {
					panic(pyReturnSignal{value: false})
				}
				v_pair = &pyTuple{items: []any{pyCall(pyBuiltin("id"), []any{v_left}, nil), pyCall(pyBuiltin("id"), []any{v_right}, nil)}}
				if pyTruthy(pyContains(v_seen, pyLoadLocal(v_pair, "pair"))) {
					panic(pyReturnSignal{value: true})
				}
				_ = pyCall(pyAttr(v_seen, "add"), []any{pyLoadLocal(v_pair, "pair")}, nil)
				panic(pyReturnSignal{value: pyAnd(pyEq(pyCall(pyBuiltin("len"), []any{v_left}, nil), pyCall(pyBuiltin("len"), []any{v_right}, nil)), func() any {
					return pyCall(pyBuiltin("all"), []any{func() any {
						var v_item_left any = pyUnbound
						_ = v_item_left
						var v_item_right any = pyUnbound
						_ = v_item_right
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("zip"), []any{v_left, v_right}, pyKwargs("strict", true)))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t144_item, t145_ok := it0.next()
									if !t145_ok {
										it0 = nil
										return nil, false
									}
									t146_unpack := pyUnpack(t144_item, 2)
									v_item_left = t146_unpack[0]
									v_item_right = t146_unpack[1]
									return pyCall(pyAttr(v_cls, "_equal"), []any{pyLoadLocal(v_item_left, "item_left"), pyLoadLocal(v_item_right, "item_right"), v_seen}, nil), true
								}
							}
							return nil, false
						}
						return &pyIter{next: func() (any, bool) {
							if done {
								return nil, false
							}
							value, ok := pull(0)
							if !ok {
								done = true
							}
							return value, ok
						}}
					}()}, nil)
				})})
			}
			panic(pyReturnSignal{value: pyEq(v_left, v_right)})
		})
	}}, "_display": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t147_bound := pyBind("_display", []string{"value"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t147_bound
		v_value := t147_bound[0]
		_ = v_cls
		_ = v_value
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr(v_cls, "_display_inner"), []any{v_value, pyCall(pyBuiltin("set"), nil, nil)}, nil)})
		})
	}}, "_display_inner": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t148_bound := pyBind("_display_inner", []string{"value", "seen"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t148_bound
		v_value := t148_bound[0]
		v_seen := t148_bound[1]
		var v_items any = pyUnbound
		_ = v_cls
		_ = v_items
		_ = v_seen
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("bool")}, nil)) {
				panic(pyReturnSignal{value: pyCond(pyTruthy(v_value), func() any { return "true" }, func() any { return "false" })})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("dict")}, nil)) {
				if pyTruthy(pyContains(v_seen, pyCall(pyBuiltin("id"), []any{v_value}, nil))) {
					panic(pyReturnSignal{value: "{...}"})
				}
				_ = pyCall(pyAttr(v_seen, "add"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
				func() {
					defer func() {
						_ = pyCall(pyAttr(v_seen, "discard"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
					}()
					v_items = pyCall(pyAttr(", ", "join"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var v_key any = pyUnbound
						_ = v_key
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyAttr(v_value, "items"), nil, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t150_item, t151_ok := it0.next()
									if !t151_ok {
										it0 = nil
										return nil, false
									}
									t152_unpack := pyUnpack(t150_item, 2)
									v_key = t152_unpack[0]
									v_item = t152_unpack[1]
									return pyFStr("\"", pyFStrValue(pyLoadLocal(v_key, "key"), 0, ""), "\": ", pyFStrValue(pyCall(pyAttr(v_cls, "_display_element"), []any{pyLoadLocal(v_item, "item"), v_seen}, nil), 0, "")), true
								}
							}
							return nil, false
						}
						return &pyIter{next: func() (any, bool) {
							if done {
								return nil, false
							}
							value, ok := pull(0)
							if !ok {
								done = true
							}
							return value, ok
						}}
					}()}, nil)
				}()
				panic(pyReturnSignal{value: pyFStr("{", pyFStrValue(pyLoadLocal(v_items, "items"), 0, ""), "}")})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("list")}, nil)) {
				if pyTruthy(pyContains(v_seen, pyCall(pyBuiltin("id"), []any{v_value}, nil))) {
					panic(pyReturnSignal{value: "[...]"})
				}
				_ = pyCall(pyAttr(v_seen, "add"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
				func() {
					defer func() {
						_ = pyCall(pyAttr(v_seen, "discard"), []any{pyCall(pyBuiltin("id"), []any{v_value}, nil)}, nil)
					}()
					v_items = pyCall(pyAttr(", ", "join"), []any{func() any {
						var v_item any = pyUnbound
						_ = v_item
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(v_value)
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t154_item, t155_ok := it0.next()
									if !t155_ok {
										it0 = nil
										return nil, false
									}
									v_item = t154_item
									return pyCall(pyAttr(v_cls, "_display_element"), []any{pyLoadLocal(v_item, "item"), v_seen}, nil), true
								}
							}
							return nil, false
						}
						return &pyIter{next: func() (any, bool) {
							if done {
								return nil, false
							}
							value, ok := pull(0)
							if !ok {
								done = true
							}
							return value, ok
						}}
					}()}, nil)
				}()
				panic(pyReturnSignal{value: pyFStr("[", pyFStrValue(pyLoadLocal(v_items, "items"), 0, ""), "]")})
			}
			if pyTruthy(pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("int")}, nil), func() any { return pyCompareOp(">", pyCall(pyAttr(v_value, "bit_length"), nil, nil), pyInt(14000)) })) {
				pyRaise(pyCall(pyLoadGlobal(asl_evaluator_AslRuntimeError, "AslRuntimeError"), []any{"桁数が大きすぎて表示できません（4300 桁を超える整数です）"}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{v_value}, nil)})
		})
	}}, "_display_element": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t156_bound := pyBind("_display_element", []string{"value", "seen"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t156_bound
		v_value := t156_bound[0]
		v_seen := t156_bound[1]
		_ = v_cls
		_ = v_seen
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("str")}, nil)) {
				panic(pyReturnSignal{value: pyFStr("\"", pyFStrValue(v_value, 0, ""), "\"")})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_cls, "_display_inner"), []any{v_value, v_seen}, nil)})
		})
	}}}, t1_classVars)
	asl_evaluator_Evaluator = t157_class
}
