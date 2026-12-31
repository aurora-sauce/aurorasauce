// 📌 Python版（src/asl）をGoへ移植するための実行時基盤
// 生成コード（gen_*.go）はPythonの値・例外・演算の意味を
// この基盤のヘルパー経由で再現する。標準ライブラリのみ。
package main

import (
	"fmt"
	"math"
	"math/big"
	"reflect"
	"sort"
	"strconv"
	"strings"
	"unicode/utf8"
)

// 📌 値の型（Pythonの型に対応）
type pyList struct{ items []any }
type pyTuple struct{ items []any }
type pyDict struct {
	keys    []any
	vals    map[string]any
	version int
}
type pySet struct {
	items  []any
	set    map[string]bool
	frozen bool
}
type pyRange struct{ start, stop, step *big.Int }
type pySlice struct{ start, stop, step any }
type pyByteArray struct{ data []byte }
type pyFunc struct {
	name string
	fn   func(args []any, kwargs map[string]any) any
}
type pyModule struct {
	name  string
	attrs map[string]any
}
type pyMethod struct {
	kind string // 💡 instance / static / class
	fn   func(self any, args []any, kwargs map[string]any) any
}
type pyClass struct {
	name            string
	bases           []*pyClass
	methods         map[string]*pyMethod
	classVars       map[string]any
	dataclassFields []string
	frozen          bool
	builtin         string // 💡 対応する組み込み型名（例外など）
}
type pyObj struct {
	class  *pyClass
	fields map[string]any
}
type pyType struct{ name string }
type pySuper struct {
	class *pyClass
	self  any
}

// 💡 値なし・特殊値の目印
var pyNoneSentinel = &struct{ name string }{"None"}
var pyNotImplemented = &struct{ name string }{"NotImplemented"}

// 💡 PythonのNoneはGoのnilで表す
func pyIsNone(v any) bool { return v == nil }

// 📌 整数（任意精度）
func pyInt(v int64) *big.Int { return big.NewInt(v) }
func pyIntStr(s string) *big.Int {
	n, ok := new(big.Int).SetString(s, 10)
	if !ok {
		panic(pyExc("ValueError", "invalid literal for int() with base 10: "+pyRepr(s)))
	}
	return n
}
func pyIsInt(v any) bool {
	switch v.(type) {
	case *big.Int, bool:
		return true
	}
	return false
}
func pyIsNumber(v any) bool {
	switch v.(type) {
	case *big.Int, float64, bool:
		return true
	}
	return false
}

// 💡 boolはintのサブクラスとして数値化する
func pyToBig(v any) *big.Int {
	switch x := v.(type) {
	case *big.Int:
		return new(big.Int).Set(x)
	case bool:
		if x {
			return big.NewInt(1)
		}
		return big.NewInt(0)
	}
	panic(pyExc("TypeError", "expected int, got "+pyTypeName(v)))
}
func pyToFloat(v any) float64 {
	switch x := v.(type) {
	case float64:
		return x
	case bool:
		if x {
			return 1
		}
		return 0
	case *big.Int:
		f, _ := new(big.Float).SetInt(x).Float64()
		if math.IsInf(f, 0) {
			panic(pyExc("OverflowError", "int too large to convert to float"))
		}
		return f
	case *pyDecimal:
		return x.toFloat()
	}
	panic(pyExc("TypeError", "expected number, got "+pyTypeName(v)))
}
func pyToInt64(v any) int64 {
	n := pyToBig(v)
	if !n.IsInt64() {
		panic(pyExc("OverflowError", "Python int too large to convert to C long"))
	}
	return n.Int64()
}

// 📌 例外
var pyExcClasses = map[string]*pyClass{}

func pyDefineExc(name, base string) *pyClass {
	c := &pyClass{name: name, builtin: name, methods: map[string]*pyMethod{},
		classVars: map[string]any{}}
	if base != "" {
		c.bases = []*pyClass{pyExcClasses[base]}
	}
	pyExcClasses[name] = c
	return c
}

func init() {
	pyDefineExc("BaseException", "")
	pyDefineExc("Exception", "BaseException")
	pyDefineExc("KeyboardInterrupt", "BaseException")
	pyDefineExc("SystemExit", "BaseException")
	for _, n := range []string{
		"ArithmeticError", "AssertionError", "AttributeError",
		"EOFError", "ImportError", "LookupError", "NameError",
		"NotImplementedError", "OSError", "RecursionError",
		"RuntimeError", "SyntaxError", "TypeError", "ValueError",
	} {
		pyDefineExc(n, "Exception")
	}
	pyDefineExc("OverflowError", "ArithmeticError")
	pyDefineExc("ZeroDivisionError", "ArithmeticError")
	pyDefineExc("FloatingPointError", "ArithmeticError")
	pyDefineExc("IndexError", "LookupError")
	pyDefineExc("KeyError", "LookupError")
	pyDefineExc("UnicodeError", "ValueError")
	pyDefineExc("UnicodeDecodeError", "UnicodeError")
	pyDefineExc("UnicodeEncodeError", "UnicodeError")
	for _, n := range []string{
		"FileNotFoundError", "IsADirectoryError", "NotADirectoryError",
		"PermissionError", "FileExistsError", "BrokenPipeError",
		"ConnectionError", "TimeoutError",
	} {
		pyDefineExc(n, "OSError")
	}
	pyDefineExc("ModuleNotFoundError", "ImportError")
	pyDefineExc("StopIteration", "Exception")
	pyDefineExc("GeneratorExit", "BaseException")
}

