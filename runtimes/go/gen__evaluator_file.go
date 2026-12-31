// 📌 生成コード: src/asl/_evaluator_file.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_file_AslRuntimeError any = pyUnbound
var asl__evaluator_file_Path any = pyUnbound
var asl__evaluator_file__FileMixin any = pyUnbound
var asl__evaluator_file__path_suffix any = pyUnbound
var asl__evaluator_file_datetime any = pyUnbound
var asl__evaluator_file_os any = pyUnbound

func aslInit__evaluator_file() {
	__name__ := "asl._evaluator_file"
	_ = __name__
	asl__evaluator_file_datetime = pyModuleOf("datetime")
	asl__evaluator_file_os = pyModuleOf("os")
	asl__evaluator_file_Path = pyAttr(pyModuleOf("pathlib"), "Path")
	asl__evaluator_file_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	asl__evaluator_file__path_suffix = pyLoadGlobal(asl__evaluator_common__path_suffix, "_path_suffix")
	t1_classVars := map[string]any{}
	t174_class := pyMakeClass("_FileMixin", []any{}, map[string]*pyMethod{"_is_absolute_path_text": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t2_bound := pyBind("_is_absolute_path_text", []string{"text"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_text := t2_bound[0]
		_ = v_text
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyOr(pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{v_text}, nil), "is_absolute"), nil, nil), func() any { return pyCall(pyAttr(v_text, "startswith"), []any{&pyTuple{items: []any{"/", "\\"}}}, nil) })})
		})
	}}, "_normalize_path_result": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t3_bound := pyBind("_normalize_path_result", []string{"result"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t3_bound
		v_result := t3_bound[0]
		_ = v_cls
		_ = v_result
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_result, pyBuiltin("str")}, nil)) {
				if pyTruthy((!pyEq(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "name"), "nt"))) {
					panic(pyReturnSignal{value: v_result})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyAttr(v_result, "replace"), []any{"\\", "/"}, nil), "removeprefix"), []any{"//?/"}, nil)})
			}
			if pyTruthy(pyCall(pyBuiltin("isinstance"), []any{v_result, pyBuiltin("list")}, nil)) {
				panic(pyReturnSignal{value: func() any {
					var v_item any = pyUnbound
					_ = v_item
					var items []any
					t4_iter := pyIterate(v_result)
					for {
						t5_item, t6_ok := t4_iter.next()
						if !t6_ok {
							break
						}
						v_item = t5_item
						items = append(items, pyCall(pyAttr(v_cls, "_normalize_path_result"), []any{pyLoadLocal(v_item, "item")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			panic(pyReturnSignal{value: v_result})
		})
	}}, "_file_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t7_bound := pyBind("_file_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t7_bound
		v_name := t7_bound[0]
		v_values := t7_bound[1]
		v_line := t7_bound[2]
		var v_data any = pyUnbound
		var v_error any = pyUnbound
		var v_extensions any = pyUnbound
		var v_file any = pyUnbound
		var v_moment any = pyUnbound
		var v_parent any = pyUnbound
		var v_part any = pyUnbound
		var v_parts any = pyUnbound
		var v_path any = pyUnbound
		var v_path_text any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		var v_text any = pyUnbound
		_ = v_data
		_ = v_error
		_ = v_extensions
		_ = v_file
		_ = v_line
		_ = v_moment
		_ = v_name
		_ = v_parent
		_ = v_part
		_ = v_parts
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_target
		_ = v_target_text
		_ = v_text
		_ = v_values
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "join_path")) {
				v_parts = func() any {
					var v_value any = pyUnbound
					_ = v_value
					var items []any
					t8_iter := pyIterate(v_values)
					for {
						t9_item, t10_ok := t8_iter.next()
						if !t10_ok {
							break
						}
						v_value = t9_item
						items = append(items, pyCall(pyAttr(v_self, "_require_path"), []any{pyLoadLocal(v_value, "value"), v_line, v_name}, nil))
					}
					return &pyList{items: items}
				}()
				t11_iter := pyIterate(pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyInt(1), stop: nil, step: nil}))
				for {
					t13_item, t14_ok := t11_iter.next()
					if !t14_ok {
						break
					}
					v_part = t13_item
					t15_code := pyRunLoopBody(func() {
						if pyTruthy(pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_part, "part")}, nil)) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の 2 つ目以降のパスは絶対パスにできません（前の部分が消えてしまうためです）")}, nil))
						}
					})
					if t15_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), pyArgList(pyArg(pySubscript(pyLoadLocal(v_parts, "parts"), pyInt(0))), pyStarArg(pySubscript(pyLoadLocal(v_parts, "parts"), &pySlice{start: pyInt(1), stop: nil, step: nil}))), nil)}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"path_name", "path_folder", "path_extension", "path_stem", "is_absolute_path"}}, v_name)) {
				v_target = pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)}, nil)
				if pyTruthy(pyEq(v_name, "path_name")) {
					panic(pyReturnSignal{value: pyAttr(pyLoadLocal(v_target, "target"), "name")})
				}
				if pyTruthy(pyEq(v_name, "path_folder")) {
					v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return "" }, func() any { return pyLoadLocal(v_parent, "parent") })})
				}
				if pyTruthy(pyEq(v_name, "path_extension")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil), "removeprefix"), []any{"."}, nil)})
				}
				if pyTruthy(pyEq(v_name, "path_stem")) {
					if pyTruthy(pyAnd((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil))), func() any {
						return pyAnd(pyCall(pyAttr(pyAttr(pyLoadLocal(v_target, "target"), "name"), "endswith"), []any{"."}, nil), func() any {
							return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name")))
						})
					})) {
						panic(pyReturnSignal{value: pySubscript(pyAttr(pyLoadLocal(v_target, "target"), "name"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})})
					}
					panic(pyReturnSignal{value: pyAttr(pyLoadLocal(v_target, "target"), "stem")})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pySubscript(v_values, pyInt(0))}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"path_parts", "normalize_path"}}, v_name)) {
				v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
				if pyTruthy(pyEq(v_name, "path_parts")) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_target_text, "target_text")}, nil), "parts")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "replace_extension")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_replace_extension"), []any{v_values, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "relative_path")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_relative_path"), []any{v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"path_ancestors", "path_depth", "path_extensions", "strip_extensions", "is_relative_path", "is_hidden_path", "has_extension", "is_same_path", "is_path_inside", "common_path", "with_path_name", "add_path_suffix"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion3"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"absolute_path", "split_path", "with_path_folder", "add_path_prefix", "is_path_root"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion4"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"sanitize_file_name", "contract_home_path", "lower_path_extension", "upper_path_extension", "unique_path", "is_same_entry"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion6"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"has_same_extension", "has_same_folder", "parent_path", "insert_path_part", "remove_path_part", "replace_path_part"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion7"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"has_same_name", "is_path_ancestor", "path_part", "drop_first_path_part", "drop_last_path_part", "reverse_path_parts", "take_path_parts"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion8"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"has_same_stem", "is_path_descendant", "take_last_path_parts", "drop_path_parts", "drop_last_path_parts", "slice_path_parts", "move_path_part", "swap_path_parts"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion9"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_path_child", "is_path_parent", "is_same_path_depth", "first_path_part", "last_path_part", "center_path_parts", "duplicate_path_part", "rotate_path_parts", "sort_path_parts", "unique_path_parts"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion10"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_half_path_parts", "second_half_path_parts", "even_index_path_parts", "odd_index_path_parts", "remove_shortest_path_part", "remove_longest_path_part", "sort_range_path_parts", "rotate_range_path_parts", "path_parts_between_lengths", "count_path_parts_between", "count_distinct_path_parts"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion11"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_third_path_parts", "middle_third_path_parts", "last_third_path_parts", "drop_shortest_path_parts", "drop_longest_path_parts", "keep_shortest_path_parts", "keep_longest_path_parts", "adjacent_path_part_length_differences", "reverse_sort_range_path_parts", "count_path_parts_longer_than", "count_path_parts_shorter_than"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion12"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_quarter_path_parts", "second_quarter_path_parts", "third_quarter_path_parts", "fourth_quarter_path_parts", "count_path_parts_at_least_length", "count_path_parts_at_most_length", "path_parts_longer_than", "path_parts_shorter_than", "adjacent_path_part_length_maxima", "adjacent_path_part_length_minima", "adjacent_path_part_length_averages"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion13"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_fifth_path_parts", "second_fifth_path_parts", "third_fifth_path_parts", "fourth_fifth_path_parts", "fifth_fifth_path_parts", "path_parts_at_least_length", "path_parts_at_most_length", "path_parts_exactly_length", "count_path_parts_exactly_length", "adjacent_path_part_length_sums"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion14"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"first_sixth_path_parts", "second_sixth_path_parts", "third_sixth_path_parts", "fourth_sixth_path_parts", "fifth_sixth_path_parts", "sixth_sixth_path_parts", "path_parts_not_exactly_length", "count_path_parts_not_exactly_length", "shortest_path_part_length", "longest_path_part_length", "adjacent_path_part_length_products"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion15"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"current_folder", "home_folder"}}, v_name)) {
				func() {
					defer func() {
						t17_exc := recover()
						if t17_exc == nil {
							return
						}
						if pyExcMatches(t17_exc, &pyTuple{items: []any{pyBuiltin("OSError"), pyBuiltin("RuntimeError")}}) {
							pyCurrentExc = append(pyCurrentExc, t17_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t17_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のフォルダを確かめられません (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
							return
						}
						panic(t17_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCond(pyTruthy(pyEq(v_name, "current_folder")), func() any { return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_Path, "Path"), "cwd"), nil, nil) }, func() any { return pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_Path, "Path"), "home"), nil, nil) })}, nil)})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_valid_file_name", "ensure_extension", "remove_extension", "with_path_stem", "expand_home_path"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_path_expansion5"), []any{v_name, v_values, v_line}, nil)})
			}
			if pyTruthy(pyAnd(pyContains(&pyTuple{items: []any{"list_files", "list_files_recursive", "list_folders", "list_regular_files", "count_entries", "list_hidden_entries", "list_symlinks", "count_files", "count_folders", "extension_counts", "count_hidden_entries", "count_symlinks", "total_file_size", "list_empty_files", "count_empty_files", "average_file_size", "extension_total_sizes", "list_nonempty_files", "count_nonempty_files", "median_file_size", "extension_average_sizes"}}, v_name), func() any { return (!pyTruthy(v_values)) })) {
				v_path_text = "."
			} else {
				v_path_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			}
			v_path = pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_path_text, "path_text")}, nil)
			if pyTruthy(pyContains(&pyTuple{items: []any{"file_exists", "folder_exists"}}, v_name)) {
				func() {
					defer func() {
						t19_exc := recover()
						if t19_exc == nil {
							return
						}
						if pyExcMatches(t19_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t19_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t19_exc)
					}()
					panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(v_name, "file_exists")), func() any { return pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_file"), nil, nil) }, func() any { return pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_dir"), nil, nil) })})
				}()
			}
			if pyTruthy(pyEq(v_name, "path_exists")) {
				func() {
					defer func() {
						t21_exc := recover()
						if t21_exc == nil {
							return
						}
						if pyExcMatches(t21_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t21_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t21_exc)
					}()
					panic(pyReturnSignal{value: pyOr(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_path, "path"), "exists"), nil, nil) })})
				}()
			}
			if pyTruthy(pyEq(v_name, "path_kind")) {
				func() {
					defer func() {
						t23_exc := recover()
						if t23_exc == nil {
							return
						}
						if pyExcMatches(t23_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t23_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							_ = 0
							return
						}
						panic(t23_exc)
					}()
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_symlink"), nil, nil)) {
						panic(pyReturnSignal{value: "リンク"})
					}
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_file"), nil, nil)) {
						panic(pyReturnSignal{value: "ファイル"})
					}
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_dir"), nil, nil)) {
						panic(pyReturnSignal{value: "フォルダ"})
					}
					if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "exists"), nil, nil)) {
						panic(pyReturnSignal{value: "その他"})
					}
				}()
				panic(pyReturnSignal{value: "なし"})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_folders", "list_regular_files"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_entries_by_kind"), []any{v_name, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_readable_path", "is_writable_path"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "access"), []any{pyLoadLocal(v_path, "path"), pyCond(pyTruthy(pyEq(v_name, "is_readable_path")), func() any { return pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "R_OK") }, func() any { return pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "W_OK") })}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_files_with_extension", "count_entries"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion5"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_executable_path")) {
				if pyTruthy(pyEq(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "name"), "nt")) {
					v_extensions = func() any {
						var v_item any = pyUnbound
						_ = v_item
						var items []any
						t24_iter := pyIterate(pyCall(pyAttr(pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "environ"), "get"), []any{"PATHEXT", ".COM;.EXE;.BAT;.CMD"}, nil), "split"), []any{";"}, nil))
						for {
							t25_item, t26_ok := t24_iter.next()
							if !t26_ok {
								break
							}
							v_item = t25_item
							items = append(items, pyCall(pyAttr(pyLoadLocal(v_item, "item"), "lower"), nil, nil))
						}
						return pyToSet(items)
					}()
					panic(pyReturnSignal{value: pyAnd(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_file"), nil, nil), func() any {
						return pyContains(pyLoadLocal(v_extensions, "extensions"), pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_path, "path")}, nil), "lower"), nil, nil))
					})})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "access"), []any{pyLoadLocal(v_path, "path"), pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "X_OK")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_broken_symlink")) {
				panic(pyReturnSignal{value: pyAnd(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "is_symlink"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "exists"), nil, nil))) })})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_regular_file", "is_regular_folder", "is_newer_file", "is_larger_file", "count_hidden_entries", "count_symlinks", "total_file_size"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion7"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_older_file", "is_smaller_file", "list_empty_files", "count_empty_files", "average_file_size", "extension_total_sizes"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion8"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_same_size_file", "is_same_age_file", "list_nonempty_files", "count_nonempty_files", "median_file_size"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion9"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_larger_files", "count_larger_files", "extension_average_sizes"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion10"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_smaller_files", "count_smaller_files"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion11"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_files_between_sizes", "count_files_between_sizes"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion12"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_files_at_least_size", "count_files_at_least_size"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion13"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_files_at_most_size", "count_files_at_most_size", "list_files_exactly_size", "count_files_exactly_size"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion14"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_files_not_exactly_size", "count_files_not_exactly_size"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion15"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"list_hidden_entries", "list_symlinks", "count_files", "count_folders", "extension_counts"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion6"), []any{v_name, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_empty_folder", "is_empty_file", "is_symlink_path", "read_link", "newest_file", "largest_file", "oldest_file", "smallest_file"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_file_expansion4"), []any{v_name, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "list_files")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_files"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "list_files_recursive")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_list_files_recursive"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "folder_size")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_folder_size"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "touch_file")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_touch_file"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "ensure_folder")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_ensure_folder"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "delete_folder")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_delete_folder"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "file_modified")) {
				_ = pyCall(pyAttr(v_self, "_require_file"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line, "更新日時を読めません"}, pyKwargs("follow_symlink", true))
				func() {
					defer func() {
						t28_exc := recover()
						if t28_exc == nil {
							return
						}
						if pyExcMatches(t28_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t28_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t28_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{"更新日時を読めません", pyLoadLocal(v_path_text, "path_text"), pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
							return
						}
						panic(t28_exc)
					}()
					v_moment = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_datetime, "datetime"), "datetime"), "fromtimestamp"), []any{pyAttr(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "stat"), nil, nil), "st_mtime")}, nil)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadLocal(v_moment, "moment"), "strftime"), []any{"%Y-%m-%d %H:%M:%S"}, nil)})
			}
			if pyTruthy(pyEq(v_name, "make_folder")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_make_folder"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "delete_file")) {
				_ = pyCall(pyAttr(v_self, "_require_file"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line, "削除できません"}, nil)
				func() {
					defer func() {
						t30_exc := recover()
						if t30_exc == nil {
							return
						}
						if pyExcMatches(t30_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t30_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t30_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{"削除できません", pyLoadLocal(v_path_text, "path_text"), pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
							return
						}
						panic(t30_exc)
					}()
					_ = pyCall(pyAttr(pyLoadLocal(v_path, "path"), "unlink"), nil, nil)
				}()
				panic(pyReturnSignal{value: pyLoadLocal(v_path_text, "path_text")})
			}
			if pyTruthy(pyEq(v_name, "file_size")) {
				_ = pyCall(pyAttr(v_self, "_require_file"), []any{pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line, "大きさを読めません"}, pyKwargs("follow_symlink", true))
				func() {
					defer func() {
						t32_exc := recover()
						if t32_exc == nil {
							return
						}
						if pyExcMatches(t32_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t32_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t32_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{"大きさを読めません", pyLoadLocal(v_path_text, "path_text"), pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
							return
						}
						panic(t32_exc)
					}()
					panic(pyReturnSignal{value: pyAttr(pyCall(pyAttr(pyLoadLocal(v_path, "path"), "stat"), nil, nil), "st_size")})
				}()
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"rename_file", "copy_file"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_move_or_copy"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"read_file", "read_lines"}}, v_name)) {
				func() {
					defer func() {
						t34_exc := recover()
						if t34_exc == nil {
							return
						}
						if pyExcMatches(t34_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t34_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t34_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{"読めません", pyLoadLocal(v_path_text, "path_text"), pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
							return
						}
						panic(t34_exc)
					}()
					v_data = pyCall(pyAttr(pyLoadLocal(v_path, "path"), "read_bytes"), nil, nil)
				}()
				func() {
					defer func() {
						t36_exc := recover()
						if t36_exc == nil {
							return
						}
						if pyExcMatches(t36_exc, pyBuiltin("UnicodeDecodeError")) {
							pyCurrentExc = append(pyCurrentExc, t36_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの文字コードが UTF-8 ではありません: ", pyFStrValue(pyLoadLocal(v_path_text, "path_text"), 0, ""))}, nil))
							return
						}
						panic(t36_exc)
					}()
					v_text = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "decode"), []any{"utf-8-sig"}, nil)
				}()
				if pyTruthy(pyEq(v_name, "read_lines")) {
					panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_split_lines"), []any{pyLoadLocal(v_text, "text")}, nil)})
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"write_lines", "append_lines", "append_line"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_write_lines"), []any{v_name, v_values, pyLoadLocal(v_path, "path"), pyLoadLocal(v_path_text, "path_text"), v_line}, nil)})
			}
			v_text = pySubscript(v_values, pyInt(1))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_text, "text"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の内容は文字列で書いてください（text(値) で文字列にできます）")}, nil))
			}
			func() {
				defer func() {
					t38_exc := recover()
					if t38_exc == nil {
						return
					}
					if pyExcMatches(t38_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t38_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t38_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{"書けません", pyLoadLocal(v_path_text, "path_text"), pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
						return
					}
					panic(t38_exc)
				}()
				t39_mgr := pyCall(pyAttr(pyLoadLocal(v_path, "path"), "open"), []any{pyCond(pyTruthy(pyEq(v_name, "append_file")), func() any { return "ab" }, func() any { return "wb" })}, nil)
				t40_entered := pyWithEnter(t39_mgr)
				_ = t40_entered
				v_file = t40_entered
				func() {
					defer func() {
						t41_exc := recover()
						if t41_exc == nil {
							pyWithExit(t39_mgr, nil)
							return
						}
						if pyIsExc(t41_exc) && pyWithExit(t39_mgr, t41_exc) {
							return
						}
						if !pyIsExc(t41_exc) {
							pyWithExit(t39_mgr, nil)
						}
						panic(t41_exc)
					}()
					_ = pyCall(pyAttr(pyLoadLocal(v_file, "file"), "write"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil)
				}()
			}()
			panic(pyReturnSignal{value: pyLoadLocal(v_text, "text")})
		})
	}}, "_write_lines": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t42_bound := pyBind("_write_lines", []string{"name", "values", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t42_bound
		v_name := t42_bound[0]
		v_values := t42_bound[1]
		v_path := t42_bound[2]
		v_path_text := t42_bound[3]
		v_line := t42_bound[4]
		var v_body any = pyUnbound
		var v_error any = pyUnbound
		var v_file any = pyUnbound
		var v_index any = pyUnbound
		var v_item any = pyUnbound
		var v_lines any = pyUnbound
		var v_raw any = pyUnbound
		var v_text any = pyUnbound
		var v_where any = pyUnbound
		_ = v_body
		_ = v_error
		_ = v_file
		_ = v_index
		_ = v_item
		_ = v_line
		_ = v_lines
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_raw
		_ = v_self
		_ = v_text
		_ = v_values
		_ = v_where
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "append_line")) {
				v_text = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_text, "text"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の行は文字列で書いてください（text(値) で文字列にできます）")}, nil))
				}
				v_lines = &pyList{items: []any{pyLoadLocal(v_text, "text")}}
			} else {
				v_raw = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_raw, "raw"), pyBuiltin("list")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の行は文字列のリストで書いてください")}, nil))
				}
				v_lines = &pyList{items: []any{}}
				t43_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_raw, "raw")}, nil))
				for {
					t45_item, t46_ok := t43_iter.next()
					if !t46_ok {
						break
					}
					t47_unpack := pyUnpack(t45_item, 2)
					v_index = t47_unpack[0]
					v_item = t47_unpack[1]
					t48_code := pyRunLoopBody(func() {
						if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_item, "item"), pyBuiltin("str")}, nil)))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の ", pyFStrValue(pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), 0, ""), " 行目は文字列で書いてください（text(値) で文字列にできます）")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyLoadLocal(v_item, "item")}, nil)
					})
					if t48_code == 1 {
						break
					}
				}
			}
			t49_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_lines, "lines")}, nil))
			for {
				t51_item, t52_ok := t49_iter.next()
				if !t52_ok {
					break
				}
				t53_unpack := pyUnpack(t51_item, 2)
				v_index = t53_unpack[0]
				v_item = t53_unpack[1]
				t54_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr(pyContains(pyLoadLocal(v_item, "item"), "\n"), func() any { return pyContains(pyLoadLocal(v_item, "item"), "\r") })) {
						v_where = pyCond(pyTruthy(pyEq(v_name, "append_line")), func() any { return "行" }, func() any {
							return pyFStr(pyFStrValue(pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(1)), 0, ""), " 行目")
						})
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の", pyFStrValue(pyLoadLocal(v_where, "where"), 0, ""), "に改行は入れられません（行ごとに分けて渡してください）")}, nil))
					}
				})
				if t54_code == 1 {
					break
				}
			}
			v_body = pyCall(pyAttr(pyCall(pyAttr("", "join"), []any{func() any {
				var v_item any = pyUnbound
				_ = v_item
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
							t55_item, t56_ok := it0.next()
							if !t56_ok {
								it0 = nil
								return nil, false
							}
							v_item = t55_item
							return pyFStr(pyFStrValue(pyLoadLocal(v_item, "item"), 0, ""), "\n"), true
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
			}()}, nil), "encode"), []any{"utf-8"}, nil)
			func() {
				defer func() {
					t58_exc := recover()
					if t58_exc == nil {
						return
					}
					if pyExcMatches(t58_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t58_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t58_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{"書けません", v_path_text, pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
						return
					}
					panic(t58_exc)
				}()
				if pyTruthy(pyEq(v_name, "write_lines")) {
					t59_mgr := pyCall(pyAttr(v_path, "open"), []any{"wb"}, nil)
					t60_entered := pyWithEnter(t59_mgr)
					_ = t60_entered
					v_file = t60_entered
					func() {
						defer func() {
							t61_exc := recover()
							if t61_exc == nil {
								pyWithExit(t59_mgr, nil)
								return
							}
							if pyIsExc(t61_exc) && pyWithExit(t59_mgr, t61_exc) {
								return
							}
							if !pyIsExc(t61_exc) {
								pyWithExit(t59_mgr, nil)
							}
							panic(t61_exc)
						}()
						_ = pyCall(pyAttr(pyLoadLocal(v_file, "file"), "write"), []any{pyLoadLocal(v_body, "body")}, nil)
					}()
				} else {
					t62_mgr := pyCall(pyAttr(v_path, "open"), []any{"a+b"}, nil)
					t63_entered := pyWithEnter(t62_mgr)
					_ = t63_entered
					v_file = t63_entered
					func() {
						defer func() {
							t64_exc := recover()
							if t64_exc == nil {
								pyWithExit(t62_mgr, nil)
								return
							}
							if pyIsExc(t64_exc) && pyWithExit(t62_mgr, t64_exc) {
								return
							}
							if !pyIsExc(t64_exc) {
								pyWithExit(t62_mgr, nil)
							}
							panic(t64_exc)
						}()
						if pyTruthy(pyLoadLocal(v_body, "body")) {
							_ = pyCall(pyAttr(pyLoadLocal(v_file, "file"), "seek"), []any{pyInt(0), pyInt(2)}, nil)
							if pyTruthy(pyCompareOp(">", pyCall(pyAttr(pyLoadLocal(v_file, "file"), "tell"), nil, nil), pyInt(0))) {
								_ = pyCall(pyAttr(pyLoadLocal(v_file, "file"), "seek"), []any{pyUnary("-", pyInt(1)), pyInt(2)}, nil)
								if pyTruthy((!pyContains(&pyTuple{items: []any{[]byte("\n"), []byte("\r")}}, pyCall(pyAttr(pyLoadLocal(v_file, "file"), "read"), []any{pyInt(1)}, nil)))) {
									_ = pyCall(pyAttr(pyLoadLocal(v_file, "file"), "write"), []any{[]byte("\n")}, nil)
								}
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_file, "file"), "write"), []any{pyLoadLocal(v_body, "body")}, nil)
						}
					}()
				}
			}()
			if pyTruthy(pyEq(v_name, "append_line")) {
				panic(pyReturnSignal{value: pySubscript(pyLoadLocal(v_lines, "lines"), pyInt(0))})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("list"), []any{pyLoadLocal(v_lines, "lines")}, nil)})
		})
	}}, "_list_files": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t65_bound := pyBind("_list_files", []string{"path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t65_bound
		v_path := t65_bound[0]
		v_path_text := t65_bound[1]
		v_line := t65_bound[2]
		var v_error any = pyUnbound
		_ = v_error
		_ = v_line
		_ = v_path
		_ = v_path_text
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t67_exc := recover()
					if t67_exc == nil {
						return
					}
					if pyExcMatches(t67_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t67_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t67_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t67_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyCall(pyAttr(v_path, "iterdir"), nil, nil))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t68_item, t69_ok := it0.next()
								if !t69_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t68_item
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			}()
		})
	}}, "_make_folder": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t70_bound := pyBind("_make_folder", []string{"path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t70_bound
		v_path := t70_bound[0]
		v_path_text := t70_bound[1]
		v_line := t70_bound[2]
		var v_error any = pyUnbound
		_ = v_error
		_ = v_line
		_ = v_path
		_ = v_path_text
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)) {
				panic(pyReturnSignal{value: v_path_text})
			}
			if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t72_exc := recover()
					if t72_exc == nil {
						return
					}
					if pyExcMatches(t72_exc, pyBuiltin("FileExistsError")) {
						pyCurrentExc = append(pyCurrentExc, t72_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						if pyTruthy(pyAnd(pyCall(pyAttr(v_path, "is_dir"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_path, "is_symlink"), nil, nil))) })) {
							panic(pyReturnSignal{value: v_path_text})
						}
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
						return
					}
					if pyExcMatches(t72_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t72_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t72_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_folder_error"), []any{v_path_text, pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
						return
					}
					panic(t72_exc)
				}()
				_ = pyCall(pyAttr(v_path, "mkdir"), nil, nil)
			}()
			panic(pyReturnSignal{value: v_path_text})
		})
	}}, "_touch_file": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t73_bound := pyBind("_touch_file", []string{"path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t73_bound
		v_path := t73_bound[0]
		v_path_text := t73_bound[1]
		v_line := t73_bound[2]
		var v_error any = pyUnbound
		_ = v_error
		_ = v_line
		_ = v_path
		_ = v_path_text
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyAnd(pyCall(pyAttr(v_path, "is_dir"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_path, "is_symlink"), nil, nil))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルを用意できません（フォルダです）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_path, "exists"), nil, nil))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルを用意できません（リンク先がありません）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			if pyTruthy(pyAnd(pyCall(pyAttr(v_path, "exists"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(v_path, "is_file"), nil, nil))) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルを用意できません（ファイルではありません）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t75_exc := recover()
					if t75_exc == nil {
						return
					}
					if pyExcMatches(t75_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t75_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t75_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_file_error"), []any{"用意できません", v_path_text, pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
						return
					}
					panic(t75_exc)
				}()
				_ = pyCall(pyAttr(v_path, "touch"), nil, pyKwargs("exist_ok", true))
			}()
			panic(pyReturnSignal{value: v_path_text})
		})
	}}, "_ensure_folder": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t76_bound := pyBind("_ensure_folder", []string{"path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t76_bound
		v_path := t76_bound[0]
		v_path_text := t76_bound[1]
		v_line := t76_bound[2]
		var v_error any = pyUnbound
		_ = v_error
		_ = v_line
		_ = v_path
		_ = v_path_text
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)) {
				panic(pyReturnSignal{value: v_path_text})
			}
			if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダを作れません（同じ名前のファイルがあります）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t78_exc := recover()
					if t78_exc == nil {
						return
					}
					if pyExcMatches(t78_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t78_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t78_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(pyCall(pyAttr(v_self, "_folder_error"), []any{v_path_text, pyLoadLocal(v_error, "error")}, nil), 0, ""))}, nil))
						return
					}
					panic(t78_exc)
				}()
				_ = pyCall(pyAttr(v_path, "mkdir"), nil, pyKwargs("parents", true, "exist_ok", true))
			}()
			panic(pyReturnSignal{value: v_path_text})
		})
	}}, "_delete_folder": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t79_bound := pyBind("_delete_folder", []string{"path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t79_bound
		v_path := t79_bound[0]
		v_path_text := t79_bound[1]
		v_line := t79_bound[2]
		var v_error any = pyUnbound
		var v_has_entries any = pyUnbound
		_ = v_error
		_ = v_has_entries
		_ = v_line
		_ = v_path
		_ = v_path_text
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyAttr(v_path, "is_symlink"), nil, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダを削除できません（リンクです）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "exists"), nil, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダを削除できません（フォルダではありません）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t81_exc := recover()
					if t81_exc == nil {
						return
					}
					if pyExcMatches(t81_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t81_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t81_exc
						defer func() {
							v_error = pyUnbound
						}()
						func() {
							defer func() {
								t83_exc := recover()
								if t83_exc == nil {
									return
								}
								if pyExcMatches(t83_exc, pyBuiltin("OSError")) {
									pyCurrentExc = append(pyCurrentExc, t83_exc)
									defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
									v_has_entries = false
									return
								}
								panic(t83_exc)
							}()
							v_has_entries = pyCall(pyBuiltin("any"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
						}()
						if pyTruthy(pyLoadLocal(v_has_entries, "has_entries")) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダを削除できません（中身があります）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
						}
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダを削除できません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t81_exc)
				}()
				_ = pyCall(pyAttr(v_path, "rmdir"), nil, nil)
			}()
			panic(pyReturnSignal{value: v_path_text})
		})
	}}, "_list_files_recursive": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t84_bound := pyBind("_list_files_recursive", []string{"path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t84_bound
		v_path := t84_bound[0]
		v_path_text := t84_bound[1]
		v_line := t84_bound[2]
		var v__fail any = pyUnbound
		var v_entry any = pyUnbound
		var v_files any = pyUnbound
		var v_folder any = pyUnbound
		var v_found any = pyUnbound
		var v_subfolders any = pyUnbound
		_ = v__fail
		_ = v_entry
		_ = v_files
		_ = v_folder
		_ = v_found
		_ = v_line
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_subfolders
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			v_found = &pyList{items: []any{}}
			v__fail = &pyFunc{name: "_fail", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t85_bound := pyBind("_fail", []string{"error"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t85_bound
				v_error := t85_bound[0]
				_ = v_error
				return pyRunFunc(func() {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(v_error, 0, ""), ")")}, nil))
				})
			}}
			t86_iter := pyIterate(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "walk"), []any{v_path}, pyKwargs("onerror", pyLoadLocal(v__fail, "_fail"), "followlinks", false)))
			for {
				t88_item, t89_ok := t86_iter.next()
				if !t89_ok {
					break
				}
				t90_unpack := pyUnpack(t88_item, 3)
				v_folder = t90_unpack[0]
				v_subfolders = t90_unpack[1]
				v_files = t90_unpack[2]
				t91_code := pyRunLoopBody(func() {
					_ = pyCall(pyAttr(pyLoadLocal(v_subfolders, "subfolders"), "sort"), nil, nil)
					t92_iter := pyIterate(pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_files, "files")}, nil))
					for {
						t94_item, t95_ok := t92_iter.next()
						if !t95_ok {
							break
						}
						v_entry = t94_item
						t96_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_found, "found"), "append"), []any{pyCall(pyBuiltin("str"), []any{pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_folder, "folder"), pyLoadLocal(v_entry, "entry")}, nil), "relative_to"), []any{v_path}, nil)}, nil)}, nil)
							if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_found, "found")}, nil), pyInt(1000000))) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": list_files_recursive の結果が多すぎます（1000000 件まで）")}, nil))
							}
						})
						if t96_code == 1 {
							break
						}
					}
				})
				if t91_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{pyLoadLocal(v_found, "found")}, nil)})
		})
	}}, "_folder_size": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t97_bound := pyBind("_folder_size", []string{"path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t97_bound
		v_path := t97_bound[0]
		v_path_text := t97_bound[1]
		v_line := t97_bound[2]
		var v__fail any = pyUnbound
		var v__subfolders any = pyUnbound
		var v_entry any = pyUnbound
		var v_error any = pyUnbound
		var v_files any = pyUnbound
		var v_folder any = pyUnbound
		var v_target any = pyUnbound
		var v_total any = pyUnbound
		_ = v__fail
		_ = v__subfolders
		_ = v_entry
		_ = v_error
		_ = v_files
		_ = v_folder
		_ = v_line
		_ = v_path
		_ = v_path_text
		_ = v_self
		_ = v_target
		_ = v_total
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			v_total = pyInt(0)
			v__fail = &pyFunc{name: "_fail", fn: func(args []any, kwargs map[string]any) any {
				defer pyEnter()()
				t98_bound := pyBind("_fail", []string{"error"}, []any{}, []string{}, []any{}, args, kwargs)
				_ = t98_bound
				v_error := t98_bound[0]
				_ = v_error
				return pyRunFunc(func() {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの大きさを読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(v_error, 0, ""), ")")}, nil))
				})
			}}
			t99_iter := pyIterate(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "walk"), []any{v_path}, pyKwargs("onerror", pyLoadLocal(v__fail, "_fail"), "followlinks", false)))
			for {
				t101_item, t102_ok := t99_iter.next()
				if !t102_ok {
					break
				}
				t103_unpack := pyUnpack(t101_item, 3)
				v_folder = t103_unpack[0]
				v__subfolders = t103_unpack[1]
				v_files = t103_unpack[2]
				t104_code := pyRunLoopBody(func() {
					t105_iter := pyIterate(pyLoadLocal(v_files, "files"))
					for {
						t107_item, t108_ok := t105_iter.next()
						if !t108_ok {
							break
						}
						v_entry = t107_item
						t109_code := pyRunLoopBody(func() {
							v_target = pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_folder, "folder"), pyLoadLocal(v_entry, "entry")}, nil)
							if pyTruthy(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "is_symlink"), nil, nil)) {
								panic(pyContinueSignal{})
							}
							func() {
								defer func() {
									t111_exc := recover()
									if t111_exc == nil {
										return
									}
									if pyExcMatches(t111_exc, pyBuiltin("OSError")) {
										pyCurrentExc = append(pyCurrentExc, t111_exc)
										defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
										v_error = t111_exc
										defer func() {
											v_error = pyUnbound
										}()
										_ = pyCall(pyLoadLocal(v__fail, "_fail"), []any{pyLoadLocal(v_error, "error")}, nil)
										return
									}
									panic(t111_exc)
								}()
								v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyAttr(pyCall(pyAttr(pyLoadLocal(v_target, "target"), "stat"), nil, nil), "st_size"))
							}()
						})
						if t109_code == 1 {
							break
						}
					}
				})
				if t104_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_total, "total")})
		})
	}}, "_replace_extension": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t112_bound := pyBind("_replace_extension", []string{"values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t112_bound
		v_values := t112_bound[0]
		v_line := t112_bound[1]
		var v_extension any = pyUnbound
		var v_new_name any = pyUnbound
		var v_parent any = pyUnbound
		var v_stem any = pyUnbound
		var v_target any = pyUnbound
		_ = v_extension
		_ = v_line
		_ = v_new_name
		_ = v_parent
		_ = v_self
		_ = v_stem
		_ = v_target
		_ = v_values
		return pyRunFunc(func() {
			v_target = pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, "replace_extension"}, nil)}, nil)
			v_extension = pySubscript(v_values, pyInt(1))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_extension, "extension"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": replace_extension の拡張子は文字列で書いてください")}, nil))
			}
			v_extension = pyCall(pyAttr(pyLoadLocal(v_extension, "extension"), "removeprefix"), []any{"."}, nil)
			if pyTruthy(pyOr((!pyEq(pyLoadLocal(v_extension, "extension"), pyCall(pyAttr(pyLoadLocal(v_extension, "extension"), "strip"), nil, nil))), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_mark any = pyUnbound
					_ = v_mark
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate("./\\\x00")
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t113_item, t114_ok := it0.next()
								if !t114_ok {
									it0 = nil
									return nil, false
								}
								v_mark = t113_item
								return pyContains(pyLoadLocal(v_extension, "extension"), pyLoadLocal(v_mark, "mark")), true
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
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": replace_extension の拡張子に区切りや点や空白は入れられません")}, nil))
			}
			if pyTruthy(pyOr((!pyTruthy(pyAttr(pyLoadLocal(v_target, "target"), "name"))), func() any {
				return pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name"))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": replace_extension のパスには名前が必要です")}, nil))
			}
			v_stem = pyAttr(pyLoadLocal(v_target, "target"), "stem")
			if pyTruthy(pyAnd((!pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil))), func() any {
				return pyAnd(pyCall(pyAttr(pyAttr(pyLoadLocal(v_target, "target"), "name"), "endswith"), []any{"."}, nil), func() any {
					return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name")))
				})
			})) {
				v_stem = pySubscript(pyAttr(pyLoadLocal(v_target, "target"), "name"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})
			}
			v_new_name = pyCond(pyTruthy(pyLoadLocal(v_extension, "extension")), func() any {
				return pyFStr(pyFStrValue(pyLoadLocal(v_stem, "stem"), 0, ""), ".", pyFStrValue(pyLoadLocal(v_extension, "extension"), 0, ""))
			}, func() any { return pyLoadLocal(v_stem, "stem") })
			v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
			if pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")) {
				panic(pyReturnSignal{value: pyLoadLocal(v_new_name, "new_name")})
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_new_name, "new_name")}, nil)}, nil)})
		})
	}}, "_relative_path": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t115_bound := pyBind("_relative_path", []string{"values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t115_bound
		v_values := t115_bound[0]
		v_line := t115_bound[1]
		var v_start_text any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_line
		_ = v_self
		_ = v_start_text
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, "relative_path"}, nil)
			v_start_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, "relative_path"}, nil)
			if pyTruthy((!pyEq(pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_target_text, "target_text")}, nil), pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_start_text, "start_text")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": relative_path は絶対パス同士か相対パス同士で書いてください")}, nil))
			}
			func() {
				defer func() {
					t117_exc := recover()
					if t117_exc == nil {
						return
					}
					if pyExcMatches(t117_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t117_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": relative_path の 2 つのパスは比べられません")}, nil))
						return
					}
					panic(t117_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "relpath"), []any{pyLoadLocal(v_target_text, "target_text"), pyLoadLocal(v_start_text, "start_text")}, nil)})
			}()
		})
	}}, "_path_expansion3": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t118_bound := pyBind("_path_expansion3", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t118_bound
		v_name := t118_bound[0]
		v_values := t118_bound[1]
		v_line := t118_bound[2]
		var v_common any = pyUnbound
		var v_extension any = pyUnbound
		var v_new_name any = pyUnbound
		var v_normalized any = pyUnbound
		var v_normalized_path any = pyUnbound
		var v_other_normalized any = pyUnbound
		var v_other_text any = pyUnbound
		var v_parent any = pyUnbound
		var v_stem any = pyUnbound
		var v_stripped any = pyUnbound
		var v_suffix_text any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_common
		_ = v_extension
		_ = v_line
		_ = v_name
		_ = v_new_name
		_ = v_normalized
		_ = v_normalized_path
		_ = v_other_normalized
		_ = v_other_text
		_ = v_parent
		_ = v_self
		_ = v_stem
		_ = v_stripped
		_ = v_suffix_text
		_ = v_target
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_target = pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			v_normalized_path = pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_normalized, "normalized")}, nil)
			if pyTruthy(pyEq(v_name, "path_ancestors")) {
				if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
					panic(pyReturnSignal{value: &pyList{items: []any{}}})
				}
				panic(pyReturnSignal{value: func() any {
					var v_parent any = pyUnbound
					_ = v_parent
					var items []any
					t119_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parents"))
					for {
						t120_item, t121_ok := t119_iter.next()
						if !t121_ok {
							break
						}
						v_parent = t120_item
						items = append(items, pyCall(pyBuiltin("str"), []any{pyLoadLocal(v_parent, "parent")}, nil))
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "path_depth")) {
				if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), ".")) {
					panic(pyReturnSignal{value: pyInt(0)})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("len"), []any{func() any {
					var v_part any = pyUnbound
					_ = v_part
					var items []any
					t122_iter := pyIterate(pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "parts"))
					for {
						t123_item, t124_ok := t122_iter.next()
						if !t124_ok {
							break
						}
						v_part = t123_item
						if pyTruthy((!pyEq(pyLoadLocal(v_part, "part"), pyAttr(pyLoadLocal(v_normalized_path, "normalized_path"), "anchor")))) {
							items = append(items, pyLoadLocal(v_part, "part"))
						}
					}
					return &pyList{items: items}
				}()}, nil)})
			}
			if pyTruthy(pyEq(v_name, "path_extensions")) {
				panic(pyReturnSignal{value: func() any {
					var v_suffix any = pyUnbound
					_ = v_suffix
					var items []any
					t125_iter := pyIterate(pyAttr(pyLoadLocal(v_target, "target"), "suffixes"))
					for {
						t126_item, t127_ok := t125_iter.next()
						if !t127_ok {
							break
						}
						v_suffix = t126_item
						if pyTruthy((!pyEq(pyLoadLocal(v_suffix, "suffix"), "."))) {
							items = append(items, pyCall(pyAttr(pyLoadLocal(v_suffix, "suffix"), "removeprefix"), []any{"."}, nil))
						}
					}
					return &pyList{items: items}
				}()})
			}
			if pyTruthy(pyEq(v_name, "strip_extensions")) {
				if pyTruthy(pyOr((!pyTruthy(pyAttr(pyLoadLocal(v_target, "target"), "name"))), func() any {
					return pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name"))
				})) {
					panic(pyReturnSignal{value: pyLoadLocal(v_target_text, "target_text")})
				}
				v_stripped = pyLoadLocal(v_target, "target")
				for pyTruthy(pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_stripped, "stripped")}, nil)) {
					t129_code := pyRunLoopBody(func() {
						v_stripped = pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "with_suffix"), []any{""}, nil)
					})
					if t129_code == 1 {
						break
					}
				}
				if pyTruthy(pyAnd(pyCall(pyAttr(pyAttr(pyLoadLocal(v_stripped, "stripped"), "name"), "endswith"), []any{"."}, nil), func() any {
					return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_stripped, "stripped"), "name")))
				})) {
					v_stripped = pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "with_name"), []any{pySubscript(pyAttr(pyLoadLocal(v_stripped, "stripped"), "name"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})}, nil)
				}
				v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_stripped, "stripped"), "parent")}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return pyAttr(pyLoadLocal(v_stripped, "stripped"), "name") }, func() any {
					return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyAttr(pyLoadLocal(v_stripped, "stripped"), "name")}, nil)}, nil)
				})})
			}
			if pyTruthy(pyEq(v_name, "is_relative_path")) {
				panic(pyReturnSignal{value: (!pyTruthy(pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)))})
			}
			if pyTruthy(pyEq(v_name, "is_hidden_path")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("any"), []any{func() any {
					var v_part any = pyUnbound
					_ = v_part
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyAttr(pyLoadLocal(v_target, "target"), "parts"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t130_item, t131_ok := it0.next()
								if !t131_ok {
									it0 = nil
									return nil, false
								}
								v_part = t130_item
								return pyAnd(pyCall(pyAttr(pyLoadLocal(v_part, "part"), "startswith"), []any{"."}, nil), func() any { return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyLoadLocal(v_part, "part"))) }), true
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
			}
			if pyTruthy(pyEq(v_name, "has_extension")) {
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(1))) {
					panic(pyReturnSignal{value: pyCall(pyBuiltin("bool"), []any{pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil)}, nil)})
				}
				v_extension = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_extension, "extension"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": has_extension の拡張子は文字列で書いてください")}, nil))
				}
				v_extension = pyCall(pyAttr(pyLoadLocal(v_extension, "extension"), "removeprefix"), []any{"."}, nil)
				if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_extension, "extension"))), func() any {
					return pyOr((!pyEq(pyLoadLocal(v_extension, "extension"), pyCall(pyAttr(pyLoadLocal(v_extension, "extension"), "strip"), nil, nil))), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_mark any = pyUnbound
							_ = v_mark
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate("./\\\x00")
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t132_item, t133_ok := it0.next()
										if !t133_ok {
											it0 = nil
											return nil, false
										}
										v_mark = t132_item
										return pyContains(pyLoadLocal(v_extension, "extension"), pyLoadLocal(v_mark, "mark")), true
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
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": has_extension の拡張子に区切りや点や空白は入れられません")}, nil))
				}
				panic(pyReturnSignal{value: pyEq(pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil), pyFStr(".", pyFStrValue(pyLoadLocal(v_extension, "extension"), 0, "")))})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_same_path", "is_path_inside", "common_path"}}, v_name)) {
				v_other_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_other_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)
				if pyTruthy(pyEq(v_name, "common_path")) {
					if pyTruthy((!pyEq(pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_target_text, "target_text")}, nil), pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": common_path は絶対パス同士か相対パス同士で書いてください")}, nil))
					}
					func() {
						defer func() {
							t135_exc := recover()
							if t135_exc == nil {
								return
							}
							if pyExcMatches(t135_exc, pyBuiltin("ValueError")) {
								pyCurrentExc = append(pyCurrentExc, t135_exc)
								defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": common_path の 2 つのパスは比べられません")}, nil))
								return
							}
							panic(t135_exc)
						}()
						v_common = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "commonpath"), []any{&pyList{items: []any{pyLoadLocal(v_normalized, "normalized"), pyLoadLocal(v_other_normalized, "other_normalized")}}}, nil)
					}()
					panic(pyReturnSignal{value: pyOr(pyLoadLocal(v_common, "common"), func() any { return "." })})
				}
				if pyTruthy((!pyEq(pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_target_text, "target_text")}, nil), pyCall(pyAttr(v_self, "_is_absolute_path_text"), []any{pyLoadLocal(v_other_text, "other_text")}, nil)))) {
					panic(pyReturnSignal{value: false})
				}
				if pyTruthy(pyEq(v_name, "is_same_path")) {
					panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_normalized, "normalized"), pyLoadLocal(v_other_normalized, "other_normalized"))})
				}
				if pyTruthy(pyEq(pyLoadLocal(v_normalized, "normalized"), pyLoadLocal(v_other_normalized, "other_normalized"))) {
					panic(pyReturnSignal{value: false})
				}
				func() {
					defer func() {
						t137_exc := recover()
						if t137_exc == nil {
							return
						}
						if pyExcMatches(t137_exc, pyBuiltin("ValueError")) {
							pyCurrentExc = append(pyCurrentExc, t137_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t137_exc)
					}()
					v_common = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "commonpath"), []any{&pyList{items: []any{pyLoadLocal(v_normalized, "normalized"), pyLoadLocal(v_other_normalized, "other_normalized")}}}, nil)
				}()
				if pyTruthy(pyEq(pyLoadLocal(v_other_normalized, "other_normalized"), ".")) {
					panic(pyReturnSignal{value: pyAnd((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_normalized, "normalized"), "startswith"), []any{pyBinOp("+", "..", pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "sep"))}, nil))), func() any { return (!pyEq(pyLoadLocal(v_normalized, "normalized"), "..")) })})
				}
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_common, "common"), pyLoadLocal(v_other_normalized, "other_normalized"))})
			}
			if pyTruthy(pyEq(v_name, "with_path_name")) {
				v_new_name = pySubscript(v_values, pyInt(1))
				if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_new_name, "new_name"), pyBuiltin("str")}, nil)))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": with_path_name の名前は文字列で書いてください")}, nil))
				}
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_new_name, "new_name"), "strip"), nil, nil))), func() any {
					return pyOr(pyContains(&pyTuple{items: []any{".", ".."}}, pyLoadLocal(v_new_name, "new_name")), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_mark any = pyUnbound
							_ = v_mark
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate("/\\\x00")
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t138_item, t139_ok := it0.next()
										if !t139_ok {
											it0 = nil
											return nil, false
										}
										v_mark = t138_item
										return pyContains(pyLoadLocal(v_new_name, "new_name"), pyLoadLocal(v_mark, "mark")), true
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
					})
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": with_path_name の名前に区切りは入れられません")}, nil))
				}
				if pyTruthy(pyOr((!pyTruthy(pyAttr(pyLoadLocal(v_target, "target"), "name"))), func() any {
					return pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name"))
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": with_path_name のパスには名前が必要です")}, nil))
				}
				v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
				panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return pyLoadLocal(v_new_name, "new_name") }, func() any {
					return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_new_name, "new_name")}, nil)}, nil)
				})})
			}
			v_suffix_text = pySubscript(v_values, pyInt(1))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_suffix_text, "suffix_text"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": add_path_suffix の付け足す部分は文字列で書いてください")}, nil))
			}
			if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_suffix_text, "suffix_text"))), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_mark any = pyUnbound
					_ = v_mark
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate("/\\\x00")
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t140_item, t141_ok := it0.next()
								if !t141_ok {
									it0 = nil
									return nil, false
								}
								v_mark = t140_item
								return pyContains(pyLoadLocal(v_suffix_text, "suffix_text"), pyLoadLocal(v_mark, "mark")), true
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
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": add_path_suffix の付け足す部分に区切りは入れられません")}, nil))
			}
			if pyTruthy(pyOr((!pyTruthy(pyAttr(pyLoadLocal(v_target, "target"), "name"))), func() any {
				return pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name"))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": add_path_suffix のパスには名前が必要です")}, nil))
			}
			v_stem = pyAttr(pyLoadLocal(v_target, "target"), "stem")
			v_extension = pyCall(pyLoadGlobal(asl__evaluator_file__path_suffix, "_path_suffix"), []any{pyLoadLocal(v_target, "target")}, nil)
			if pyTruthy(pyAnd((!pyTruthy(pyLoadLocal(v_extension, "extension"))), func() any {
				return pyAnd(pyCall(pyAttr(pyAttr(pyLoadLocal(v_target, "target"), "name"), "endswith"), []any{"."}, nil), func() any {
					return (!pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name")))
				})
			})) {
				v_stem = pySubscript(pyAttr(pyLoadLocal(v_target, "target"), "name"), &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil})
			}
			v_new_name = pyFStr(pyFStrValue(pyLoadLocal(v_stem, "stem"), 0, ""), pyFStrValue(pyLoadLocal(v_suffix_text, "suffix_text"), 0, ""), pyFStrValue(pyLoadLocal(v_extension, "extension"), 0, ""))
			v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return pyLoadLocal(v_new_name, "new_name") }, func() any {
				return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_new_name, "new_name")}, nil)}, nil)
			})})
		})
	}}, "_path_expansion4": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t142_bound := pyBind("_path_expansion4", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t142_bound
		v_name := t142_bound[0]
		v_values := t142_bound[1]
		v_line := t142_bound[2]
		var v_folder_text any = pyUnbound
		var v_new_name any = pyUnbound
		var v_normalized any = pyUnbound
		var v_parent any = pyUnbound
		var v_prefix_text any = pyUnbound
		var v_target any = pyUnbound
		var v_target_text any = pyUnbound
		_ = v_folder_text
		_ = v_line
		_ = v_name
		_ = v_new_name
		_ = v_normalized
		_ = v_parent
		_ = v_prefix_text
		_ = v_self
		_ = v_target
		_ = v_target_text
		_ = v_values
		return pyRunFunc(func() {
			v_target_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			v_target = pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
			if pyTruthy(pyEq(v_name, "absolute_path")) {
				if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_target_text, "target_text"), "startswith"), []any{&pyTuple{items: []any{"/", "\\"}}}, nil), func() any {
					return (!pyTruthy(pyCall(pyAttr(pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_target_text, "target_text")}, nil), "is_absolute"), nil, nil)))
				})) {
					panic(pyReturnSignal{value: pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "abspath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "split_path")) {
				v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
				panic(pyReturnSignal{value: &pyList{items: []any{pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return "" }, func() any { return pyLoadLocal(v_parent, "parent") }), pyAttr(pyLoadLocal(v_target, "target"), "name")}}})
			}
			if pyTruthy(pyEq(v_name, "is_path_root")) {
				v_normalized = pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_target_text, "target_text")}, nil)
				panic(pyReturnSignal{value: pyOr(pyContains(&pyTuple{items: []any{"/", "\\"}}, pyLoadLocal(v_normalized, "normalized")), func() any {
					return pyAnd(pyCall(pyBuiltin("bool"), []any{pyAttr(pyLoadLocal(v_target, "target"), "anchor")}, nil), func() any {
						return pyEq(pyLoadLocal(v_normalized, "normalized"), pyAttr(pyLoadLocal(v_target, "target"), "anchor"))
					})
				})})
			}
			if pyTruthy(pyOr((!pyTruthy(pyAttr(pyLoadLocal(v_target, "target"), "name"))), func() any {
				return pyContains(&pyTuple{items: []any{".", ".."}}, pyAttr(pyLoadLocal(v_target, "target"), "name"))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のパスには名前が必要です")}, nil))
			}
			if pyTruthy(pyEq(v_name, "with_path_folder")) {
				v_folder_text = pyCall(pyAttr(v_self, "_require_path"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy(pyEq(pyCall(pyAttr(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "path"), "normpath"), []any{pyLoadLocal(v_folder_text, "folder_text")}, nil), ".")) {
					panic(pyReturnSignal{value: pyAttr(pyLoadLocal(v_target, "target"), "name")})
				}
				panic(pyReturnSignal{value: pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_folder_text, "folder_text"), pyAttr(pyLoadLocal(v_target, "target"), "name")}, nil)}, nil)})
			}
			v_prefix_text = pySubscript(v_values, pyInt(1))
			if pyTruthy((!pyTruthy(pyCall(pyBuiltin("isinstance"), []any{pyLoadLocal(v_prefix_text, "prefix_text"), pyBuiltin("str")}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": add_path_prefix の付け足す部分は文字列で書いてください")}, nil))
			}
			if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_prefix_text, "prefix_text"))), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_mark any = pyUnbound
					_ = v_mark
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate("/\\\x00")
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t143_item, t144_ok := it0.next()
								if !t144_ok {
									it0 = nil
									return nil, false
								}
								v_mark = t143_item
								return pyContains(pyLoadLocal(v_prefix_text, "prefix_text"), pyLoadLocal(v_mark, "mark")), true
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
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": add_path_prefix の付け足す部分に区切りは入れられません")}, nil))
			}
			v_parent = pyCall(pyBuiltin("str"), []any{pyAttr(pyLoadLocal(v_target, "target"), "parent")}, nil)
			v_new_name = pyFStr(pyFStrValue(pyLoadLocal(v_prefix_text, "prefix_text"), 0, ""), pyFStrValue(pyAttr(pyLoadLocal(v_target, "target"), "name"), 0, ""))
			panic(pyReturnSignal{value: pyCond(pyTruthy(pyEq(pyLoadLocal(v_parent, "parent"), ".")), func() any { return pyLoadLocal(v_new_name, "new_name") }, func() any {
				return pyCall(pyBuiltin("str"), []any{pyCall(pyLoadGlobal(asl__evaluator_file_Path, "Path"), []any{pyLoadLocal(v_parent, "parent"), pyLoadLocal(v_new_name, "new_name")}, nil)}, nil)
			})})
		})
	}}, "_list_entries_by_kind": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t145_bound := pyBind("_list_entries_by_kind", []string{"name", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t145_bound
		v_name := t145_bound[0]
		v_path := t145_bound[1]
		v_path_text := t145_bound[2]
		v_line := t145_bound[3]
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		_ = v_entries
		_ = v_error
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t147_exc := recover()
					if t147_exc == nil {
						return
					}
					if pyExcMatches(t147_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t147_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t147_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t147_exc)
				}()
				v_entries = pyCall(pyBuiltin("list"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)
			}()
			if pyTruthy(pyEq(v_name, "list_folders")) {
				panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t148_item, t149_ok := it0.next()
								if !t149_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t148_item
								if !(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_dir"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) }))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("sorted"), []any{func() any {
				var v_entry any = pyUnbound
				_ = v_entry
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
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
							v_entry = t150_item
							if !(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) }))) {
								continue
							}
							return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
	}}, "_file_expansion4": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t152_bound := pyBind("_file_expansion4", []string{"name", "path", "path_text", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t152_bound
		v_name := t152_bound[0]
		v_path := t152_bound[1]
		v_path_text := t152_bound[2]
		v_line := t152_bound[3]
		var v_best any = pyUnbound
		var v_best_size any = pyUnbound
		var v_entries any = pyUnbound
		var v_error any = pyUnbound
		var v_pick any = pyUnbound
		var v_pick_size any = pyUnbound
		_ = v_best
		_ = v_best_size
		_ = v_entries
		_ = v_error
		_ = v_line
		_ = v_name
		_ = v_path
		_ = v_path_text
		_ = v_pick
		_ = v_pick_size
		_ = v_self
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_name, "is_symlink_path")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_path, "is_symlink"), nil, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_empty_file")) {
				func() {
					defer func() {
						t154_exc := recover()
						if t154_exc == nil {
							return
						}
						if pyExcMatches(t154_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t154_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t154_exc)
					}()
					panic(pyReturnSignal{value: pyAnd(pyCall(pyAttr(v_path, "is_file"), nil, nil), func() any {
						return pyAnd((!pyTruthy(pyCall(pyAttr(v_path, "is_symlink"), nil, nil))), func() any { return pyEq(pyAttr(pyCall(pyAttr(v_path, "stat"), nil, nil), "st_size"), pyInt(0)) })
					})})
				}()
			}
			if pyTruthy(pyEq(v_name, "is_empty_folder")) {
				if pyTruthy(pyOr((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil))), func() any { return pyCall(pyAttr(v_path, "is_symlink"), nil, nil) })) {
					panic(pyReturnSignal{value: false})
				}
				func() {
					defer func() {
						t156_exc := recover()
						if t156_exc == nil {
							return
						}
						if pyExcMatches(t156_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t156_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
						}
						panic(t156_exc)
					}()
					panic(pyReturnSignal{value: (!pyTruthy(pyCall(pyBuiltin("any"), []any{pyCall(pyAttr(v_path, "iterdir"), nil, nil)}, nil)))})
				}()
			}
			if pyTruthy(pyEq(v_name, "read_link")) {
				if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_symlink"), nil, nil)))) {
					if pyTruthy(pyCall(pyAttr(v_path, "exists"), nil, nil)) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": リンク先を読めません（リンクではありません）: ", pyFStrValue(v_path_text, 0, ""))}, nil))
					}
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				func() {
					defer func() {
						t158_exc := recover()
						if t158_exc == nil {
							return
						}
						if pyExcMatches(t158_exc, pyBuiltin("OSError")) {
							pyCurrentExc = append(pyCurrentExc, t158_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							v_error = t158_exc
							defer func() {
								v_error = pyUnbound
							}()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": リンク先を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
							return
						}
						panic(t158_exc)
					}()
					panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_file_os, "os"), "readlink"), []any{v_path}, nil)})
				}()
			}
			if pyTruthy((!pyTruthy(pyCall(pyAttr(v_path, "is_dir"), nil, nil)))) {
				if pyTruthy(pyOr(pyCall(pyAttr(v_path, "is_symlink"), nil, nil), func() any { return pyCall(pyAttr(v_path, "exists"), nil, nil) })) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダではありません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
				}
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダが見つかりません: ", pyFStrValue(v_path_text, 0, ""))}, nil))
			}
			func() {
				defer func() {
					t160_exc := recover()
					if t160_exc == nil {
						return
					}
					if pyExcMatches(t160_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t160_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t160_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": フォルダの一覧を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t160_exc)
				}()
				v_entries = func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var items []any
					t161_iter := pyIterate(pyCall(pyAttr(v_path, "iterdir"), nil, nil))
					for {
						t162_item, t163_ok := t161_iter.next()
						if !t163_ok {
							break
						}
						v_entry = t162_item
						if pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_file"), nil, nil), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "is_symlink"), nil, nil))) })) {
							items = append(items, pyLoadLocal(v_entry, "entry"))
						}
					}
					return &pyList{items: items}
				}()
			}()
			if pyTruthy((!pyTruthy(pyLoadLocal(v_entries, "entries")))) {
				panic(pyReturnSignal{value: nil})
			}
			func() {
				defer func() {
					t165_exc := recover()
					if t165_exc == nil {
						return
					}
					if pyExcMatches(t165_exc, pyBuiltin("OSError")) {
						pyCurrentExc = append(pyCurrentExc, t165_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						v_error = t165_exc
						defer func() {
							v_error = pyUnbound
						}()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_file_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ファイルの情報を読めません: ", pyFStrValue(v_path_text, 0, ""), " (", pyFStrValue(pyLoadLocal(v_error, "error"), 0, ""), ")")}, nil))
						return
					}
					panic(t165_exc)
				}()
				if pyTruthy(pyContains(&pyTuple{items: []any{"newest_file", "oldest_file"}}, v_name)) {
					v_pick = pyCond(pyTruthy(pyEq(v_name, "newest_file")), func() any { return pyBuiltin("max") }, func() any { return pyBuiltin("min") })
					v_best = pyCall(pyLoadLocal(v_pick, "pick"), []any{func() any {
						var v_entry any = pyUnbound
						_ = v_entry
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t166_item, t167_ok := it0.next()
									if !t167_ok {
										it0 = nil
										return nil, false
									}
									v_entry = t166_item
									return pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_mtime"), true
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
					panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{func() any {
						var v_entry any = pyUnbound
						_ = v_entry
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t168_item, t169_ok := it0.next()
									if !t169_ok {
										it0 = nil
										return nil, false
									}
									v_entry = t168_item
									if !(pyTruthy(pyEq(pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_mtime"), pyLoadLocal(v_best, "best")))) {
										continue
									}
									return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
				}
				v_pick_size = pyCond(pyTruthy(pyEq(v_name, "largest_file")), func() any { return pyBuiltin("max") }, func() any { return pyBuiltin("min") })
				v_best_size = pyCall(pyLoadLocal(v_pick_size, "pick_size"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t170_item, t171_ok := it0.next()
								if !t171_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t170_item
								return pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size"), true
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
				panic(pyReturnSignal{value: pyCall(pyBuiltin("min"), []any{func() any {
					var v_entry any = pyUnbound
					_ = v_entry
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_entries, "entries"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t172_item, t173_ok := it0.next()
								if !t173_ok {
									it0 = nil
									return nil, false
								}
								v_entry = t172_item
								if !(pyTruthy(pyEq(pyAttr(pyCall(pyAttr(pyLoadLocal(v_entry, "entry"), "stat"), nil, nil), "st_size"), pyLoadLocal(v_best_size, "best_size")))) {
									continue
								}
								return pyAttr(pyLoadLocal(v_entry, "entry"), "name"), true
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
			}()
		})
	}}}, t1_classVars)
	asl__evaluator_file__FileMixin = t174_class
}
