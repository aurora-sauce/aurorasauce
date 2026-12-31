// 📌 生成コード（gen_*.go）用の補助
package main

import (
	"fmt"
	"strings"
)

// 💡 未束縛ローカルの目印
var pyUnbound = &struct{ name string }{"unbound"}

func pyLoadLocal(v any, name string) any {
	if v == pyUnbound {
		panic(pyExc("UnboundLocalError",
			"cannot access local variable '"+name+
				"' where it is not associated with a value"))
	}
	return v
}
func pyLoadGlobal(v any, name string) any {
	if v == pyUnbound {
		panic(pyExc("NameError", "name '"+name+"' is not defined"))
	}
	return v
}

// 📌 制御信号（return / break / continue）
type pyReturnSignal struct{ value any }
type pyBreakSignal struct{}
type pyContinueSignal struct{}

// 💡 関数本体の実行（return信号を受け止める）
func pyRunFunc(body func()) (result any) {
	defer func() {
		if r := recover(); r != nil {
			if ret, ok := r.(pyReturnSignal); ok {
				result = ret.value
				return
			}
			panic(r)
		}
	}()
	body()
	return nil
}

// 💡 ループ本体の実行（break / continue信号を受け止める）
// 戻り値: 0=通常 1=break 2=continue
func pyRunLoopBody(body func()) (code int) {
	defer func() {
		if r := recover(); r != nil {
			switch r.(type) {
			case pyBreakSignal:
				code = 1
			case pyContinueSignal:
				code = 2
			default:
				panic(r)
			}
		}
	}()
	body()
	return 0
}

// 📌 例外の送出と照合
func pyRaise(v any) {
	switch x := v.(type) {
	case *pyObj:
		panic(x)
	case *pyClass:
		panic(pyConstruct(x, nil, nil))
	case *pyType:
		// 💡 組み込み例外クラス
		if c, ok := pyExcClasses[x.name]; ok {
			panic(pyNewExc(c, nil))
		}
	}
	panic(pyExc("TypeError", "exceptions must derive from BaseException"))
}

// 💡 except節の照合（クラス・タプル）
func pyExcMatches(exc any, types any) bool {
	o, ok := exc.(*pyObj)
	if !ok {
		return false
	}
	switch t := types.(type) {
	case *pyClass:
		return pyClassIsSub(o.class, t)
	case *pyTuple:
		for _, e := range t.items {
			if pyExcMatches(exc, e) {
				return true
			}
		}
		return false
	case *pyType:
		if c, ok := pyExcClasses[t.name]; ok {
			return pyClassIsSub(o.class, c)
		}
	}
	return false
}

// 💡 現在処理中の例外（bare raise用）
var pyCurrentExc []any

func pyReraise() {
	if len(pyCurrentExc) == 0 {
		panic(pyExc("RuntimeError", "No active exception to reraise"))
	}
	panic(pyCurrentExc[len(pyCurrentExc)-1])
}

// 📌 with文
func pyWithEnter(v any) any {
	if m, ok := pyAttr(v, "__enter__").(*pyFunc); ok {
		return m.fn(nil, nil)
	}
	return pyCall(pyAttr(v, "__enter__"), nil, nil)
}
func pyWithExit(v any, exc any) bool {
	var args []any
	if exc == nil {
		args = []any{nil, nil, nil}
	} else {
		o := exc.(*pyObj)
		args = []any{o.class, o, nil}
	}
	result := pyCall(pyAttr(v, "__exit__"), args, nil)
	return pyTruthy(result)
}

// 📌 クラス生成
func pyMakeClass(name string, bases []any,
	methods map[string]*pyMethod,
	classVars map[string]any) *pyClass {
	c := &pyClass{name: name, methods: methods, classVars: classVars}
	for _, b := range bases {
		switch x := b.(type) {
		case *pyClass:
			c.bases = append(c.bases, x)
		case *pyType:
			if exc, ok := pyExcClasses[x.name]; ok {
				c.bases = append(c.bases, exc)
			}
		}
	}
	if methods == nil {
		c.methods = map[string]*pyMethod{}
	}
	if classVars == nil {
		c.classVars = map[string]any{}
	}
	return c
}

// 💡 dataclass化（フィールド・既定値・frozen）
func pyMakeDataclass(c *pyClass, fields []string,
	defaults map[string]any, frozen bool) *pyClass {
	c.dataclassFields = fields
	c.frozen = frozen
	for k, v := range defaults {
		c.classVars["__default_"+k] = v
	}
	return c
}

