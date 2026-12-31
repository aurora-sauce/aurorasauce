// 📌 Pythonの演算・呼び出し・属性アクセスの意味
package main

import (
	"fmt"
	"math"
	"math/big"
	"strings"
)

// 📌 二項演算
func pyBinOp(op string, a, b any) any {
	// 💡 日時・期間・Decimal・Pathの演算を先に振り分ける
	if r, ok := pySpecialBinOp(op, a, b); ok {
		return r
	}
	switch op {
	case "+":
		if x, ok := a.(string); ok {
			if y, ok := b.(string); ok {
				return x + y
			}
			panic(pyExc("TypeError", "can only concatenate str (not \""+
				pyTypeName(b)+"\") to str"))
		}
		if x, ok := a.(*pyList); ok {
			if y, ok := b.(*pyList); ok {
				return &pyList{items: append(append([]any{}, x.items...), y.items...)}
			}
			panic(pyExc("TypeError", "can only concatenate list (not \""+
				pyTypeName(b)+"\") to list"))
		}
		if x, ok := a.(*pyTuple); ok {
			if y, ok := b.(*pyTuple); ok {
				return &pyTuple{items: append(append([]any{}, x.items...), y.items...)}
			}
			panic(pyExc("TypeError", "can only concatenate tuple (not \""+
				pyTypeName(b)+"\") to tuple"))
		}
		if x, ok := a.([]byte); ok {
			if y, ok := b.([]byte); ok {
				return append(append([]byte{}, x...), y...)
			}
			if y, ok := b.(*pyByteArray); ok {
				return append(append([]byte{}, x...), y.data...)
			}
		}
		if x, ok := a.(*pyByteArray); ok {
			if y, ok := b.([]byte); ok {
				return &pyByteArray{data: append(append([]byte{}, x.data...), y...)}
			}
			if y, ok := b.(*pyByteArray); ok {
				return &pyByteArray{data: append(append([]byte{}, x.data...), y.data...)}
			}
		}
	case "-":
		if x, ok := a.(*pySet); ok {
			if y, ok := b.(*pySet); ok {
				out := &pySet{set: map[string]bool{}, frozen: x.frozen}
				for _, e := range x.items {
					if !y.set[pyKeyID(e)] {
						out.items = append(out.items, e)
						out.set[pyKeyID(e)] = true
					}
				}
				return out
			}
		}
	case "*":
		if x, ok := a.(string); ok && pyIsInt(b) {
			return pyRepeatStr(x, pyToBig(b))
		}
		if y, ok := b.(string); ok && pyIsInt(a) {
			return pyRepeatStr(y, pyToBig(a))
		}
		if x, ok := a.(*pyList); ok && pyIsInt(b) {
			return &pyList{items: pyRepeatItems(x.items, pyToBig(b))}
		}
		if y, ok := b.(*pyList); ok && pyIsInt(a) {
			return &pyList{items: pyRepeatItems(y.items, pyToBig(a))}
		}
		if x, ok := a.(*pyTuple); ok && pyIsInt(b) {
			return &pyTuple{items: pyRepeatItems(x.items, pyToBig(b))}
		}
		if y, ok := b.(*pyTuple); ok && pyIsInt(a) {
			return &pyTuple{items: pyRepeatItems(y.items, pyToBig(a))}
		}
		if x, ok := a.([]byte); ok && pyIsInt(b) {
			return []byte(pyRepeatStr(string(x), pyToBig(b)))
		}
		if y, ok := b.([]byte); ok && pyIsInt(a) {
			return []byte(pyRepeatStr(string(y), pyToBig(a)))
		}
		if x, ok := a.(*pyByteArray); ok && pyIsInt(b) {
			return &pyByteArray{data: []byte(
				pyRepeatStr(string(x.data), pyToBig(b)))}
		}
		if y, ok := b.(*pyByteArray); ok && pyIsInt(a) {
			return &pyByteArray{data: []byte(
				pyRepeatStr(string(y.data), pyToBig(a)))}
		}
	case "|":
		if x, ok := a.(*pyDict); ok {
			if y, ok := b.(*pyDict); ok {
				out := pyNewDict()
				for _, k := range x.keys {
					pyDictSet(out, k, x.vals[pyKeyID(k)])
				}
				for _, k := range y.keys {
					pyDictSet(out, k, y.vals[pyKeyID(k)])
				}
				return out
			}
		}
		if x, ok := a.(*pySet); ok {
			if y, ok := b.(*pySet); ok {
				out := &pySet{set: map[string]bool{}, frozen: x.frozen}
				for _, e := range append(append([]any{}, x.items...), y.items...) {
					if !out.set[pyKeyID(e)] {
						out.items = append(out.items, e)
						out.set[pyKeyID(e)] = true
					}
				}
				return out
			}
		}
	case "&":
		if x, ok := a.(*pySet); ok {
			if y, ok := b.(*pySet); ok {
				out := &pySet{set: map[string]bool{}, frozen: x.frozen}
				for _, e := range x.items {
					if y.set[pyKeyID(e)] {
						out.items = append(out.items, e)
						out.set[pyKeyID(e)] = true
					}
				}
				return out
			}
		}
	case "^":
		if x, ok := a.(*pySet); ok {
			if y, ok := b.(*pySet); ok {
				out := &pySet{set: map[string]bool{}, frozen: x.frozen}
				for _, e := range x.items {
					if !y.set[pyKeyID(e)] {
						out.items = append(out.items, e)
						out.set[pyKeyID(e)] = true
					}
				}
				for _, e := range y.items {
					if !x.set[pyKeyID(e)] {
						out.items = append(out.items, e)
						out.set[pyKeyID(e)] = true
					}
				}
				return out
			}
		}
	case "%":
		if x, ok := a.(string); ok {
			return pyPercentFormat(x, b)
		}
	}
	if pyIsNumber(a) && pyIsNumber(b) {
		return pyNumBinOp(op, a, b)
	}
	// 💡 クラスの演算子メソッド
	if o, ok := a.(*pyObj); ok {
		name := map[string]string{
			"+": "__add__", "-": "__sub__", "*": "__mul__",
			"/": "__truediv__", "//": "__floordiv__", "%": "__mod__",
			"**": "__pow__", "|": "__or__", "&": "__and__",
			"^": "__xor__", "<<": "__lshift__", ">>": "__rshift__",
		}[op]
		if name != "" {
			if m := pyFindMethod(o.class, name); m != nil {
				r := m.fn(o, []any{b}, nil)
				if r != pyNotImplemented {
					return r
				}
			}
		}
	}
	panic(pyExc("TypeError", "unsupported operand type(s) for "+op+": '"+
		pyTypeName(a)+"' and '"+pyTypeName(b)+"'"))
}