// 💡 例外インスタンスを作る
func pyNewExc(class *pyClass, args []any) *pyObj {
	o := &pyObj{class: class, fields: map[string]any{
		"args": &pyTuple{items: append([]any{}, args...)},
	}}
	return o
}
func pyExc(name, msg string) *pyObj {
	return pyNewExc(pyExcClasses[name], []any{msg})
}
func pyExcMsg(o *pyObj) string {
	if v, ok := o.fields["__str__"]; ok {
		if s, ok := v.(string); ok {
			return s
		}
	}
	args, _ := o.fields["args"].(*pyTuple)
	if args == nil || len(args.items) == 0 {
		return ""
	}
	if len(args.items) == 1 {
		return pyStr(args.items[0])
	}
	return pyRepr(args)
}
func pyIsExc(v any) bool {
	o, ok := v.(*pyObj)
	if !ok {
		return false
	}
	for c := o.class; c != nil; {
		if c.name == "BaseException" {
			return true
		}
		if len(c.bases) == 0 {
			return false
		}
		c = c.bases[0]
	}
	return false
}
func pyClassIsSub(c, base *pyClass) bool {
	if c == base {
		return true
	}
	for _, b := range c.bases {
		if pyClassIsSub(b, base) {
			return true
		}
	}
	return false
}

// 💡 再帰の深さ（Pythonの再帰上限に寄せる）
var pyDepth int

func pyEnter() func() {
	pyDepth++
	if pyDepth > 1000 {
		pyDepth--
		panic(pyExc("RecursionError", "maximum recursion depth exceeded"))
	}
	return func() { pyDepth-- }
}

// 📌 真偽判定
func pyTruthy(v any) bool {
	switch x := v.(type) {
	case nil:
		return false
	case bool:
		return x
	case *big.Int:
		return x.Sign() != 0
	case float64:
		return x != 0
	case string:
		return x != ""
	case []byte:
		return len(x) > 0
	case *pyByteArray:
		return len(x.data) > 0
	case *pyList:
		return len(x.items) > 0
	case *pyTuple:
		return len(x.items) > 0
	case *pyDict:
		return len(x.keys) > 0
	case *pySet:
		return len(x.items) > 0
	case *pyNamedTuple:
		return len(x.items) > 0
	case *pyRange:
		return pyRangeLen(x).Sign() != 0
	case *pyDecimal:
		return x.sign() != 0
	}
	return true
}

// 📌 型名
func pyTypeName(v any) string {
	switch x := v.(type) {
	case nil:
		return "NoneType"
	case bool:
		return "bool"
	case *big.Int:
		return "int"
	case float64:
		return "float"
	case string:
		return "str"
	case []byte:
		return "bytes"
	case *pyByteArray:
		return "bytearray"
	case *pyList:
		return "list"
	case *pyTuple:
		return "tuple"
	case *pyDict:
		return "dict"
	case *pySet:
		if x.frozen {
			return "frozenset"
		}
		return "set"
	case *pyRange:
		return "range"
	case *pySlice:
		return "slice"
	case *pyObj:
		return x.class.name
	case *pyClass:
		return "type"
	case *pyType:
		return "type"
	case *pyFunc:
		return "function"
	case *pyModule:
		return "module"
	case *pyPath:
		return "PosixPath"
	case *pyDateTime:
		if x.dateOnly {
			return "date"
		}
		return "datetime"
	case *pyDelta:
		return "timedelta"
	case *pyDecimal:
		return "Decimal"
	case *pyNamedTuple:
		return x.typeName
	case *pyPattern:
		return "Pattern"
	case *pyMatch:
		return "Match"
	case *pyFile:
		return "TextIOWrapper"
	}
	return fmt.Sprintf("%T", v)
}

// 📌 文字列化（str / repr）
func pyIntToStr(n *big.Int) string {
	s := n.String()
	digits := len(strings.TrimPrefix(s, "-"))
	if digits > 4300 {
		panic(pyExc("ValueError",
			"Exceeds the limit (4300 digits) for integer string conversion; "+
				"use sys.set_int_max_str_digits() to increase the limit"))
	}
	return s
}

// 💡 Pythonのfloat repr（最短往復・指数表記の閾値も合わせる）
func pyFloatRepr(f float64) string {
	if math.IsNaN(f) {
		return "nan"
	}
	if math.IsInf(f, 1) {
		return "inf"
	}
	if math.IsInf(f, -1) {
		return "-inf"
	}
	if f == 0 {
		if math.Signbit(f) {
			return "-0.0"
		}
		return "0.0"
	}
	s := strconv.FormatFloat(f, 'e', -1, 64) // 💡 例: -1.2345e+16
	mant, expStr, _ := strings.Cut(s, "e")
	exp, _ := strconv.Atoi(expStr)
	neg := strings.HasPrefix(mant, "-")
	mant = strings.TrimPrefix(mant, "-")
	digits := strings.Replace(mant, ".", "", 1)
	var out string
	if exp < -4 || exp >= 16 {
		// 💡 指数表記（仮数は1桁.残り、指数は符号＋2桁以上）
		m := digits[:1]
		if len(digits) > 1 {
			m += "." + digits[1:]
		}
		sign := "+"
		if exp < 0 {
			sign = "-"
		}
		out = fmt.Sprintf("%se%s%02d", m, sign, absInt(exp))
	} else if exp >= 0 {
		if len(digits) > exp+1 {
			out = digits[:exp+1] + "." + digits[exp+1:]
		} else {
			out = digits + strings.Repeat("0", exp+1-len(digits)) + ".0"
		}
	} else {
		out = "0." + strings.Repeat("0", -exp-1) + digits
	}
	if neg {
		return "-" + out
	}
	return out
}
func absInt(i int) int {
	if i < 0 {
		return -i
	}
	return i
}

