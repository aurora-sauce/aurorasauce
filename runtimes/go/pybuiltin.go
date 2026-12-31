// 📌 Python組み込み関数
package main

import (
	"fmt"
	"math"
	"math/big"
	"reflect"
	"strconv"
	"strings"
	"unicode/utf8"
)

func pyToBytes(v any) []byte {
	switch x := v.(type) {
	case []byte:
		return x
	case *pyByteArray:
		return x.data
	case string:
		panic(pyExc("TypeError",
			"string argument without an encoding"))
	case *pyList, *pyTuple:
		items := pyIterItems(v)
		out := make([]byte, len(items))
		for i, e := range items {
			n := pyToInt64(e)
			if n < 0 || n > 255 {
				panic(pyExc("ValueError",
					"bytes must be in range(0, 256)"))
			}
			out[i] = byte(n)
		}
		return out
	case *big.Int:
		n := pyToInt64(x)
		if n < 0 {
			panic(pyExc("ValueError", "negative count"))
		}
		return make([]byte, n)
	}
	panic(pyExc("TypeError",
		"cannot convert '"+pyTypeName(v)+"' object to bytes"))
}

// 💡 int変換
func pyToIntValue(v any, base int) *big.Int {
	switch x := v.(type) {
	case *big.Int:
		return new(big.Int).Set(x)
	case bool:
		if x {
			return big.NewInt(1)
		}
		return big.NewInt(0)
	case float64:
		if math.IsNaN(x) {
			panic(pyExc("ValueError",
				"cannot convert float NaN to integer"))
		}
		if math.IsInf(x, 0) {
			panic(pyExc("OverflowError",
				"cannot convert float infinity to integer"))
		}
		n, _ := new(big.Float).SetFloat64(x).Int(nil)
		return n
	case string:
		return pyParseIntString(x, base)
	case []byte:
		return pyParseIntString(string(x), base)
	case *pyDecimal:
		n, _ := x.toRat().Float64()
		_ = n
		// 💡 切り捨て
		r := x.toRat()
		q := new(big.Int).Quo(r.Num(), r.Denom())
		return q
	}
	panic(pyExc("TypeError", "int() argument must be a string, a "+
		"bytes-like object or a real number, not '"+pyTypeName(v)+"'"))
}
func pyParseIntString(s string, base int) *big.Int {
	orig := s
	s = strings.TrimSpace(s)
	s = strings.ReplaceAll(s, "_", "")
	neg := false
	if strings.HasPrefix(s, "+") {
		s = s[1:]
	} else if strings.HasPrefix(s, "-") {
		neg = true
		s = s[1:]
	}
	if base == 0 {
		switch {
		case strings.HasPrefix(s, "0x") || strings.HasPrefix(s, "0X"):
			base = 16
			s = s[2:]
		case strings.HasPrefix(s, "0o") || strings.HasPrefix(s, "0O"):
			base = 8
			s = s[2:]
		case strings.HasPrefix(s, "0b") || strings.HasPrefix(s, "0B"):
			base = 2
			s = s[2:]
		default:
			base = 10
		}
	} else {
		// 💡 基数に合う接頭辞は読み飛ばす
		lower := strings.ToLower(s)
		if base == 16 && strings.HasPrefix(lower, "0x") {
			s = s[2:]
		} else if base == 8 && strings.HasPrefix(lower, "0o") {
			s = s[2:]
		} else if base == 2 && strings.HasPrefix(lower, "0b") {
			s = s[2:]
		}
	}
	if s == "" {
		panic(pyExc("ValueError", fmt.Sprintf(
			"invalid literal for int() with base %d: %s",
			base, pyStrRepr(orig))))
	}
	// 💡 Unicode数字をASCIIへ寄せる
	var normalized strings.Builder
	for _, r := range s {
		if r >= '0' && r <= '9' || r >= 'a' && r <= 'z' ||
			r >= 'A' && r <= 'Z' {
			normalized.WriteRune(r)
		} else if pyInRanges(pyDecimalRanges, r) {
			// 💡 Nd文字の値はカテゴリ表だけでは分からないため、
			// よくある全角数字だけ変換する
			if r >= '０' && r <= '９' {
				normalized.WriteRune('0' + (r - '０'))
			} else {
				normalized.WriteRune(r)
			}
		} else {
			panic(pyExc("ValueError", fmt.Sprintf(
				"invalid literal for int() with base %d: %s",
				base, pyStrRepr(orig))))
		}
	}
	if base == 10 && len(normalized.String()) > 4300 {
		panic(pyExc("ValueError",
			"Exceeds the limit (4300 digits) for integer string conversion; "+
				"use sys.set_int_max_str_digits() to increase the limit"))
	}
	n, ok := new(big.Int).SetString(normalized.String(), base)
	if !ok {
		panic(pyExc("ValueError", fmt.Sprintf(
			"invalid literal for int() with base %d: %s",
			base, pyStrRepr(orig))))
	}
	if neg {
		n.Neg(n)
	}
	return n
}
func pyToFloatValue(v any) float64 {
	switch x := v.(type) {
	case float64:
		return x
	case *big.Int:
		return pyToFloat(x)
	case bool:
		if x {
			return 1
		}
		return 0
	case string:
		return pyParseFloatString(x)
	case []byte:
		return pyParseFloatString(string(x))
	case *pyDecimal:
		return x.toFloat()
	}
	panic(pyExc("TypeError", "float() argument must be a string or a "+
		"real number, not '"+pyTypeName(v)+"'"))
}
func pyParseFloatString(s string) float64 {
	orig := s
	s = strings.TrimSpace(strings.ReplaceAll(s, "_", ""))
	lower := strings.ToLower(s)
	switch lower {
	case "inf", "+inf", "infinity", "+infinity":
		return math.Inf(1)
	case "-inf", "-infinity":
		return math.Inf(-1)
	case "nan", "+nan", "-nan":
		return math.NaN()
	}
	f, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(pyExc("ValueError",
			"could not convert string to float: "+pyStrRepr(orig)))
	}
	return f
}

