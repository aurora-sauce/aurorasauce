// 📌 生成コード: src/asl/_evaluator_string.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_string__StringMixin any = pyUnbound
var asl__evaluator_string_unicodedata any = pyUnbound

func aslInit__evaluator_string() {
	__name__ := "asl._evaluator_string"
	_ = __name__
	asl__evaluator_string_unicodedata = pyModuleOf("unicodedata")
	t1_classVars := map[string]any{}
	t44_class := pyMakeClass("_StringMixin", []any{}, map[string]*pyMethod{"_case_words": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t2_bound := pyBind("_case_words", []string{"text"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_text := t2_bound[0]
		var v_category any = pyUnbound
		var v_char any = pyUnbound
		var v_current any = pyUnbound
		var v_following any = pyUnbound
		var v_index any = pyUnbound
		var v_previous any = pyUnbound
		var v_words any = pyUnbound
		_ = v_category
		_ = v_char
		_ = v_current
		_ = v_following
		_ = v_index
		_ = v_previous
		_ = v_text
		_ = v_words
		return pyRunFunc(func() {
			v_words = &pyList{items: []any{}}
			v_current = &pyList{items: []any{}}
			t3_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_text}, nil))
			for {
				t5_item, t6_ok := t3_iter.next()
				if !t6_ok {
					break
				}
				t7_unpack := pyUnpack(t5_item, 2)
				v_index = t7_unpack[0]
				v_char = t7_unpack[1]
				t8_code := pyRunLoopBody(func() {
					v_category = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_string_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_char, "char")}, nil)
					if pyTruthy((!pyTruthy(pyOr(pyCall(pyAttr(pyLoadLocal(v_category, "category"), "startswith"), []any{"L"}, nil), func() any { return pyEq(pyLoadLocal(v_category, "category"), "Nd") })))) {
						if pyTruthy(pyLoadLocal(v_current, "current")) {
							_ = pyCall(pyAttr(pyLoadLocal(v_words, "words"), "append"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_current, "current")}, nil)}, nil)
							v_current = &pyList{items: []any{}}
						}
						panic(pyContinueSignal{})
					}
					if pyTruthy(pyAnd(pyLoadLocal(v_current, "current"), func() any { return pyCall(pyAttr(pyLoadLocal(v_category, "category"), "startswith"), []any{"Lu"}, nil) })) {
						v_previous = pySubscript(pyLoadLocal(v_current, "current"), pyUnary("-", pyInt(1)))
						v_following = pySubscript(v_text, &pySlice{start: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(2)), step: nil})
						if pyTruthy(pyOr(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_string_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_previous, "previous")}, nil), "startswith"), []any{"Ll"}, nil), func() any {
							return pyOr(pyEq(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_string_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_previous, "previous")}, nil), "Nd"), func() any {
								return pyAnd(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_string_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_previous, "previous")}, nil), "startswith"), []any{"Lu"}, nil), func() any {
									return pyAnd(pyLoadLocal(v_following, "following"), func() any {
										return pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_string_unicodedata, "unicodedata"), "category"), []any{pyLoadLocal(v_following, "following")}, nil), "startswith"), []any{"Ll"}, nil)
									})
								})
							})
						})) {
							_ = pyCall(pyAttr(pyLoadLocal(v_words, "words"), "append"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_current, "current")}, nil)}, nil)
							v_current = &pyList{items: []any{}}
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_current, "current"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
				})
				if t8_code == 1 {
					break
				}
			}
			if pyTruthy(pyLoadLocal(v_current, "current")) {
				_ = pyCall(pyAttr(pyLoadLocal(v_words, "words"), "append"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_current, "current")}, nil)}, nil)
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_words, "words")})
		})
	}}, "_split_lines": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t9_bound := pyBind("_split_lines", []string{"text"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t9_bound
		v_text := t9_bound[0]
		var v_lines any = pyUnbound
		var v_normalized any = pyUnbound
		_ = v_lines
		_ = v_normalized
		_ = v_text
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(v_text))) {
				panic(pyReturnSignal{value: &pyList{items: []any{}}})
			}
			v_normalized = pyCall(pyAttr(pyCall(pyAttr(v_text, "replace"), []any{"\r\n", "\n"}, nil), "replace"), []any{"\r", "\n"}, nil)
			v_lines = pyCall(pyAttr(pyLoadLocal(v_normalized, "normalized"), "split"), []any{"\n"}, nil)
			if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_normalized, "normalized"), "endswith"), []any{"\n"}, nil)) {
				_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "pop"), nil, nil)
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_lines, "lines")})
		})
	}}, "_dedent_lines": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t10_bound := pyBind("_dedent_lines", []string{"text"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t10_bound
		v_text := t10_bound[0]
		var v_common any = pyUnbound
		var v_entry any = pyUnbound
		var v_indent any = pyUnbound
		var v_indents any = pyUnbound
		var v_lines any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_cls
		_ = v_common
		_ = v_entry
		_ = v_indent
		_ = v_indents
		_ = v_lines
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_lines = pyCall(pyAttr(v_cls, "_split_lines"), []any{v_text}, nil)
			v_indents = &pyList{items: []any{}}
			t11_iter := pyIterate(pyLoadLocal(v_lines, "lines"))
			for {
				t13_item, t14_ok := t11_iter.next()
				if !t14_ok {
					break
				}
				v_entry = t13_item
				t15_code := pyRunLoopBody(func() {
					if pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "strip"), nil, nil)))) {
						panic(pyContinueSignal{})
					}
					v_stripped = pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "lstrip"), []any{" \t　"}, nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_indents, "indents"), "append"), []any{pySubscript(pyLoadLocal(v_entry, "entry"), &pySlice{start: nil, stop: pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_entry, "entry")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil)), step: nil})}, nil)
				})
				if t15_code == 1 {
					break
				}
			}
			v_common = ""
			if pyTruthy(pyLoadLocal(v_indents, "indents")) {
				v_common = pySubscript(pyLoadLocal(v_indents, "indents"), pyInt(0))
				t16_iter := pyIterate(pySubscript(pyLoadLocal(v_indents, "indents"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t18_item, t19_ok := t16_iter.next()
					if !t19_ok {
						break
					}
					v_indent = t18_item
					t20_code := pyRunLoopBody(func() {
						for pyTruthy((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_indent, "indent"), "startswith"), []any{pyLoadLocal(v_common, "common")}, nil)))) {
							t22_code := pyRunLoopBody(func() {
								v_common = pySubscript(pyLoadLocal(v_common, "common"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})
							})
							if t22_code == 1 {
								break
							}
						}
					})
					if t20_code == 1 {
						break
					}
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{func() any {
				var v_entry any = pyUnbound
				_ = v_entry
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_lines, "lines"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t23_item, t24_ok := it0.next()
							if !t24_ok {
								it0 = nil
								return nil, false
							}
							v_entry = t23_item
							return pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "strip"), nil, nil)), func() any {
								return pySubscript(pyLoadLocal(v_entry, "entry"), &pySlice{start: pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_common, "common")}, nil), stop: nil, step: nil})
							}, func() any { return "" }), true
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
			}()}, nil)})
		})
	}}, "_wrap_text": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t25_bound := pyBind("_wrap_text", []string{"text", "width"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t25_bound
		v_text := t25_bound[0]
		v_width := t25_bound[1]
		var v_current any = pyUnbound
		var v_paragraph any = pyUnbound
		var v_word any = pyUnbound
		var v_words any = pyUnbound
		var v_wrapped any = pyUnbound
		_ = v_cls
		_ = v_current
		_ = v_paragraph
		_ = v_text
		_ = v_width
		_ = v_word
		_ = v_words
		_ = v_wrapped
		return pyRunFunc(func() {
			v_wrapped = &pyList{items: []any{}}
			t26_iter := pyIterate(pyCall(pyAttr(v_cls, "_split_lines"), []any{v_text}, nil))
			for {
				t28_item, t29_ok := t26_iter.next()
				if !t29_ok {
					break
				}
				v_paragraph = t28_item
				t30_code := pyRunLoopBody(func() {
					v_words = pyCall(pyAttr(pyLoadLocal(v_paragraph, "paragraph"), "split"), nil, nil)
					if pyTruthy((!pyTruthy(pyLoadLocal(v_words, "words")))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_wrapped, "wrapped"), "append"), []any{""}, nil)
						panic(pyContinueSignal{})
					}
					v_current = ""
					t31_iter := pyIterate(pyLoadLocal(v_words, "words"))
					for {
						t33_item, t34_ok := t31_iter.next()
						if !t34_ok {
							break
						}
						v_word = t33_item
						t35_code := pyRunLoopBody(func() {
							for pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil), v_width)) {
								t37_code := pyRunLoopBody(func() {
									if pyTruthy(pyLoadLocal(v_current, "current")) {
										_ = pyCall(pyAttr(pyLoadLocal(v_wrapped, "wrapped"), "append"), []any{pyLoadLocal(v_current, "current")}, nil)
										v_current = ""
									}
									_ = pyCall(pyAttr(pyLoadLocal(v_wrapped, "wrapped"), "append"), []any{pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: nil, stop: v_width, step: nil})}, nil)
									v_word = pySubscript(pyLoadLocal(v_word, "word"), &pySlice{start: v_width, stop: nil, step: nil})
								})
								if t37_code == 1 {
									break
								}
							}
							if pyTruthy((!pyTruthy(pyLoadLocal(v_current, "current")))) {
								v_current = pyLoadLocal(v_word, "word")
							} else {
								if pyTruthy(pyCompareOp("<=", pyBinOp("+", pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_current, "current")}, nil), pyInt(1)), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_word, "word")}, nil)), v_width)) {
									v_current = pyFStr(pyFStrValue(pyLoadLocal(v_current, "current"), 0, ""), " ", pyFStrValue(pyLoadLocal(v_word, "word"), 0, ""))
								} else {
									_ = pyCall(pyAttr(pyLoadLocal(v_wrapped, "wrapped"), "append"), []any{pyLoadLocal(v_current, "current")}, nil)
									v_current = pyLoadLocal(v_word, "word")
								}
							}
						})
						if t35_code == 1 {
							break
						}
					}
					if pyTruthy(pyLoadLocal(v_current, "current")) {
						_ = pyCall(pyAttr(pyLoadLocal(v_wrapped, "wrapped"), "append"), []any{pyLoadLocal(v_current, "current")}, nil)
					}
				})
				if t30_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_wrapped, "wrapped")})
		})
	}}, "_find_any_matches": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t38_bound := pyBind("_find_any_matches", []string{"text", "candidates"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t38_bound
		v_text := t38_bound[0]
		v_candidates := t38_bound[1]
		var v_candidate any = pyUnbound
		var v_index any = pyUnbound
		var v_matched any = pyUnbound
		var v_matches any = pyUnbound
		_ = v_candidate
		_ = v_candidates
		_ = v_index
		_ = v_matched
		_ = v_matches
		_ = v_text
		return pyRunFunc(func() {
			v_matches = &pyList{items: []any{}}
			v_index = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{v_text}, nil))) {
				t40_code := pyRunLoopBody(func() {
					v_matched = func() any {
						var v_candidate any = pyUnbound
						_ = v_candidate
						var items []any
						t41_iter := pyIterate(v_candidates)
						for {
							t42_item, t43_ok := t41_iter.next()
							if !t43_ok {
								break
							}
							v_candidate = t42_item
							if pyTruthy(pyCall(pyAttr(v_text, "startswith"), []any{pyLoadLocal(v_candidate, "candidate"), pyLoadLocal(v_index, "index")}, nil)) {
								items = append(items, pyLoadLocal(v_candidate, "candidate"))
							}
						}
						return &pyList{items: items}
					}()
					if pyTruthy((!pyTruthy(pyLoadLocal(v_matched, "matched")))) {
						v_index = pyAugAssign("+", pyLoadLocal(v_index, "index"), pyInt(1))
						panic(pyContinueSignal{})
					}
					v_candidate = pyCall(pyBuiltin("max"), []any{pyLoadLocal(v_matched, "matched")}, pyKwargs("key", pyBuiltin("len")))
					_ = pyCall(pyAttr(pyLoadLocal(v_matches, "matches"), "append"), []any{&pyTuple{items: []any{pyLoadLocal(v_index, "index"), pyLoadLocal(v_candidate, "candidate")}}}, nil)
					v_index = pyAugAssign("+", pyLoadLocal(v_index, "index"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_candidate, "candidate")}, nil))
				})
				if t40_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_matches, "matches")})
		})
	}}}, t1_classVars)
	asl__evaluator_string__StringMixin = t44_class
}