// 💡 Pythonの文字列repr（引用符の選択・エスケープ）
func pyStrRepr(s string) string {
	quote := byte('\'')
	if strings.Contains(s, "'") && !strings.Contains(s, "\"") {
		quote = '"'
	}
	var b strings.Builder
	b.WriteByte(quote)
	for _, r := range s {
		switch {
		case byte(r) == quote && r < 128:
			b.WriteByte('\\')
			b.WriteRune(r)
		case r == '\\':
			b.WriteString("\\\\")
		case r == '\n':
			b.WriteString("\\n")
		case r == '\r':
			b.WriteString("\\r")
		case r == '\t':
			b.WriteString("\\t")
		case r < 0x20 || r == 0x7f:
			fmt.Fprintf(&b, "\\x%02x", r)
		default:
			if pyIsPrintable(r) {
				b.WriteRune(r)
			} else if r <= 0xffff {
				fmt.Fprintf(&b, "\\u%04x", r)
			} else {
				fmt.Fprintf(&b, "\\U%08x", r)
			}
		}
	}
	b.WriteByte(quote)
	return b.String()
}
func pyBytesRepr(data []byte) string {
	var b strings.Builder
	b.WriteString("b'")
	for _, c := range data {
		switch {
		case c == '\'':
			b.WriteString("\\'")
		case c == '\\':
			b.WriteString("\\\\")
		case c == '\n':
			b.WriteString("\\n")
		case c == '\r':
			b.WriteString("\\r")
		case c == '\t':
			b.WriteString("\\t")
		case c >= 0x20 && c < 0x7f:
			b.WriteByte(c)
		default:
			fmt.Fprintf(&b, "\\x%02x", c)
		}
	}
	b.WriteByte('\'')
	return b.String()
}

func pyRepr(v any) string {
	switch x := v.(type) {
	case nil:
		return "None"
	case bool:
		if x {
			return "True"
		}
		return "False"
	case *big.Int:
		return pyIntToStr(x)
	case float64:
		return pyFloatRepr(x)
	case string:
		return pyStrRepr(x)
	case []byte:
		return pyBytesRepr(x)
	case *pyByteArray:
		return "bytearray(" + pyBytesRepr(x.data) + ")"
	case *pyList:
		return pyReprSeq(x.items, "[", "]")
	case *pyTuple:
		if len(x.items) == 1 {
			return "(" + pyRepr(x.items[0]) + ",)"
		}
		return pyReprSeq(x.items, "(", ")")
	case *pyDict:
		parts := make([]string, len(x.keys))
		for i, k := range x.keys {
			parts[i] = pyRepr(k) + ": " + pyRepr(x.vals[pyKeyID(k)])
		}
		return "{" + strings.Join(parts, ", ") + "}"
	case *pySet:
		if len(x.items) == 0 {
			if x.frozen {
				return "frozenset()"
			}
			return "set()"
		}
		s := pyReprSeq(x.items, "{", "}")
		if x.frozen {
			return "frozenset(" + s + ")"
		}
		return s
	case *pyNamedTuple:
		parts := make([]string, len(x.items))
		for i, e := range x.items {
			parts[i] = x.names[i] + "=" + pyRepr(e)
		}
		return x.typeName + "(" + strings.Join(parts, ", ") + ")"
	case *pyRange:
		if x.step.Cmp(big.NewInt(1)) == 0 {
			return fmt.Sprintf("range(%s, %s)", x.start, x.stop)
		}
		return fmt.Sprintf("range(%s, %s, %s)", x.start, x.stop, x.step)
	case *pyObj:
		if pyIsExc(v) {
			args, _ := x.fields["args"].(*pyTuple)
			if args != nil {
				parts := make([]string, len(args.items))
				for i, a := range args.items {
					parts[i] = pyRepr(a)
				}
				return x.class.name + "(" + strings.Join(parts, ", ") + ")"
			}
		}
		if m := pyFindMethod(x.class, "__repr__"); m != nil {
			return pyStr(m.fn(x, nil, nil))
		}
		// 💡 dataclassは Class(field=value, ...) 形式
		if len(x.class.dataclassFields) > 0 {
			parts := make([]string, len(x.class.dataclassFields))
			for i, f := range x.class.dataclassFields {
				parts[i] = f + "=" + pyRepr(x.fields[f])
			}
			return x.class.name + "(" + strings.Join(parts, ", ") + ")"
		}
		if name, ok := x.fields["__enum_name__"].(string); ok {
			return "<" + x.class.name + "." + name + ": " +
				pyRepr(x.fields["value"]) + ">"
		}
		return "<" + x.class.name + " object>"
	case *pyClass:
		return "<class '" + x.name + "'>"
	case *pyType:
		return "<class '" + x.name + "'>"
	case *pyPath:
		return "PosixPath(" + pyStrRepr(x.s) + ")"
	case *pyDateTime:
		return x.repr()
	case *pyDelta:
		return x.repr()
	case *pyDecimal:
		return "Decimal('" + x.String() + "')"
	case *pyPattern:
		return "re.compile(" + pyStrRepr(x.source) + ")"
	case *pyFunc:
		return "<function " + x.name + ">"
	case *pyModule:
		return "<module '" + x.name + "'>"
	}
	return fmt.Sprintf("%v", v)
}
func pyReprSeq(items []any, open, close string) string {
	parts := make([]string, len(items))
	for i, e := range items {
		parts[i] = pyRepr(e)
	}
	return open + strings.Join(parts, ", ") + close
}