// 📌 組み込み型の生成
func pyConstructBuiltinType(name string, args []any,
	kwargs map[string]any) any {
	switch name {
	case "int":
		if len(args) == 0 {
			return pyInt(0)
		}
		base := 10
		if len(args) > 1 {
			base = int(pyToInt64(args[1]))
		} else if _, isStr := args[0].(string); !isStr {
			base = 10
		}
		if len(args) > 1 {
			return pyToIntValue(args[0], base)
		}
		return pyToIntValue(args[0], 10)
	case "float":
		if len(args) == 0 {
			return 0.0
		}
		return pyToFloatValue(args[0])
	case "str":
		if len(args) == 0 {
			return ""
		}
		if len(args) >= 2 {
			// 💡 str(bytes, encoding)
			enc := "utf-8"
			if len(args) > 1 {
				enc = args[1].(string)
			}
			errors := "strict"
			if len(args) > 2 {
				errors = args[2].(string)
			}
			return pyDecodeBytes(pyToBytes(args[0]), enc, errors)
		}
		return pyStr(args[0])
	case "bool":
		if len(args) == 0 {
			return false
		}
		return pyTruthy(args[0])
	case "list":
		if len(args) == 0 {
			return &pyList{}
		}
		return &pyList{items: pyIterItems(args[0])}
	case "tuple":
		if len(args) == 0 {
			return &pyTuple{}
		}
		return &pyTuple{items: pyIterItems(args[0])}
	case "dict":
		d := pyNewDict()
		if len(args) > 0 && args[0] != nil {
			switch src := args[0].(type) {
			case *pyDict:
				for _, k := range src.keys {
					pyDictSet(d, k, src.vals[pyKeyID(k)])
				}
			default:
				// 💡 keys()を持つもの（os.environ等）
				if pyHasAttr(args[0], "keys") {
					keys := pyIterItems(pyCall(
						pyAttr(args[0], "keys"), nil, nil))
					for _, k := range keys {
						pyDictSet(d, k, pySubscript(args[0], k))
					}
				} else {
					for _, pair := range pyIterItems(args[0]) {
						kv := pyUnpack(pair, 2)
						pyDictSet(d, kv[0], kv[1])
					}
				}
			}
		}
		for k, v := range kwargs {
			pyDictSet(d, k, v)
		}
		return d
	case "set":
		s := &pySet{set: map[string]bool{}}
		if len(args) > 0 {
			for _, e := range pyIterItems(args[0]) {
				if !s.set[pyKeyID(e)] {
					s.set[pyKeyID(e)] = true
					s.items = append(s.items, e)
				}
			}
		}
		return s
	case "frozenset":
		s := &pySet{set: map[string]bool{}, frozen: true}
		if len(args) > 0 {
			for _, e := range pyIterItems(args[0]) {
				if !s.set[pyKeyID(e)] {
					s.set[pyKeyID(e)] = true
					s.items = append(s.items, e)
				}
			}
		}
		return s
	case "bytes":
		if len(args) == 0 {
			return []byte{}
		}
		if s, ok := args[0].(string); ok {
			enc := "utf-8"
			if len(args) > 1 {
				enc = args[1].(string)
			}
			errors := "strict"
			if len(args) > 2 {
				errors = args[2].(string)
			}
			return pyEncodeStr(s, enc, errors)
		}
		return pyToBytes(args[0])
	case "bytearray":
		if len(args) == 0 {
			return &pyByteArray{}
		}
		if s, ok := args[0].(string); ok {
			enc := "utf-8"
			if len(args) > 1 {
				enc = args[1].(string)
			}
			return &pyByteArray{data: pyEncodeStr(s, enc, "strict")}
		}
		return &pyByteArray{data: append([]byte{}, pyToBytes(args[0])...)}
	case "range":
		return pyMakeRange(args)
	case "slice":
		s := &pySlice{}
		if len(args) == 1 {
			s.stop = args[0]
		} else {
			if len(args) > 0 {
				s.start = args[0]
			}
			if len(args) > 1 {
				s.stop = args[1]
			}
			if len(args) > 2 {
				s.step = args[2]
			}
		}
		return s
	case "object":
		return &pyObj{class: &pyClass{name: "object",
			methods:   map[string]*pyMethod{},
			classVars: map[string]any{}}, fields: map[string]any{}}
	case "type":
		if len(args) == 1 {
			return pyTypeOf(args[0])
		}
		panic(pyExc("TypeError", "type() with 3 arguments is not supported"))
	case "enumerate":
		items := pyIterItems(args[0])
		start := int64(0)
		if len(args) > 1 {
			start = pyToInt64(args[1])
		}
		if v, ok := kwargs["start"]; ok {
			start = pyToInt64(v)
		}
		out := make([]any, len(items))
		for i, e := range items {
			out[i] = &pyTuple{items: []any{
				pyInt(start + int64(i)), e}}
		}
		return &pyList{items: out}
	case "zip":
		var lists [][]any
		for _, a := range args {
			lists = append(lists, pyIterItems(a))
		}
		strict := false
		if v, ok := kwargs["strict"]; ok {
			strict = pyTruthy(v)
		}
		if len(lists) == 0 {
			return &pyList{}
		}
		n := len(lists[0])
		for _, l := range lists[1:] {
			if strict && len(l) != n {
				panic(pyExc("ValueError",
					"zip() argument lengths differ"))
			}
			if len(l) < n {
				n = len(l)
			}
		}
		out := make([]any, n)
		for i := 0; i < n; i++ {
			tuple := make([]any, len(lists))
			for j, l := range lists {
				tuple[j] = l[i]
			}
			out[i] = &pyTuple{items: tuple}
		}
		return &pyList{items: out}
	case "reversed":
		items := pyIterItems(args[0])
		out := make([]any, len(items))
		for i, e := range items {
			out[len(items)-1-i] = e
		}
		return &pyList{items: out}
	}
	panic(pyExc("TypeError", "'"+name+"' object is not callable"))
}
func pyMakeRange(args []any) *pyRange {
	var start, stop, step *big.Int
	step = big.NewInt(1)
	switch len(args) {
	case 1:
		start = big.NewInt(0)
		stop = pyToBig(args[0])
	case 2:
		start = pyToBig(args[0])
		stop = pyToBig(args[1])
	case 3:
		start = pyToBig(args[0])
		stop = pyToBig(args[1])
		step = pyToBig(args[2])
	default:
		panic(pyExc("TypeError",
			fmt.Sprintf("range expected at most 3 arguments, got %d",
				len(args))))
	}
	if step.Sign() == 0 {
		panic(pyExc("ValueError", "range() arg 3 must not be zero"))
	}
	return &pyRange{start: start, stop: stop, step: step}
}