func pyRepeatStr(s string, n *big.Int) string {
	if n.Sign() <= 0 {
		return ""
	}
	if !n.IsInt64() || n.Int64() > 100_000_000 {
		panic(pyExc("OverflowError", "repeated string is too long"))
	}
	return strings.Repeat(s, int(n.Int64()))
}
func pyRepeatItems(items []any, n *big.Int) []any {
	if n.Sign() <= 0 {
		return nil
	}
	if !n.IsInt64() || n.Int64() > 10_000_000 {
		panic(pyExc("OverflowError", "repeated sequence is too long"))
	}
	var out []any
	for i := int64(0); i < n.Int64(); i++ {
		out = append(out, items...)
	}
	return out
}

// 💡 数値同士の演算（int任意精度・float混在）
func pyNumBinOp(op string, a, b any) any {
	_, aFloat := a.(float64)
	_, bFloat := b.(float64)
	if !aFloat && !bFloat {
		x, y := pyToBig(a), pyToBig(b)
		switch op {
		case "+":
			return new(big.Int).Add(x, y)
		case "-":
			return new(big.Int).Sub(x, y)
		case "*":
			return new(big.Int).Mul(x, y)
		case "/":
			if y.Sign() == 0 {
				panic(pyExc("ZeroDivisionError", "division by zero"))
			}
			r := new(big.Rat).SetFrac(x, y)
			f, _ := r.Float64()
			if math.IsInf(f, 0) {
				panic(pyExc("OverflowError",
					"integer division result too large for a float"))
			}
			return f
		case "//":
			if y.Sign() == 0 {
				panic(pyExc("ZeroDivisionError",
					"integer division or modulo by zero"))
			}
			q, _ := pyFloorDivMod(x, y)
			return q
		case "%":
			if y.Sign() == 0 {
				panic(pyExc("ZeroDivisionError",
					"integer division or modulo by zero"))
			}
			_, r := pyFloorDivMod(x, y)
			return r
		case "**":
			if y.Sign() < 0 {
				// 💡 負の指数はfloatになる
				return pyPowFloat(pyToFloat(a), pyToFloat(b))
			}
			if y.BitLen() > 24 {
				panic(pyExc("OverflowError", "exponent too large"))
			}
			return new(big.Int).Exp(x, y, nil)
		case "<<":
			if y.Sign() < 0 {
				panic(pyExc("ValueError", "negative shift count"))
			}
			if !y.IsInt64() || y.Int64() > 10_000_000 {
				panic(pyExc("OverflowError", "shift count too large"))
			}
			return new(big.Int).Lsh(x, uint(y.Int64()))
		case ">>":
			if y.Sign() < 0 {
				panic(pyExc("ValueError", "negative shift count"))
			}
			if !y.IsInt64() {
				if x.Sign() < 0 {
					return pyInt(-1)
				}
				return pyInt(0)
			}
			return new(big.Int).Rsh(x, uint(y.Int64()))
		case "&":
			return new(big.Int).And(x, y)
		case "|":
			return new(big.Int).Or(x, y)
		case "^":
			return new(big.Int).Xor(x, y)
		}
	}
	// 💡 float混在（ビット演算は不可）
	if op == "&" || op == "|" || op == "^" || op == "<<" || op == ">>" {
		panic(pyExc("TypeError", "unsupported operand type(s) for "+op+
			": '"+pyTypeName(a)+"' and '"+pyTypeName(b)+"'"))
	}
	x, y := pyToFloat(a), pyToFloat(b)
	switch op {
	case "+":
		return x + y
	case "-":
		return x - y
	case "*":
		return x * y
	case "/":
		if y == 0 {
			panic(pyExc("ZeroDivisionError", "float division by zero"))
		}
		return x / y
	case "//":
		if y == 0 {
			panic(pyExc("ZeroDivisionError", "float floor division by zero"))
		}
		return pyFloatFloorDiv(x, y)
	case "%":
		if y == 0 {
			panic(pyExc("ZeroDivisionError", "float modulo"))
		}
		return pyFloatMod(x, y)
	case "**":
		if x == 0 && y < 0 {
			panic(pyExc("ZeroDivisionError",
				"0.0 cannot be raised to a negative power"))
		}
		if x < 0 && y != math.Trunc(y) && !math.IsNaN(y) {
			// 💡 Pythonは複素数を返すが本言語では使わないためエラーにする
			panic(pyExc("ValueError",
				"negative number cannot be raised to a fractional power"))
		}
		r := pyPowFloat(x, y)
		if math.IsNaN(r) && !math.IsNaN(x) && !math.IsNaN(y) {
			// 💡 Pythonは複素数を返すが本言語では使わないためエラーにする
			panic(pyExc("ValueError",
				"negative number cannot be raised to a fractional power"))
		}
		if math.IsInf(r, 0) && !math.IsInf(x, 0) && !math.IsInf(y, 0) {
			panic(pyExc("OverflowError", "(34, 'Numerical result out of range')"))
		}
		return r
	}
	panic(pyExc("TypeError", "unsupported operand type(s) for "+op))
}