func pyStr(v any) string {
	switch x := v.(type) {
	case string:
		return x
	case *pyObj:
		if pyIsExc(v) {
			// 💡 OSError系は strerror 形式を持つ場合がある
			if s, ok := x.fields["__str__"].(string); ok {
				return s
			}
			return pyExcMsg(x)
		}
		if m := pyFindMethod(x.class, "__str__"); m != nil {
			return pyStr(m.fn(x, nil, nil))
		}
		if name, ok := x.fields["__enum_name__"].(string); ok {
			return x.class.name + "." + name
		}
		return pyRepr(v)
	case *pyPath:
		return x.s
	case *pyDateTime:
		return x.String()
	case *pyDelta:
		return x.String()
	case *pyDecimal:
		return x.String()
	case []byte:
		return pyBytesRepr(x)
	}
	return pyRepr(v)
}

// 📌 ハッシュ可能なキーの識別子
func pyKeyID(v any) string {
	switch x := v.(type) {
	case nil:
		return "none:"
	case bool:
		if x {
			return "num:1"
		}
		return "num:0"
	case *big.Int:
		return "num:" + x.String()
	case float64:
		if x == math.Trunc(x) && !math.IsInf(x, 0) && !math.IsNaN(x) {
			if bi, acc := new(big.Float).SetFloat64(x).Int(nil); acc == big.Exact {
				return "num:" + bi.String()
			}
		}
		return "float:" + strconv.FormatUint(math.Float64bits(x), 16)
	case string:
		return "str:" + x
	case []byte:
		return "bytes:" + string(x)
	case *pyTuple:
		parts := make([]string, len(x.items))
		for i, e := range x.items {
			parts[i] = pyKeyID(e)
		}
		return "tuple:(" + strings.Join(parts, ",") + ")"
	case *pySet:
		if x.frozen {
			ids := make([]string, len(x.items))
			for i, e := range x.items {
				ids[i] = pyKeyID(e)
			}
			sort.Strings(ids)
			return "frozenset:{" + strings.Join(ids, ",") + "}"
		}
	case *pyObj:
		return fmt.Sprintf("obj:%p", x)
	case *pyClass:
		return fmt.Sprintf("class:%p", x)
	case *pyType:
		return "type:" + x.name
	case *pyDateTime:
		return "dt:" + x.repr()
	case *pyDelta:
		return "delta:" + x.micros.String()
	case *pyDecimal:
		return "dec:" + x.normalizedKey()
	case *pyPath:
		return "path:" + x.s
	case *pyNamedTuple:
		parts := make([]string, len(x.items))
		for i, e := range x.items {
			parts[i] = pyKeyID(e)
		}
		return "tuple:(" + strings.Join(parts, ",") + ")"
	case *pyRange:
		return "range:" + x.start.String() + "," + x.stop.String() +
			"," + x.step.String()
	}
	panic(pyExc("TypeError", "unhashable type: '"+pyTypeName(v)+"'"))
}
func pyHashable(v any) bool {
	defer func() { _ = recover() }()
	pyKeyID(v)
	return true
}

// 📌 等しさ・順序
func pyEq(a, b any) bool {
	if a == nil || b == nil {
		return a == nil && b == nil
	}
	if pyIsNumber(a) && pyIsNumber(b) {
		return pyNumCmp(a, b) == 0
	}
	switch x := a.(type) {
	case string:
		y, ok := b.(string)
		return ok && x == y
	case []byte:
		switch y := b.(type) {
		case []byte:
			return string(x) == string(y)
		case *pyByteArray:
			return string(x) == string(y.data)
		}
		return false
	case *pyByteArray:
		switch y := b.(type) {
		case []byte:
			return string(x.data) == string(y)
		case *pyByteArray:
			return string(x.data) == string(y.data)
		}
		return false
	case *pyList:
		y, ok := b.(*pyList)
		return ok && pySeqEq(x.items, y.items)
	case *pyTuple:
		if y, ok := b.(*pyNamedTuple); ok {
			return pySeqEq(x.items, y.items)
		}
		y, ok := b.(*pyTuple)
		return ok && pySeqEq(x.items, y.items)
	case *pyNamedTuple:
		switch y := b.(type) {
		case *pyNamedTuple:
			return pySeqEq(x.items, y.items)
		case *pyTuple:
			return pySeqEq(x.items, y.items)
		}
		return false
	case *pyDict:
		y, ok := b.(*pyDict)
		if !ok || len(x.keys) != len(y.keys) {
			return false
		}
		for _, k := range x.keys {
			yv, ok := y.vals[pyKeyID(k)]
			if !ok || !pyEq(x.vals[pyKeyID(k)], yv) {
				return false
			}
		}
		return true
	case *pySet:
		// 💡 集合と辞書ビューの比較
		if y, ok := b.(*pyDictView); ok && y.kind != "values" {
			return pyEq(x, pyToSet(pyDictViewItems(y)))
		}
		y, ok := b.(*pySet)
		if !ok || len(x.items) != len(y.items) {
			return false
		}
		for _, e := range x.items {
			if !y.set[pyKeyID(e)] {
				return false
			}
		}
		return true
	case *pyDictView:
		if x.kind == "values" {
			return a == b
		}
		return pyEq(pyToSet(pyDictViewItems(x)), b)
	case *pyRange:
		y, ok := b.(*pyRange)
		if !ok {
			return false
		}
		// 💡 rangeの等しさは生成する列で決まる
		la, lb := pyRangeLen(x), pyRangeLen(y)
		if la.Cmp(lb) != 0 {
			return false
		}
		if la.Sign() == 0 {
			return true
		}
		if x.start.Cmp(y.start) != 0 {
			return false
		}
		if la.Cmp(big.NewInt(1)) == 0 {
			return true
		}
		return x.step.Cmp(y.step) == 0
	case *pyObj:
		y, ok := b.(*pyObj)
		if !ok {
			return false
		}
		if x == y {
			return true
		}
		if m := pyFindMethod(x.class, "__eq__"); m != nil {
			r := m.fn(x, []any{b}, nil)
			if r == pyNotImplemented {
				return false
			}
			return pyTruthy(r)
		}
		// 💡 dataclassはフィールドの組で比べる
		if len(x.class.dataclassFields) > 0 && x.class == y.class {
			for _, f := range x.class.dataclassFields {
				if !pyEq(x.fields[f], y.fields[f]) {
					return false
				}
			}
			return true
		}
		return false
	case *pyPath:
		y, ok := b.(*pyPath)
		return ok && x.s == y.s
	case *pyDateTime:
		y, ok := b.(*pyDateTime)
		return ok && x.equal(y)
	case *pyDelta:
		y, ok := b.(*pyDelta)
		return ok && x.micros.Cmp(y.micros) == 0
	case *pyDecimal:
		if pyIsNumber(b) {
			return x.cmpNumber(b) == 0
		}
		y, ok := b.(*pyDecimal)
		return ok && x.cmp(y) == 0
	case *pyClass:
		y, ok := b.(*pyClass)
		return ok && x == y
	case *pyType:
		y, ok := b.(*pyType)
		return ok && x.name == y.name
	}
	if _, ok := b.(*pyDecimal); ok && pyIsNumber(a) {
		return b.(*pyDecimal).cmpNumber(a) == 0
	}
	return a == b
}
func pySeqEq(a, b []any) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if !pyEq(a[i], b[i]) {
			return false
		}
	}
	return true
}