// 📌 組み込み関数の一覧
var pyBuiltins = map[string]any{}

func pyRegisterBuiltin(name string,
	fn func(args []any, kwargs map[string]any) any) {
	pyBuiltins[name] = &pyFunc{name: name, fn: fn}
}

func init() {
	pyInitStdio()
	// 💡 型
	for _, name := range []string{
		"int", "float", "str", "bool", "list", "tuple", "dict",
		"set", "frozenset", "bytes", "bytearray", "range", "slice",
		"object", "type", "enumerate", "zip", "reversed",
	} {
		pyBuiltins[name] = pyTypeObj(name)
	}
	// 💡 例外クラス
	for name, class := range pyExcClasses {
		pyBuiltins[name] = class
	}
	pyBuiltins["NotImplemented"] = pyNotImplemented
	pyBuiltins["Ellipsis"] = &pyEllipsis{}
	pyBuiltins["True"] = true
	pyBuiltins["False"] = false
	pyBuiltins["None"] = nil

	pyRegisterBuiltin("len", func(args []any,
		kwargs map[string]any) any {
		return pyInt(int64(pyLen(args[0])))
	})
	pyRegisterBuiltin("print", func(args []any,
		kwargs map[string]any) any {
		sep := " "
		end := "\n"
		var file *pyFile
		flush := false
		if v, ok := kwargs["sep"]; ok && v != nil {
			sep = v.(string)
		}
		if v, ok := kwargs["end"]; ok && v != nil {
			end = v.(string)
		}
		if v, ok := kwargs["file"]; ok && v != nil {
			file = v.(*pyFile)
		}
		if v, ok := kwargs["flush"]; ok {
			flush = pyTruthy(v)
		}
		parts := make([]string, len(args))
		for i, a := range args {
			parts[i] = pyStr(a)
		}
		text := strings.Join(parts, sep) + end
		if file == nil {
			pyStdoutFile.writeText(text)
			if flush {
				pyStdoutFile.flush()
			}
		} else if file.binary {
			file.writeBytes([]byte(text))
			if flush {
				file.flush()
			}
		} else {
			file.writeText(text)
			if flush {
				file.flush()
			}
		}
		return nil
	})
	pyRegisterBuiltin("input", func(args []any,
		kwargs map[string]any) any {
		if len(args) > 0 {
			pyStdoutFile.writeText(pyStr(args[0]))
			pyStdoutFile.flush()
		}
		line, ok := pyStdinFile.readLine()
		if !ok {
			panic(pyExc("EOFError", "EOF when reading a line"))
		}
		text := line.(string)
		text = strings.TrimSuffix(text, "\n")
		text = strings.TrimSuffix(text, "\r")
		return text
	})
	pyRegisterBuiltin("open", func(args []any,
		kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		mode := "r"
		encoding := ""
		errors := ""
		var newline *string
		if len(args) > 1 {
			mode = args[1].(string)
		}
		if v, ok := kwargs["mode"]; ok {
			mode = v.(string)
		}
		if v, ok := kwargs["encoding"]; ok && v != nil {
			encoding = v.(string)
		}
		if v, ok := kwargs["errors"]; ok && v != nil {
			errors = v.(string)
		}
		if v, ok := kwargs["newline"]; ok {
			if v == nil {
				n := ""
				newline = &n
			} else {
				n := v.(string)
				newline = &n
			}
		}
		return pyOpenFile(path, mode, encoding, errors, newline)
	})
	pyRegisterBuiltin("isinstance", func(args []any,
		kwargs map[string]any) any {
		return pyIsInstance(args[0], args[1])
	})
	pyRegisterBuiltin("issubclass", func(args []any,
		kwargs map[string]any) any {
		c, ok1 := args[0].(*pyClass)
		base, ok2 := args[1].(*pyClass)
		if ok1 && ok2 {
			return pyClassIsSub(c, base)
		}
		return false
	})
	pyRegisterBuiltin("repr", func(args []any,
		kwargs map[string]any) any {
		return pyRepr(args[0])
	})
	pyRegisterBuiltin("ascii", func(args []any,
		kwargs map[string]any) any {
		return pyAsciiRepr(args[0])
	})
	pyRegisterBuiltin("format", func(args []any,
		kwargs map[string]any) any {
		spec := ""
		if len(args) > 1 {
			spec = args[1].(string)
		}
		return pyFormatValue(args[0], spec)
	})
	pyRegisterBuiltin("abs", func(args []any,
		kwargs map[string]any) any {
		switch x := args[0].(type) {
		case *big.Int:
			return new(big.Int).Abs(x)
		case float64:
			return math.Abs(x)
		case bool:
			if x {
				return pyInt(1)
			}
			return pyInt(0)
		case *pyDecimal:
			return &pyDecimal{coeff: new(big.Int).Set(x.coeff),
				exp: x.exp, inf: x.inf, nan: x.nan}
		case *pyDelta:
			return &pyDelta{micros: new(big.Int).Abs(x.micros)}
		}
		panic(pyExc("TypeError",
			"bad operand type for abs(): '"+pyTypeName(args[0])+"'"))
	})
	pyRegisterBuiltin("round", func(args []any,
		kwargs map[string]any) any {
		// 💡 Pythonのroundは最近接偶数丸め
		if len(args) == 1 || args[1] == nil {
			switch x := args[0].(type) {
			case *big.Int:
				return new(big.Int).Set(x)
			case float64:
				return pyInt(int64(math.RoundToEven(x)))
			case *pyDecimal:
				q := x.quantize(&pyDecimal{coeff: big.NewInt(1)},
					"ROUND_HALF_EVEN")
				n, _ := q.toRat().Float64()
				return pyInt(int64(n))
			}
		}
		digits := int(pyToInt64(args[1]))
		switch x := args[0].(type) {
		case *big.Int:
			if digits >= 0 {
				return new(big.Int).Set(x)
			}
			d := pyDecimalFromInt(x)
			q := d.quantize(&pyDecimal{coeff: big.NewInt(1),
				exp: -digits}, "ROUND_HALF_EVEN")
			return pyToIntValue(q, 10)
		case float64:
			// 💡 floatの正確な値から十進丸めする
			d := pyDecimalFromFloat(x)
			q := d.quantize(&pyDecimal{coeff: big.NewInt(1),
				exp: -digits}, "ROUND_HALF_EVEN")
			return q.toFloat()
		case *pyDecimal:
			return x.quantize(&pyDecimal{coeff: big.NewInt(1),
				exp: -digits}, "ROUND_HALF_EVEN")
		}
		panic(pyExc("TypeError", "type "+pyTypeName(args[0])+
			" doesn't define __round__ method"))
	})
	pyRegisterBuiltin("divmod", func(args []any,
		kwargs map[string]any) any {
		a, b := args[0], args[1]
		if pyIsInt(a) && pyIsInt(b) {
			x, y := pyToBig(a), pyToBig(b)
			if y.Sign() == 0 {
				panic(pyExc("ZeroDivisionError",
					"integer division or modulo by zero"))
			}
			q, r := pyFloorDivMod(x, y)
			return &pyTuple{items: []any{q, r}}
		}
		x, y := pyToFloat(a), pyToFloat(b)
		if y == 0 {
			panic(pyExc("ZeroDivisionError", "float divmod()"))
		}
		q := math.Floor(x / y)
		r := math.Mod(x, y)
		if r != 0 && (r < 0) != (y < 0) {
			r += y
		}
		return &pyTuple{items: []any{q, r}}
	})
	pyRegisterBuiltin("pow", func(args []any,
		kwargs map[string]any) any {
		if len(args) == 3 {
			// 💡 剰余付き累乗
			base := pyToBig(args[0])
			exp := pyToBig(args[1])
			mod := pyToBig(args[2])
			if mod.Sign() == 0 {
				panic(pyExc("ValueError",
					"pow() 3rd argument cannot be 0"))
			}
			if exp.Sign() < 0 {
				// 💡 逆元を使う
				inv := new(big.Int).ModInverse(
					new(big.Int).Mod(base, mod), mod)
				if inv == nil {
					panic(pyExc("ValueError",
						"base is not invertible for the given modulus"))
				}
				return new(big.Int).Exp(inv,
					new(big.Int).Neg(exp), mod)
			}
			result := new(big.Int).Exp(base, exp, mod)
			if mod.Sign() < 0 && result.Sign() > 0 {
				result.Add(result, mod)
			}
			return result
		}
		return pyBinOp("**", args[0], args[1])
	})
	pyRegisterBuiltin("min", func(args []any,
		kwargs map[string]any) any {
		return pyMinMax(args, kwargs, true)
	})
	pyRegisterBuiltin("max", func(args []any,
		kwargs map[string]any) any {
		return pyMinMax(args, kwargs, false)
	})
	pyRegisterBuiltin("sum", func(args []any,
		kwargs map[string]any) any {
		var start any = pyInt(0)
		if len(args) > 1 {
			start = args[1]
		}
		result := start
		for _, e := range pyIterItems(args[0]) {
			if _, isStr := e.(string); isStr {
				panic(pyExc("TypeError",
					"sum() can't sum strings [use ''.join(seq) instead]"))
			}
			result = pyBinOp("+", result, e)
		}
		return result
	})
	pyRegisterBuiltin("sorted", func(args []any,
		kwargs map[string]any) any {
		items := pyIterItems(args[0])
		pySortItems(items, kwargs)
		return &pyList{items: items}
	})
	pyRegisterBuiltin("any", func(args []any,
		kwargs map[string]any) any {
		it := pyIterate(args[0])
		for {
			e, ok := it.next()
			if !ok {
				return false
			}
			if pyTruthy(e) {
				return true
			}
		}
	})
	pyRegisterBuiltin("all", func(args []any,
		kwargs map[string]any) any {
		it := pyIterate(args[0])
		for {
			e, ok := it.next()
			if !ok {
				return true
			}
			if !pyTruthy(e) {
				return false
			}
		}
	})
	pyRegisterBuiltin("ord", func(args []any,
		kwargs map[string]any) any {
		switch x := args[0].(type) {
		case string:
			runes := []rune(x)
			if len(runes) != 1 {
				panic(pyExc("TypeError", fmt.Sprintf(
					"ord() expected a character, but string of length %d found",
					len(runes))))
			}
			return pyInt(int64(runes[0]))
		case []byte:
			if len(x) != 1 {
				panic(pyExc("TypeError",
					"ord() expected a character"))
			}
			return pyInt(int64(x[0]))
		}
		panic(pyExc("TypeError",
			"ord() expected string of length 1"))
	})
	pyRegisterBuiltin("chr", func(args []any,
		kwargs map[string]any) any {
		n := pyToInt64(args[0])
		if n < 0 || n > 0x10FFFF {
			panic(pyExc("ValueError", "chr() arg not in range(0x110000)"))
		}
		return string(rune(n))
	})
	pyRegisterBuiltin("id", func(args []any,
		kwargs map[string]any) any {
		v := args[0]
		if v == nil {
			return pyInt(0)
		}
		rv := reflect.ValueOf(v)
		if rv.Kind() == reflect.Pointer {
			return pyInt(int64(rv.Pointer()))
		}
		// 💡 値型は内容から安定した識別子を作る
		h := int64(1469598103934665603)
		for _, c := range pyRepr(v) {
			h = (h ^ int64(c)) * 1099511628211
		}
		return pyInt(h)
	})
	pyRegisterBuiltin("hash", func(args []any,
		kwargs map[string]any) any {
		return pyInt(pyHashValue(args[0]))
	})
	pyRegisterBuiltin("getattr", func(args []any,
		kwargs map[string]any) any {
		name := args[1].(string)
		defer func() {
			// 💡 既定値がある場合は呼び出し側で処理できないため、
			// ここでは通常の属性取得に任せる
		}()
		if len(args) > 2 && !pyHasAttr(args[0], name) {
			return args[2]
		}
		return pyAttr(args[0], name)
	})
	pyRegisterBuiltin("setattr", func(args []any,
		kwargs map[string]any) any {
		pySetAttr(args[0], args[1].(string), args[2])
		return nil
	})
	pyRegisterBuiltin("hasattr", func(args []any,
		kwargs map[string]any) any {
		return pyHasAttr(args[0], args[1].(string))
	})
	pyRegisterBuiltin("delattr", func(args []any,
		kwargs map[string]any) any {
		pyDelAttr(args[0], args[1].(string))
		return nil
	})
	pyRegisterBuiltin("callable", func(args []any,
		kwargs map[string]any) any {
		switch args[0].(type) {
		case *pyFunc, *pyClass, *pyType:
			return true
		case *pyObj:
			o := args[0].(*pyObj)
			return pyFindMethod(o.class, "__call__") != nil
		}
		return false
	})
	pyRegisterBuiltin("iter", func(args []any,
		kwargs map[string]any) any {
		if len(args) == 2 {
			// 💡 番兵付きiter
			fn, sentinel := args[0], args[1]
			return &pyIter{next: func() (any, bool) {
				v := pyCall(fn, nil, nil)
				if pyEq(v, sentinel) {
					return nil, false
				}
				return v, true
			}}
		}
		return pyIterate(args[0])
	})
	pyRegisterBuiltin("next", func(args []any,
		kwargs map[string]any) any {
		it := pyIterate(args[0])
		v, ok := it.next()
		if !ok {
			if len(args) > 1 {
				return args[1]
			}
			panic(pyExc("StopIteration", ""))
		}
		return v
	})
	pyBuiltins["StopIteration"] = func() *pyClass {
		if c, ok := pyExcClasses["StopIteration"]; ok {
			return c
		}
		return pyDefineExc("StopIteration", "Exception")
	}()
	pyRegisterBuiltin("vars", func(args []any,
		kwargs map[string]any) any {
		if o, ok := args[0].(*pyObj); ok {
			d := pyNewDict()
			for k, v := range o.fields {
				pyDictSet(d, k, v)
			}
			return d
		}
		panic(pyExc("TypeError", "vars() argument must have __dict__"))
	})
	pyRegisterBuiltin("dir", func(args []any,
		kwargs map[string]any) any {
		return &pyList{}
	})
	pyRegisterBuiltin("globals", func(args []any,
		kwargs map[string]any) any {
		return pyNewDict()
	})
	pyRegisterBuiltin("locals", func(args []any,
		kwargs map[string]any) any {
		return pyNewDict()
	})
}