// 💡 Pythonの床除算（余りの符号は割る数に合わせる）
func pyFloorDivMod(x, y *big.Int) (q, r *big.Int) {
	q = new(big.Int)
	r = new(big.Int)
	q.QuoRem(x, y, r) // 💡 Goは切り捨て除算
	if r.Sign() != 0 && (r.Sign() < 0) != (y.Sign() < 0) {
		q.Sub(q, big.NewInt(1))
		r.Add(r, y)
	}
	return q, r
}

func pyUnary(op string, a any) any {
	switch op {
	case "not":
		return !pyTruthy(a)
	case "-":
		switch x := a.(type) {
		case *big.Int:
			return new(big.Int).Neg(x)
		case float64:
			return -x
		case bool:
			if x {
				return pyInt(-1)
			}
			return pyInt(0)
		case *pyDecimal:
			return x.negated()
		case *pyDelta:
			return &pyDelta{micros: new(big.Int).Neg(x.micros)}
		}
	case "+":
		switch x := a.(type) {
		case *big.Int:
			return new(big.Int).Set(x)
		case float64:
			return x
		case bool:
			if x {
				return pyInt(1)
			}
			return pyInt(0)
		case *pyDecimal:
			return x
		case *pyDelta:
			return x
		}
	case "~":
		if pyIsInt(a) {
			return new(big.Int).Not(pyToBig(a))
		}
	}
	panic(pyExc("TypeError", "bad operand type for unary "+op+
		": '"+pyTypeName(a)+"'"))
}