// 💡 数値比較（int/float/bool/Decimalを正確に比べる）
func pyNumCmp(a, b any) int {
	if da, ok := a.(*pyDecimal); ok {
		return da.cmpNumber(b)
	}
	if db, ok := b.(*pyDecimal); ok {
		return -db.cmpNumber(a)
	}
	af, aIsFloat := a.(float64)
	bf, bIsFloat := b.(float64)
	if !aIsFloat && !bIsFloat {
		return pyToBig(a).Cmp(pyToBig(b))
	}
	if aIsFloat && math.IsNaN(af) || bIsFloat && math.IsNaN(bf) {
		return 2 // 💡 NaNは順序を持たない（呼び出し側で扱う）
	}
	ra := pyToRat(a)
	rb := pyToRat(b)
	if ra == nil || rb == nil {
		// 💡 infを含む場合
		fa, fb := pyToFloat(a), pyToFloat(b)
		if fa < fb {
			return -1
		}
		if fa > fb {
			return 1
		}
		return 0
	}
	return ra.Cmp(rb)
}
func pyToRat(v any) *big.Rat {
	switch x := v.(type) {
	case float64:
		if math.IsInf(x, 0) || math.IsNaN(x) {
			return nil
		}
		return new(big.Rat).SetFloat64(x)
	case *big.Int:
		return new(big.Rat).SetInt(x)
	case bool:
		if x {
			return big.NewRat(1, 1)
		}
		return big.NewRat(0, 1)
	}
	return nil
}

// 💡 順序比較（比べられない型はTypeError）
func pyCompare(a, b any) int {
	if (pyIsNumber(a) || isDecimal(a)) && (pyIsNumber(b) || isDecimal(b)) {
		c := pyNumCmp(a, b)
		if c == 2 {
			// 💡 NaNとの比較はすべてFalse（等しさも含め呼び出し側で判定）
			return 2
		}
		return c
	}
	switch x := a.(type) {
	case string:
		if y, ok := b.(string); ok {
			return strings.Compare(x, y)
		}
	case []byte:
		if y, ok := b.([]byte); ok {
			return strings.Compare(string(x), string(y))
		}
	case *pyList:
		if y, ok := b.(*pyList); ok {
			return pySeqCmp(x.items, y.items)
		}
	case *pyTuple:
		if y, ok := b.(*pyTuple); ok {
			return pySeqCmp(x.items, y.items)
		}
	case *pyDateTime:
		if y, ok := b.(*pyDateTime); ok {
			return x.compare(y)
		}
	case *pyDelta:
		if y, ok := b.(*pyDelta); ok {
			return x.micros.Cmp(y.micros)
		}
	case *pyPath:
		if y, ok := b.(*pyPath); ok {
			return strings.Compare(x.s, y.s)
		}
	}
	panic(pyExc("TypeError",
		"'<' not supported between instances of '"+pyTypeName(a)+
			"' and '"+pyTypeName(b)+"'"))
}
func isDecimal(v any) bool { _, ok := v.(*pyDecimal); return ok }
func pySeqCmp(a, b []any) int {
	for i := 0; i < len(a) && i < len(b); i++ {
		if !pyEq(a[i], b[i]) {
			return pyCompare(a[i], b[i])
		}
	}
	if len(a) < len(b) {
		return -1
	}
	if len(a) > len(b) {
		return 1
	}
	return 0
}

func pyIs(a, b any) bool {
	if a == nil || b == nil {
		return a == nil && b == nil
	}
	// 💡 小さい整数・boolは同一視される（CPythonのキャッシュ相当）
	if pyIsInt(a) && pyIsInt(b) {
		_, aBool := a.(bool)
		_, bBool := b.(bool)
		if aBool == bBool {
			return pyToBig(a).Cmp(pyToBig(b)) == 0
		}
		return false
	}
	switch a.(type) {
	case string, float64, bool:
		return a == b
	}
	if pyTypeName(a) != pyTypeName(b) {
		return false
	}
	va, vb := reflect.ValueOf(a), reflect.ValueOf(b)
	if va.Kind() != reflect.Pointer || vb.Kind() != reflect.Pointer {
		return a == b
	}
	return va.Pointer() == vb.Pointer()
}

