// 📌 生成コード: src/asl/_evaluator_common.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_common_AslRuntimeError any = pyUnbound
var asl__evaluator_common_Environment any = pyUnbound
var asl__evaluator_common_InputEndedError any = pyUnbound
var asl__evaluator_common_KEYWORDS any = pyUnbound
var asl__evaluator_common_Path any = pyUnbound
var asl__evaluator_common__BASE32_CROCKFORD_ALPHABET any = pyUnbound
var asl__evaluator_common__BASE36_ALPHABET any = pyUnbound
var asl__evaluator_common__BASE45_ALPHABET any = pyUnbound
var asl__evaluator_common__BASE58_ALPHABET any = pyUnbound
var asl__evaluator_common__BASE58_LIMIT any = pyUnbound
var asl__evaluator_common__BASE62_ALPHABET any = pyUnbound
var asl__evaluator_common__BASE91_ALPHABET any = pyUnbound
var asl__evaluator_common__BreakSignal any = pyUnbound
var asl__evaluator_common__ContinueSignal any = pyUnbound
var asl__evaluator_common__DATE_TEXT any = pyUnbound
var asl__evaluator_common__ENCODING_LIMIT any = pyUnbound
var asl__evaluator_common__FORMAT_PRECISION_LIMIT any = pyUnbound
var asl__evaluator_common__FORMAT_SPEC any = pyUnbound
var asl__evaluator_common__FORMAT_WIDTH_LIMIT any = pyUnbound
var asl__evaluator_common__LIST_RESULT_LIMIT any = pyUnbound
var asl__evaluator_common__MASK64 any = pyUnbound
var asl__evaluator_common__NO_VALUE any = pyUnbound
var asl__evaluator_common__NUMBER_TEXT any = pyUnbound
var asl__evaluator_common__PATTERN_LIMIT any = pyUnbound
var asl__evaluator_common__PATTERN_REPEAT_LIMIT any = pyUnbound
var asl__evaluator_common__PATTERN_RESULT_LIMIT any = pyUnbound
var asl__evaluator_common__PATTERN_TEXT_LIMIT any = pyUnbound
var asl__evaluator_common__ServeSignal any = pyUnbound
var asl__evaluator_common__TEXT_RESULT_LIMIT any = pyUnbound
var asl__evaluator_common__TIME_TEXT any = pyUnbound
var asl__evaluator_common__URL_SAFE any = pyUnbound
var asl__evaluator_common__WAIT_LIMIT any = pyUnbound
var asl__evaluator_common__WEEKDAY_NAMES any = pyUnbound
var asl__evaluator_common__WHILE_LIMIT any = pyUnbound
var asl__evaluator_common__XX_ALPHABET any = pyUnbound
var asl__evaluator_common__Z85_ALPHABET any = pyUnbound
var asl__evaluator_common__is_number any = pyUnbound
var asl__evaluator_common__path_suffix any = pyUnbound
var asl__evaluator_common__suggestion any = pyUnbound
var asl__evaluator_common_re any = pyUnbound