// 💡 比較演算（NaNはすべてFalse）
func pyCompareOp(op string, a, b any) bool {
	// 💡 集合の包含比較
	if x, ok := a.(*pySet); ok {
		if y, ok := b.(*pySet); ok {
			switch op {
			case "<=":
				for _, e := range x.items {
					if !y.set[pyKeyID(e)] {
						return false
					}
				}
				return true
			case "<":
				return len(x.items) < len(y.items) && pyCompareOp("<=", a, b)
			case ">=":
				return pyCompareOp("<=", b, a)
			case ">":
				return pyCompareOp("<", b, a)
			}
		}
	}
	// 💡 辞書ビューの集合比較
	if _, ok := a.(*pyDictView); ok {
		a = pyToSet(pyDictViewItems(a.(*pyDictView)))
	}
	if _, ok := b.(*pyDictView); ok {
		b = pyToSet(pyDictViewItems(b.(*pyDictView)))
	}
	if _, ok := a.(*pySet); ok {
		if _, ok := b.(*pySet); ok {
			return pyCompareOp(op, a, b)
		}
	}
	c := pyCompare(a, b)
	if c == 2 {
		return false
	}
	switch op {
	case "<":
		return c < 0
	case "<=":
		return c <= 0
	case ">":
		return c > 0
	case ">=":
		return c >= 0
	}
	return false
}
func pyToSet(items []any) *pySet {
	s := &pySet{set: map[string]bool{}}
	for _, e := range items {
		if !s.set[pyKeyID(e)] {
			s.set[pyKeyID(e)] = true
			s.items = append(s.items, e)
		}
	}
	return s
}

