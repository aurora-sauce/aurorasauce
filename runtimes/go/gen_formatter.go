// 📌 生成コード: src/asl/formatter.py から gen.py で変換（手編集しない）
package main

var asl_formatter__strip_strings_and_comment any = pyUnbound
var asl_formatter_format_source any = pyUnbound

func aslInit_formatter() {
	__name__ := "asl.formatter"
	_ = __name__
	asl_formatter_format_source = &pyFunc{name: "format_source", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t1_bound := pyBind("format_source", []string{"source"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t1_bound
		v_source := t1_bound[0]
		var v_code any = pyUnbound
		var v_depth any = pyUnbound
		var v_level any = pyUnbound
		var v_lines any = pyUnbound
		var v_raw any = pyUnbound
		var v_text any = pyUnbound
		_ = v_code
		_ = v_depth
		_ = v_level
		_ = v_lines
		_ = v_raw
		_ = v_source
		_ = v_text
		return pyRunFunc(func() {
			v_lines = &pyList{items: []any{}}
			v_depth = pyInt(0)
			t2_iter := pyIterate(pyCall(pyAttr(v_source, "splitlines"), nil, nil))
			for {
				t4_item, t5_ok := t2_iter.next()
				if !t5_ok {
					break
				}
				v_raw = t4_item
				t6_code := pyRunLoopBody(func() {
					v_text = pyCall(pyAttr(pyLoadLocal(v_raw, "raw"), "strip"), nil, nil)
					if pyTruthy((!pyTruthy(pyLoadLocal(v_text, "text")))) {
						if pyTruthy(pyAnd(pyLoadLocal(v_lines, "lines"), func() any { return (!pyEq(pySubscript(pyLoadLocal(v_lines, "lines"), pyUnary("-", pyInt(1))), "")) })) {
							_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{""}, nil)
						}
						panic(pyContinueSignal{})
					}
					v_level = pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "startswith"), []any{"}"}, nil)), func() any { return pyBinOp("-", pyLoadLocal(v_depth, "depth"), pyInt(1)) }, func() any { return pyLoadLocal(v_depth, "depth") })
					_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyBinOp("+", pyBinOp("*", "  ", pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_level, "level"), pyInt(0)}, nil)), pyLoadLocal(v_text, "text"))}, nil)
					v_code = pyCall(pyLoadGlobal(asl_formatter__strip_strings_and_comment, "_strip_strings_and_comment"), []any{pyLoadLocal(v_text, "text")}, nil)
					v_depth = pyCall(pyBuiltin("max"), []any{pyBinOp("-", pyBinOp("+", pyLoadLocal(v_depth, "depth"), pyCall(pyAttr(pyLoadLocal(v_code, "code"), "count"), []any{"{"}, nil)), pyCall(pyAttr(pyLoadLocal(v_code, "code"), "count"), []any{"}"}, nil)), pyInt(0)}, nil)
				})
				if t6_code == 1 {
					break
				}
			}
			for pyTruthy(pyAnd(pyLoadLocal(v_lines, "lines"), func() any { return pyEq(pySubscript(pyLoadLocal(v_lines, "lines"), pyUnary("-", pyInt(1))), "") })) {
				t8_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "pop"), nil, nil)
				})
				if t8_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyBinOp("+", pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_lines, "lines")}, nil), pyCond(pyTruthy(pyLoadLocal(v_lines, "lines")), func() any { return "\n" }, func() any { return "" }))})
		})
	}}
	asl_formatter__strip_strings_and_comment = &pyFunc{name: "_strip_strings_and_comment", fn: func(args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t9_bound := pyBind("_strip_strings_and_comment", []string{"text"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t9_bound
		v_text := t9_bound[0]
		var v_char any = pyUnbound
		var v_escaped any = pyUnbound
		var v_in_string any = pyUnbound
		var v_result any = pyUnbound
		_ = v_char
		_ = v_escaped
		_ = v_in_string
		_ = v_result
		_ = v_text
		return pyRunFunc(func() {
			v_result = &pyList{items: []any{}}
			v_in_string = false
			v_escaped = false
			t10_iter := pyIterate(v_text)
			for {
				t12_item, t13_ok := t10_iter.next()
				if !t13_ok {
					break
				}
				v_char = t12_item
				t14_code := pyRunLoopBody(func() {
					if pyTruthy(pyLoadLocal(v_in_string, "in_string")) {
						if pyTruthy(pyLoadLocal(v_escaped, "escaped")) {
							v_escaped = false
						} else {
							if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "\\")) {
								v_escaped = true
							} else {
								if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "\"")) {
									v_in_string = false
								}
							}
						}
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "\"")) {
						v_in_string = true
					} else {
						if pyTruthy(pyEq(pyLoadLocal(v_char, "char"), "#")) {
							panic(pyBreakSignal{})
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_result, "result"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
						}
					}
				})
				if t14_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_result, "result")}, nil)})
		})
	}}
}