// 💡 Enum化（メンバーをクラス変数へ）
func pyMakeEnum(c *pyClass, members []string) *pyClass {
	for i, name := range members {
		member := &pyObj{class: c, fields: map[string]any{
			"__enum_name__": name,
			"name":          name,
			"value":         pyInt(int64(i + 1)),
		}}
		c.classVars[name] = member
	}
	c.classVars["__members__"] = func() *pyDict {
		d := pyNewDict()
		for _, name := range members {
			pyDictSet(d, name, c.classVars[name])
		}
		return d
	}()
	return c
}

// 💡 super()相当
func pySuperOf(class any, self any) any {
	if c, ok := class.(*pyClass); ok {
		return &pySuper{class: c, self: self}
	}
	panic(pyExc("TypeError", "super() argument 1 must be a type"))
}

// 💡 書式付き文字列の部品（f-string）
func pyFStr(parts ...string) string {
	return strings.Join(parts, "")
}
func pyFStrValue(v any, conversion byte, spec string) string {
	switch conversion {
	case 'r':
		v = pyRepr(v)
	case 's':
		v = pyStr(v)
	case 'a':
		v = pyAsciiRepr(v)
	}
	if spec == "" && conversion == 0 {
		return pyStr(v)
	}
	return pyFormatValue(v, spec)
}

// 💡 辞書リテラル（**展開含む）
func pyDictLiteral(pairs ...any) *pyDict {
	d := pyNewDict()
	for i := 0; i < len(pairs); i += 2 {
		if pairs[i] == nil {
			other := pairs[i+1].(*pyDict)
			for _, k := range other.keys {
				pyDictSet(d, k, other.vals[pyKeyID(k)])
			}
			continue
		}
		pyDictSet(d, pairs[i], pairs[i+1])
	}
	return d
}

// 💡 集合リテラル
func pySetLiteral(items ...any) *pySet {
	return pyToSet(items)
}

// 💡 assert文
func pyAssert(cond bool, msg any) {
	if !cond {
		if msg == nil {
			panic(pyExc("AssertionError", ""))
		}
		o := pyNewExc(pyExcClasses["AssertionError"], []any{msg})
		panic(o)
	}
}

// 💡 組み込み名の解決（モジュール名・例外・型・関数）
func pyBuiltin(name string) any {
	if v, ok := pyBuiltins[name]; ok {
		return v
	}
	if c, ok := pyExcClasses[name]; ok {
		return c
	}
	panic(pyExc("NameError", "name '"+name+"' is not defined"))
}

var _ = fmt.Sprintf

// 💡 条件式（三項演算子）
func pyCond(cond bool, thenFn, elseFn func() any) any {
	if cond {
		return thenFn()
	}
	return elseFn()
}

// 💡 and / or の短絡評価
func pyAnd(a any, bFn func() any) any {
	if !pyTruthy(a) {
		return a
	}
	return bFn()
}
func pyOr(a any, bFn func() any) any {
	if pyTruthy(a) {
		return a
	}
	return bFn()
}

// 💡 星付き展開代入
func pyUnpackStar(v any, before, after int) []any {
	items := pyIterItems(v)
	if len(items) < before+after {
		panic(pyExc("ValueError",
			"not enough values to unpack"))
	}
	out := make([]any, 0, before+1+after)
	out = append(out, items[:before]...)
	middle := items[before : len(items)-after]
	out = append(out, &pyList{items: append([]any{}, middle...)})
	out = append(out, items[len(items)-after:]...)
	return out
}

var pyFloatNaN = func() float64 {
	zero := 0.0
	return zero / zero
}()
var pyFloatInf = func() float64 {
	one := 1.0
	zero := 0.0
	return one / zero
}()

// 📌 名前付きタプル（Decimal.as_tuple等）
type pyNamedTuple struct {
	typeName string
	names    []string
	items    []any
}

// 💡 標準ライブラリ例外クラスの共有（except照合のため）
func pySharedExcClass(key, name, base string) *pyClass {
	if c, ok := pyExcClasses[key]; ok {
		return c
	}
	c := &pyClass{name: name,
		bases:     []*pyClass{pyExcClasses[base]},
		methods:   map[string]*pyMethod{},
		classVars: map[string]any{}}
	pyExcClasses[key] = c
	return c
}