// 📌 長さ・反復
func pyLen(v any) int {
	if x, ok := v.(*pyNamedTuple); ok {
		return len(x.items)
	}
	switch x := v.(type) {
	case string:
		return utf8.RuneCountInString(x)
	case []byte:
		return len(x)
	case *pyByteArray:
		return len(x.data)
	case *pyList:
		return len(x.items)
	case *pyTuple:
		return len(x.items)
	case *pyDict:
		return len(x.keys)
	case *pySet:
		return len(x.items)
	case *pyNamedTuple:
		return len(x.items)
	case *pyRange:
		n := pyRangeLen(x)
		if !n.IsInt64() {
			panic(pyExc("OverflowError", "range length too large"))
		}
		return int(n.Int64())
	case *pyDictView:
		return len(x.dict.keys)
	}
	panic(pyExc("TypeError",
		"object of type '"+pyTypeName(v)+"' has no len()"))
}

type pyIter struct {
	next func() (any, bool)
}

func pyIterate(v any) *pyIter {
	switch x := v.(type) {
	case *pyList:
		i := 0
		return &pyIter{next: func() (any, bool) {
			if i >= len(x.items) {
				return nil, false
			}
			e := x.items[i]
			i++
			return e, true
		}}
	case *pyTuple:
		i := 0
		return &pyIter{next: func() (any, bool) {
			if i >= len(x.items) {
				return nil, false
			}
			e := x.items[i]
			i++
			return e, true
		}}
	case *pyDict:
		i, ver := 0, x.version
		return &pyIter{next: func() (any, bool) {
			if x.version != ver {
				panic(pyExc("RuntimeError",
					"dictionary changed size during iteration"))
			}
			if i >= len(x.keys) {
				return nil, false
			}
			k := x.keys[i]
			i++
			return k, true
		}}
	case *pySet:
		items := append([]any{}, x.items...)
		i := 0
		return &pyIter{next: func() (any, bool) {
			if i >= len(items) {
				return nil, false
			}
			e := items[i]
			i++
			return e, true
		}}
	case string:
		runes := []rune(x)
		i := 0
		return &pyIter{next: func() (any, bool) {
			if i >= len(runes) {
				return nil, false
			}
			e := string(runes[i])
			i++
			return e, true
		}}
	case []byte:
		i := 0
		return &pyIter{next: func() (any, bool) {
			if i >= len(x) {
				return nil, false
			}
			e := pyInt(int64(x[i]))
			i++
			return e, true
		}}
	case *pyByteArray:
		i := 0
		return &pyIter{next: func() (any, bool) {
			if i >= len(x.data) {
				return nil, false
			}
			e := pyInt(int64(x.data[i]))
			i++
			return e, true
		}}
	case *pyRange:
		cur := new(big.Int).Set(x.start)
		return &pyIter{next: func() (any, bool) {
			if x.step.Sign() > 0 && cur.Cmp(x.stop) >= 0 ||
				x.step.Sign() < 0 && cur.Cmp(x.stop) <= 0 {
				return nil, false
			}
			e := new(big.Int).Set(cur)
			cur.Add(cur, x.step)
			return e, true
		}}
	case *pyDictView:
		return pyIterate(&pyList{items: pyDictViewItems(x)})
	case *pyIter:
		return x
	case *pyFile:
		return &pyIter{next: func() (any, bool) {
			line, ok := x.readLine()
			if !ok {
				return nil, false
			}
			return line, true
		}}
	case *pyCSVReader:
		return &pyIter{next: func() (any, bool) {
			row := x.readRow()
			if row == nil {
				return nil, false
			}
			items := make([]any, len(row))
			for i, f := range row {
				items[i] = f
			}
			return &pyList{items: items}, true
		}}
	case *pyTimeTuple:
		return pyIterate(&pyTuple{items: x.items})
	case *pyNamedTuple:
		return pyIterate(&pyTuple{items: x.items})
	case *pyObj:
		if m := pyFindMethod(x.class, "__iter__"); m != nil {
			return pyIterate(m.fn(x, nil, nil))
		}
	}
	panic(pyExc("TypeError",
		"'"+pyTypeName(v)+"' object is not iterable"))
}
func pyIterItems(v any) []any {
	it := pyIterate(v)
	var out []any
	for {
		e, ok := it.next()
		if !ok {
			return out
		}
		out = append(out, e)
	}
}
func pyRangeLen(r *pyRange) *big.Int {
	diff := new(big.Int).Sub(r.stop, r.start)
	if r.step.Sign() > 0 {
		if diff.Sign() <= 0 {
			return big.NewInt(0)
		}
		// 💡 ceil(diff/step)
		n := new(big.Int).Add(diff, new(big.Int).Sub(r.step, big.NewInt(1)))
		return n.Quo(n, r.step)
	}
	if diff.Sign() >= 0 {
		return big.NewInt(0)
	}
	negStep := new(big.Int).Neg(r.step)
	negDiff := new(big.Int).Neg(diff)
	n := new(big.Int).Add(negDiff, new(big.Int).Sub(negStep, big.NewInt(1)))
	return n.Quo(n, negStep)
}

// 📌 添字・スライス
func pyIndexInt(v any, length int, typeName string) int {
	if !pyIsInt(v) {
		panic(pyExc("TypeError", typeName+" indices must be integers or slices, not "+pyTypeName(v)))
	}
	n := pyToBig(v)
	i := 0
	if n.IsInt64() {
		i = int(n.Int64())
	} else if n.Sign() > 0 {
		i = length + 1
	} else {
		i = -length - 1
	}
	if i < 0 {
		i += length
	}
	if i < 0 || i >= length {
		panic(pyExc("IndexError", typeName+" index out of range"))
	}
	return i
}