type pyEllipsis struct{}

func pyMinMax(args []any, kwargs map[string]any, isMin bool) any {
	var items []any
	if len(args) == 1 {
		items = pyIterItems(args[0])
	} else {
		items = args
	}
	var keyFn any
	if kwargs != nil {
		keyFn = kwargs["key"]
	}
	if len(items) == 0 {
		if kwargs != nil {
			if def, ok := kwargs["default"]; ok {
				return def
			}
		}
		name := "min"
		if !isMin {
			name = "max"
		}
		panic(pyExc("ValueError",
			name+"() arg is an empty sequence"))
	}
	best := items[0]
	bestKey := best
	if keyFn != nil {
		bestKey = pyCall(keyFn, []any{best}, nil)
	}
	for _, e := range items[1:] {
		k := e
		if keyFn != nil {
			k = pyCall(keyFn, []any{e}, nil)
		}
		c := pyCompare(k, bestKey)
		if isMin && c < 0 || !isMin && c > 0 {
			best, bestKey = e, k
		}
	}
	return best
}

func pyHashValue(v any) int64 {
	// 💡 Pythonのhashは実行ごとに変わる（文字列）ため近似でよい
	switch x := v.(type) {
	case nil:
		return 0
	case bool:
		if x {
			return 1
		}
		return 0
	case *big.Int:
		m := new(big.Int).Mod(x, pyInt(2305843009213693951))
		return m.Int64()
	case float64:
		if x == math.Trunc(x) && !math.IsInf(x, 0) {
			return pyHashValue(pyInt(int64(x)))
		}
		bits := math.Float64bits(x)
		return int64(bits ^ (bits >> 32))
	case string:
		h := int64(1469598103934665603)
		for _, c := range x {
			h = (h ^ int64(c)) * 1099511628211
		}
		return h
	case *pyTuple:
		h := int64(3430008)
		for _, e := range x.items {
			h = h*1000003 ^ pyHashValue(e)
		}
		return h
	}
	rv := reflect.ValueOf(v)
	if rv.Kind() == reflect.Pointer {
		return int64(rv.Pointer() >> 4)
	}
	panic(pyExc("TypeError",
		"unhashable type: '"+pyTypeName(v)+"'"))
}

var _ = utf8.RuneCountInString
