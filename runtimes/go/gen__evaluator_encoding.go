// 📌 生成コード: src/asl/_evaluator_encoding.py から gen.py で変換（手編集しない）
package main

var asl__evaluator_encoding_AslRuntimeError any = pyUnbound
var asl__evaluator_encoding__BASE32_CROCKFORD_ALPHABET any = pyUnbound
var asl__evaluator_encoding__BASE36_ALPHABET any = pyUnbound
var asl__evaluator_encoding__BASE45_ALPHABET any = pyUnbound
var asl__evaluator_encoding__BASE58_ALPHABET any = pyUnbound
var asl__evaluator_encoding__BASE58_LIMIT any = pyUnbound
var asl__evaluator_encoding__BASE62_ALPHABET any = pyUnbound
var asl__evaluator_encoding__BASE91_ALPHABET any = pyUnbound
var asl__evaluator_encoding__ENCODING_LIMIT any = pyUnbound
var asl__evaluator_encoding__EncodingMixin any = pyUnbound
var asl__evaluator_encoding__URL_SAFE any = pyUnbound
var asl__evaluator_encoding__XX_ALPHABET any = pyUnbound
var asl__evaluator_encoding__Z85_ALPHABET any = pyUnbound
var asl__evaluator_encoding_base64 any = pyUnbound
var asl__evaluator_encoding_binascii any = pyUnbound
var asl__evaluator_encoding_hashlib any = pyUnbound
var asl__evaluator_encoding_hmac any = pyUnbound
var asl__evaluator_encoding_html any = pyUnbound
var asl__evaluator_encoding_quote_plus any = pyUnbound
var asl__evaluator_encoding_zlib any = pyUnbound