// 💡 slice.indices 相当
func pySliceIndices(s *pySlice, length int) (start, stop, step int) {
	step = 1
	if s.step != nil {
		if !pyIsInt(s.step) {
			panic(pyExc("TypeError", "slice indices must be integers or None"))
		}
		step = int(pyToInt64(s.step))
		if step == 0 {
			panic(pyExc("ValueError", "slice step cannot be zero"))
		}
	}
	clamp := func(v any, def int) int {
		if v == nil {
			return def
		}
		if !pyIsInt(v) {
			panic(pyExc("TypeError", "slice indices must be integers or None"))
		}
		n := pyToBig(v)
		var i int
		if n.IsInt64() {
			i = int(n.Int64())
		} else if n.Sign() > 0 {
			i = length + 1
		} else {
			i = -length - 1
		}
		if i < 0 {
			i += length
			if i < 0 {
				if step < 0 {
					return -1
				}
				return 0
			}
			return i
		}
		if i > length {
			if step < 0 {
				return length - 1
			}
			return length
		}
		return i
	}
	if step > 0 {
		start = clamp(s.start, 0)
		stop = clamp(s.stop, length)
	} else {
		start = clamp(s.start, length-1)
		stop = clamp(s.stop, -1)
	}
	return start, stop, step
}
func pySliceIndexes(s *pySlice, length int) []int {
	start, stop, step := pySliceIndices(s, length)
	var out []int
	if step > 0 {
		for i := start; i < stop; i += step {
			out = append(out, i)
		}
	} else {
		for i := start; i > stop; i += step {
			out = append(out, i)
		}
	}
	return out
}

func pySubscript(obj, idx any) any {
	switch x := obj.(type) {
	case *pyList:
		if s, ok := idx.(*pySlice); ok {
			var out []any
			for _, i := range pySliceIndexes(s, len(x.items)) {
				out = append(out, x.items[i])
			}
			return &pyList{items: out}
		}
		return x.items[pyIndexInt(idx, len(x.items), "list")]
	case *pyTuple:
		if s, ok := idx.(*pySlice); ok {
			var out []any
			for _, i := range pySliceIndexes(s, len(x.items)) {
				out = append(out, x.items[i])
			}
			return &pyTuple{items: out}
		}
		return x.items[pyIndexInt(idx, len(x.items), "tuple")]
	case string:
		runes := []rune(x)
		if s, ok := idx.(*pySlice); ok {
			var out []rune
			for _, i := range pySliceIndexes(s, len(runes)) {
				out = append(out, runes[i])
			}
			return string(out)
		}
		return string(runes[pyIndexInt(idx, len(runes), "string")])
	case []byte:
		if s, ok := idx.(*pySlice); ok {
			var out []byte
			for _, i := range pySliceIndexes(s, len(x)) {
				out = append(out, x[i])
			}
			return out
		}
		return pyInt(int64(x[pyIndexInt(idx, len(x), "bytes")]))
	case *pyByteArray:
		if s, ok := idx.(*pySlice); ok {
			var out []byte
			for _, i := range pySliceIndexes(s, len(x.data)) {
				out = append(out, x.data[i])
			}
			return &pyByteArray{data: out}
		}
		return pyInt(int64(x.data[pyIndexInt(idx, len(x.data), "bytearray")]))
	case *pyDict:
		v, ok := x.vals[pyKeyID(idx)]
		if !ok {
			e := pyExc("KeyError", "")
			e.fields["args"] = &pyTuple{items: []any{idx}}
			e.fields["__str__"] = pyRepr(idx)
			panic(e)
		}
		return v
	case *pyNamedTuple:
		if s, ok := idx.(*pySlice); ok {
			var out []any
			for _, i := range pySliceIndexes(s, len(x.items)) {
				out = append(out, x.items[i])
			}
			return &pyTuple{items: out}
		}
		return x.items[pyIndexInt(idx, len(x.items), "tuple")]
	case *pyTimeTuple:
		if s, ok := idx.(*pySlice); ok {
			var out []any
			for _, i := range pySliceIndexes(s, len(x.items)) {
				out = append(out, x.items[i])
			}
			return &pyTuple{items: out}
		}
		return x.items[pyIndexInt(idx, len(x.items), "tuple")]
	case *pyRange:
		if s, ok := idx.(*pySlice); ok {
			start, stop, step := pySliceIndices(s, int(pyRangeLen(x).Int64()))
			newStart := new(big.Int).Add(x.start,
				new(big.Int).Mul(pyInt(int64(start)), x.step))
			newStop := new(big.Int).Add(x.start,
				new(big.Int).Mul(pyInt(int64(stop)), x.step))
			newStep := new(big.Int).Mul(x.step, pyInt(int64(step)))
			return &pyRange{start: newStart, stop: newStop, step: newStep}
		}
		i := pyIndexInt(idx, int(pyRangeLen(x).Int64()), "range")
		return new(big.Int).Add(x.start,
			new(big.Int).Mul(pyInt(int64(i)), x.step))
	case *pyObj:
		if m := pyFindMethod(x.class, "__getitem__"); m != nil {
			return m.fn(x, []any{idx}, nil)
		}
	case *pyModule:
		// 💡 os.environ[...] など
		if x.name == "environ" {
			if s, ok := idx.(string); ok {
				if v, ok := pyEnvironGet(s); ok {
					return v
				}
				e := pyExc("KeyError", "")
				e.fields["args"] = &pyTuple{items: []any{idx}}
				e.fields["__str__"] = pyRepr(idx)
				panic(e)
			}
		}
	}
	panic(pyExc("TypeError",
		"'"+pyTypeName(obj)+"' object is not subscriptable"))
}