// 💡 複合代入（リスト・集合・辞書はその場で書き換える）
func pyAugAssign(op string, a, b any) any {
	switch op {
	case "+":
		if x, ok := a.(*pyList); ok {
			x.items = append(x.items, pyIterItems(b)...)
			return x
		}
		if x, ok := a.(*pyByteArray); ok {
			x.data = append(x.data, pyToBytes(b)...)
			return x
		}
	case "-":
		if x, ok := a.(*pySet); ok {
			if y, ok := b.(*pySet); ok {
				var out []any
				for _, e := range x.items {
					if !y.set[pyKeyID(e)] {
						out = append(out, e)
					} else {
						delete(x.set, pyKeyID(e))
					}
				}
				x.items = out
				return x
			}
		}
	case "*":
		if x, ok := a.(*pyList); ok && pyIsInt(b) {
			x.items = pyRepeatItems(x.items, pyToBig(b))
			return x
		}
	case "|":
		if x, ok := a.(*pyDict); ok {
			if y, ok := b.(*pyDict); ok {
				for _, k := range y.keys {
					pyDictSet(x, k, y.vals[pyKeyID(k)])
				}
				return x
			}
		}
		if x, ok := a.(*pySet); ok {
			for _, e := range pyIterItems(b) {
				if !x.set[pyKeyID(e)] {
					x.set[pyKeyID(e)] = true
					x.items = append(x.items, e)
				}
			}
			return x
		}
	case "&":
		if x, ok := a.(*pySet); ok {
			y := pyToSet(pyIterItems(b))
			var out []any
			for _, e := range x.items {
				if y.set[pyKeyID(e)] {
					out = append(out, e)
				} else {
					delete(x.set, pyKeyID(e))
				}
			}
			x.items = out
			return x
		}
	case "^":
		if x, ok := a.(*pySet); ok {
			y := pyToSet(pyIterItems(b))
			for _, e := range y.items {
				if x.set[pyKeyID(e)] {
					delete(x.set, pyKeyID(e))
					for i, old := range x.items {
						if pyKeyID(old) == pyKeyID(e) {
							x.items = append(x.items[:i], x.items[i+1:]...)
							break
						}
					}
				} else {
					x.set[pyKeyID(e)] = true
					x.items = append(x.items, e)
				}
			}
			return x
		}
	}
	return pyBinOp(op, a, b)
}

// 📌 呼び出し
func pyCall(fn any, args []any, kwargs map[string]any) any {
	switch f := fn.(type) {
	case *pyFunc:
		return f.fn(args, kwargs)
	case *pyClass:
		return pyConstruct(f, args, kwargs)
	case *pyType:
		return pyConstructBuiltinType(f.name, args, kwargs)
	case *pyObj:
		if m := pyFindMethod(f.class, "__call__"); m != nil {
			return m.fn(f, args, kwargs)
		}
	}
	panic(pyExc("TypeError",
		"'"+pyTypeName(fn)+"' object is not callable"))
}

// 💡 引数リスト構築（*展開を含む）
type pyArgPart struct {
	star bool
	val  any
}

func pyArg(v any) pyArgPart     { return pyArgPart{val: v} }
func pyStarArg(v any) pyArgPart { return pyArgPart{star: true, val: v} }
func pyArgList(parts ...pyArgPart) []any {
	var out []any
	for _, p := range parts {
		if p.star {
			out = append(out, pyIterItems(p.val)...)
		} else {
			out = append(out, p.val)
		}
	}
	return out
}
func pyKwargs(pairs ...any) map[string]any {
	if len(pairs) == 0 {
		return nil
	}
	m := map[string]any{}
	for i := 0; i < len(pairs); i += 2 {
		if pairs[i] == nil {
			// 💡 **展開
			d, ok := pairs[i+1].(*pyDict)
			if !ok {
				panic(pyExc("TypeError", "argument of type '"+
					pyTypeName(pairs[i+1])+"' is not a mapping"))
			}
			for _, k := range d.keys {
				ks, ok := k.(string)
				if !ok {
					panic(pyExc("TypeError", "keywords must be strings"))
				}
				m[ks] = d.vals[pyKeyID(k)]
			}
			continue
		}
		m[pairs[i].(string)] = pairs[i+1]
	}
	return m
}