func aslInit__evaluator_encoding() {
	__name__ := "asl._evaluator_encoding"
	_ = __name__
	asl__evaluator_encoding_base64 = pyModuleOf("base64")
	asl__evaluator_encoding_binascii = pyModuleOf("binascii")
	asl__evaluator_encoding_hashlib = pyModuleOf("hashlib")
	asl__evaluator_encoding_hmac = pyModuleOf("hmac")
	asl__evaluator_encoding_html = pyModuleOf("html")
	asl__evaluator_encoding_zlib = pyModuleOf("zlib")
	asl__evaluator_encoding_quote_plus = pyAttr(pyModuleOf("urllib.parse"), "quote_plus")
	asl__evaluator_encoding__BASE32_CROCKFORD_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE32_CROCKFORD_ALPHABET, "_BASE32_CROCKFORD_ALPHABET")
	asl__evaluator_encoding__BASE36_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE36_ALPHABET, "_BASE36_ALPHABET")
	asl__evaluator_encoding__BASE45_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE45_ALPHABET, "_BASE45_ALPHABET")
	asl__evaluator_encoding__BASE58_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE58_ALPHABET, "_BASE58_ALPHABET")
	asl__evaluator_encoding__BASE58_LIMIT = pyLoadGlobal(asl__evaluator_common__BASE58_LIMIT, "_BASE58_LIMIT")
	asl__evaluator_encoding__BASE62_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE62_ALPHABET, "_BASE62_ALPHABET")
	asl__evaluator_encoding__BASE91_ALPHABET = pyLoadGlobal(asl__evaluator_common__BASE91_ALPHABET, "_BASE91_ALPHABET")
	asl__evaluator_encoding__ENCODING_LIMIT = pyLoadGlobal(asl__evaluator_common__ENCODING_LIMIT, "_ENCODING_LIMIT")
	asl__evaluator_encoding__URL_SAFE = pyLoadGlobal(asl__evaluator_common__URL_SAFE, "_URL_SAFE")
	asl__evaluator_encoding__XX_ALPHABET = pyLoadGlobal(asl__evaluator_common__XX_ALPHABET, "_XX_ALPHABET")
	asl__evaluator_encoding__Z85_ALPHABET = pyLoadGlobal(asl__evaluator_common__Z85_ALPHABET, "_Z85_ALPHABET")
	asl__evaluator_encoding_AslRuntimeError = pyLoadGlobal(asl__evaluator_common_AslRuntimeError, "AslRuntimeError")
	t1_classVars := map[string]any{}
	t389_class := pyMakeClass("_EncodingMixin", []any{}, map[string]*pyMethod{"_encoding_builtin": &pyMethod{kind: "instance", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_self := self
		t2_bound := pyBind("_encoding_builtin", []string{"name", "values", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t2_bound
		v_name := t2_bound[0]
		v_values := t2_bound[1]
		v_line := t2_bound[2]
		var v_actual any = pyUnbound
		var v_algorithm any = pyUnbound
		var v_algorithm_name any = pyUnbound
		var v_algorithms any = pyUnbound
		var v_allowed any = pyUnbound
		var v_char any = pyUnbound
		var v_chosen any = pyUnbound
		var v_data any = pyUnbound
		var v_digest any = pyUnbound
		var v_digits any = pyUnbound
		var v_digits_by_algorithm any = pyUnbound
		var v_expected any = pyUnbound
		var v_index any = pyUnbound
		var v_key any = pyUnbound
		var v_kind any = pyUnbound
		var v_length any = pyUnbound
		var v_limits any = pyUnbound
		var v_named any = pyUnbound
		var v_pieces any = pyUnbound
		var v_result any = pyUnbound
		var v_shift any = pyUnbound
		var v_stripped any = pyUnbound
		var v_text any = pyUnbound
		var v_total any = pyUnbound
		var v_value any = pyUnbound
		_ = v_actual
		_ = v_algorithm
		_ = v_algorithm_name
		_ = v_algorithms
		_ = v_allowed
		_ = v_char
		_ = v_chosen
		_ = v_data
		_ = v_digest
		_ = v_digits
		_ = v_digits_by_algorithm
		_ = v_expected
		_ = v_index
		_ = v_key
		_ = v_kind
		_ = v_length
		_ = v_limits
		_ = v_line
		_ = v_name
		_ = v_named
		_ = v_pieces
		_ = v_result
		_ = v_self
		_ = v_shift
		_ = v_stripped
		_ = v_text
		_ = v_total
		_ = v_value
		_ = v_values
		return pyRunFunc(func() {
			v_text = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(0)), v_line, v_name}, nil)
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_text, "text")}, nil), pyLoadGlobal(asl__evaluator_encoding__ENCODING_LIMIT, "_ENCODING_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__ENCODING_LIMIT, "_ENCODING_LIMIT"), 0, ""), " 文字までです")}, nil))
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"hash_shake128", "hash_shake256"}}, v_name)) {
				v_length = pyInt(32)
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))) {
					v_length = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "バイト数"}, nil)
				}
				if pyTruthy((!pyTruthy(func() bool {
					t3_cmp := pyInt(1)
					t4_cmp := pyLoadLocal(v_length, "length")
					if !pyCompareOp("<=", t3_cmp, t4_cmp) {
						return false
					}
					t5_cmp := pyInt(512)
					if !pyCompareOp("<=", t4_cmp, t5_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のバイト数は 1 から 512 までで書いてください")}, nil))
				}
				v_algorithm = pyCond(pyTruthy(pyEq(v_name, "hash_shake128")), func() any { return pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "shake_128") }, func() any { return pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "shake_256") })
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyLoadLocal(v_algorithm, "algorithm"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "hexdigest"), []any{pyLoadLocal(v_length, "length")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"hash_md5", "hash_sha1", "hash_sha224", "hash_sha256", "hash_sha384", "hash_sha512", "hash_sha3_256", "hash_sha3_512", "hash_sha3_224", "hash_sha3_384", "hash_blake2s", "hash_blake2b", "hash_sha512_224", "hash_sha512_256"}}, v_name)) {
				v_algorithm = pySubscript(pyDictLiteral("hash_md5", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t6_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t6_bound
					v_data := t6_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "md5"), []any{v_data}, pyKwargs("usedforsecurity", false))})
					})
				}}, "hash_sha1", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t7_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t7_bound
					v_data := t7_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha1"), []any{v_data}, pyKwargs("usedforsecurity", false))})
					})
				}}, "hash_sha224", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha224"), "hash_sha256", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha256"), "hash_sha384", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha384"), "hash_sha512", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha512"), "hash_sha3_256", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_256"), "hash_sha3_512", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_512"), "hash_sha3_224", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_224"), "hash_sha3_384", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_384"), "hash_blake2s", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "blake2s"), "hash_blake2b", pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "blake2b"), "hash_sha512_224", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t8_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t8_bound
					v_data := t8_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "new"), []any{"sha512_224", v_data}, nil)})
					})
				}}, "hash_sha512_256", &pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t9_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t9_bound
					v_data := t9_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "new"), []any{"sha512_256", v_data}, nil)})
					})
				}}), v_name)
				panic(pyReturnSignal{value: pyCall(pyAttr(pyCall(pyLoadLocal(v_algorithm, "algorithm"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "hexdigest"), nil, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"hmac_md5", "hmac_sha1", "hmac_sha224", "hmac_sha256", "hmac_sha384", "hmac_sha512", "hmac_sha3_256", "hmac_sha3_512", "hmac_sha3_224", "hmac_sha3_384", "hmac_sha512_224", "hmac_sha512_256", "hmac_blake2s", "hmac_blake2b", "hmac_matches"}}, v_name)) {
				v_key = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				if pyTruthy((!pyTruthy(pyLoadLocal(v_key, "key")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の鍵は空でない文字列で書いてください")}, nil))
				}
				if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_key, "key")}, nil), pyLoadGlobal(asl__evaluator_encoding__ENCODING_LIMIT, "_ENCODING_LIMIT"))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の鍵は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__ENCODING_LIMIT, "_ENCODING_LIMIT"), 0, ""), " 文字までです")}, nil))
				}
				v_algorithms = pyDictLiteral("md5", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t10_bound := pyBind("<lambda>", []string{"data"}, []any{[]byte("")}, []string{}, []any{}, args, kwargs)
					_ = t10_bound
					v_data := t10_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "md5"), []any{v_data}, pyKwargs("usedforsecurity", false))})
					})
				}}, pyInt(32)}}, "sha1", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t11_bound := pyBind("<lambda>", []string{"data"}, []any{[]byte("")}, []string{}, []any{}, args, kwargs)
					_ = t11_bound
					v_data := t11_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha1"), []any{v_data}, pyKwargs("usedforsecurity", false))})
					})
				}}, pyInt(40)}}, "sha224", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha224"), pyInt(56)}}, "sha256", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha256"), pyInt(64)}}, "sha384", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha384"), pyInt(96)}}, "sha512", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha512"), pyInt(128)}}, "sha3_256", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_256"), pyInt(64)}}, "sha3_512", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_512"), pyInt(128)}}, "sha3_224", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_224"), pyInt(56)}}, "sha3_384", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_384"), pyInt(96)}}, "sha512_224", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t12_bound := pyBind("<lambda>", []string{"data"}, []any{[]byte("")}, []string{}, []any{}, args, kwargs)
					_ = t12_bound
					v_data := t12_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "new"), []any{"sha512_224", v_data}, nil)})
					})
				}}, pyInt(56)}}, "sha512_256", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t13_bound := pyBind("<lambda>", []string{"data"}, []any{[]byte("")}, []string{}, []any{}, args, kwargs)
					_ = t13_bound
					v_data := t13_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "new"), []any{"sha512_256", v_data}, nil)})
					})
				}}, pyInt(64)}}, "blake2s", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "blake2s"), pyInt(64)}}, "blake2b", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "blake2b"), pyInt(128)}})
				if pyTruthy(pyEq(v_name, "hmac_matches")) {
					v_algorithm_name = "sha256"
					if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(4))) {
						v_algorithm_name = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(3)), v_line, v_name}, nil)
					}
					v_chosen = pyCall(pyAttr(pyLoadLocal(v_algorithms, "algorithms"), "get"), []any{pyLoadLocal(v_algorithm_name, "algorithm_name")}, nil)
					if pyTruthy(pyIs(pyLoadLocal(v_chosen, "chosen"), nil)) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"sha512_224\" / \"sha512_256\" / \"blake2s\" / \"blake2b\" のどれかで書いてください")}, nil))
					}
					t14_unpack := pyUnpack(pyLoadLocal(v_chosen, "chosen"), 2)
					v_digest = t14_unpack[0]
					v_digits = t14_unpack[1]
					v_expected = pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil), "strip"), nil, nil), "lower"), nil, nil)
					if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_expected, "expected")}, nil), pyLoadLocal(v_digits, "digits"))), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_expected, "expected"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t15_item, t16_ok := it0.next()
										if !t16_ok {
											it0 = nil
											return nil, false
										}
										v_char = t15_item
										return (!pyContains("0123456789abcdef", pyLoadLocal(v_char, "char"))), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の値は ", pyFStrValue(pyLoadLocal(v_algorithm_name, "algorithm_name"), 0, ""), " の ", pyFStrValue(pyLoadLocal(v_digits, "digits"), 0, ""), " 桁の16 進数で書いてください")}, nil))
					}
				} else {
					t17_unpack := pyUnpack(pySubscript(pyLoadLocal(v_algorithms, "algorithms"), pyCall(pyAttr(v_name, "removeprefix"), []any{"hmac_"}, nil)), 2)
					v_digest = t17_unpack[0]
					v_digits = t17_unpack[1]
					v_expected = nil
				}
				v_actual = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hmac, "hmac"), "new"), []any{pyCall(pyAttr(pyLoadLocal(v_key, "key"), "encode"), []any{"utf-8"}, nil), pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), pyLoadLocal(v_digest, "digest")}, nil), "hexdigest"), nil, nil)
				if pyTruthy(pyIs(pyLoadLocal(v_expected, "expected"), nil)) {
					panic(pyReturnSignal{value: pyLoadLocal(v_actual, "actual")})
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hmac, "hmac"), "compare_digest"), []any{pyLoadLocal(v_actual, "actual"), pyLoadLocal(v_expected, "expected")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"checksum_crc32", "checksum_adler32", "checksum_fnv1a_32", "checksum_fnv1a_64", "checksum_djb2", "checksum_fnv1_32", "checksum_fnv1_64", "checksum_sdbm", "checksum_jenkins_32", "checksum_bkdr", "checksum_crc32c", "checksum_elf", "checksum_ap", "checksum_js"}}, v_name)) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_checksum_value"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), pySubscript(pyDictLiteral("checksum_crc32", "crc32", "checksum_adler32", "adler32", "checksum_fnv1a_32", "fnv1a32", "checksum_fnv1a_64", "fnv1a64", "checksum_djb2", "djb2", "checksum_fnv1_32", "fnv132", "checksum_fnv1_64", "fnv164", "checksum_sdbm", "sdbm", "checksum_jenkins_32", "jenkins32", "checksum_bkdr", "bkdr", "checksum_crc32c", "crc32c", "checksum_elf", "elf", "checksum_ap", "ap", "checksum_js", "js"), v_name)}, nil)})
			}
			if pyTruthy(pyEq(v_name, "checksum_matches")) {
				v_expected = pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "比べる数"}, nil)
				v_kind = "crc32"
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(3))) {
					v_kind = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
				}
				v_limits = pyDictLiteral("crc32", pyInt(4294967295), "adler32", pyInt(4294967295), "fnv1a32", pyInt(4294967295), "fnv1a64", pyIntStr("18446744073709551615"), "djb2", pyInt(4294967295), "fnv132", pyInt(4294967295), "fnv164", pyIntStr("18446744073709551615"), "sdbm", pyInt(4294967295), "jenkins32", pyInt(4294967295), "bkdr", pyInt(4294967295), "crc32c", pyInt(4294967295), "elf", pyInt(4294967295), "ap", pyInt(4294967295), "js", pyInt(4294967295))
				if pyTruthy((!pyContains(pyLoadLocal(v_limits, "limits"), pyLoadLocal(v_kind, "kind")))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の種類は \"crc32\" / \"adler32\" / \"fnv1a32\" / \"fnv1a64\" / \"djb2\" / \"fnv132\" / \"fnv164\" / \"sdbm\" / \"jenkins32\" / \"bkdr\" / \"crc32c\" / \"elf\" / \"ap\" / \"js\" のどれかで書いてください")}, nil))
				}
				if pyTruthy((!pyTruthy(func() bool {
					t18_cmp := pyInt(0)
					t19_cmp := pyLoadLocal(v_expected, "expected")
					if !pyCompareOp("<=", t18_cmp, t19_cmp) {
						return false
					}
					t20_cmp := pySubscript(pyLoadLocal(v_limits, "limits"), pyLoadLocal(v_kind, "kind"))
					if !pyCompareOp("<=", t19_cmp, t20_cmp) {
						return false
					}
					return true
				}()))) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の比べる数は 0 から ", pyFStrValue(pySubscript(pyLoadLocal(v_limits, "limits"), pyLoadLocal(v_kind, "kind")), 0, ""), " までで書いてください")}, nil))
				}
				v_actual = pyCall(pyAttr(v_self, "_checksum_value"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), pyLoadLocal(v_kind, "kind")}, nil)
				panic(pyReturnSignal{value: pyEq(pyLoadLocal(v_actual, "actual"), pyLoadLocal(v_expected, "expected"))})
			}
			if pyTruthy(pyEq(v_name, "hash_matches")) {
				v_expected = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
				v_stripped = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_expected, "expected"), "strip"), nil, nil), "lower"), nil, nil)
				v_named = pyDictLiteral("md5", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t21_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t21_bound
					v_data := t21_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "md5"), []any{v_data}, pyKwargs("usedforsecurity", false))})
					})
				}}, pyInt(32)}}, "sha1", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t22_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t22_bound
					v_data := t22_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha1"), []any{v_data}, pyKwargs("usedforsecurity", false))})
					})
				}}, pyInt(40)}}, "sha224", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha224"), pyInt(56)}}, "sha256", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha256"), pyInt(64)}}, "sha384", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha384"), pyInt(96)}}, "sha512", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha512"), pyInt(128)}}, "sha3_256", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_256"), pyInt(64)}}, "sha3_512", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_512"), pyInt(128)}}, "sha3_224", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_224"), pyInt(56)}}, "sha3_384", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha3_384"), pyInt(96)}}, "blake2s", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "blake2s"), pyInt(64)}}, "blake2b", &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "blake2b"), pyInt(128)}}, "sha512_224", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t23_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t23_bound
					v_data := t23_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "new"), []any{"sha512_224", v_data}, nil)})
					})
				}}, pyInt(56)}}, "sha512_256", &pyTuple{items: []any{&pyFunc{name: "<lambda>", fn: func(args []any, kwargs map[string]any) any {
					defer pyEnter()()
					t24_bound := pyBind("<lambda>", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
					_ = t24_bound
					v_data := t24_bound[0]
					_ = v_data
					return pyRunFunc(func() {
						panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "new"), []any{"sha512_256", v_data}, nil)})
					})
				}}, pyInt(64)}})
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(3))) {
					v_algorithm_name = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(2)), v_line, v_name}, nil)
					v_chosen = pyCall(pyAttr(pyLoadLocal(v_named, "named"), "get"), []any{pyLoadLocal(v_algorithm_name, "algorithm_name")}, nil)
					if pyTruthy(pyIs(pyLoadLocal(v_chosen, "chosen"), nil)) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"blake2s\" / \"blake2b\" / \"sha512_224\" / \"sha512_256\" のどれかで書いてください")}, nil))
					}
					t25_unpack := pyUnpack(pyLoadLocal(v_chosen, "chosen"), 2)
					v_algorithm = t25_unpack[0]
					v_digits = t25_unpack[1]
					if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyLoadLocal(v_digits, "digits"))), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t26_item, t27_ok := it0.next()
										if !t27_ok {
											it0 = nil
											return nil, false
										}
										v_char = t26_item
										return (!pyContains("0123456789abcdef", pyLoadLocal(v_char, "char"))), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のハッシュ値は ", pyFStrValue(pyLoadLocal(v_algorithm_name, "algorithm_name"), 0, ""), " の ", pyFStrValue(pyLoadLocal(v_digits, "digits"), 0, ""), " 桁の16 進数で書いてください")}, nil))
					}
				} else {
					v_algorithms = pyDictLiteral(pyInt(64), pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha256"), pyInt(96), pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha384"), pyInt(128), pyAttr(pyLoadGlobal(asl__evaluator_encoding_hashlib, "hashlib"), "sha512"))
					v_algorithm = pyCall(pyAttr(pyLoadLocal(v_algorithms, "algorithms"), "get"), []any{pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil)}, nil)
					if pyTruthy(pyOr(pyIs(pyLoadLocal(v_algorithm, "algorithm"), nil), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t28_item, t29_ok := it0.next()
										if !t29_ok {
											it0 = nil
											return nil, false
										}
										v_char = t28_item
										return (!pyContains("0123456789abcdef", pyLoadLocal(v_char, "char"))), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " のハッシュ値は 64・96・128 桁の 16 進数で書いてください")}, nil))
					}
				}
				v_actual = pyCall(pyAttr(pyCall(pyLoadLocal(v_algorithm, "algorithm"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "hexdigest"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_hmac, "hmac"), "compare_digest"), []any{pyLoadLocal(v_actual, "actual"), pyLoadLocal(v_stripped, "stripped")}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"is_valid_base64", "is_valid_hex", "is_valid_url_encoded", "is_valid_base64_url", "is_valid_base32", "is_valid_base85", "is_valid_base32_hex", "is_valid_ascii85", "is_valid_quoted_printable", "is_valid_base58", "is_valid_z85", "is_valid_base45", "is_valid_base62", "is_valid_base32_crockford", "is_valid_base36", "is_valid_base91", "is_valid_uu", "is_valid_xx", "is_valid_utf7", "is_valid_morse"}}, v_name)) {
				func() {
					defer func() {
						t31_exc := recover()
						if t31_exc == nil {
							return
						}
						if pyExcMatches(t31_exc, pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError")) {
							pyCurrentExc = append(pyCurrentExc, t31_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
							return
						}
						panic(t31_exc)
					}()
					if pyTruthy(pyEq(v_name, "is_valid_base64")) {
						_ = pyCall(pyAttr(v_self, "_base64_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "is_valid_hex")) {
							_ = pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
						} else {
							if pyTruthy(pyEq(v_name, "is_valid_base64_url")) {
								_ = pyCall(pyAttr(v_self, "_base64_url_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
							} else {
								if pyTruthy(pyEq(v_name, "is_valid_base32")) {
									_ = pyCall(pyAttr(v_self, "_base32_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
								} else {
									if pyTruthy(pyEq(v_name, "is_valid_base85")) {
										_ = pyCall(pyAttr(v_self, "_base85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
									} else {
										if pyTruthy(pyEq(v_name, "is_valid_base32_hex")) {
											_ = pyCall(pyAttr(v_self, "_base32_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
										} else {
											if pyTruthy(pyEq(v_name, "is_valid_ascii85")) {
												_ = pyCall(pyAttr(v_self, "_ascii85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
											} else {
												if pyTruthy(pyEq(v_name, "is_valid_quoted_printable")) {
													_ = pyCall(pyAttr(v_self, "_quoted_printable_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
												} else {
													if pyTruthy(pyEq(v_name, "is_valid_base58")) {
														_ = pyCall(pyAttr(v_self, "_base58_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
													} else {
														if pyTruthy(pyEq(v_name, "is_valid_z85")) {
															_ = pyCall(pyAttr(v_self, "_z85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
														} else {
															if pyTruthy(pyEq(v_name, "is_valid_base45")) {
																_ = pyCall(pyAttr(v_self, "_base45_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
															} else {
																if pyTruthy(pyEq(v_name, "is_valid_base62")) {
																	_ = pyCall(pyAttr(v_self, "_base62_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																} else {
																	if pyTruthy(pyEq(v_name, "is_valid_base32_crockford")) {
																		_ = pyCall(pyAttr(v_self, "_base32_crockford_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																	} else {
																		if pyTruthy(pyEq(v_name, "is_valid_base36")) {
																			_ = pyCall(pyAttr(v_self, "_base36_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																		} else {
																			if pyTruthy(pyEq(v_name, "is_valid_base91")) {
																				_ = pyCall(pyAttr(v_self, "_base91_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																			} else {
																				if pyTruthy(pyEq(v_name, "is_valid_uu")) {
																					_ = pyCall(pyAttr(v_self, "_uu_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																				} else {
																					if pyTruthy(pyEq(v_name, "is_valid_xx")) {
																						_ = pyCall(pyAttr(v_self, "_xx_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																					} else {
																						if pyTruthy(pyEq(v_name, "is_valid_utf7")) {
																							_ = pyCall(pyAttr(v_self, "_utf7_text"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																						} else {
																							if pyTruthy(pyEq(v_name, "is_valid_morse")) {
																								_ = pyCall(pyAttr(v_self, "_morse_text"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
																							} else {
																								_ = pyCall(pyAttr(v_self, "_url_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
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
				}()
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy(pyEq(v_name, "is_valid_hash")) {
				v_digits_by_algorithm = pyDictLiteral("md5", pyInt(32), "sha1", pyInt(40), "sha224", pyInt(56), "sha256", pyInt(64), "sha384", pyInt(96), "sha512", pyInt(128), "sha3_224", pyInt(56), "sha3_256", pyInt(64), "sha3_384", pyInt(96), "sha3_512", pyInt(128), "blake2s", pyInt(64), "blake2b", pyInt(128), "sha512_224", pyInt(56), "sha512_256", pyInt(64))
				if pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{v_values}, nil), pyInt(2))) {
					v_algorithm_name = pyCall(pyAttr(v_self, "_require_string"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name}, nil)
					v_digits = pyCall(pyAttr(pyLoadLocal(v_digits_by_algorithm, "digits_by_algorithm"), "get"), []any{pyLoadLocal(v_algorithm_name, "algorithm_name")}, nil)
					if pyTruthy(pyIs(pyLoadLocal(v_digits, "digits"), nil)) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の方式は \"md5\" / \"sha1\" / \"sha224\" / \"sha256\" / \"sha384\" / \"sha512\" / \"sha3_224\" / \"sha3_256\" / \"sha3_384\" / \"sha3_512\" / \"blake2s\" / \"blake2b\" / \"sha512_224\" / \"sha512_256\" のどれかで書いてください")}, nil))
					}
					v_allowed = pySetLiteral(pyLoadLocal(v_digits, "digits"))
				} else {
					v_allowed = pyCall(pyBuiltin("set"), []any{pyCall(pyAttr(pyLoadLocal(v_digits_by_algorithm, "digits_by_algorithm"), "values"), nil, nil)}, nil)
				}
				v_stripped = pyCall(pyAttr(pyLoadLocal(v_text, "text"), "strip"), nil, nil)
				panic(pyReturnSignal{value: pyAnd(pyContains(pyLoadLocal(v_allowed, "allowed"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil)), func() any {
					return pyCall(pyBuiltin("all"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t32_item, t33_ok := it0.next()
									if !t33_ok {
										it0 = nil
										return nil, false
									}
									v_char = t32_item
									return pyContains("0123456789abcdefABCDEF", pyLoadLocal(v_char, "char")), true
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
			if pyTruthy(pyContains(&pyTuple{items: []any{"ascii85_to_hex", "hex_to_ascii85", "quoted_printable_to_hex", "hex_to_quoted_printable"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "ascii85_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_ascii85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					if pyTruthy(pyEq(v_name, "hex_to_ascii85")) {
						v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "a85encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil), "decode"), []any{"ascii"}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "quoted_printable_to_hex")) {
							v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_quoted_printable_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
						} else {
							v_result = pyCall(pyAttr(v_self, "_quoted_printable_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil)
						}
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"base58_to_hex", "hex_to_base58", "z85_to_hex", "hex_to_z85"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "base58_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base58_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					if pyTruthy(pyEq(v_name, "hex_to_base58")) {
						v_result = pyCall(pyAttr(v_self, "_base58_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "z85_to_hex")) {
							v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_z85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
						} else {
							v_result = pyCall(pyAttr(v_self, "_z85_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)
						}
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"base45_to_hex", "hex_to_base45", "base62_to_hex", "hex_to_base62"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "base45_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base45_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					if pyTruthy(pyEq(v_name, "hex_to_base45")) {
						v_result = pyCall(pyAttr(v_self, "_base45_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "base62_to_hex")) {
							v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base62_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
						} else {
							v_result = pyCall(pyAttr(v_self, "_base62_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)
						}
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"base91_to_hex", "hex_to_base91"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "base91_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base91_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					v_result = pyCall(pyAttr(v_self, "_base91_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil)
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base91")) {
				v_result = pyCall(pyAttr(v_self, "_base91_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base91")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base91_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_uu")) {
				v_result = pyCall(pyAttr(v_self, "_uu_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_uu")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_uu_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"xx_to_hex", "hex_to_xx"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "xx_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_xx_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					v_result = pyCall(pyAttr(v_self, "_xx_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil)
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_xx")) {
				v_result = pyCall(pyAttr(v_self, "_xx_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_xx")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_xx_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_utf7")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-7"}, nil), "decode"), []any{"ascii"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_utf7")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_utf7_text"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"uu_to_hex", "hex_to_uu"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "uu_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_uu_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					v_result = pyCall(pyAttr(v_self, "_uu_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil)
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"encode_caesar", "decode_caesar"}}, v_name)) {
				v_shift = pyBinOp("%", pyCall(pyAttr(v_self, "_require_integer"), []any{pySubscript(v_values, pyInt(1)), v_line, v_name, "ずらす数"}, nil), pyInt(26))
				if pyTruthy(pyEq(v_name, "decode_caesar")) {
					v_shift = pyUnary("-", pyLoadLocal(v_shift, "shift"))
				}
				v_result = pyCall(pyAttr("", "join"), []any{func() any {
					var v_base any = pyUnbound
					_ = v_base
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					var it1 *pyIter
					innerActive1 := false
					_ = innerActive1
					it0 = pyIterate(pyLoadLocal(v_text, "text"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								if innerActive0 {
									t34_value, t35_found := pull(1)
									if t35_found {
										return t34_value, true
									}
									innerActive0 = false
								}
								t36_item, t37_ok := it0.next()
								if !t37_ok {
									it0 = nil
									return nil, false
								}
								v_char = t36_item
								innerActive0 = true
								t38_value, t39_found := pull(1)
								if t39_found {
									return t38_value, true
								}
								innerActive0 = false
							}
						case 1:
							for {
								if it1 == nil {
									it1 = pyIterate(&pyTuple{items: []any{pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isupper"), nil, nil)), func() any { return pyInt(65) }, func() any { return pyInt(97) })}})
								}
								t40_item, t41_ok := it1.next()
								if !t41_ok {
									it1 = nil
									return nil, false
								}
								v_base = t40_item
								return pyCond(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isascii"), nil, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isalpha"), nil, nil) })), func() any {
									return pyCall(pyBuiltin("chr"), []any{pyBinOp("+", pyLoadLocal(v_base, "base"), pyBinOp("%", pyBinOp("+", pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyLoadLocal(v_base, "base")), pyLoadLocal(v_shift, "shift")), pyInt(26)))}, nil)
								}, func() any { return pyLoadLocal(v_char, "char") }), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"encode_atbash", "decode_atbash"}}, v_name)) {
				v_result = pyCall(pyAttr("", "join"), []any{func() any {
					var v_base any = pyUnbound
					_ = v_base
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					var it1 *pyIter
					innerActive1 := false
					_ = innerActive1
					it0 = pyIterate(pyLoadLocal(v_text, "text"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								if innerActive0 {
									t42_value, t43_found := pull(1)
									if t43_found {
										return t42_value, true
									}
									innerActive0 = false
								}
								t44_item, t45_ok := it0.next()
								if !t45_ok {
									it0 = nil
									return nil, false
								}
								v_char = t44_item
								innerActive0 = true
								t46_value, t47_found := pull(1)
								if t47_found {
									return t46_value, true
								}
								innerActive0 = false
							}
						case 1:
							for {
								if it1 == nil {
									it1 = pyIterate(&pyTuple{items: []any{pyCond(pyTruthy(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isupper"), nil, nil)), func() any { return pyInt(65) }, func() any { return pyInt(97) })}})
								}
								t48_item, t49_ok := it1.next()
								if !t49_ok {
									it1 = nil
									return nil, false
								}
								v_base = t48_item
								return pyCond(pyTruthy(pyAnd(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isascii"), nil, nil), func() any { return pyCall(pyAttr(pyLoadLocal(v_char, "char"), "isalpha"), nil, nil) })), func() any {
									return pyCall(pyBuiltin("chr"), []any{pyBinOp("-", pyBinOp("+", pyLoadLocal(v_base, "base"), pyInt(25)), pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyLoadLocal(v_base, "base")))}, nil)
								}, func() any { return pyLoadLocal(v_char, "char") }), true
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
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_morse")) {
				v_result = pyCall(pyAttr(v_self, "_morse_encode"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_morse")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_morse_text"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "checksum_luhn")) {
				v_digits = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "replace"), []any{" ", ""}, nil), "replace"), []any{"-", ""}, nil)
				if pyTruthy(pyOr(pyCompareOp("<", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_digits, "digits")}, nil), pyInt(2)), func() any {
					return pyOr((!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_digits, "digits"), "isascii"), nil, nil))), func() any { return (!pyTruthy(pyCall(pyAttr(pyLoadLocal(v_digits, "digits"), "isdigit"), nil, nil))) })
				})) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列は数字を 2 つ以上並べた形で書いてください")}, nil))
				}
				v_total = pyInt(0)
				t50_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_digits, "digits")}, nil)}, nil))
				for {
					t52_item, t53_ok := t50_iter.next()
					if !t53_ok {
						break
					}
					t54_unpack := pyUnpack(t52_item, 2)
					v_index = t54_unpack[0]
					v_char = t54_unpack[1]
					t55_code := pyRunLoopBody(func() {
						v_value = pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_char, "char")}, nil)
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_index, "index"), pyInt(2)), pyInt(1))) {
							v_value = pyAugAssign("*", pyLoadLocal(v_value, "value"), pyInt(2))
							if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(9))) {
								v_value = pyAugAssign("-", pyLoadLocal(v_value, "value"), pyInt(9))
							}
						}
						v_total = pyAugAssign("+", pyLoadLocal(v_total, "total"), pyLoadLocal(v_value, "value"))
					})
					if t55_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyEq(pyBinOp("%", pyLoadLocal(v_total, "total"), pyInt(10)), pyInt(0))})
			}
			if pyTruthy(pyEq(v_name, "encode_base45")) {
				v_result = pyCall(pyAttr(v_self, "_base45_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base45")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base45_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base62")) {
				v_result = pyCall(pyAttr(v_self, "_base62_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), v_name, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base62")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base62_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"base32_crockford_to_hex", "hex_to_base32_crockford", "base36_to_hex", "hex_to_base36"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "base32_crockford_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base32_crockford_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					if pyTruthy(pyEq(v_name, "hex_to_base32_crockford")) {
						v_result = pyCall(pyAttr(v_self, "_base32_crockford_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "base36_to_hex")) {
							v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base36_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
						} else {
							v_result = pyCall(pyAttr(v_self, "_base36_encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)
						}
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base32_crockford")) {
				v_result = pyCall(pyAttr(v_self, "_base32_crockford_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base32_crockford")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base32_crockford_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base36")) {
				v_result = pyCall(pyAttr(v_self, "_base36_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), v_name, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base36")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base36_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base58")) {
				v_result = pyCall(pyAttr(v_self, "_base58_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), v_name, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base58")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base58_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_z85")) {
				v_result = pyCall(pyAttr(v_self, "_z85_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), v_name, v_line}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_z85")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_z85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_punycode")) {
				func() {
					defer func() {
						t57_exc := recover()
						if t57_exc == nil {
							return
						}
						if pyExcMatches(t57_exc, pyBuiltin("UnicodeError")) {
							pyCurrentExc = append(pyCurrentExc, t57_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はPunycode に変換できません")}, nil))
							return
						}
						panic(t57_exc)
					}()
					v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"punycode"}, nil), "decode"), []any{"ascii"}, nil)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_punycode")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_punycode_text"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "is_valid_punycode")) {
				func() {
					defer func() {
						t59_exc := recover()
						if t59_exc == nil {
							return
						}
						if pyExcMatches(t59_exc, pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError")) {
							pyCurrentExc = append(pyCurrentExc, t59_exc)
							defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
							panic(pyReturnSignal{value: false})
							return
						}
						panic(t59_exc)
					}()
					_ = pyCall(pyAttr(v_self, "_punycode_text"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
				}()
				panic(pyReturnSignal{value: true})
			}
			if pyTruthy(pyEq(v_name, "encode_ascii85")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "a85encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "decode"), []any{"ascii"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_ascii85")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_ascii85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"base32_hex_to_hex", "hex_to_base32_hex", "base85_to_hex", "hex_to_base85"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "base32_hex_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base32_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					if pyTruthy(pyEq(v_name, "hex_to_base32_hex")) {
						v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32hexencode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil), "decode"), []any{"ascii"}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "base85_to_hex")) {
							v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
						} else {
							v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b85encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil), "decode"), []any{"ascii"}, nil)
						}
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_quoted_printable")) {
				v_result = pyCall(pyAttr(v_self, "_quoted_printable_encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_quoted_printable")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_quoted_printable_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base85")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b85encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "decode"), []any{"ascii"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base85")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base85_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base32_hex")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32hexencode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "decode"), []any{"ascii"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base32_hex")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base32_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"base32_to_hex", "hex_to_base32"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "base32_to_hex")) {
					v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base32_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				} else {
					v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil), "decode"), []any{"ascii"}, nil)
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base32")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "decode"), []any{"ascii"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base32")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base32_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"base64_to_base64_url", "base64_url_to_base64", "hex_to_base64_url", "base64_url_to_hex"}}, v_name)) {
				if pyTruthy(pyEq(v_name, "base64_to_base64_url")) {
					v_data = pyCall(pyAttr(v_self, "_base64_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
					v_result = pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "urlsafe_b64encode"), []any{pyLoadLocal(v_data, "data")}, nil), "decode"), []any{"ascii"}, nil), "rstrip"), []any{"="}, nil)
				} else {
					if pyTruthy(pyEq(v_name, "base64_url_to_base64")) {
						v_data = pyCall(pyAttr(v_self, "_base64_url_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
						v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b64encode"), []any{pyLoadLocal(v_data, "data")}, nil), "decode"), []any{"ascii"}, nil)
					} else {
						if pyTruthy(pyEq(v_name, "hex_to_base64_url")) {
							v_data = pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)
							v_result = pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "urlsafe_b64encode"), []any{pyLoadLocal(v_data, "data")}, nil), "decode"), []any{"ascii"}, nil), "rstrip"), []any{"="}, nil)
						} else {
							v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base64_url_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
						}
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_url_plus")) {
				v_result = pyCall(pyLoadGlobal(asl__evaluator_encoding_quote_plus, "quote_plus"), []any{pyLoadLocal(v_text, "text")}, pyKwargs("safe", ""))
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_url_plus")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_url_bytes"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "replace"), []any{"+", " "}, nil), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base64_url")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "urlsafe_b64encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "decode"), []any{"ascii"}, nil), "rstrip"), []any{"="}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base64_url")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base64_url_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "base64_to_hex")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(v_self, "_base64_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), "hex"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "hex_to_base64")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b64encode"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil)}, nil), "decode"), []any{"ascii"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_html")) {
				v_result = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_html, "html"), "escape"), []any{pyLoadLocal(v_text, "text")}, pyKwargs("quote", true))
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_html")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_html, "html"), "unescape"), []any{pyLoadLocal(v_text, "text")}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_base64")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b64encode"), []any{pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil)}, nil), "decode"), []any{"ascii"}, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_base64")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_base64_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_hex")) {
				v_result = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_text, "text"), "encode"), []any{"utf-8"}, nil), "hex"), nil, nil)
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "decode_hex")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_hex_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
			}
			if pyTruthy(pyEq(v_name, "encode_url")) {
				v_pieces = &pyList{items: []any{}}
				t60_iter := pyIterate(pyLoadLocal(v_text, "text"))
				for {
					t62_item, t63_ok := t60_iter.next()
					if !t63_ok {
						break
					}
					v_char = t62_item
					t64_code := pyRunLoopBody(func() {
						if pyTruthy(pyContains(pyLoadGlobal(asl__evaluator_encoding__URL_SAFE, "_URL_SAFE"), pyLoadLocal(v_char, "char"))) {
							_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
						} else {
							_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "extend"), []any{func() any {
								var v_byte any = pyUnbound
								_ = v_byte
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyCall(pyAttr(pyLoadLocal(v_char, "char"), "encode"), []any{"utf-8"}, nil))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t65_item, t66_ok := it0.next()
											if !t66_ok {
												it0 = nil
												return nil, false
											}
											v_byte = t65_item
											return pyFStr("%", pyFStrValue(pyLoadLocal(v_byte, "byte"), 0, "02X")), true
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
						}
					})
					if t64_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_check_encoding_result"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil), v_name, v_line}, nil)})
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(v_self, "_decode_bytes"), []any{pyCall(pyAttr(v_self, "_url_bytes"), []any{pyLoadLocal(v_text, "text"), v_name, v_line}, nil), v_name, v_line}, nil)})
		})
	}}, "_check_encoding_result": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t67_bound := pyBind("_check_encoding_result", []string{"result", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t67_bound
		v_result := t67_bound[0]
		v_name := t67_bound[1]
		v_line := t67_bound[2]
		_ = v_line
		_ = v_name
		_ = v_result
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_result}, nil), pyLoadGlobal(asl__evaluator_encoding__ENCODING_LIMIT, "_ENCODING_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の結果は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__ENCODING_LIMIT, "_ENCODING_LIMIT"), 0, ""), " 文字までです")}, nil))
			}
			panic(pyReturnSignal{value: v_result})
		})
	}}, "_decode_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t68_bound := pyBind("_decode_bytes", []string{"data", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t68_bound
		v_data := t68_bound[0]
		v_name := t68_bound[1]
		v_line := t68_bound[2]
		_ = v_data
		_ = v_line
		_ = v_name
		return pyRunFunc(func() {
			func() {
				defer func() {
					t70_exc := recover()
					if t70_exc == nil {
						return
					}
					if pyExcMatches(t70_exc, pyBuiltin("UnicodeDecodeError")) {
						pyCurrentExc = append(pyCurrentExc, t70_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の中身は文字列（UTF-8）として読めません")}, nil))
						return
					}
					panic(t70_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(v_data, "decode"), []any{"utf-8"}, nil)})
			}()
		})
	}}, "_checksum_value": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t71_bound := pyBind("_checksum_value", []string{"data", "kind"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t71_bound
		v_data := t71_bound[0]
		v_kind := t71_bound[1]
		var v__ any = pyUnbound
		var v_byte any = pyUnbound
		var v_high any = pyUnbound
		var v_index any = pyUnbound
		var v_mask any = pyUnbound
		var v_prime any = pyUnbound
		var v_value any = pyUnbound
		_ = v__
		_ = v_byte
		_ = v_data
		_ = v_high
		_ = v_index
		_ = v_kind
		_ = v_mask
		_ = v_prime
		_ = v_value
		return pyRunFunc(func() {
			if pyTruthy(pyEq(v_kind, "crc32")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_zlib, "zlib"), "crc32"), []any{v_data}, nil)})
			}
			if pyTruthy(pyEq(v_kind, "adler32")) {
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_zlib, "zlib"), "adler32"), []any{v_data}, nil)})
			}
			if pyTruthy(pyEq(v_kind, "djb2")) {
				v_value = pyInt(5381)
				t72_iter := pyIterate(v_data)
				for {
					t74_item, t75_ok := t72_iter.next()
					if !t75_ok {
						break
					}
					v_byte = t74_item
					t76_code := pyRunLoopBody(func() {
						v_value = pyBinOp("&", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(33)), pyLoadLocal(v_byte, "byte")), pyInt(4294967295))
					})
					if t76_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_kind, "sdbm")) {
				v_value = pyInt(0)
				t77_iter := pyIterate(v_data)
				for {
					t79_item, t80_ok := t77_iter.next()
					if !t80_ok {
						break
					}
					v_byte = t79_item
					t81_code := pyRunLoopBody(func() {
						v_value = pyBinOp("&", pyBinOp("+", pyLoadLocal(v_byte, "byte"), pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(65599))), pyInt(4294967295))
					})
					if t81_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_kind, "jenkins32")) {
				v_value = pyInt(0)
				t82_iter := pyIterate(v_data)
				for {
					t84_item, t85_ok := t82_iter.next()
					if !t85_ok {
						break
					}
					v_byte = t84_item
					t86_code := pyRunLoopBody(func() {
						v_value = pyBinOp("&", pyBinOp("+", pyLoadLocal(v_value, "value"), pyLoadLocal(v_byte, "byte")), pyInt(4294967295))
						v_value = pyBinOp("&", pyBinOp("+", pyLoadLocal(v_value, "value"), pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(10))), pyInt(4294967295))
						v_value = pyAugAssign("^", pyLoadLocal(v_value, "value"), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(6)))
					})
					if t86_code == 1 {
						break
					}
				}
				v_value = pyBinOp("&", pyBinOp("+", pyLoadLocal(v_value, "value"), pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(3))), pyInt(4294967295))
				v_value = pyAugAssign("^", pyLoadLocal(v_value, "value"), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(11)))
				v_value = pyBinOp("&", pyBinOp("+", pyLoadLocal(v_value, "value"), pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(15))), pyInt(4294967295))
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_kind, "bkdr")) {
				v_value = pyInt(0)
				t87_iter := pyIterate(v_data)
				for {
					t89_item, t90_ok := t87_iter.next()
					if !t90_ok {
						break
					}
					v_byte = t89_item
					t91_code := pyRunLoopBody(func() {
						v_value = pyBinOp("&", pyBinOp("+", pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(131)), pyLoadLocal(v_byte, "byte")), pyInt(4294967295))
					})
					if t91_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_kind, "crc32c")) {
				v_value = pyInt(4294967295)
				t92_iter := pyIterate(v_data)
				for {
					t94_item, t95_ok := t92_iter.next()
					if !t95_ok {
						break
					}
					v_byte = t94_item
					t96_code := pyRunLoopBody(func() {
						v_value = pyAugAssign("^", pyLoadLocal(v_value, "value"), pyLoadLocal(v_byte, "byte"))
						t97_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(8)}, nil))
						for {
							t99_item, t100_ok := t97_iter.next()
							if !t100_ok {
								break
							}
							v__ = t99_item
							t101_code := pyRunLoopBody(func() {
								if pyTruthy(pyBinOp("&", pyLoadLocal(v_value, "value"), pyInt(1))) {
									v_value = pyBinOp("^", pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(1)), pyInt(2197175160))
								} else {
									v_value = pyAugAssign(">>", pyLoadLocal(v_value, "value"), pyInt(1))
								}
							})
							if t101_code == 1 {
								break
							}
						}
					})
					if t96_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyBinOp("^", pyLoadLocal(v_value, "value"), pyInt(4294967295))})
			}
			if pyTruthy(pyEq(v_kind, "elf")) {
				v_value = pyInt(0)
				t102_iter := pyIterate(v_data)
				for {
					t104_item, t105_ok := t102_iter.next()
					if !t105_ok {
						break
					}
					v_byte = t104_item
					t106_code := pyRunLoopBody(func() {
						v_value = pyBinOp("&", pyBinOp("+", pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(4)), pyLoadLocal(v_byte, "byte")), pyInt(4294967295))
						v_high = pyBinOp("&", pyLoadLocal(v_value, "value"), pyInt(4026531840))
						if pyTruthy(pyLoadLocal(v_high, "high")) {
							v_value = pyAugAssign("^", pyLoadLocal(v_value, "value"), pyBinOp(">>", pyLoadLocal(v_high, "high"), pyInt(24)))
						}
						v_value = pyAugAssign("&", pyLoadLocal(v_value, "value"), pyBinOp("&", pyUnary("~", pyLoadLocal(v_high, "high")), pyInt(4294967295)))
					})
					if t106_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_kind, "ap")) {
				v_value = pyInt(2863311530)
				t107_iter := pyIterate(pyCall(pyBuiltin("enumerate"), []any{v_data}, nil))
				for {
					t109_item, t110_ok := t107_iter.next()
					if !t110_ok {
						break
					}
					t111_unpack := pyUnpack(t109_item, 2)
					v_index = t111_unpack[0]
					v_byte = t111_unpack[1]
					t112_code := pyRunLoopBody(func() {
						if pyTruthy(pyEq(pyBinOp("%", pyLoadLocal(v_index, "index"), pyInt(2)), pyInt(0))) {
							v_value = pyAugAssign("^", pyLoadLocal(v_value, "value"), pyBinOp("&", pyBinOp("^", pyBinOp("^", pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(7)), pyLoadLocal(v_byte, "byte")), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(3))), pyInt(4294967295)))
						} else {
							v_value = pyAugAssign("^", pyLoadLocal(v_value, "value"), pyBinOp("&", pyUnary("~", pyBinOp("^", pyBinOp("+", pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(11)), pyLoadLocal(v_byte, "byte")), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(5)))), pyInt(4294967295)))
						}
						v_value = pyAugAssign("&", pyLoadLocal(v_value, "value"), pyInt(4294967295))
					})
					if t112_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyEq(v_kind, "js")) {
				v_value = pyInt(1315423911)
				t113_iter := pyIterate(v_data)
				for {
					t115_item, t116_ok := t113_iter.next()
					if !t116_ok {
						break
					}
					v_byte = t115_item
					t117_code := pyRunLoopBody(func() {
						v_value = pyAugAssign("^", pyLoadLocal(v_value, "value"), pyBinOp("&", pyBinOp("+", pyBinOp("+", pyBinOp("<<", pyLoadLocal(v_value, "value"), pyInt(5)), pyLoadLocal(v_byte, "byte")), pyBinOp(">>", pyLoadLocal(v_value, "value"), pyInt(2))), pyInt(4294967295)))
						v_value = pyAugAssign("&", pyLoadLocal(v_value, "value"), pyInt(4294967295))
					})
					if t117_code == 1 {
						break
					}
				}
				panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
			}
			if pyTruthy(pyContains(&pyTuple{items: []any{"fnv1a32", "fnv132"}}, v_kind)) {
				t118_unpack := pyUnpack(&pyTuple{items: []any{pyInt(2166136261), pyInt(16777619), pyInt(4294967295)}}, 3)
				v_value = t118_unpack[0]
				v_prime = t118_unpack[1]
				v_mask = t118_unpack[2]
			} else {
				v_value = pyIntStr("14695981039346656037")
				v_prime = pyInt(1099511628211)
				v_mask = pyIntStr("18446744073709551615")
			}
			t119_iter := pyIterate(v_data)
			for {
				t121_item, t122_ok := t119_iter.next()
				if !t122_ok {
					break
				}
				v_byte = t121_item
				t123_code := pyRunLoopBody(func() {
					if pyTruthy(pyCall(pyAttr(v_kind, "startswith"), []any{"fnv1a"}, nil)) {
						v_value = pyBinOp("&", pyBinOp("*", pyBinOp("^", pyLoadLocal(v_value, "value"), pyLoadLocal(v_byte, "byte")), pyLoadLocal(v_prime, "prime")), pyLoadLocal(v_mask, "mask"))
					} else {
						v_value = pyBinOp("^", pyBinOp("&", pyBinOp("*", pyLoadLocal(v_value, "value"), pyLoadLocal(v_prime, "prime")), pyLoadLocal(v_mask, "mask")), pyLoadLocal(v_byte, "byte"))
					}
				})
				if t123_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_value, "value")})
		})
	}}, "_base91_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t124_bound := pyBind("_base91_encode", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t124_bound
		v_data := t124_bound[0]
		var v_bits any = pyUnbound
		var v_buffer any = pyUnbound
		var v_byte any = pyUnbound
		var v_pieces any = pyUnbound
		var v_value any = pyUnbound
		_ = v_bits
		_ = v_buffer
		_ = v_byte
		_ = v_data
		_ = v_pieces
		_ = v_value
		return pyRunFunc(func() {
			v_pieces = &pyList{items: []any{}}
			v_buffer = pyInt(0)
			v_bits = pyInt(0)
			t125_iter := pyIterate(v_data)
			for {
				t127_item, t128_ok := t125_iter.next()
				if !t128_ok {
					break
				}
				v_byte = t127_item
				t129_code := pyRunLoopBody(func() {
					v_buffer = pyAugAssign("|", pyLoadLocal(v_buffer, "buffer"), pyBinOp("<<", pyLoadLocal(v_byte, "byte"), pyLoadLocal(v_bits, "bits")))
					v_bits = pyAugAssign("+", pyLoadLocal(v_bits, "bits"), pyInt(8))
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_bits, "bits"), pyInt(13))) {
						v_value = pyBinOp("&", pyLoadLocal(v_buffer, "buffer"), pyInt(8191))
						if pyTruthy(pyCompareOp(">", pyLoadLocal(v_value, "value"), pyInt(88))) {
							v_buffer = pyAugAssign(">>", pyLoadLocal(v_buffer, "buffer"), pyInt(13))
							v_bits = pyAugAssign("-", pyLoadLocal(v_bits, "bits"), pyInt(13))
						} else {
							v_value = pyBinOp("&", pyLoadLocal(v_buffer, "buffer"), pyInt(16383))
							v_buffer = pyAugAssign(">>", pyLoadLocal(v_buffer, "buffer"), pyInt(14))
							v_bits = pyAugAssign("-", pyLoadLocal(v_bits, "bits"), pyInt(14))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE91_ALPHABET, "_BASE91_ALPHABET"), pyBinOp("%", pyLoadLocal(v_value, "value"), pyInt(91)))}, nil)
						_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE91_ALPHABET, "_BASE91_ALPHABET"), pyBinOp("//", pyLoadLocal(v_value, "value"), pyInt(91)))}, nil)
					}
				})
				if t129_code == 1 {
					break
				}
			}
			if pyTruthy(pyLoadLocal(v_bits, "bits")) {
				_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE91_ALPHABET, "_BASE91_ALPHABET"), pyBinOp("%", pyLoadLocal(v_buffer, "buffer"), pyInt(91)))}, nil)
				if pyTruthy(pyOr(pyCompareOp(">", pyLoadLocal(v_bits, "bits"), pyInt(7)), func() any { return pyCompareOp(">", pyLoadLocal(v_buffer, "buffer"), pyInt(90)) })) {
					_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE91_ALPHABET, "_BASE91_ALPHABET"), pyBinOp("//", pyLoadLocal(v_buffer, "buffer"), pyInt(91)))}, nil)
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil)})
		})
	}}, "_base91_bytes": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t130_bound := pyBind("_base91_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t130_bound
		v_text := t130_bound[0]
		v_name := t130_bound[1]
		v_line := t130_bound[2]
		var v_bits any = pyUnbound
		var v_buffer any = pyUnbound
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_pending any = pyUnbound
		var v_result any = pyUnbound
		var v_stripped any = pyUnbound
		var v_value any = pyUnbound
		_ = v_bits
		_ = v_buffer
		_ = v_char
		_ = v_cls
		_ = v_data
		_ = v_line
		_ = v_name
		_ = v_pending
		_ = v_result
		_ = v_stripped
		_ = v_text
		_ = v_value
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t131_item, t132_ok := it0.next()
							if !t132_ok {
								it0 = nil
								return nil, false
							}
							v_char = t131_item
							return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__BASE91_ALPHABET, "_BASE91_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase91 の形ではありません")}, nil))
			}
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			v_buffer = pyInt(0)
			v_bits = pyInt(0)
			v_pending = pyUnary("-", pyInt(1))
			t133_iter := pyIterate(pyLoadLocal(v_stripped, "stripped"))
			for {
				t135_item, t136_ok := t133_iter.next()
				if !t136_ok {
					break
				}
				v_char = t135_item
				t137_code := pyRunLoopBody(func() {
					v_value = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__BASE91_ALPHABET, "_BASE91_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil)
					if pyTruthy(pyCompareOp("<", pyLoadLocal(v_pending, "pending"), pyInt(0))) {
						v_pending = pyLoadLocal(v_value, "value")
						panic(pyContinueSignal{})
					}
					v_value = pyBinOp("+", pyLoadLocal(v_pending, "pending"), pyBinOp("*", pyLoadLocal(v_value, "value"), pyInt(91)))
					v_buffer = pyAugAssign("|", pyLoadLocal(v_buffer, "buffer"), pyBinOp("<<", pyLoadLocal(v_value, "value"), pyLoadLocal(v_bits, "bits")))
					v_bits = pyAugAssign("+", pyLoadLocal(v_bits, "bits"), pyCond(pyTruthy(pyCompareOp(">", pyBinOp("&", pyLoadLocal(v_value, "value"), pyInt(8191)), pyInt(88))), func() any { return pyInt(13) }, func() any { return pyInt(14) }))
					for pyTruthy(pyCompareOp(">=", pyLoadLocal(v_bits, "bits"), pyInt(8))) {
						t139_code := pyRunLoopBody(func() {
							_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "append"), []any{pyBinOp("&", pyLoadLocal(v_buffer, "buffer"), pyInt(255))}, nil)
							v_buffer = pyAugAssign(">>", pyLoadLocal(v_buffer, "buffer"), pyInt(8))
							v_bits = pyAugAssign("-", pyLoadLocal(v_bits, "bits"), pyInt(8))
						})
						if t139_code == 1 {
							break
						}
					}
					v_pending = pyUnary("-", pyInt(1))
				})
				if t137_code == 1 {
					break
				}
			}
			if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_pending, "pending"), pyInt(0))) {
				_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "append"), []any{pyBinOp("&", pyBinOp("|", pyLoadLocal(v_buffer, "buffer"), pyBinOp("<<", pyLoadLocal(v_pending, "pending"), pyLoadLocal(v_bits, "bits"))), pyInt(255))}, nil)
			}
			v_result = pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)
			if pyTruthy((!pyEq(pyCall(pyAttr(v_cls, "_base91_encode"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadLocal(v_stripped, "stripped")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase91 の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_morse_encode": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t140_bound := pyBind("_morse_encode", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t140_bound
		v_text := t140_bound[0]
		v_name := t140_bound[1]
		v_line := t140_bound[2]
		var v_char any = pyUnbound
		var v_code any = pyUnbound
		var v_codes any = pyUnbound
		var v_pieces any = pyUnbound
		var v_word any = pyUnbound
		var v_words any = pyUnbound
		_ = v_char
		_ = v_cls
		_ = v_code
		_ = v_codes
		_ = v_line
		_ = v_name
		_ = v_pieces
		_ = v_text
		_ = v_word
		_ = v_words
		return pyRunFunc(func() {
			v_words = pyCall(pyAttr(pyCall(pyAttr(v_text, "lower"), nil, nil), "split"), nil, nil)
			v_pieces = &pyList{items: []any{}}
			t141_iter := pyIterate(pyLoadLocal(v_words, "words"))
			for {
				t143_item, t144_ok := t141_iter.next()
				if !t144_ok {
					break
				}
				v_word = t143_item
				t145_code := pyRunLoopBody(func() {
					v_codes = &pyList{items: []any{}}
					t146_iter := pyIterate(pyLoadLocal(v_word, "word"))
					for {
						t148_item, t149_ok := t146_iter.next()
						if !t149_ok {
							break
						}
						v_char = t148_item
						t150_code := pyRunLoopBody(func() {
							v_code = pyCall(pyAttr(pyAttr(v_cls, "_MORSE_CODES"), "get"), []any{pyLoadLocal(v_char, "char")}, nil)
							if pyTruthy(pyIs(pyLoadLocal(v_code, "code"), nil)) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列にはモールス信号にできない文字が含まれています")}, nil))
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_codes, "codes"), "append"), []any{pyLoadLocal(v_code, "code")}, nil)
						})
						if t150_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pyCall(pyAttr(" ", "join"), []any{pyLoadLocal(v_codes, "codes")}, nil)}, nil)
				})
				if t145_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr(" / ", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil)})
		})
	}}, "_morse_text": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t151_bound := pyBind("_morse_text", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t151_bound
		v_text := t151_bound[0]
		v_name := t151_bound[1]
		v_line := t151_bound[2]
		var v_char any = pyUnbound
		var v_chars any = pyUnbound
		var v_code any = pyUnbound
		var v_result any = pyUnbound
		var v_reverse any = pyUnbound
		var v_word any = pyUnbound
		var v_words any = pyUnbound
		_ = v_char
		_ = v_chars
		_ = v_cls
		_ = v_code
		_ = v_line
		_ = v_name
		_ = v_result
		_ = v_reverse
		_ = v_text
		_ = v_word
		_ = v_words
		return pyRunFunc(func() {
			if pyTruthy((!pyTruthy(v_text))) {
				panic(pyReturnSignal{value: ""})
			}
			v_reverse = func() any {
				var v_char any = pyUnbound
				_ = v_char
				var v_code any = pyUnbound
				_ = v_code
				result := pyNewDict()
				t152_iter := pyIterate(pyCall(pyAttr(pyAttr(v_cls, "_MORSE_CODES"), "items"), nil, nil))
				for {
					t153_item, t154_ok := t152_iter.next()
					if !t154_ok {
						break
					}
					t155_unpack := pyUnpack(t153_item, 2)
					v_char = t155_unpack[0]
					v_code = t155_unpack[1]
					pyDictSet(result, pyLoadLocal(v_code, "code"), pyLoadLocal(v_char, "char"))
				}
				return result
			}()
			v_words = &pyList{items: []any{}}
			t156_iter := pyIterate(pyCall(pyAttr(v_text, "split"), []any{" / "}, nil))
			for {
				t158_item, t159_ok := t156_iter.next()
				if !t159_ok {
					break
				}
				v_word = t158_item
				t160_code := pyRunLoopBody(func() {
					v_chars = &pyList{items: []any{}}
					t161_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_word, "word"), "split"), []any{" "}, nil))
					for {
						t163_item, t164_ok := t161_iter.next()
						if !t164_ok {
							break
						}
						v_code = t163_item
						t165_code := pyRunLoopBody(func() {
							v_char = pyCall(pyAttr(pyLoadLocal(v_reverse, "reverse"), "get"), []any{pyLoadLocal(v_code, "code")}, nil)
							if pyTruthy(pyIs(pyLoadLocal(v_char, "char"), nil)) {
								pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はモールス信号の形ではありません")}, nil))
							}
							_ = pyCall(pyAttr(pyLoadLocal(v_chars, "chars"), "append"), []any{pyLoadLocal(v_char, "char")}, nil)
						})
						if t165_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_words, "words"), "append"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_chars, "chars")}, nil)}, nil)
				})
				if t160_code == 1 {
					break
				}
			}
			v_result = pyCall(pyAttr(" ", "join"), []any{pyLoadLocal(v_words, "words")}, nil)
			if pyTruthy((!pyEq(pyCall(pyAttr(v_cls, "_morse_encode"), []any{pyLoadLocal(v_result, "result"), v_name, v_line}, nil), v_text))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はモールス信号の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_uu_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t166_bound := pyBind("_uu_encode", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t166_bound
		v_data := t166_bound[0]
		var v_chunk any = pyUnbound
		var v_group any = pyUnbound
		var v_index any = pyUnbound
		var v_lines any = pyUnbound
		var v_padded any = pyUnbound
		var v_pieces any = pyUnbound
		var v_start any = pyUnbound
		var v_values any = pyUnbound
		_ = v_chunk
		_ = v_data
		_ = v_group
		_ = v_index
		_ = v_lines
		_ = v_padded
		_ = v_pieces
		_ = v_start
		_ = v_values
		return pyRunFunc(func() {
			v_lines = &pyList{items: []any{}}
			t167_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{v_data}, nil), pyInt(45)}, nil))
			for {
				t169_item, t170_ok := t167_iter.next()
				if !t170_ok {
					break
				}
				v_start = t169_item
				t171_code := pyRunLoopBody(func() {
					v_chunk = pySubscript(v_data, &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyInt(45)), step: nil})
					v_pieces = &pyList{items: []any{pyCall(pyBuiltin("chr"), []any{pyBinOp("+", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_chunk, "chunk")}, nil), pyInt(32))}, nil)}}
					t172_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_chunk, "chunk")}, nil), pyInt(3)}, nil))
					for {
						t174_item, t175_ok := t172_iter.next()
						if !t175_ok {
							break
						}
						v_index = t174_item
						t176_code := pyRunLoopBody(func() {
							v_group = pySubscript(pyLoadLocal(v_chunk, "chunk"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(3)), step: nil})
							v_padded = pyBinOp("+", pyLoadLocal(v_group, "group"), pyBinOp("*", []byte("\x00"), pyBinOp("-", pyInt(3), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_group, "group")}, nil))))
							v_values = &pyTuple{items: []any{pyBinOp(">>", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(0)), pyInt(2)), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(0)), pyInt(3)), pyInt(4)), pyBinOp(">>", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(1)), pyInt(4))), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(1)), pyInt(15)), pyInt(2)), pyBinOp(">>", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(2)), pyInt(6))), pyBinOp("&", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(2)), pyInt(63))}}
							_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "extend"), []any{func() any {
								var v_value any = pyUnbound
								_ = v_value
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyLoadLocal(v_values, "values"))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t177_item, t178_ok := it0.next()
											if !t178_ok {
												it0 = nil
												return nil, false
											}
											v_value = t177_item
											return pyCond(pyTruthy(pyEq(pyLoadLocal(v_value, "value"), pyInt(0))), func() any { return "`" }, func() any {
												return pyCall(pyBuiltin("chr"), []any{pyBinOp("+", pyLoadLocal(v_value, "value"), pyInt(32))}, nil)
											}), true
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
						if t176_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil)}, nil)
				})
				if t171_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_lines, "lines")}, nil)})
		})
	}}, "_uu_bytes": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t179_bound := pyBind("_uu_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t179_bound
		v_text := t179_bound[0]
		v_name := t179_bound[1]
		v_line := t179_bound[2]
		var v_body any = pyUnbound
		var v_data any = pyUnbound
		var v_decoded any = pyUnbound
		var v_encoded any = pyUnbound
		var v_first any = pyUnbound
		var v_fourth any = pyUnbound
		var v_index any = pyUnbound
		var v_length any = pyUnbound
		var v_result any = pyUnbound
		var v_row any = pyUnbound
		var v_second any = pyUnbound
		var v_third any = pyUnbound
		var v_values any = pyUnbound
		_ = v_body
		_ = v_cls
		_ = v_data
		_ = v_decoded
		_ = v_encoded
		_ = v_first
		_ = v_fourth
		_ = v_index
		_ = v_length
		_ = v_line
		_ = v_name
		_ = v_result
		_ = v_row
		_ = v_second
		_ = v_text
		_ = v_third
		_ = v_values
		return pyRunFunc(func() {
			v_body = pyCond(pyTruthy(pyCall(pyAttr(v_text, "endswith"), []any{"\n"}, nil)), func() any { return pySubscript(v_text, &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}) }, func() any { return v_text })
			if pyTruthy((!pyTruthy(pyLoadLocal(v_body, "body")))) {
				if pyTruthy(v_text) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はuuencode の形ではありません")}, nil))
				}
				panic(pyReturnSignal{value: []byte("")})
			}
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			t180_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_body, "body"), "split"), []any{"\n"}, nil))
			for {
				t182_item, t183_ok := t180_iter.next()
				if !t183_ok {
					break
				}
				v_row = t182_item
				t184_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_row, "row"))), func() any {
						return (!pyTruthy(func() bool {
							t185_cmp := pyInt(33)
							t186_cmp := pyCall(pyBuiltin("ord"), []any{pySubscript(pyLoadLocal(v_row, "row"), pyInt(0))}, nil)
							if !pyCompareOp("<=", t185_cmp, t186_cmp) {
								return false
							}
							t187_cmp := pyInt(77)
							if !pyCompareOp("<=", t186_cmp, t187_cmp) {
								return false
							}
							return true
						}()))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はuuencode の形ではありません")}, nil))
					}
					v_length = pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pySubscript(pyLoadLocal(v_row, "row"), pyInt(0))}, nil), pyInt(32))
					v_encoded = pySubscript(pyLoadLocal(v_row, "row"), &pySlice{start: pyInt(1), stop: nil, step: nil})
					if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_encoded, "encoded")}, nil), pyBinOp("*", pyBinOp("//", pyBinOp("+", pyLoadLocal(v_length, "length"), pyInt(2)), pyInt(3)), pyInt(4)))), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_encoded, "encoded"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t188_item, t189_ok := it0.next()
										if !t189_ok {
											it0 = nil
											return nil, false
										}
										v_char = t188_item
										return (!pyTruthy(func() bool {
											t190_cmp := pyInt(32)
											t191_cmp := pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil)
											if !pyCompareOp("<=", t190_cmp, t191_cmp) {
												return false
											}
											t192_cmp := pyInt(96)
											if !pyCompareOp("<=", t191_cmp, t192_cmp) {
												return false
											}
											return true
										}())), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はuuencode の形ではありません")}, nil))
					}
					v_values = func() any {
						var v_char any = pyUnbound
						_ = v_char
						var items []any
						t193_iter := pyIterate(pyLoadLocal(v_encoded, "encoded"))
						for {
							t194_item, t195_ok := t193_iter.next()
							if !t195_ok {
								break
							}
							v_char = t194_item
							items = append(items, pyCond(pyTruthy(pyContains(" `", pyLoadLocal(v_char, "char"))), func() any { return pyInt(0) }, func() any {
								return pyBinOp("-", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(32))
							}))
						}
						return &pyList{items: items}
					}()
					v_decoded = pyCall(pyBuiltin("bytearray"), nil, nil)
					t196_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(4)}, nil))
					for {
						t198_item, t199_ok := t196_iter.next()
						if !t199_ok {
							break
						}
						v_index = t198_item
						t200_code := pyRunLoopBody(func() {
							t201_unpack := pyUnpack(pySubscript(pyLoadLocal(v_values, "values"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(4)), step: nil}), 4)
							v_first = t201_unpack[0]
							v_second = t201_unpack[1]
							v_third = t201_unpack[2]
							v_fourth = t201_unpack[3]
							_ = pyCall(pyAttr(pyLoadLocal(v_decoded, "decoded"), "extend"), []any{&pyTuple{items: []any{pyBinOp("|", pyBinOp("<<", pyLoadLocal(v_first, "first"), pyInt(2)), pyBinOp(">>", pyLoadLocal(v_second, "second"), pyInt(4))), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pyLoadLocal(v_second, "second"), pyInt(15)), pyInt(4)), pyBinOp(">>", pyLoadLocal(v_third, "third"), pyInt(2))), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pyLoadLocal(v_third, "third"), pyInt(3)), pyInt(6)), pyLoadLocal(v_fourth, "fourth"))}}}, nil)
						})
						if t200_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "extend"), []any{pySubscript(pyLoadLocal(v_decoded, "decoded"), &pySlice{start: nil, stop: pyLoadLocal(v_length, "length"), step: nil})}, nil)
				})
				if t184_code == 1 {
					break
				}
			}
			v_result = pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)
			if pyTruthy((!pyEq(pyCall(pyAttr(v_cls, "_uu_encode"), []any{pyLoadLocal(v_result, "result")}, nil), pyCall(pyAttr(pyLoadLocal(v_body, "body"), "replace"), []any{" ", "`"}, nil)))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はuuencode の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_xx_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t202_bound := pyBind("_xx_encode", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t202_bound
		v_data := t202_bound[0]
		var v_chunk any = pyUnbound
		var v_group any = pyUnbound
		var v_index any = pyUnbound
		var v_lines any = pyUnbound
		var v_padded any = pyUnbound
		var v_pieces any = pyUnbound
		var v_start any = pyUnbound
		var v_values any = pyUnbound
		_ = v_chunk
		_ = v_data
		_ = v_group
		_ = v_index
		_ = v_lines
		_ = v_padded
		_ = v_pieces
		_ = v_start
		_ = v_values
		return pyRunFunc(func() {
			v_lines = &pyList{items: []any{}}
			t203_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{v_data}, nil), pyInt(45)}, nil))
			for {
				t205_item, t206_ok := t203_iter.next()
				if !t206_ok {
					break
				}
				v_start = t205_item
				t207_code := pyRunLoopBody(func() {
					v_chunk = pySubscript(v_data, &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyInt(45)), step: nil})
					v_pieces = &pyList{items: []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__XX_ALPHABET, "_XX_ALPHABET"), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_chunk, "chunk")}, nil))}}
					t208_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_chunk, "chunk")}, nil), pyInt(3)}, nil))
					for {
						t210_item, t211_ok := t208_iter.next()
						if !t211_ok {
							break
						}
						v_index = t210_item
						t212_code := pyRunLoopBody(func() {
							v_group = pySubscript(pyLoadLocal(v_chunk, "chunk"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(3)), step: nil})
							v_padded = pyBinOp("+", pyLoadLocal(v_group, "group"), pyBinOp("*", []byte("\x00"), pyBinOp("-", pyInt(3), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_group, "group")}, nil))))
							v_values = &pyTuple{items: []any{pyBinOp(">>", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(0)), pyInt(2)), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(0)), pyInt(3)), pyInt(4)), pyBinOp(">>", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(1)), pyInt(4))), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(1)), pyInt(15)), pyInt(2)), pyBinOp(">>", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(2)), pyInt(6))), pyBinOp("&", pySubscript(pyLoadLocal(v_padded, "padded"), pyInt(2)), pyInt(63))}}
							_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "extend"), []any{func() any {
								var v_value any = pyUnbound
								_ = v_value
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyLoadLocal(v_values, "values"))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t213_item, t214_ok := it0.next()
											if !t214_ok {
												it0 = nil
												return nil, false
											}
											v_value = t213_item
											return pySubscript(pyLoadGlobal(asl__evaluator_encoding__XX_ALPHABET, "_XX_ALPHABET"), pyLoadLocal(v_value, "value")), true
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
						if t212_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_lines, "lines"), "append"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil)}, nil)
				})
				if t207_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("\n", "join"), []any{pyLoadLocal(v_lines, "lines")}, nil)})
		})
	}}, "_xx_bytes": &pyMethod{kind: "class", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		v_cls := self
		t215_bound := pyBind("_xx_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t215_bound
		v_text := t215_bound[0]
		v_name := t215_bound[1]
		v_line := t215_bound[2]
		var v_body any = pyUnbound
		var v_data any = pyUnbound
		var v_decoded any = pyUnbound
		var v_encoded any = pyUnbound
		var v_first any = pyUnbound
		var v_fourth any = pyUnbound
		var v_index any = pyUnbound
		var v_length any = pyUnbound
		var v_result any = pyUnbound
		var v_row any = pyUnbound
		var v_second any = pyUnbound
		var v_third any = pyUnbound
		var v_values any = pyUnbound
		_ = v_body
		_ = v_cls
		_ = v_data
		_ = v_decoded
		_ = v_encoded
		_ = v_first
		_ = v_fourth
		_ = v_index
		_ = v_length
		_ = v_line
		_ = v_name
		_ = v_result
		_ = v_row
		_ = v_second
		_ = v_text
		_ = v_third
		_ = v_values
		return pyRunFunc(func() {
			v_body = pyCond(pyTruthy(pyCall(pyAttr(v_text, "endswith"), []any{"\n"}, nil)), func() any { return pySubscript(v_text, &pySlice{start: nil, stop: pyUnary("-", pyInt(1)), step: nil}) }, func() any { return v_text })
			if pyTruthy((!pyTruthy(pyLoadLocal(v_body, "body")))) {
				if pyTruthy(v_text) {
					pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はxxencode の形ではありません")}, nil))
				}
				panic(pyReturnSignal{value: []byte("")})
			}
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			t216_iter := pyIterate(pyCall(pyAttr(pyLoadLocal(v_body, "body"), "split"), []any{"\n"}, nil))
			for {
				t218_item, t219_ok := t216_iter.next()
				if !t219_ok {
					break
				}
				v_row = t218_item
				t220_code := pyRunLoopBody(func() {
					if pyTruthy(pyOr((!pyTruthy(pyLoadLocal(v_row, "row"))), func() any {
						return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__XX_ALPHABET, "_XX_ALPHABET"), pySubscript(pyLoadLocal(v_row, "row"), pyInt(0))))
					})) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はxxencode の形ではありません")}, nil))
					}
					v_length = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__XX_ALPHABET, "_XX_ALPHABET"), "index"), []any{pySubscript(pyLoadLocal(v_row, "row"), pyInt(0))}, nil)
					v_encoded = pySubscript(pyLoadLocal(v_row, "row"), &pySlice{start: pyInt(1), stop: nil, step: nil})
					if pyTruthy(pyOr((!pyTruthy(func() bool {
						t223_cmp := pyInt(1)
						t224_cmp := pyLoadLocal(v_length, "length")
						if !pyCompareOp("<=", t223_cmp, t224_cmp) {
							return false
						}
						t225_cmp := pyInt(45)
						if !pyCompareOp("<=", t224_cmp, t225_cmp) {
							return false
						}
						return true
					}())), func() any {
						return pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_encoded, "encoded")}, nil), pyBinOp("*", pyBinOp("//", pyBinOp("+", pyLoadLocal(v_length, "length"), pyInt(2)), pyInt(3)), pyInt(4)))), func() any {
							return pyCall(pyBuiltin("any"), []any{func() any {
								var v_char any = pyUnbound
								_ = v_char
								var it0 *pyIter
								innerActive0 := false
								_ = innerActive0
								it0 = pyIterate(pyLoadLocal(v_encoded, "encoded"))
								done := false
								var pull func(level int) (any, bool)
								pull = func(level int) (any, bool) {
									switch level {
									case 0:
										for {
											t221_item, t222_ok := it0.next()
											if !t222_ok {
												it0 = nil
												return nil, false
											}
											v_char = t221_item
											return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__XX_ALPHABET, "_XX_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はxxencode の形ではありません")}, nil))
					}
					v_values = func() any {
						var v_char any = pyUnbound
						_ = v_char
						var items []any
						t226_iter := pyIterate(pyLoadLocal(v_encoded, "encoded"))
						for {
							t227_item, t228_ok := t226_iter.next()
							if !t228_ok {
								break
							}
							v_char = t227_item
							items = append(items, pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__XX_ALPHABET, "_XX_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil))
						}
						return &pyList{items: items}
					}()
					v_decoded = pyCall(pyBuiltin("bytearray"), nil, nil)
					t229_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_values, "values")}, nil), pyInt(4)}, nil))
					for {
						t231_item, t232_ok := t229_iter.next()
						if !t232_ok {
							break
						}
						v_index = t231_item
						t233_code := pyRunLoopBody(func() {
							t234_unpack := pyUnpack(pySubscript(pyLoadLocal(v_values, "values"), &pySlice{start: pyLoadLocal(v_index, "index"), stop: pyBinOp("+", pyLoadLocal(v_index, "index"), pyInt(4)), step: nil}), 4)
							v_first = t234_unpack[0]
							v_second = t234_unpack[1]
							v_third = t234_unpack[2]
							v_fourth = t234_unpack[3]
							_ = pyCall(pyAttr(pyLoadLocal(v_decoded, "decoded"), "extend"), []any{&pyTuple{items: []any{pyBinOp("|", pyBinOp("<<", pyLoadLocal(v_first, "first"), pyInt(2)), pyBinOp(">>", pyLoadLocal(v_second, "second"), pyInt(4))), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pyLoadLocal(v_second, "second"), pyInt(15)), pyInt(4)), pyBinOp(">>", pyLoadLocal(v_third, "third"), pyInt(2))), pyBinOp("|", pyBinOp("<<", pyBinOp("&", pyLoadLocal(v_third, "third"), pyInt(3)), pyInt(6)), pyLoadLocal(v_fourth, "fourth"))}}}, nil)
						})
						if t233_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "extend"), []any{pySubscript(pyLoadLocal(v_decoded, "decoded"), &pySlice{start: nil, stop: pyLoadLocal(v_length, "length"), step: nil})}, nil)
				})
				if t220_code == 1 {
					break
				}
			}
			v_result = pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)
			if pyTruthy((!pyEq(pyCall(pyAttr(v_cls, "_xx_encode"), []any{pyLoadLocal(v_result, "result")}, nil), pyLoadLocal(v_body, "body")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はxxencode の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_utf7_text": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t235_bound := pyBind("_utf7_text", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t235_bound
		v_text := t235_bound[0]
		v_name := t235_bound[1]
		v_line := t235_bound[2]
		var v_result any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_result
		_ = v_text
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(v_text)
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t236_item, t237_ok := it0.next()
							if !t237_ok {
								it0 = nil
								return nil, false
							}
							v_char = t236_item
							return pyCompareOp(">", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)), true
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
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はUTF-7 の形ではありません")}, nil))
			}
			func() {
				defer func() {
					t239_exc := recover()
					if t239_exc == nil {
						return
					}
					if pyExcMatches(t239_exc, pyBuiltin("UnicodeError")) {
						pyCurrentExc = append(pyCurrentExc, t239_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はUTF-7 の形ではありません")}, nil))
						return
					}
					panic(t239_exc)
				}()
				v_result = pyCall(pyAttr(pyCall(pyAttr(v_text, "encode"), []any{"ascii"}, nil), "decode"), []any{"utf-7"}, nil)
			}()
			if pyTruthy((!pyEq(pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_result, "result"), "encode"), []any{"utf-7"}, nil), "decode"), []any{"ascii"}, nil), v_text))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はUTF-7 の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_result, "result")})
		})
	}}, "_base32_crockford_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t240_bound := pyBind("_base32_crockford_encode", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t240_bound
		v_data := t240_bound[0]
		var v_bits any = pyUnbound
		var v_buffer any = pyUnbound
		var v_byte any = pyUnbound
		var v_pieces any = pyUnbound
		_ = v_bits
		_ = v_buffer
		_ = v_byte
		_ = v_data
		_ = v_pieces
		return pyRunFunc(func() {
			v_pieces = &pyList{items: []any{}}
			v_buffer = pyInt(0)
			v_bits = pyInt(0)
			t241_iter := pyIterate(v_data)
			for {
				t243_item, t244_ok := t241_iter.next()
				if !t244_ok {
					break
				}
				v_byte = t243_item
				t245_code := pyRunLoopBody(func() {
					v_buffer = pyBinOp("|", pyBinOp("<<", pyLoadLocal(v_buffer, "buffer"), pyInt(8)), pyLoadLocal(v_byte, "byte"))
					v_bits = pyAugAssign("+", pyLoadLocal(v_bits, "bits"), pyInt(8))
					for pyTruthy(pyCompareOp(">=", pyLoadLocal(v_bits, "bits"), pyInt(5))) {
						t247_code := pyRunLoopBody(func() {
							v_bits = pyAugAssign("-", pyLoadLocal(v_bits, "bits"), pyInt(5))
							_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE32_CROCKFORD_ALPHABET, "_BASE32_CROCKFORD_ALPHABET"), pyBinOp("&", pyBinOp(">>", pyLoadLocal(v_buffer, "buffer"), pyLoadLocal(v_bits, "bits")), pyInt(31)))}, nil)
						})
						if t247_code == 1 {
							break
						}
					}
					v_buffer = pyAugAssign("&", pyLoadLocal(v_buffer, "buffer"), pyBinOp("-", pyBinOp("<<", pyInt(1), pyLoadLocal(v_bits, "bits")), pyInt(1)))
				})
				if t245_code == 1 {
					break
				}
			}
			if pyTruthy(pyLoadLocal(v_bits, "bits")) {
				_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE32_CROCKFORD_ALPHABET, "_BASE32_CROCKFORD_ALPHABET"), pyBinOp("&", pyBinOp("<<", pyLoadLocal(v_buffer, "buffer"), pyBinOp("-", pyInt(5), pyLoadLocal(v_bits, "bits"))), pyInt(31)))}, nil)
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil)})
		})
	}}, "_base32_crockford_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t248_bound := pyBind("_base32_crockford_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t248_bound
		v_text := t248_bound[0]
		v_name := t248_bound[1]
		v_line := t248_bound[2]
		var v_bits any = pyUnbound
		var v_buffer any = pyUnbound
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_bits
		_ = v_buffer
		_ = v_char
		_ = v_data
		_ = v_line
		_ = v_name
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(v_text, "strip"), nil, nil), "upper"), nil, nil), "replace"), []any{"-", ""}, nil)
			v_stripped = pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "replace"), []any{"I", "1"}, nil), "replace"), []any{"L", "1"}, nil), "replace"), []any{"O", "0"}, nil)
			if pyTruthy(pyOr(pyContains(&pyTuple{items: []any{pyInt(1), pyInt(3), pyInt(6)}}, pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyInt(8))), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t249_item, t250_ok := it0.next()
								if !t250_ok {
									it0 = nil
									return nil, false
								}
								v_char = t249_item
								return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__BASE32_CROCKFORD_ALPHABET, "_BASE32_CROCKFORD_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はCrockford Base32 の形ではありません")}, nil))
			}
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			v_buffer = pyInt(0)
			v_bits = pyInt(0)
			t251_iter := pyIterate(pyLoadLocal(v_stripped, "stripped"))
			for {
				t253_item, t254_ok := t251_iter.next()
				if !t254_ok {
					break
				}
				v_char = t253_item
				t255_code := pyRunLoopBody(func() {
					v_buffer = pyBinOp("|", pyBinOp("<<", pyLoadLocal(v_buffer, "buffer"), pyInt(5)), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__BASE32_CROCKFORD_ALPHABET, "_BASE32_CROCKFORD_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil))
					v_bits = pyAugAssign("+", pyLoadLocal(v_bits, "bits"), pyInt(5))
					if pyTruthy(pyCompareOp(">=", pyLoadLocal(v_bits, "bits"), pyInt(8))) {
						v_bits = pyAugAssign("-", pyLoadLocal(v_bits, "bits"), pyInt(8))
						_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "append"), []any{pyBinOp("&", pyBinOp(">>", pyLoadLocal(v_buffer, "buffer"), pyLoadLocal(v_bits, "bits")), pyInt(255))}, nil)
					}
					v_buffer = pyAugAssign("&", pyLoadLocal(v_buffer, "buffer"), pyBinOp("-", pyBinOp("<<", pyInt(1), pyLoadLocal(v_bits, "bits")), pyInt(1)))
				})
				if t255_code == 1 {
					break
				}
			}
			if pyTruthy(pyLoadLocal(v_buffer, "buffer")) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はCrockford Base32 の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)})
		})
	}}, "_base36_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t256_bound := pyBind("_base36_encode", []string{"data", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t256_bound
		v_data := t256_bound[0]
		v_name := t256_bound[1]
		v_line := t256_bound[2]
		var v_digits any = pyUnbound
		var v_leading any = pyUnbound
		var v_number any = pyUnbound
		var v_remainder any = pyUnbound
		_ = v_data
		_ = v_digits
		_ = v_leading
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_remainder
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
			}
			v_leading = pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(v_data, "lstrip"), []any{[]byte("\x00")}, nil)}, nil))
			v_number = pyCond(pyTruthy(v_data), func() any { return pyCall(pyAttr(pyBuiltin("int"), "from_bytes"), []any{v_data, "big"}, nil) }, func() any { return pyInt(0) })
			v_digits = &pyList{items: []any{}}
			for pyTruthy(pyLoadLocal(v_number, "number")) {
				t258_code := pyRunLoopBody(func() {
					t259_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_number, "number"), pyInt(36)}, nil), 2)
					v_number = t259_unpack[0]
					v_remainder = t259_unpack[1]
					_ = pyCall(pyAttr(pyLoadLocal(v_digits, "digits"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE36_ALPHABET, "_BASE36_ALPHABET"), pyLoadLocal(v_remainder, "remainder"))}, nil)
				})
				if t258_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("*", "0", pyLoadLocal(v_leading, "leading")), pyCall(pyAttr("", "join"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_digits, "digits")}, nil)}, nil))})
		})
	}}, "_base36_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t260_bound := pyBind("_base36_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t260_bound
		v_text := t260_bound[0]
		v_name := t260_bound[1]
		v_line := t260_bound[2]
		var v_body any = pyUnbound
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_leading any = pyUnbound
		var v_number any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_body
		_ = v_char
		_ = v_data
		_ = v_leading
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(pyCall(pyAttr(v_text, "strip"), nil, nil), "lower"), nil, nil)
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t261_item, t262_ok := it0.next()
							if !t262_ok {
								it0 = nil
								return nil, false
							}
							v_char = t261_item
							return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__BASE36_ALPHABET, "_BASE36_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase36 の形ではありません")}, nil))
			}
			v_leading = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "lstrip"), []any{"0"}, nil)}, nil))
			v_number = pyInt(0)
			t263_iter := pyIterate(pyLoadLocal(v_stripped, "stripped"))
			for {
				t265_item, t266_ok := t263_iter.next()
				if !t266_ok {
					break
				}
				v_char = t265_item
				t267_code := pyRunLoopBody(func() {
					v_number = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_number, "number"), pyInt(36)), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__BASE36_ALPHABET, "_BASE36_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil))
					if pyTruthy(pyCompareOp(">", pyCall(pyAttr(pyLoadLocal(v_number, "number"), "bit_length"), nil, nil), pyBinOp("*", pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), pyInt(8)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
					}
				})
				if t267_code == 1 {
					break
				}
			}
			v_body = pyCond(pyTruthy(pyLoadLocal(v_number, "number")), func() any {
				return pyCall(pyAttr(pyLoadLocal(v_number, "number"), "to_bytes"), []any{pyBinOp("//", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_number, "number"), "bit_length"), nil, nil), pyInt(7)), pyInt(8)), "big"}, nil)
			}, func() any { return []byte("") })
			v_data = pyBinOp("+", pyBinOp("*", []byte("\x00"), pyLoadLocal(v_leading, "leading")), pyLoadLocal(v_body, "body"))
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_data, "data")}, nil), pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_data, "data")})
		})
	}}, "_base45_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t268_bound := pyBind("_base45_encode", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t268_bound
		v_data := t268_bound[0]
		var v_number any = pyUnbound
		var v_pieces any = pyUnbound
		var v_start any = pyUnbound
		_ = v_data
		_ = v_number
		_ = v_pieces
		_ = v_start
		return pyRunFunc(func() {
			v_pieces = &pyList{items: []any{}}
			t269_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyInt(1)), pyInt(2)}, nil))
			for {
				t271_item, t272_ok := t269_iter.next()
				if !t272_ok {
					break
				}
				v_start = t271_item
				t273_code := pyRunLoopBody(func() {
					v_number = pyBinOp("+", pyBinOp("*", pySubscript(v_data, pyLoadLocal(v_start, "start")), pyInt(256)), pySubscript(v_data, pyBinOp("+", pyLoadLocal(v_start, "start"), pyInt(1))))
					_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE45_ALPHABET, "_BASE45_ALPHABET"), pyBinOp("%", pyLoadLocal(v_number, "number"), pyInt(45)))}, nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE45_ALPHABET, "_BASE45_ALPHABET"), pyBinOp("%", pyBinOp("//", pyLoadLocal(v_number, "number"), pyInt(45)), pyInt(45)))}, nil)
					_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE45_ALPHABET, "_BASE45_ALPHABET"), pyBinOp("//", pyLoadLocal(v_number, "number"), pyInt(2025)))}, nil)
				})
				if t273_code == 1 {
					break
				}
			}
			if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyInt(2))) {
				v_number = pySubscript(v_data, pyUnary("-", pyInt(1)))
				_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE45_ALPHABET, "_BASE45_ALPHABET"), pyBinOp("%", pyLoadLocal(v_number, "number"), pyInt(45)))}, nil)
				_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE45_ALPHABET, "_BASE45_ALPHABET"), pyBinOp("//", pyLoadLocal(v_number, "number"), pyInt(45)))}, nil)
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil)})
		})
	}}, "_base45_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t274_bound := pyBind("_base45_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t274_bound
		v_text := t274_bound[0]
		v_name := t274_bound[1]
		v_line := t274_bound[2]
		var v_data any = pyUnbound
		var v_group any = pyUnbound
		var v_limit any = pyUnbound
		var v_number any = pyUnbound
		var v_position any = pyUnbound
		_ = v_data
		_ = v_group
		_ = v_limit
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_position
		_ = v_text
		return pyRunFunc(func() {
			if pyTruthy(pyOr(pyEq(pyBinOp("%", pyCall(pyBuiltin("len"), []any{v_text}, nil), pyInt(3)), pyInt(1)), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(v_text)
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t275_item, t276_ok := it0.next()
								if !t276_ok {
									it0 = nil
									return nil, false
								}
								v_char = t275_item
								return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__BASE45_ALPHABET, "_BASE45_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase45 の形ではありません")}, nil))
			}
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			v_position = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{v_text}, nil))) {
				t278_code := pyRunLoopBody(func() {
					v_group = pySubscript(v_text, &pySlice{start: pyLoadLocal(v_position, "position"), stop: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(3)), step: nil})
					v_number = pyCall(pyBuiltin("sum"), []any{func() any {
						var v_char any = pyUnbound
						_ = v_char
						var v_index any = pyUnbound
						_ = v_index
						var it0 *pyIter
						innerActive0 := false
						_ = innerActive0
						it0 = pyIterate(pyCall(pyBuiltin("enumerate"), []any{pyLoadLocal(v_group, "group")}, nil))
						done := false
						var pull func(level int) (any, bool)
						pull = func(level int) (any, bool) {
							switch level {
							case 0:
								for {
									t279_item, t280_ok := it0.next()
									if !t280_ok {
										it0 = nil
										return nil, false
									}
									t281_unpack := pyUnpack(t279_item, 2)
									v_index = t281_unpack[0]
									v_char = t281_unpack[1]
									return pyBinOp("*", pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__BASE45_ALPHABET, "_BASE45_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil), pyBinOp("**", pyInt(45), pyLoadLocal(v_index, "index"))), true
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
					v_limit = pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_group, "group")}, nil), pyInt(3))), func() any { return pyInt(65535) }, func() any { return pyInt(255) })
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_number, "number"), pyLoadLocal(v_limit, "limit"))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase45 の形ではありません")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "extend"), []any{pyCall(pyAttr(pyLoadLocal(v_number, "number"), "to_bytes"), []any{pyCond(pyTruthy(pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_group, "group")}, nil), pyInt(3))), func() any { return pyInt(2) }, func() any { return pyInt(1) }), "big"}, nil)}, nil)
					v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(3))
				})
				if t278_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)})
		})
	}}, "_base62_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t282_bound := pyBind("_base62_encode", []string{"data", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t282_bound
		v_data := t282_bound[0]
		v_name := t282_bound[1]
		v_line := t282_bound[2]
		var v_digits any = pyUnbound
		var v_leading any = pyUnbound
		var v_number any = pyUnbound
		var v_remainder any = pyUnbound
		_ = v_data
		_ = v_digits
		_ = v_leading
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_remainder
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
			}
			v_leading = pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(v_data, "lstrip"), []any{[]byte("\x00")}, nil)}, nil))
			v_number = pyCond(pyTruthy(v_data), func() any { return pyCall(pyAttr(pyBuiltin("int"), "from_bytes"), []any{v_data, "big"}, nil) }, func() any { return pyInt(0) })
			v_digits = &pyList{items: []any{}}
			for pyTruthy(pyLoadLocal(v_number, "number")) {
				t284_code := pyRunLoopBody(func() {
					t285_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_number, "number"), pyInt(62)}, nil), 2)
					v_number = t285_unpack[0]
					v_remainder = t285_unpack[1]
					_ = pyCall(pyAttr(pyLoadLocal(v_digits, "digits"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE62_ALPHABET, "_BASE62_ALPHABET"), pyLoadLocal(v_remainder, "remainder"))}, nil)
				})
				if t284_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("*", "0", pyLoadLocal(v_leading, "leading")), pyCall(pyAttr("", "join"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_digits, "digits")}, nil)}, nil))})
		})
	}}, "_base62_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t286_bound := pyBind("_base62_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t286_bound
		v_text := t286_bound[0]
		v_name := t286_bound[1]
		v_line := t286_bound[2]
		var v_body any = pyUnbound
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_leading any = pyUnbound
		var v_number any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_body
		_ = v_char
		_ = v_data
		_ = v_leading
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t287_item, t288_ok := it0.next()
							if !t288_ok {
								it0 = nil
								return nil, false
							}
							v_char = t287_item
							return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__BASE62_ALPHABET, "_BASE62_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase62 の形ではありません")}, nil))
			}
			v_leading = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "lstrip"), []any{"0"}, nil)}, nil))
			v_number = pyInt(0)
			t289_iter := pyIterate(pyLoadLocal(v_stripped, "stripped"))
			for {
				t291_item, t292_ok := t289_iter.next()
				if !t292_ok {
					break
				}
				v_char = t291_item
				t293_code := pyRunLoopBody(func() {
					v_number = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_number, "number"), pyInt(62)), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__BASE62_ALPHABET, "_BASE62_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil))
					if pyTruthy(pyCompareOp(">", pyCall(pyAttr(pyLoadLocal(v_number, "number"), "bit_length"), nil, nil), pyBinOp("*", pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), pyInt(8)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
					}
				})
				if t293_code == 1 {
					break
				}
			}
			v_body = pyCond(pyTruthy(pyLoadLocal(v_number, "number")), func() any {
				return pyCall(pyAttr(pyLoadLocal(v_number, "number"), "to_bytes"), []any{pyBinOp("//", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_number, "number"), "bit_length"), nil, nil), pyInt(7)), pyInt(8)), "big"}, nil)
			}, func() any { return []byte("") })
			v_data = pyBinOp("+", pyBinOp("*", []byte("\x00"), pyLoadLocal(v_leading, "leading")), pyLoadLocal(v_body, "body"))
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_data, "data")}, nil), pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_data, "data")})
		})
	}}, "_base58_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t294_bound := pyBind("_base58_encode", []string{"data", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t294_bound
		v_data := t294_bound[0]
		v_name := t294_bound[1]
		v_line := t294_bound[2]
		var v_digits any = pyUnbound
		var v_leading any = pyUnbound
		var v_number any = pyUnbound
		var v_remainder any = pyUnbound
		_ = v_data
		_ = v_digits
		_ = v_leading
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_remainder
		return pyRunFunc(func() {
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
			}
			v_leading = pyBinOp("-", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(v_data, "lstrip"), []any{[]byte("\x00")}, nil)}, nil))
			v_number = pyCond(pyTruthy(v_data), func() any { return pyCall(pyAttr(pyBuiltin("int"), "from_bytes"), []any{v_data, "big"}, nil) }, func() any { return pyInt(0) })
			v_digits = &pyList{items: []any{}}
			for pyTruthy(pyLoadLocal(v_number, "number")) {
				t296_code := pyRunLoopBody(func() {
					t297_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_number, "number"), pyInt(58)}, nil), 2)
					v_number = t297_unpack[0]
					v_remainder = t297_unpack[1]
					_ = pyCall(pyAttr(pyLoadLocal(v_digits, "digits"), "append"), []any{pySubscript(pyLoadGlobal(asl__evaluator_encoding__BASE58_ALPHABET, "_BASE58_ALPHABET"), pyLoadLocal(v_remainder, "remainder"))}, nil)
				})
				if t296_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyBinOp("+", pyBinOp("*", "1", pyLoadLocal(v_leading, "leading")), pyCall(pyAttr("", "join"), []any{pyCall(pyBuiltin("reversed"), []any{pyLoadLocal(v_digits, "digits")}, nil)}, nil))})
		})
	}}, "_base58_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t298_bound := pyBind("_base58_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t298_bound
		v_text := t298_bound[0]
		v_name := t298_bound[1]
		v_line := t298_bound[2]
		var v_body any = pyUnbound
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_leading any = pyUnbound
		var v_number any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_body
		_ = v_char
		_ = v_data
		_ = v_leading
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t299_item, t300_ok := it0.next()
							if !t300_ok {
								it0 = nil
								return nil, false
							}
							v_char = t299_item
							return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__BASE58_ALPHABET, "_BASE58_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase58 の形ではありません")}, nil))
			}
			v_leading = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyCall(pyBuiltin("len"), []any{pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "lstrip"), []any{"1"}, nil)}, nil))
			v_number = pyInt(0)
			t301_iter := pyIterate(pyLoadLocal(v_stripped, "stripped"))
			for {
				t303_item, t304_ok := t301_iter.next()
				if !t304_ok {
					break
				}
				v_char = t303_item
				t305_code := pyRunLoopBody(func() {
					v_number = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_number, "number"), pyInt(58)), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__BASE58_ALPHABET, "_BASE58_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil))
					if pyTruthy(pyCompareOp(">", pyCall(pyAttr(pyLoadLocal(v_number, "number"), "bit_length"), nil, nil), pyBinOp("*", pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), pyInt(8)))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
					}
				})
				if t305_code == 1 {
					break
				}
			}
			v_body = pyCond(pyTruthy(pyLoadLocal(v_number, "number")), func() any {
				return pyCall(pyAttr(pyLoadLocal(v_number, "number"), "to_bytes"), []any{pyBinOp("//", pyBinOp("+", pyCall(pyAttr(pyLoadLocal(v_number, "number"), "bit_length"), nil, nil), pyInt(7)), pyInt(8)), "big"}, nil)
			}, func() any { return []byte("") })
			v_data = pyBinOp("+", pyBinOp("*", []byte("\x00"), pyLoadLocal(v_leading, "leading")), pyLoadLocal(v_body, "body"))
			if pyTruthy(pyCompareOp(">", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_data, "data")}, nil), pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は ", pyFStrValue(pyLoadGlobal(asl__evaluator_encoding__BASE58_LIMIT, "_BASE58_LIMIT"), 0, ""), " バイトまでです")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_data, "data")})
		})
	}}, "_z85_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t306_bound := pyBind("_z85_encode", []string{"data", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t306_bound
		v_data := t306_bound[0]
		v_name := t306_bound[1]
		v_line := t306_bound[2]
		var v_digits any = pyUnbound
		var v_number any = pyUnbound
		var v_pieces any = pyUnbound
		var v_position any = pyUnbound
		var v_remainder any = pyUnbound
		var v_start any = pyUnbound
		_ = v_data
		_ = v_digits
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_pieces
		_ = v_position
		_ = v_remainder
		_ = v_start
		return pyRunFunc(func() {
			if pyTruthy(pyBinOp("%", pyCall(pyBuiltin("len"), []any{v_data}, nil), pyInt(4))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の対象は4 バイトの倍数で書いてください")}, nil))
			}
			v_pieces = &pyList{items: []any{}}
			t307_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{v_data}, nil), pyInt(4)}, nil))
			for {
				t309_item, t310_ok := t307_iter.next()
				if !t310_ok {
					break
				}
				v_start = t309_item
				t311_code := pyRunLoopBody(func() {
					v_number = pyCall(pyAttr(pyBuiltin("int"), "from_bytes"), []any{pySubscript(v_data, &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyInt(4)), step: nil}), "big"}, nil)
					v_digits = pyBinOp("*", &pyList{items: []any{""}}, pyInt(5))
					t312_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(4), pyUnary("-", pyInt(1)), pyUnary("-", pyInt(1))}, nil))
					for {
						t314_item, t315_ok := t312_iter.next()
						if !t315_ok {
							break
						}
						v_position = t314_item
						t316_code := pyRunLoopBody(func() {
							t317_unpack := pyUnpack(pyCall(pyBuiltin("divmod"), []any{pyLoadLocal(v_number, "number"), pyInt(85)}, nil), 2)
							v_number = t317_unpack[0]
							v_remainder = t317_unpack[1]
							pySetItem(pyLoadLocal(v_digits, "digits"), pyLoadLocal(v_position, "position"), pySubscript(pyLoadGlobal(asl__evaluator_encoding__Z85_ALPHABET, "_Z85_ALPHABET"), pyLoadLocal(v_remainder, "remainder")))
						})
						if t316_code == 1 {
							break
						}
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_pieces, "pieces"), "append"), []any{pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_digits, "digits")}, nil)}, nil)
				})
				if t311_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{pyLoadLocal(v_pieces, "pieces")}, nil)})
		})
	}}, "_z85_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t318_bound := pyBind("_z85_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t318_bound
		v_text := t318_bound[0]
		v_name := t318_bound[1]
		v_line := t318_bound[2]
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_number any = pyUnbound
		var v_start any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_char
		_ = v_data
		_ = v_line
		_ = v_name
		_ = v_number
		_ = v_start
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyOr(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyInt(5)), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t319_item, t320_ok := it0.next()
								if !t320_ok {
									it0 = nil
									return nil, false
								}
								v_char = t319_item
								return (!pyContains(pyLoadGlobal(asl__evaluator_encoding__Z85_ALPHABET, "_Z85_ALPHABET"), pyLoadLocal(v_char, "char"))), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はZ85 の形ではありません")}, nil))
			}
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			t321_iter := pyIterate(pyCall(pyBuiltin("range"), []any{pyInt(0), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyInt(5)}, nil))
			for {
				t323_item, t324_ok := t321_iter.next()
				if !t324_ok {
					break
				}
				v_start = t323_item
				t325_code := pyRunLoopBody(func() {
					v_number = pyInt(0)
					t326_iter := pyIterate(pySubscript(pyLoadLocal(v_stripped, "stripped"), &pySlice{start: pyLoadLocal(v_start, "start"), stop: pyBinOp("+", pyLoadLocal(v_start, "start"), pyInt(5)), step: nil}))
					for {
						t328_item, t329_ok := t326_iter.next()
						if !t329_ok {
							break
						}
						v_char = t328_item
						t330_code := pyRunLoopBody(func() {
							v_number = pyBinOp("+", pyBinOp("*", pyLoadLocal(v_number, "number"), pyInt(85)), pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding__Z85_ALPHABET, "_Z85_ALPHABET"), "index"), []any{pyLoadLocal(v_char, "char")}, nil))
						})
						if t330_code == 1 {
							break
						}
					}
					if pyTruthy(pyCompareOp(">", pyLoadLocal(v_number, "number"), pyInt(4294967295))) {
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はZ85 の形ではありません")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "extend"), []any{pyCall(pyAttr(pyLoadLocal(v_number, "number"), "to_bytes"), []any{pyInt(4), "big"}, nil)}, nil)
				})
				if t325_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)})
		})
	}}, "_base64_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t331_bound := pyBind("_base64_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t331_bound
		v_text := t331_bound[0]
		v_name := t331_bound[1]
		v_line := t331_bound[2]
		var v_stripped any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			func() {
				defer func() {
					t333_exc := recover()
					if t333_exc == nil {
						return
					}
					if pyExcMatches(t333_exc, &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_binascii, "binascii"), "Error"), pyBuiltin("UnicodeEncodeError")}}) {
						pyCurrentExc = append(pyCurrentExc, t333_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase64 の形ではありません")}, nil))
						return
					}
					panic(t333_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b64decode"), []any{pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "encode"), []any{"ascii"}, nil)}, pyKwargs("validate", true))})
			}()
		})
	}}, "_base64_url_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t334_bound := pyBind("_base64_url_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t334_bound
		v_text := t334_bound[0]
		v_name := t334_bound[1]
		v_line := t334_bound[2]
		var v_padded any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_padded
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t335_item, t336_ok := it0.next()
							if !t336_ok {
								it0 = nil
								return nil, false
							}
							v_char = t335_item
							return (!pyContains("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_=", pyLoadLocal(v_char, "char"))), true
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
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はURL 用 Base64 の形ではありません")}, nil))
			}
			v_padded = pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "rstrip"), []any{"="}, nil)
			if pyTruthy(pyOr(pyContains(pyLoadLocal(v_padded, "padded"), "="), func() any {
				return pyEq(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_padded, "padded")}, nil), pyInt(4)), pyInt(1))
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はURL 用 Base64 の形ではありません")}, nil))
			}
			v_padded = pyAugAssign("+", pyLoadLocal(v_padded, "padded"), pyBinOp("*", "=", pyBinOp("%", pyUnary("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_padded, "padded")}, nil)), pyInt(4))))
			func() {
				defer func() {
					t338_exc := recover()
					if t338_exc == nil {
						return
					}
					if pyExcMatches(t338_exc, &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_binascii, "binascii"), "Error"), pyBuiltin("UnicodeEncodeError")}}) {
						pyCurrentExc = append(pyCurrentExc, t338_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はURL 用 Base64 の形ではありません")}, nil))
						return
					}
					panic(t338_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "urlsafe_b64decode"), []any{pyCall(pyAttr(pyLoadLocal(v_padded, "padded"), "encode"), []any{"ascii"}, nil)}, nil)})
			}()
		})
	}}, "_base32_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t339_bound := pyBind("_base32_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t339_bound
		v_text := t339_bound[0]
		v_name := t339_bound[1]
		v_line := t339_bound[2]
		var v_core any = pyUnbound
		var v_data any = pyUnbound
		var v_expected any = pyUnbound
		var v_padding any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_core
		_ = v_data
		_ = v_expected
		_ = v_line
		_ = v_name
		_ = v_padding
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(pyCall(pyAttr(v_text, "strip"), nil, nil), "upper"), nil, nil)
			v_core = pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "rstrip"), []any{"="}, nil)
			v_padding = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil))
			v_expected = pyBinOp("%", pyUnary("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil)), pyInt(8))
			if pyTruthy(pyOr(pyContains(pyLoadLocal(v_core, "core"), "="), func() any {
				return pyOr(pyContains(&pyTuple{items: []any{pyInt(1), pyInt(3), pyInt(6)}}, pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil), pyInt(8))), func() any {
					return pyOr(pyAnd(pyLoadLocal(v_padding, "padding"), func() any { return (!pyEq(pyLoadLocal(v_padding, "padding"), pyLoadLocal(v_expected, "expected"))) }), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_core, "core"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t340_item, t341_ok := it0.next()
										if !t341_ok {
											it0 = nil
											return nil, false
										}
										v_char = t340_item
										return (!pyContains("ABCDEFGHIJKLMNOPQRSTUVWXYZ234567", pyLoadLocal(v_char, "char"))), true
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
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase32 の形ではありません")}, nil))
			}
			func() {
				defer func() {
					t343_exc := recover()
					if t343_exc == nil {
						return
					}
					if pyExcMatches(t343_exc, &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_binascii, "binascii"), "Error"), pyBuiltin("UnicodeEncodeError")}}) {
						pyCurrentExc = append(pyCurrentExc, t343_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase32 の形ではありません")}, nil))
						return
					}
					panic(t343_exc)
				}()
				v_data = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32decode"), []any{pyCall(pyAttr(pyBinOp("+", pyLoadLocal(v_core, "core"), pyBinOp("*", "=", pyLoadLocal(v_expected, "expected"))), "encode"), []any{"ascii"}, nil)}, nil)
			}()
			if pyTruthy((!pyEq(pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32encode"), []any{pyLoadLocal(v_data, "data")}, nil), "decode"), []any{"ascii"}, nil), "rstrip"), []any{"="}, nil), pyLoadLocal(v_core, "core")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase32 の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_data, "data")})
		})
	}}, "_base85_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t344_bound := pyBind("_base85_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t344_bound
		v_text := t344_bound[0]
		v_name := t344_bound[1]
		v_line := t344_bound[2]
		var v_data any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_data
		_ = v_line
		_ = v_name
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyEq(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyInt(5)), pyInt(1))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase85 の形ではありません")}, nil))
			}
			func() {
				defer func() {
					t346_exc := recover()
					if t346_exc == nil {
						return
					}
					if pyExcMatches(t346_exc, &pyTuple{items: []any{pyBuiltin("ValueError"), pyBuiltin("UnicodeEncodeError")}}) {
						pyCurrentExc = append(pyCurrentExc, t346_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase85 の形ではありません")}, nil))
						return
					}
					panic(t346_exc)
				}()
				v_data = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b85decode"), []any{pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "encode"), []any{"ascii"}, nil)}, nil)
			}()
			if pyTruthy((!pyEq(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b85encode"), []any{pyLoadLocal(v_data, "data")}, nil), "decode"), []any{"ascii"}, nil), pyLoadLocal(v_stripped, "stripped")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase85 の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_data, "data")})
		})
	}}, "_ascii85_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t347_bound := pyBind("_ascii85_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t347_bound
		v_text := t347_bound[0]
		v_name := t347_bound[1]
		v_line := t347_bound[2]
		var v_data any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_data
		_ = v_line
		_ = v_name
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyOr(pyEq(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyInt(5)), pyInt(1)), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t348_item, t349_ok := it0.next()
								if !t349_ok {
									it0 = nil
									return nil, false
								}
								v_char = t348_item
								return (!pyTruthy(func() bool {
									t350_cmp := "!"
									t351_cmp := pyLoadLocal(v_char, "char")
									if !pyCompareOp("<=", t350_cmp, t351_cmp) {
										return false
									}
									t352_cmp := "u"
									if !pyCompareOp("<=", t351_cmp, t352_cmp) {
										return false
									}
									return true
								}())), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はAscii85 の形ではありません")}, nil))
			}
			func() {
				defer func() {
					t354_exc := recover()
					if t354_exc == nil {
						return
					}
					if pyExcMatches(t354_exc, &pyTuple{items: []any{pyBuiltin("ValueError"), pyBuiltin("UnicodeEncodeError")}}) {
						pyCurrentExc = append(pyCurrentExc, t354_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はAscii85 の形ではありません")}, nil))
						return
					}
					panic(t354_exc)
				}()
				v_data = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "a85decode"), []any{pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "encode"), []any{"ascii"}, nil)}, nil)
			}()
			if pyTruthy((!pyEq(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "a85encode"), []any{pyLoadLocal(v_data, "data")}, nil), "decode"), []any{"ascii"}, nil), pyLoadLocal(v_stripped, "stripped")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はAscii85 の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_data, "data")})
		})
	}}, "_quoted_printable_encode": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t355_bound := pyBind("_quoted_printable_encode", []string{"data"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t355_bound
		v_data := t355_bound[0]
		_ = v_data
		return pyRunFunc(func() {
			panic(pyReturnSignal{value: pyCall(pyAttr("", "join"), []any{func() any {
				var v_byte any = pyUnbound
				_ = v_byte
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(v_data)
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t356_item, t357_ok := it0.next()
							if !t357_ok {
								it0 = nil
								return nil, false
							}
							v_byte = t356_item
							return pyCond(pyTruthy(pyAnd(func() bool {
								t358_cmp := pyInt(33)
								t359_cmp := pyLoadLocal(v_byte, "byte")
								if !pyCompareOp("<=", t358_cmp, t359_cmp) {
									return false
								}
								t360_cmp := pyInt(126)
								if !pyCompareOp("<=", t359_cmp, t360_cmp) {
									return false
								}
								return true
							}(), func() any { return (!pyEq(pyLoadLocal(v_byte, "byte"), pyInt(61))) })), func() any { return pyCall(pyBuiltin("chr"), []any{pyLoadLocal(v_byte, "byte")}, nil) }, func() any { return pyFStr("=", pyFStrValue(pyLoadLocal(v_byte, "byte"), 0, "02X")) }), true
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
	}}, "_punycode_text": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t361_bound := pyBind("_punycode_text", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t361_bound
		v_text := t361_bound[0]
		v_name := t361_bound[1]
		v_line := t361_bound[2]
		var v_canonical any = pyUnbound
		var v_decoded any = pyUnbound
		_ = v_canonical
		_ = v_decoded
		_ = v_line
		_ = v_name
		_ = v_text
		return pyRunFunc(func() {
			if pyTruthy(pyCall(pyBuiltin("any"), []any{func() any {
				var v_char any = pyUnbound
				_ = v_char
				var it0 *pyIter
				innerActive0 := false
				_ = innerActive0
				it0 = pyIterate(v_text)
				done := false
				var pull func(level int) (any, bool)
				pull = func(level int) (any, bool) {
					switch level {
					case 0:
						for {
							t362_item, t363_ok := it0.next()
							if !t363_ok {
								it0 = nil
								return nil, false
							}
							v_char = t362_item
							return pyCompareOp(">", pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil), pyInt(127)), true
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
			}()}, nil)) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はPunycode の形ではありません")}, nil))
			}
			func() {
				defer func() {
					t365_exc := recover()
					if t365_exc == nil {
						return
					}
					if pyExcMatches(t365_exc, &pyTuple{items: []any{pyBuiltin("UnicodeError"), pyBuiltin("OverflowError")}}) {
						pyCurrentExc = append(pyCurrentExc, t365_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はPunycode の形ではありません")}, nil))
						return
					}
					panic(t365_exc)
				}()
				v_decoded = pyCall(pyAttr(pyCall(pyAttr(v_text, "encode"), []any{"ascii"}, nil), "decode"), []any{"punycode"}, nil)
				v_canonical = pyCall(pyAttr(pyCall(pyAttr(pyLoadLocal(v_decoded, "decoded"), "encode"), []any{"punycode"}, nil), "decode"), []any{"ascii"}, nil)
			}()
			if pyTruthy((!pyEq(pyLoadLocal(v_canonical, "canonical"), v_text))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はPunycode の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_decoded, "decoded")})
		})
	}}, "_quoted_printable_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t366_bound := pyBind("_quoted_printable_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t366_bound
		v_text := t366_bound[0]
		v_name := t366_bound[1]
		v_line := t366_bound[2]
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_digits any = pyUnbound
		var v_position any = pyUnbound
		_ = v_char
		_ = v_data
		_ = v_digits
		_ = v_line
		_ = v_name
		_ = v_position
		_ = v_text
		return pyRunFunc(func() {
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			v_position = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{v_text}, nil))) {
				t368_code := pyRunLoopBody(func() {
					v_char = pySubscript(v_text, pyLoadLocal(v_position, "position"))
					if pyTruthy((!pyEq(pyLoadLocal(v_char, "char"), "="))) {
						if pyTruthy((!pyTruthy(pyOr(func() bool {
							t369_cmp := " "
							t370_cmp := pyLoadLocal(v_char, "char")
							if !pyCompareOp("<=", t369_cmp, t370_cmp) {
								return false
							}
							t371_cmp := "~"
							if !pyCompareOp("<=", t370_cmp, t371_cmp) {
								return false
							}
							return true
						}(), func() any { return pyEq(pyLoadLocal(v_char, "char"), "\t") })))) {
							pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はQuoted-Printable の形ではありません")}, nil))
						}
						_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "append"), []any{pyCall(pyBuiltin("ord"), []any{pyLoadLocal(v_char, "char")}, nil)}, nil)
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						panic(pyContinueSignal{})
					}
					v_digits = pySubscript(v_text, &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(3)), step: nil})
					if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_digits, "digits")}, nil), pyInt(2))), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_digit any = pyUnbound
							_ = v_digit
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_digits, "digits"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t372_item, t373_ok := it0.next()
										if !t373_ok {
											it0 = nil
											return nil, false
										}
										v_digit = t372_item
										return (!pyContains("0123456789abcdefABCDEF", pyLoadLocal(v_digit, "digit"))), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の = の後ろには16 進数を 2 桁書いてください")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "append"), []any{pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digits, "digits"), pyInt(16)}, nil)}, nil)
					v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(3))
				})
				if t368_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)})
		})
	}}, "_base32_hex_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t374_bound := pyBind("_base32_hex_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t374_bound
		v_text := t374_bound[0]
		v_name := t374_bound[1]
		v_line := t374_bound[2]
		var v_core any = pyUnbound
		var v_data any = pyUnbound
		var v_expected any = pyUnbound
		var v_padding any = pyUnbound
		var v_stripped any = pyUnbound
		_ = v_core
		_ = v_data
		_ = v_expected
		_ = v_line
		_ = v_name
		_ = v_padding
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(pyCall(pyAttr(v_text, "strip"), nil, nil), "upper"), nil, nil)
			v_core = pyCall(pyAttr(pyLoadLocal(v_stripped, "stripped"), "rstrip"), []any{"="}, nil)
			v_padding = pyBinOp("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil))
			v_expected = pyBinOp("%", pyUnary("-", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil)), pyInt(8))
			if pyTruthy(pyOr(pyContains(pyLoadLocal(v_core, "core"), "="), func() any {
				return pyOr(pyContains(&pyTuple{items: []any{pyInt(1), pyInt(3), pyInt(6)}}, pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_core, "core")}, nil), pyInt(8))), func() any {
					return pyOr(pyAnd(pyLoadLocal(v_padding, "padding"), func() any { return (!pyEq(pyLoadLocal(v_padding, "padding"), pyLoadLocal(v_expected, "expected"))) }), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_char any = pyUnbound
							_ = v_char
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_core, "core"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t375_item, t376_ok := it0.next()
										if !t376_ok {
											it0 = nil
											return nil, false
										}
										v_char = t375_item
										return (!pyContains("0123456789ABCDEFGHIJKLMNOPQRSTUV", pyLoadLocal(v_char, "char"))), true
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
				})
			})) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase32hex の形ではありません")}, nil))
			}
			func() {
				defer func() {
					t378_exc := recover()
					if t378_exc == nil {
						return
					}
					if pyExcMatches(t378_exc, &pyTuple{items: []any{pyAttr(pyLoadGlobal(asl__evaluator_encoding_binascii, "binascii"), "Error"), pyBuiltin("UnicodeEncodeError")}}) {
						pyCurrentExc = append(pyCurrentExc, t378_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase32hex の形ではありません")}, nil))
						return
					}
					panic(t378_exc)
				}()
				v_data = pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32hexdecode"), []any{pyCall(pyAttr(pyBinOp("+", pyLoadLocal(v_core, "core"), pyBinOp("*", "=", pyLoadLocal(v_expected, "expected"))), "encode"), []any{"ascii"}, nil)}, nil)
			}()
			if pyTruthy((!pyEq(pyCall(pyAttr(pyCall(pyAttr(pyCall(pyAttr(pyLoadGlobal(asl__evaluator_encoding_base64, "base64"), "b32hexencode"), []any{pyLoadLocal(v_data, "data")}, nil), "decode"), []any{"ascii"}, nil), "rstrip"), []any{"="}, nil), pyLoadLocal(v_core, "core")))) {
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列はBase32hex の形ではありません")}, nil))
			}
			panic(pyReturnSignal{value: pyLoadLocal(v_data, "data")})
		})
	}}, "_hex_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t379_bound := pyBind("_hex_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t379_bound
		v_text := t379_bound[0]
		v_name := t379_bound[1]
		v_line := t379_bound[2]
		var v_stripped any = pyUnbound
		_ = v_line
		_ = v_name
		_ = v_stripped
		_ = v_text
		return pyRunFunc(func() {
			v_stripped = pyCall(pyAttr(v_text, "strip"), nil, nil)
			if pyTruthy(pyOr(pyBinOp("%", pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_stripped, "stripped")}, nil), pyInt(2)), func() any {
				return pyCall(pyBuiltin("any"), []any{func() any {
					var v_char any = pyUnbound
					_ = v_char
					var it0 *pyIter
					innerActive0 := false
					_ = innerActive0
					it0 = pyIterate(pyLoadLocal(v_stripped, "stripped"))
					done := false
					var pull func(level int) (any, bool)
					pull = func(level int) (any, bool) {
						switch level {
						case 0:
							for {
								t380_item, t381_ok := it0.next()
								if !t381_ok {
									it0 = nil
									return nil, false
								}
								v_char = t380_item
								return (!pyContains("0123456789abcdefABCDEF", pyLoadLocal(v_char, "char"))), true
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
				pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列は16 進数の形ではありません")}, nil))
			}
			func() {
				defer func() {
					t383_exc := recover()
					if t383_exc == nil {
						return
					}
					if pyExcMatches(t383_exc, pyBuiltin("ValueError")) {
						pyCurrentExc = append(pyCurrentExc, t383_exc)
						defer func() { pyCurrentExc = pyCurrentExc[:len(pyCurrentExc)-1] }()
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の文字列は16 進数の形ではありません")}, nil))
						return
					}
					panic(t383_exc)
				}()
				panic(pyReturnSignal{value: pyCall(pyAttr(pyBuiltin("bytes"), "fromhex"), []any{pyLoadLocal(v_stripped, "stripped")}, nil)})
			}()
		})
	}}, "_url_bytes": &pyMethod{kind: "static", fn: func(self any, args []any, kwargs map[string]any) any {
		defer pyEnter()()
		t384_bound := pyBind("_url_bytes", []string{"text", "name", "line"}, []any{}, []string{}, []any{}, args, kwargs)
		_ = t384_bound
		v_text := t384_bound[0]
		v_name := t384_bound[1]
		v_line := t384_bound[2]
		var v_char any = pyUnbound
		var v_data any = pyUnbound
		var v_digits any = pyUnbound
		var v_position any = pyUnbound
		_ = v_char
		_ = v_data
		_ = v_digits
		_ = v_line
		_ = v_name
		_ = v_position
		_ = v_text
		return pyRunFunc(func() {
			v_data = pyCall(pyBuiltin("bytearray"), nil, nil)
			v_position = pyInt(0)
			for pyTruthy(pyCompareOp("<", pyLoadLocal(v_position, "position"), pyCall(pyBuiltin("len"), []any{v_text}, nil))) {
				t386_code := pyRunLoopBody(func() {
					v_char = pySubscript(v_text, pyLoadLocal(v_position, "position"))
					if pyTruthy((!pyEq(pyLoadLocal(v_char, "char"), "%"))) {
						_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "extend"), []any{pyCall(pyAttr(pyLoadLocal(v_char, "char"), "encode"), []any{"utf-8"}, nil)}, nil)
						v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(1))
						panic(pyContinueSignal{})
					}
					v_digits = pySubscript(v_text, &pySlice{start: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(1)), stop: pyBinOp("+", pyLoadLocal(v_position, "position"), pyInt(3)), step: nil})
					if pyTruthy(pyOr((!pyEq(pyCall(pyBuiltin("len"), []any{pyLoadLocal(v_digits, "digits")}, nil), pyInt(2))), func() any {
						return pyCall(pyBuiltin("any"), []any{func() any {
							var v_digit any = pyUnbound
							_ = v_digit
							var it0 *pyIter
							innerActive0 := false
							_ = innerActive0
							it0 = pyIterate(pyLoadLocal(v_digits, "digits"))
							done := false
							var pull func(level int) (any, bool)
							pull = func(level int) (any, bool) {
								switch level {
								case 0:
									for {
										t387_item, t388_ok := it0.next()
										if !t388_ok {
											it0 = nil
											return nil, false
										}
										v_digit = t387_item
										return (!pyContains("0123456789abcdefABCDEF", pyLoadLocal(v_digit, "digit"))), true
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
						pyRaise(pyCall(pyLoadGlobal(asl__evaluator_encoding_AslRuntimeError, "AslRuntimeError"), []any{pyFStr("line ", pyFStrValue(v_line, 0, ""), ": ", pyFStrValue(v_name, 0, ""), " の % の後ろには16 進数を 2 桁書いてください")}, nil))
					}
					_ = pyCall(pyAttr(pyLoadLocal(v_data, "data"), "append"), []any{pyCall(pyBuiltin("int"), []any{pyLoadLocal(v_digits, "digits"), pyInt(16)}, nil)}, nil)
					v_position = pyAugAssign("+", pyLoadLocal(v_position, "position"), pyInt(3))
				})
				if t386_code == 1 {
					break
				}
			}
			panic(pyReturnSignal{value: pyCall(pyBuiltin("bytes"), []any{pyLoadLocal(v_data, "data")}, nil)})
		})
	}}}, t1_classVars)
	t1_classVars["_MORSE_CODES"] = pyDictLiteral("a", ".-", "b", "-...", "c", "-.-.", "d", "-..", "e", ".", "f", "..-.", "g", "--.", "h", "....", "i", "..", "j", ".---", "k", "-.-", "l", ".-..", "m", "--", "n", "-.", "o", "---", "p", ".--.", "q", "--.-", "r", ".-.", "s", "...", "t", "-", "u", "..-", "v", "...-", "w", ".--", "x", "-..-", "y", "-.--", "z", "--..", "0", "-----", "1", ".----", "2", "..---", "3", "...--", "4", "....-", "5", ".....", "6", "-....", "7", "--...", "8", "---..", "9", "----.", ".", ".-.-.-", ",", "--..--", "?", "..--..", "'", ".----.", "!", "-.-.--", "/", "-..-.", "(", "-.--.", ")", "-.--.-", "&", ".-...", ":", "---...", ";", "-.-.-.", "=", "-...-", "+", ".-.-.", "-", "-....-", "_", "..--.-", "\"", ".-..-.", "@", ".--.-.")
	asl__evaluator_encoding__EncodingMixin = t389_class
}