func pySetItem(obj, idx, val any) {
	switch x := obj.(type) {
	case *pyList:
		if s, ok := idx.(*pySlice); ok {
			items := pyIterItems(val)
			start, stop, step := pySliceIndices(s, len(x.items))
			if step == 1 {
				if stop < start {
					stop = start
				}
				newItems := append([]any{}, x.items[:start]...)
				newItems = append(newItems, items...)
				newItems = append(newItems, x.items[stop:]...)
				x.items = newItems
				return
			}
			idxs := pySliceIndexes(s, len(x.items))
			if len(idxs) != len(items) {
				panic(pyExc("ValueError", fmt.Sprintf(
					"attempt to assign sequence of size %d to extended slice of size %d",
					len(items), len(idxs))))
			}
			for j, i := range idxs {
				x.items[i] = items[j]
			}
			return
		}
		x.items[pyIndexInt(idx, len(x.items), "list")] = val
		return
	case *pyDict:
		pyDictSet(x, idx, val)
		return
	case *pyByteArray:
		if s, ok := idx.(*pySlice); ok {
			data := pyToBytes(val)
			start, stop, step := pySliceIndices(s, len(x.data))
			if step == 1 {
				if stop < start {
					stop = start
				}
				nd := append([]byte{}, x.data[:start]...)
				nd = append(nd, data...)
				nd = append(nd, x.data[stop:]...)
				x.data = nd
				return
			}
			idxs := pySliceIndexes(s, len(x.data))
			if len(idxs) != len(data) {
				panic(pyExc("ValueError",
					"attempt to assign sequence of wrong size to extended slice"))
			}
			for j, i := range idxs {
				x.data[i] = data[j]
			}
			return
		}
		n := pyToInt64(val)
		if n < 0 || n > 255 {
			panic(pyExc("ValueError", "byte must be in range(0, 256)"))
		}
		x.data[pyIndexInt(idx, len(x.data), "bytearray")] = byte(n)
		return
	case *pyObj:
		if m := pyFindMethod(x.class, "__setitem__"); m != nil {
			m.fn(x, []any{idx, val}, nil)
			return
		}
	}
	panic(pyExc("TypeError",
		"'"+pyTypeName(obj)+"' object does not support item assignment"))
}

func pyDelItem(obj, idx any) {
	switch x := obj.(type) {
	case *pyList:
		if s, ok := idx.(*pySlice); ok {
			remove := map[int]bool{}
			for _, i := range pySliceIndexes(s, len(x.items)) {
				remove[i] = true
			}
			var out []any
			for i, e := range x.items {
				if !remove[i] {
					out = append(out, e)
				}
			}
			x.items = out
			return
		}
		i := pyIndexInt(idx, len(x.items), "list")
		x.items = append(x.items[:i], x.items[i+1:]...)
		return
	case *pyDict:
		id := pyKeyID(idx)
		if _, ok := x.vals[id]; !ok {
			e := pyExc("KeyError", "")
			e.fields["args"] = &pyTuple{items: []any{idx}}
			e.fields["__str__"] = pyRepr(idx)
			panic(e)
		}
		delete(x.vals, id)
		for i, k := range x.keys {
			if pyKeyID(k) == id {
				x.keys = append(x.keys[:i], x.keys[i+1:]...)
				break
			}
		}
		x.version++
		return
	}
	panic(pyExc("TypeError",
		"'"+pyTypeName(obj)+"' object does not support item deletion"))
}

func pyDictSet(d *pyDict, key, val any) {
	id := pyKeyID(key)
	if _, ok := d.vals[id]; !ok {
		d.keys = append(d.keys, key)
		d.version++
	}
	if d.vals == nil {
		d.vals = map[string]any{}
	}
	d.vals[id] = val
}
func pyNewDict() *pyDict { return &pyDict{vals: map[string]any{}} }

// 📌 包含判定
func pyContains(container, item any) bool {
	switch x := container.(type) {
	case string:
		s, ok := item.(string)
		if !ok {
			panic(pyExc("TypeError",
				"'in <string>' requires string as left operand, not "+pyTypeName(item)))
		}
		return strings.Contains(x, s)
	case []byte:
		switch y := item.(type) {
		case []byte:
			return strings.Contains(string(x), string(y))
		case *big.Int:
			n := pyToInt64(y)
			for _, c := range x {
				if int64(c) == n {
					return true
				}
			}
			return false
		}
	case *pyList:
		for _, e := range x.items {
			if pyEq(e, item) {
				return true
			}
		}
		return false
	case *pyTuple:
		for _, e := range x.items {
			if pyEq(e, item) {
				return true
			}
		}
		return false
	case *pyDict:
		_, ok := x.vals[pyKeyID(item)]
		return ok
	case *pySet:
		return x.set[pyKeyID(item)]
	case *pyNamedTuple:
		for _, e := range x.items {
			if pyEq(e, item) {
				return true
			}
		}
		return false
	case *pyRange:
		if !pyIsInt(item) {
			return false
		}
		n := pyToBig(item)
		if x.step.Sign() > 0 {
			if n.Cmp(x.start) < 0 || n.Cmp(x.stop) >= 0 {
				return false
			}
		} else {
			if n.Cmp(x.start) > 0 || n.Cmp(x.stop) <= 0 {
				return false
			}
		}
		rem := new(big.Int).Mod(new(big.Int).Sub(n, x.start), x.step)
		return rem.Sign() == 0
	case *pyDictView:
		for _, e := range pyDictViewItems(x) {
			if pyEq(e, item) {
				return true
			}
		}
		return false
	case *pyModule:
		if x.name == "environ" {
			if s, ok := item.(string); ok {
				_, ok := pyEnvironGet(s)
				return ok
			}
		}
	}
	panic(pyExc("TypeError",
		"argument of type '"+pyTypeName(container)+"' is not iterable"))
}