func aslInit__evaluator_common() {
	__name__ := "asl._evaluator_common"
	_ = __name__
	asl__evaluator_common_re = pyModuleOf("re")
	asl__evaluator_common_Path = pyAttr(pyModuleOf("pathlib"), "Path")
	asl__evaluator_common_KEYWORDS = pyLoadGlobal(asl_suggestions_KEYWORDS, "KEYWORDS")
	asl__evaluator_common__suggestion = pyLoadGlobal(asl_suggestions_suggestion, "suggestion")
	t1_classVars := map[string]any{}
	t2_class := pyMakeClass("AslRuntimeError", []any{pyBuiltin("RuntimeError")}, map[string]*pyMethod{}, t1_classVars)
	t1_classVars["source_attributed"] = false
	asl__evaluator_common_AslRuntimeError = t2_class
	t3_classVars := map[string]any{}
	t4_class := pyMakeClass("InputEndedError", []any{pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")}, map[string]*pyMethod{}, t3_classVars)
	asl__evaluator_common_InputEndedError = t4_class
	t5_classVars := map[string]any{}
	t15_class := pyMakeClass("Environment", []any{}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t6_bound := pyBind("__init__", []string{"parent"}, []any{nil}, []string{}, []any{}, args, kwargs)
		_ = t6_bound
		v_parent := t6_bound[0]
		_ = v_parent
		_ = v_self
		return pyRunFunc(func() {
			pySetAttr(v_self, "bindings", pyDictLiteral())
			pySetAttr(v_self, "parent", v_parent)
		})
	}}, "names": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t7_bound := pyBind("names", []string{}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t7_bound
		var v_names any = pyUnbound
		_ = v_names
		_ = v_self
		return pyRunFunc(func() {
			v_names = pyCall(pyBuiltin("list"), []any{pyAttr(v_self, "bindings")}, nil)
			if pyTruthy((!pyIs(pyAttr(v_self, "parent"), nil))) {
				_ = pyCall(pyAttr(pyLoadLocal(v_names, "names"), "extend"), []any{pyCall(pyAttr(pyAttr(v_self, "parent"), "names"), nil, nil)}, nil)
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_names, "names")})
		})
	}}, "check_define": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t8_bound := pyBind("check_define", []string{"name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t8_bound
		v_name := t8_bound[0]
		v_line := t8_bound[1]
		_ = v_line
		_ = v_name
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyContains(pyAttr(v_self, "bindings"), v_name)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 変数 '", pyFStrValue(v_name, 0, ""), "' はすでに定義されています")}, nil))
			}
		})
	}}, "define": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t9_bound := pyBind("define", []string{"name", "value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t9_bound
		v_name := t9_bound[0]
		v_value := t9_bound[1]
		v_line := t9_bound[2]
		_ = v_line
		_ = v_name
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(v_self, "check_define"), []any{v_name, v_line}, nil)
			pySetItem(pyAttr(v_self, "bindings"), v_name, v_value)
		})
	}}, "check_assign": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t10_bound := pyBind("check_assign", []string{"name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t10_bound
		v_name := t10_bound[0]
		v_line := t10_bound[1]
		_ = v_line
		_ = v_name
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyContains(pyAttr(v_self, "bindings"), v_name)) {
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyAnd((!pyIs(pyAttr(v_self, "parent"), nil)), func() any { return pyContains(pyAttr(pyAttr(v_self, "parent"), "bindings"), v_name) })) {
				panic(pyReturnSignal{value: nil})
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 変数 '", pyFStrValue(v_name, 0, ""), "' は定義されていません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_common__suggestion, "_suggestion"), []any{v_name, &pyList{items: pyArgList(pyStarArg(pyCall(pyAttr(v_self, "names"), nil, nil)), pyStarArg(pyLoadGlobal(asl__evaluator_common_KEYWORDS, "KEYWORDS")))}}, nil), 0, ""))}, nil))
		})
	}}, "assign": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t11_bound := pyBind("assign", []string{"name", "value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t11_bound
		v_name := t11_bound[0]
		v_value := t11_bound[1]
		v_line := t11_bound[2]
		_ = v_line
		_ = v_name
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyContains(pyAttr(v_self, "bindings"), v_name)) {
				pySetItem(pyAttr(v_self, "bindings"), v_name, v_value)
				panic(pyReturnSignal{value: nil})
			}
			if pyTruthy(pyAnd((!pyIs(pyAttr(v_self, "parent"), nil)), func() any { return pyContains(pyAttr(pyAttr(v_self, "parent"), "bindings"), v_name) })) {
				pySetItem(pyAttr(v_self, "bindings"), v_name, v_value)
				panic(pyReturnSignal{value: nil})
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 変数 '", pyFStrValue(v_name, 0, ""), "' は定義されていません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_common__suggestion, "_suggestion"), []any{v_name, &pyList{items: pyArgList(pyStarArg(pyCall(pyAttr(v_self, "names"), nil, nil)), pyStarArg(pyLoadGlobal(asl__evaluator_common_KEYWORDS, "KEYWORDS")))}}, nil), 0, ""))}, nil))
		})
	}}, "lookup": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t12_bound := pyBind("lookup", []string{"name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t12_bound
		v_name := t12_bound[0]
		v_line := t12_bound[1]
		var v_scope any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_scope
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyContains(pyAttr(v_self, "bindings"), v_name)) {
				panic(pyReturnSignal{value: pySubscript(pyAttr(v_self, "bindings"), v_name)})
			}
			v_scope = pyAttr(v_self, "parent")
			for pyTruthy((!pyIs(pyLoadLocal(v_scope, "scope"), nil))) {
				t14_code := pyRunLoopBody(func() {
					if pyTruthy(pyContains(pyAttr(pyLoadLocal(v_scope, "scope"), "bindings"), v_name)) {
						panic(pyReturnSignal{value: pySubscript(pyAttr(pyLoadLocal(v_scope, "scope"), "bindings"), v_name)})
					}
					v_scope = pyAttr(pyLoadLocal(v_scope, "scope"), "parent")
				})
				if t14_code == 1 {
					break
				}
			}
			pyRaise(pyCall(pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": 変数 '", pyFStrValue(v_name, 0, ""), "' は定義されていません", pyFStrValue(pyCall(pyLoadGlobal(asl__evaluator_common__suggestion, "_suggestion"), []any{v_name, &pyList{items: pyArgList(pyStarArg(pyCall(pyAttr(v_self, "names"), nil, nil)), pyStarArg(pyLoadGlobal(asl__evaluator_common_KEYWORDS, "KEYWORDS")))}}, nil), 0, ""))}, nil))
		})
	}}}, t5_classVars)
	asl__evaluator_common_Environment = t15_class
	t16_classVars := map[string]any{}
	t18_class := pyMakeClass("_BreakSignal", []any{pyBuiltin("Exception")}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t17_bound := pyBind("__init__", []string{"line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t17_bound
		v_line := t17_bound[0]
		_ = v_line
		_ = v_self
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(pySuperOf(pyLoadGlobal(asl__evaluator_common__BreakSignal, "_BreakSignal"), v_self), "__init__"), nil, nil)
			pySetAttr(v_self, "line", v_line)
		})
	}}}, t16_classVars)
	asl__evaluator_common__BreakSignal = t18_class
	t19_classVars := map[string]any{}
	t21_class := pyMakeClass("_ContinueSignal", []any{pyBuiltin("Exception")}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t20_bound := pyBind("__init__", []string{"line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t20_bound
		v_line := t20_bound[0]
		_ = v_line
		_ = v_self
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(pySuperOf(pyLoadGlobal(asl__evaluator_common__ContinueSignal, "_ContinueSignal"), v_self), "__init__"), nil, nil)
			pySetAttr(v_self, "line", v_line)
		})
	}}}, t19_classVars)
	asl__evaluator_common__ContinueSignal = t21_class
	t22_classVars := map[string]any{}
	t24_class := pyMakeClass("_ServeSignal", []any{pyBuiltin("Exception")}, map[string]*pyMethod{"__init__": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t23_bound := pyBind("__init__", []string{"value", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t23_bound
		v_value := t23_bound[0]
		v_line := t23_bound[1]
		_ = v_line
		_ = v_self
		_ = v_value
		return pyRunFunc(func() {
			_ = pyCall(pyAttr(pySuperOf(pyLoadGlobal(asl__evaluator_common__ServeSignal, "_ServeSignal"), v_self), "__init__"), nil, nil)
			pySetAttr(v_self, "value", v_value)
			pySetAttr(v_self, "line", v_line)
		})
	}}}, t22_classVars)
	asl__evaluator_common__ServeSignal = t24_class
	asl__evaluator_common__NO_VALUE = pyCall(pyBuiltin("object"), nil, nil)
	asl__evaluator_common__WHILE_LIMIT = pyInt(1000000)
	asl__evaluator_common__WAIT_LIMIT = pyInt(3600)
	asl__evaluator_common__WEEKDAY_NAMES = &pyTuple{items: []any{"月曜日", "火曜日", "水曜日", "木曜日", "金曜日", "土曜日", "日曜日"}}
	asl__evaluator_common__DATE_TEXT = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_common_re, "re"), "compile"), []any{"(\\d{4})-(\\d{2})-(\\d{2})(?:[ T](\\d{2}):(\\d{2}):(\\d{2}))?"}, nil)
	asl__evaluator_common__TIME_TEXT = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_common_re, "re"), "compile"), []any{"(\\d{2}):(\\d{2})(?::(\\d{2}))?"}, nil)
	asl__evaluator_common__MASK64 = pyBinOp("-", pyBinOp("<<", pyInt(1), pyInt(64)), pyInt(1))
	asl__evaluator_common__NUMBER_TEXT = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_common_re, "re"), "compile"), []any{"[+-]?(?:[0-9]+(?:\\.[0-9]*)?|\\.[0-9]+)"}, nil)
	asl__evaluator_common__FORMAT_SPEC = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_common_re, "re"), "compile"), []any{"(?:(.)?([<>^]))?([+\\- ])?(0)?([0-9]*)(,)?(?:\\.([0-9]+))?([fd%s])?", pyAttr(pyLoadGlobal(asl__evaluator_common_re, "re"), "DOTALL")}, nil)
	asl__evaluator_common__FORMAT_WIDTH_LIMIT = pyInt(1000)
	asl__evaluator_common__FORMAT_PRECISION_LIMIT = pyInt(100)
	asl__evaluator_common__TEXT_RESULT_LIMIT = pyInt(1000000)
	asl__evaluator_common__LIST_RESULT_LIMIT = pyInt(1000000)
	asl__evaluator_common__PATTERN_LIMIT = pyInt(500)
	asl__evaluator_common__PATTERN_TEXT_LIMIT = pyInt(100000)
	asl__evaluator_common__PATTERN_REPEAT_LIMIT = pyInt(1000)
	asl__evaluator_common__PATTERN_RESULT_LIMIT = pyInt(100000)
	asl__evaluator_common__ENCODING_LIMIT = pyLoadGlobal(asl__evaluator_common__TEXT_RESULT_LIMIT, "_TEXT_RESULT_LIMIT")
	asl__evaluator_common__BASE58_LIMIT = pyInt(4096)
	asl__evaluator_common__BASE58_ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
	asl__evaluator_common__Z85_ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#"
	asl__evaluator_common__BASE45_ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:"
	asl__evaluator_common__BASE62_ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
	asl__evaluator_common__BASE32_CROCKFORD_ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
	asl__evaluator_common__BASE36_ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyz"
	asl__evaluator_common__BASE91_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&()*+,./:;<=>?@[]^_`{|}~\""
	asl__evaluator_common__XX_ALPHABET = "+-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
	asl__evaluator_common__URL_SAFE = pyCall(pyBuiltin("frozenset"), []any{"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.~"}, nil)
	asl__evaluator_common__path_suffix = &pyFunc{name: "_path_suffix", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t25_bound := pyBind("_path_suffix", []string{"path"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t25_bound
		v_path := t25_bound[0]
		var v_suffix any = pyUnbound
		_ = v_path
		_ = v_suffix
		return pyRunFunc(func() {
			v_suffix = pyAttr(v_path, "suffix")
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_suffix, "suffix"), ".")), func() any { return "" }, func() any { return pyLoadLocal(v_suffix, "suffix") })})
		})
	}}
	asl__evaluator_common__is_number = &pyFunc{name: "_is_number", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t26_bound := pyBind("_is_number", []string{"value"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t26_bound
		v_value := t26_bound[0]
		_ = v_value
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyAnd(pyCall(pyBuiltin("isinstance"), []any{v_value, &pyTuple{items: []any{pyBuiltin("int"), pyBuiltin("float")}}}, nil), func() any {
				return (!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_value, pyBuiltin("bool")}, nil)))
			})})
		})
	}}
}