// 💡 関数引数の束縛（既定値・キーワード専用を含む）
func pyBind(name string, params []string, defaults []any,
	kwOnly []string, kwDefaults []any,
	args []any, kwargs map[string]any) []any {
	total := len(params) + len(kwOnly)
	out := make([]any, total)
	filled := make([]bool, total)
	if len(args) > len(params) {
		panic(pyExc("TypeError", fmt.Sprintf(
			"%s() takes %d positional arguments but %d were given",
			name, len(params), len(args))))
	}
	for i, a := range args {
		out[i] = a
		filled[i] = true
	}
	// 💡 既定値（paramsの末尾に対応）
	for i, d := range defaults {
		idx := len(params) - len(defaults) + i
		if !filled[idx] {
			out[idx] = d
			filled[idx] = true
		}
	}
	for i, d := range kwDefaults {
		if d != pyNoDefault {
			out[len(params)+i] = d
			filled[len(params)+i] = true
		}
	}
	for k, v := range kwargs {
		found := -1
		for i, p := range params {
			if p == k {
				found = i
			}
		}
		for i, p := range kwOnly {
			if p == k {
				found = len(params) + i
			}
		}
		if found < 0 {
			panic(pyExc("TypeError",
				name+"() got an unexpected keyword argument '"+k+"'"))
		}
		// 💡 位置引数で埋まっている場合は重複（既定値で埋めた分は上書き可）
		if found < len(args) {
			panic(pyExc("TypeError",
				name+"() got multiple values for argument '"+k+"'"))
		}
		out[found] = v
		filled[found] = true
	}
	for i := range out {
		if !filled[i] {
			pname := ""
			if i < len(params) {
				pname = params[i]
			} else {
				pname = kwOnly[i-len(params)]
			}
			panic(pyExc("TypeError",
				name+"() missing 1 required positional argument: '"+pname+"'"))
		}
	}
	return out
}

var pyNoDefault = &struct{ name string }{"no-default"}

// 💡 タプル展開代入
func pyUnpack(v any, count int) []any {
	items := pyIterItems(v)
	if len(items) > count {
		panic(pyExc("ValueError", fmt.Sprintf(
			"too many values to unpack (expected %d)", count)))
	}
	if len(items) < count {
		panic(pyExc("ValueError", fmt.Sprintf(
			"not enough values to unpack (expected %d, got %d)",
			count, len(items))))
	}
	return items
}

// 📌 isinstance / type
var pyBuiltinTypes = map[string]*pyType{}

func pyTypeObj(name string) *pyType {
	if t, ok := pyBuiltinTypes[name]; ok {
		return t
	}
	t := &pyType{name: name}
	pyBuiltinTypes[name] = t
	return t
}
func pyTypeOf(v any) any {
	switch x := v.(type) {
	case *pyObj:
		return x.class
	case *pyClass, *pyType:
		return pyTypeObj("type")
	}
	return pyTypeObj(pyTypeName(v))
}

func pyIsInstance(v, cls any) bool {
	switch c := cls.(type) {
	case *pyTuple:
		for _, e := range c.items {
			if pyIsInstance(v, e) {
				return true
			}
		}
		return false
	case *pyClass:
		if o, ok := v.(*pyObj); ok {
			return pyClassIsSub(o.class, c)
		}
		// 💡 組み込み例外クラスへのisinstance（値が例外でない場合）
		return false
	case *pyType:
		return pyIsBuiltinType(v, c.name)
	case *pyFunc:
		// 💡 datetime / Decimal / Path等のクラス相当
		switch c.name {
		case "datetime":
			dt, ok := v.(*pyDateTime)
			return ok && !dt.dateOnly && !dt.timeOnly
		case "date":
			_, ok := v.(*pyDateTime)
			return ok
		case "time":
			dt, ok := v.(*pyDateTime)
			return ok && dt.timeOnly
		case "timedelta":
			_, ok := v.(*pyDelta)
			return ok
		case "Decimal":
			_, ok := v.(*pyDecimal)
			return ok
		case "Path", "PosixPath", "PurePath", "PurePosixPath":
			_, ok := v.(*pyPath)
			return ok
		}
	}
	panic(pyExc("TypeError",
		"isinstance() arg 2 must be a type, a tuple of types, or a union"))
}

func pyIsBuiltinType(v any, name string) bool {
	switch name {
	case "object":
		return true
	case "bool":
		_, ok := v.(bool)
		return ok
	case "int":
		return pyIsInt(v)
	case "float":
		_, ok := v.(float64)
		return ok
	case "str":
		_, ok := v.(string)
		return ok
	case "bytes":
		_, ok := v.([]byte)
		return ok
	case "bytearray":
		_, ok := v.(*pyByteArray)
		return ok
	case "list":
		_, ok := v.(*pyList)
		return ok
	case "tuple":
		_, ok := v.(*pyTuple)
		return ok
	case "dict":
		_, ok := v.(*pyDict)
		return ok
	case "set":
		s, ok := v.(*pySet)
		return ok && !s.frozen
	case "frozenset":
		s, ok := v.(*pySet)
		return ok && s.frozen
	case "range":
		_, ok := v.(*pyRange)
		return ok
	case "slice":
		_, ok := v.(*pySlice)
		return ok
	case "type":
		switch v.(type) {
		case *pyClass, *pyType:
			return true
		}
		return false
	case "NoneType":
		return v == nil
	case "Path", "PosixPath", "PurePath", "PurePosixPath":
		_, ok := v.(*pyPath)
		return ok
	case "datetime":
		d, ok := v.(*pyDateTime)
		return ok && !d.dateOnly
	case "date":
		_, ok := v.(*pyDateTime)
		return ok
	case "timedelta":
		_, ok := v.(*pyDelta)
		return ok
	case "Decimal":
		_, ok := v.(*pyDecimal)
		return ok
	case "Pattern":
		_, ok := v.(*pyPattern)
		return ok
	case "Match":
		_, ok := v.(*pyMatch)
		return ok
	}
	if c, ok := pyExcClasses[name]; ok {
		if o, ok := v.(*pyObj); ok {
			return pyClassIsSub(o.class, c)
		}
		return false
	}
	return pyTypeName(v) == name
}

// 💡 クラス生成（dataclass・例外・通常クラス）
func pyConstruct(c *pyClass, args []any, kwargs map[string]any) any {
	if len(c.dataclassFields) > 0 {
		if len(args) > len(c.dataclassFields) {
			panic(pyExc("TypeError", fmt.Sprintf(
				"%s.__init__() takes %d positional arguments but %d were given",
				c.name, len(c.dataclassFields)+1, len(args)+1)))
		}
		o := &pyObj{class: c, fields: map[string]any{}}
		for i, f := range c.dataclassFields {
			if i < len(args) {
				o.fields[f] = args[i]
			} else if v, ok := kwargs[f]; ok {
				o.fields[f] = v
			} else if dv, ok := c.classVars["__default_"+f]; ok {
				o.fields[f] = dv
			} else {
				panic(pyExc("TypeError",
					c.name+".__init__() missing 1 required positional argument: '"+f+"'"))
			}
		}
		return o
	}
	o := &pyObj{class: c, fields: map[string]any{}}
	if pyClassIsSub(c, pyExcClasses["BaseException"]) {
		o.fields["args"] = &pyTuple{items: append([]any{}, args...)}
		if c.name == "OSError" || pyClassIsSub(c, pyExcClasses["OSError"]) {
			pyInitOSError(o, args, kwargs)
		}
		if c.name == "UnicodeDecodeError" || c.name == "UnicodeEncodeError" {
			pyInitUnicodeError(o, args)
		}
		// 💡 自前の__init__があれば呼ぶ（_ServeSignal等）
		if m, ok := c.methods["__init__"]; ok {
			m.fn(o, args, kwargs)
		}
		return o
	}
	if m := pyFindMethod(c, "__init__"); m != nil {
		m.fn(o, args, kwargs)
	} else if len(args) > 0 {
		panic(pyExc("TypeError", c.name+"() takes no arguments"))
	}
	return o
}

func pyFindMethod(c *pyClass, name string) *pyMethod {
	if c == nil {
		return nil
	}
	if m, ok := c.methods[name]; ok {
		return m
	}
	for _, b := range c.bases {
		if m := pyFindMethod(b, name); m != nil {
			return m
		}
	}
	return nil
}
func pyFindClassVar(c *pyClass, name string) (any, bool) {
	if c == nil {
		return nil, false
	}
	if v, ok := c.classVars[name]; ok {
		return v, true
	}
	for _, b := range c.bases {
		if v, ok := pyFindClassVar(b, name); ok {
			return v, true
		}
	}
	return nil, false
}
