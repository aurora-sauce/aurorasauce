// 📌 属性アクセスと各型のメソッド
package main

import (
	"fmt"
	"math"
	"math/big"
	"os"
	"sort"
	"strings"
	"time"
)

type pyDictView struct {
	dict *pyDict
	kind string // 💡 keys / values / items
}

func pyDictViewItems(v *pyDictView) []any {
	var out []any
	for _, k := range v.dict.keys {
		switch v.kind {
		case "keys":
			out = append(out, k)
		case "values":
			out = append(out, v.dict.vals[pyKeyID(k)])
		case "items":
			out = append(out, &pyTuple{items: []any{
				k, v.dict.vals[pyKeyID(k)]}})
		}
	}
	return out
}

func pyBoundMethod(name string,
	fn func(args []any, kwargs map[string]any) any) *pyFunc {
	return &pyFunc{name: name, fn: fn}
}
func pyAttrError(obj any, name string) {
	panic(pyExc("AttributeError",
		"'"+pyTypeName(obj)+"' object has no attribute '"+name+"'"))
}

// 📌 属性取得
func pyAttr(obj any, name string) any {
	switch x := obj.(type) {
	case *pyObj:
		if v, ok := x.fields[name]; ok {
			return v
		}
		if m := pyFindMethod(x.class, name); m != nil {
			switch m.kind {
			case "static":
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					return m.fn(nil, args, kwargs)
				})
			case "class":
				cls := x.class
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					return m.fn(cls, args, kwargs)
				})
			default:
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					return m.fn(x, args, kwargs)
				})
			}
		}
		if v, ok := pyFindClassVar(x.class, name); ok {
			return v
		}
		// 💡 例外の属性
		if pyIsExc(obj) {
			switch name {
			case "args":
				return &pyTuple{}
			case "errno", "strerror", "filename", "filename2":
				return nil
			}
		}
		if name == "__class__" {
			return x.class
		}
		if name == "__dict__" {
			d := pyNewDict()
			for k, v := range x.fields {
				pyDictSet(d, k, v)
			}
			return d
		}
		pyAttrError(obj, name)
	case *pyClass:
		if m := pyFindMethod(x, name); m != nil {
			switch m.kind {
			case "static":
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					return m.fn(nil, args, kwargs)
				})
			case "class":
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					return m.fn(x, args, kwargs)
				})
			default:
				// 💡 クラス経由の通常メソッドは関数として返す
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					if len(args) == 0 {
						panic(pyExc("TypeError",
							name+"() missing self argument"))
					}
					return m.fn(args[0], args[1:], kwargs)
				})
			}
		}
		if v, ok := pyFindClassVar(x, name); ok {
			return v
		}
		if name == "__name__" {
			return x.name
		}
		pyAttrError(obj, name)
	case *pySuper:
		// 💡 親クラスから探す
		for _, base := range x.class.bases {
			if m := pyFindMethod(base, name); m != nil {
				self := x.self
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					return m.fn(self, args, kwargs)
				})
			}
			if v, ok := pyFindClassVar(base, name); ok {
				return v
			}
		}
		// 💡 Exception.__init__等は基底の組み込みとして扱う
		if name == "__init__" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				if o, ok := x.self.(*pyObj); ok {
					o.fields["args"] = &pyTuple{items: args}
				}
				return nil
			})
		}
		pyAttrError(obj, name)
	case *pyModule:
		if v, ok := x.attrs[name]; ok {
			return v
		}
		if x.name == "environ" {
			return pyEnvironMethod(name)
		}
		pyAttrError(obj, name)
	case string:
		if name == "__class__" {
			return pyTypeObj("str")
		}
		if !pyStrMethods[name] {
			pyAttrError(obj, name)
		}
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			if r, ok := pyStrMethod(x, name, args, kwargs); ok {
				return r
			}
			pyAttrError(obj, name)
			return nil
		})
	case *pyList:
		if !pyListMethods[name] {
			pyAttrError(obj, name)
		}
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			if r, ok := pyListMethod(x, name, args, kwargs); ok {
				return r
			}
			pyAttrError(obj, name)
			return nil
		})
	case *pyTuple:
		if !pyTupleMethods[name] {
			pyAttrError(obj, name)
		}
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			switch name {
			case "count":
				n := 0
				for _, e := range x.items {
					if pyEq(e, args[0]) {
						n++
					}
				}
				return pyInt(int64(n))
			case "index":
				start, end := pySeqIndexRange(args, len(x.items))
				for i := start; i < end; i++ {
					if pyEq(x.items[i], args[0]) {
						return pyInt(int64(i))
					}
				}
				panic(pyExc("ValueError",
					"tuple.index(x): x not in tuple"))
			}
			pyAttrError(obj, name)
			return nil
		})
	case *pyDict:
		if !pyDictMethods[name] {
			pyAttrError(obj, name)
		}
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			if r, ok := pyDictMethod(x, name, args, kwargs); ok {
				return r
			}
			pyAttrError(obj, name)
			return nil
		})
	case *pySet:
		if !pySetMethods[name] {
			pyAttrError(obj, name)
		}
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			if r, ok := pySetMethod(x, name, args, kwargs); ok {
				return r
			}
			pyAttrError(obj, name)
			return nil
		})
	case []byte:
		if !pyBytesMethods[name] {
			pyAttrError(obj, name)
		}
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			if r, ok := pyBytesMethod(x, name, args, kwargs); ok {
				return r
			}
			pyAttrError(obj, name)
			return nil
		})
	case *pyByteArray:
		if !pyBytesMethods[name] && !pyByteArrayMethods[name] {
			pyAttrError(obj, name)
		}
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			if r, ok := pyByteArrayMethod(x, name, args, kwargs); ok {
				return r
			}
			pyAttrError(obj, name)
			return nil
		})
	case *big.Int:
		return pyIntAttr(x, name)
	case bool:
		if x {
			return pyIntAttr(big.NewInt(1), name)
		}
		return pyIntAttr(big.NewInt(0), name)
	case float64:
		return pyFloatAttr(x, name)
	case *pyDecimal:
		return pyDecimalAttr(x, name)
	case *pyDateTime:
		return pyDateTimeAttr(x, name)
	case *pyDelta:
		switch name {
		case "days":
			return pyInt(x.days())
		case "seconds":
			return pyInt(x.secondsPart())
		case "microseconds":
			return pyInt(x.microsPart())
		case "total_seconds":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				f, _ := new(big.Rat).SetFrac(x.micros,
					pyInt(1000000)).Float64()
				return f
			})
		}
		pyAttrError(obj, name)
	case *pyPath:
		return pyPathAttr(x, name)
	case *pyFile:
		return pyFileAttr(x, name)
	case *pyStat:
		return pyStatAttr(x, name)
	case *pyPattern:
		return pyPatternAttr(x, name)
	case *pyMatch:
		return pyMatchAttr(x, name)
	case *pyDictView:
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			items := pyDictViewItems(x)
			switch name {
			case "isdisjoint":
				other := pyToSet(pyIterItems(args[0]))
				for _, e := range items {
					if other.set[pyKeyID(e)] {
						return false
					}
				}
				return true
			}
			pyAttrError(obj, name)
			return nil
		})
	case *pyRange:
		switch name {
		case "start":
			return x.start
		case "stop":
			return x.stop
		case "step":
			return x.step
		case "count":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				if pyContains(x, args[0]) {
					return pyInt(1)
				}
				return pyInt(0)
			})
		case "index":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				if !pyContains(x, args[0]) {
					panic(pyExc("ValueError",
						pyRepr(args[0])+" is not in range"))
				}
				n := pyToBig(args[0])
				q := new(big.Int).Quo(
					new(big.Int).Sub(n, x.start), x.step)
				return q
			})
		}
		pyAttrError(obj, name)
	case *pySlice:
		switch name {
		case "start":
			return x.start
		case "stop":
			return x.stop
		case "step":
			return x.step
		case "indices":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				length := int(pyToInt64(args[0]))
				start, stop, step := pySliceIndices(x, length)
				return &pyTuple{items: []any{pyInt(int64(start)),
					pyInt(int64(stop)), pyInt(int64(step))}}
			})
		}
		pyAttrError(obj, name)
	case *pyType:
		if name == "__name__" {
			return x.name
		}
		// 💡 int.from_bytes等のクラスメソッド
		if r, ok := pyTypeAttr(x.name, name); ok {
			return r
		}
		pyAttrError(obj, name)
	case *pyFunc:
		if v, ok := pyAttrExtra(obj, name); ok {
			return v
		}
		pyAttrError(obj, name)
	case nil:
		pyAttrError(obj, name)
	}
	if v, ok := pyAttrExtra(obj, name); ok {
		return v
	}
	pyAttrError(obj, name)
	return nil
}

func pySetAttr(obj any, name string, value any) {
	switch x := obj.(type) {
	case *pyObj:
		if x.class.frozen && len(x.class.dataclassFields) > 0 {
			panic(pyExc("AttributeError",
				"cannot assign to field '"+name+"'"))
		}
		x.fields[name] = value
		return
	case *pyClass:
		x.classVars[name] = value
		return
	case *pyModule:
		x.attrs[name] = value
		return
	case *pyFile:
		// 💡 sys.stdout = ... の付け替え
		if name == "closed" {
			return
		}
	case *pyLocalContext:
		if name == "prec" {
			pyDecimalPrec = int(pyToInt64(value))
			return
		}
	case *pyNamespace:
		x.set(name, value)
		return
	}
	panic(pyExc("AttributeError",
		"'"+pyTypeName(obj)+"' object has no attribute '"+name+"'"))
}
func pyDelAttr(obj any, name string) {
	if x, ok := obj.(*pyObj); ok {
		if _, ok := x.fields[name]; ok {
			delete(x.fields, name)
			return
		}
	}
	pyAttrError(obj, name)
}
func pyHasAttr(obj any, name string) (result bool) {
	defer func() {
		if recover() != nil {
			result = false
		}
	}()
	pyAttr(obj, name)
	return true
}

// 📌 リストメソッド
func pySeqIndexRange(args []any, length int) (int, int) {
	start, end := 0, length
	if len(args) > 1 {
		start = int(pyToInt64(args[1]))
		if start < 0 {
			start += length
			if start < 0 {
				start = 0
			}
		}
	}
	if len(args) > 2 {
		end = int(pyToInt64(args[2]))
		if end < 0 {
			end += length
		}
		if end > length {
			end = length
		}
	}
	return start, end
}
func pyListMethod(x *pyList, name string, args []any,
	kwargs map[string]any) (any, bool) {
	switch name {
	case "append":
		x.items = append(x.items, args[0])
		return nil, true
	case "extend":
		x.items = append(x.items, pyIterItems(args[0])...)
		return nil, true
	case "insert":
		i := int(pyToInt64(args[0]))
		if i < 0 {
			i += len(x.items)
			if i < 0 {
				i = 0
			}
		}
		if i > len(x.items) {
			i = len(x.items)
		}
		x.items = append(x.items, nil)
		copy(x.items[i+1:], x.items[i:])
		x.items[i] = args[1]
		return nil, true
	case "pop":
		if len(x.items) == 0 {
			panic(pyExc("IndexError", "pop from empty list"))
		}
		i := len(x.items) - 1
		if len(args) > 0 {
			i = pyIndexInt(args[0], len(x.items), "list")
		}
		v := x.items[i]
		x.items = append(x.items[:i], x.items[i+1:]...)
		return v, true
	case "remove":
		for i, e := range x.items {
			if pyEq(e, args[0]) {
				x.items = append(x.items[:i], x.items[i+1:]...)
				return nil, true
			}
		}
		panic(pyExc("ValueError", "list.remove(x): x not in list"))
	case "clear":
		x.items = nil
		return nil, true
	case "copy":
		return &pyList{items: append([]any{}, x.items...)}, true
	case "count":
		n := 0
		for _, e := range x.items {
			if pyEq(e, args[0]) {
				n++
			}
		}
		return pyInt(int64(n)), true
	case "index":
		start, end := pySeqIndexRange(args, len(x.items))
		for i := start; i < end; i++ {
			if pyEq(x.items[i], args[0]) {
				return pyInt(int64(i)), true
			}
		}
		panic(pyExc("ValueError",
			pyRepr(args[0])+" is not in list"))
	case "reverse":
		for i, j := 0, len(x.items)-1; i < j; i, j = i+1, j-1 {
			x.items[i], x.items[j] = x.items[j], x.items[i]
		}
		return nil, true
	case "sort":
		pySortItems(x.items, kwargs)
		return nil, true
	}
	return nil, false
}

// 💡 安定ソート（key・reverse対応、比較はPythonの順序）
func pySortItems(items []any, kwargs map[string]any) {
	var keyFn any
	reverse := false
	if kwargs != nil {
		keyFn = kwargs["key"]
		if v, ok := kwargs["reverse"]; ok {
			reverse = pyTruthy(v)
		}
	}
	type entry struct {
		value any
		key   any
	}
	entries := make([]entry, len(items))
	for i, e := range items {
		k := e
		if keyFn != nil {
			k = pyCall(keyFn, []any{e}, nil)
		}
		entries[i] = entry{e, k}
	}
	// 💡 reverseは比較を反転し、安定性は保つ（Pythonと同じ）
	sort.SliceStable(entries, func(i, j int) bool {
		c := pyCompare(entries[i].key, entries[j].key)
		if reverse {
			return c > 0
		}
		return c < 0
	})
	for i, e := range entries {
		items[i] = e.value
	}
}

// 📌 辞書メソッド
func pyDictMethod(x *pyDict, name string, args []any,
	kwargs map[string]any) (any, bool) {
	switch name {
	case "get":
		if v, ok := x.vals[pyKeyID(args[0])]; ok {
			return v, true
		}
		if len(args) > 1 {
			return args[1], true
		}
		return nil, true
	case "keys":
		return &pyDictView{dict: x, kind: "keys"}, true
	case "values":
		return &pyDictView{dict: x, kind: "values"}, true
	case "items":
		return &pyDictView{dict: x, kind: "items"}, true
	case "pop":
		id := pyKeyID(args[0])
		if v, ok := x.vals[id]; ok {
			pyDelItem(x, args[0])
			return v, true
		}
		if len(args) > 1 {
			return args[1], true
		}
		e := pyExc("KeyError", "")
		e.fields["args"] = &pyTuple{items: []any{args[0]}}
		e.fields["__str__"] = pyRepr(args[0])
		panic(e)
	case "popitem":
		if len(x.keys) == 0 {
			panic(pyExc("KeyError",
				"'popitem(): dictionary is empty'"))
		}
		k := x.keys[len(x.keys)-1]
		v := x.vals[pyKeyID(k)]
		pyDelItem(x, k)
		return &pyTuple{items: []any{k, v}}, true
	case "setdefault":
		id := pyKeyID(args[0])
		if v, ok := x.vals[id]; ok {
			return v, true
		}
		var def any
		if len(args) > 1 {
			def = args[1]
		}
		pyDictSet(x, args[0], def)
		return def, true
	case "update":
		if len(args) > 0 && args[0] != nil {
			switch src := args[0].(type) {
			case *pyDict:
				for _, k := range src.keys {
					pyDictSet(x, k, src.vals[pyKeyID(k)])
				}
			default:
				for _, pair := range pyIterItems(args[0]) {
					kv := pyUnpack(pair, 2)
					pyDictSet(x, kv[0], kv[1])
				}
			}
		}
		for k, v := range kwargs {
			pyDictSet(x, k, v)
		}
		return nil, true
	case "clear":
		x.keys = nil
		x.vals = map[string]any{}
		x.version++
		return nil, true
	case "copy":
		out := pyNewDict()
		for _, k := range x.keys {
			pyDictSet(out, k, x.vals[pyKeyID(k)])
		}
		return out, true
	case "fromkeys":
		out := pyNewDict()
		var def any
		if len(args) > 1 {
			def = args[1]
		}
		for _, k := range pyIterItems(args[0]) {
			pyDictSet(out, k, def)
		}
		return out, true
	}
	return nil, false
}

// 📌 集合メソッド
func pySetMethod(x *pySet, name string, args []any,
	kwargs map[string]any) (any, bool) {
	otherSet := func(v any) *pySet {
		if s, ok := v.(*pySet); ok {
			return s
		}
		return pyToSet(pyIterItems(v))
	}
	switch name {
	case "add":
		if x.frozen {
			pyAttrError(x, name)
		}
		if !x.set[pyKeyID(args[0])] {
			x.set[pyKeyID(args[0])] = true
			x.items = append(x.items, args[0])
		}
		return nil, true
	case "discard":
		id := pyKeyID(args[0])
		if x.set[id] {
			delete(x.set, id)
			for i, e := range x.items {
				if pyKeyID(e) == id {
					x.items = append(x.items[:i], x.items[i+1:]...)
					break
				}
			}
		}
		return nil, true
	case "remove":
		id := pyKeyID(args[0])
		if !x.set[id] {
			e := pyExc("KeyError", "")
			e.fields["args"] = &pyTuple{items: []any{args[0]}}
			e.fields["__str__"] = pyRepr(args[0])
			panic(e)
		}
		return pySetMethod(x, "discard", args, kwargs)
	case "pop":
		if len(x.items) == 0 {
			panic(pyExc("KeyError", "'pop from an empty set'"))
		}
		v := x.items[0]
		pySetMethod(x, "discard", []any{v}, nil)
		return v, true
	case "clear":
		x.items = nil
		x.set = map[string]bool{}
		return nil, true
	case "copy":
		out := &pySet{set: map[string]bool{}, frozen: x.frozen}
		for _, e := range x.items {
			out.items = append(out.items, e)
			out.set[pyKeyID(e)] = true
		}
		return out, true
	case "union":
		out := &pySet{set: map[string]bool{}, frozen: x.frozen}
		for _, src := range append([]any{x}, args...) {
			for _, e := range pyIterItems(src) {
				if !out.set[pyKeyID(e)] {
					out.set[pyKeyID(e)] = true
					out.items = append(out.items, e)
				}
			}
		}
		return out, true
	case "intersection":
		out := &pySet{set: map[string]bool{}, frozen: x.frozen}
		others := make([]*pySet, len(args))
		for i, a := range args {
			others[i] = otherSet(a)
		}
		for _, e := range x.items {
			all := true
			for _, o := range others {
				if !o.set[pyKeyID(e)] {
					all = false
				}
			}
			if all {
				out.items = append(out.items, e)
				out.set[pyKeyID(e)] = true
			}
		}
		return out, true
	case "difference":
		out := &pySet{set: map[string]bool{}, frozen: x.frozen}
		others := make([]*pySet, len(args))
		for i, a := range args {
			others[i] = otherSet(a)
		}
		for _, e := range x.items {
			anyIn := false
			for _, o := range others {
				if o.set[pyKeyID(e)] {
					anyIn = true
				}
			}
			if !anyIn {
				out.items = append(out.items, e)
				out.set[pyKeyID(e)] = true
			}
		}
		return out, true
	case "symmetric_difference":
		other := otherSet(args[0])
		out := &pySet{set: map[string]bool{}, frozen: x.frozen}
		for _, e := range x.items {
			if !other.set[pyKeyID(e)] {
				out.items = append(out.items, e)
				out.set[pyKeyID(e)] = true
			}
		}
		for _, e := range other.items {
			if !x.set[pyKeyID(e)] {
				out.items = append(out.items, e)
				out.set[pyKeyID(e)] = true
			}
		}
		return out, true
	case "issubset":
		other := otherSet(args[0])
		for _, e := range x.items {
			if !other.set[pyKeyID(e)] {
				return false, true
			}
		}
		return true, true
	case "issuperset":
		other := otherSet(args[0])
		for _, e := range other.items {
			if !x.set[pyKeyID(e)] {
				return false, true
			}
		}
		return true, true
	case "isdisjoint":
		other := otherSet(args[0])
		for _, e := range x.items {
			if other.set[pyKeyID(e)] {
				return false, true
			}
		}
		return true, true
	case "update":
		for _, a := range args {
			for _, e := range pyIterItems(a) {
				pySetMethod(x, "add", []any{e}, nil)
			}
		}
		return nil, true
	case "intersection_update", "difference_update",
		"symmetric_difference_update":
		var result any
		switch name {
		case "intersection_update":
			result, _ = pySetMethod(x, "intersection", args, nil)
		case "difference_update":
			result, _ = pySetMethod(x, "difference", args, nil)
		default:
			result, _ = pySetMethod(x, "symmetric_difference", args, nil)
		}
		r := result.(*pySet)
		x.items = r.items
		x.set = r.set
		return nil, true
	}
	return nil, false
}

// 📌 bytesメソッド
func pyBytesMethod(x []byte, name string, args []any,
	kwargs map[string]any) (any, bool) {
	switch name {
	case "decode":
		enc := "utf-8"
		if len(args) > 0 {
			enc = pyArgStr(args, 0, name)
		}
		errors := "strict"
		if len(args) > 1 {
			errors = pyArgStr(args, 1, name)
		}
		return pyDecodeBytes(x, enc, errors), true
	case "hex":
		sep := ""
		if len(args) > 0 {
			sep = pyArgStr(args, 0, name)
		}
		parts := make([]string, len(x))
		for i, c := range x {
			parts[i] = fmt.Sprintf("%02x", c)
		}
		return strings.Join(parts, sep), true
	case "fromhex":
		return pyBytesFromHex(pyArgStr(args, 0, name)), true
	case "split":
		var sep []byte
		maxsplit := -1
		if len(args) > 0 && args[0] != nil {
			sep = pyToBytes(args[0])
		}
		if len(args) > 1 {
			maxsplit = pyArgInt(args, 1, name)
		}
		if sep == nil {
			fields := strings.Fields(string(x))
			items := make([]any, len(fields))
			for i, f := range fields {
				items[i] = []byte(f)
			}
			return &pyList{items: items}, true
		}
		var parts [][]byte
		if maxsplit < 0 {
			parts = splitBytes(x, sep)
		} else {
			parts = splitBytesN(x, sep, maxsplit+1)
		}
		items := make([]any, len(parts))
		for i, p := range parts {
			items[i] = p
		}
		return &pyList{items: items}, true
	case "join":
		items := pyIterItems(args[0])
		var out []byte
		for i, e := range items {
			if i > 0 {
				out = append(out, x...)
			}
			out = append(out, pyToBytes(e)...)
		}
		return out, true
	case "strip", "lstrip", "rstrip":
		var chars map[byte]bool
		if len(args) > 0 && args[0] != nil {
			chars = map[byte]bool{}
			for _, c := range pyToBytes(args[0]) {
				chars[c] = true
			}
		}
		match := func(c byte) bool {
			if chars != nil {
				return chars[c]
			}
			return c == ' ' || c == '\t' || c == '\n' || c == '\r' ||
				c == '\v' || c == '\f'
		}
		lo, hi := 0, len(x)
		if name != "rstrip" {
			for lo < hi && match(x[lo]) {
				lo++
			}
		}
		if name != "lstrip" {
			for hi > lo && match(x[hi-1]) {
				hi--
			}
		}
		return x[lo:hi], true
	case "startswith":
		return strings.HasPrefix(string(x), string(pyToBytes(args[0]))), true
	case "endswith":
		return strings.HasSuffix(string(x), string(pyToBytes(args[0]))), true
	case "find", "index", "count":
		sub := pyToBytes(args[0])
		idx := strings.Index(string(x), string(sub))
		if name == "count" {
			if len(sub) == 0 {
				return pyInt(int64(len(x) + 1)), true
			}
			return pyInt(int64(strings.Count(string(x), string(sub)))), true
		}
		if idx < 0 && name == "index" {
			panic(pyExc("ValueError", "subsection not found"))
		}
		return pyInt(int64(idx)), true
	case "replace":
		old := pyToBytes(args[0])
		newB := pyToBytes(args[1])
		count := -1
		if len(args) > 2 {
			count = pyArgInt(args, 2, name)
		}
		if count < 0 {
			return []byte(strings.ReplaceAll(string(x), string(old),
				string(newB))), true
		}
		return []byte(strings.Replace(string(x), string(old),
			string(newB), count)), true
	case "upper":
		return []byte(strings.ToUpper(string(x))), true
	case "lower":
		return []byte(strings.ToLower(string(x))), true
	case "title":
		return []byte(pyStrTitle(string(x))), true
	case "capitalize":
		if len(x) == 0 {
			return x, true
		}
		return []byte(strings.ToUpper(string(x[:1])) +
			strings.ToLower(string(x[1:]))), true
	case "zfill":
		width := pyArgInt(args, 0, name)
		s := string(x)
		if width <= len(s) {
			return x, true
		}
		if len(s) > 0 && (s[0] == '+' || s[0] == '-') {
			return []byte(s[:1] + strings.Repeat("0", width-len(s)) +
				s[1:]), true
		}
		return []byte(strings.Repeat("0", width-len(s)) + s), true
	case "center", "ljust", "rjust":
		width := pyArgInt(args, 0, name)
		fill := byte(' ')
		if len(args) > 1 {
			fb := pyToBytes(args[1])
			if len(fb) != 1 {
				panic(pyExc("TypeError",
					"The fill character must be exactly one character long"))
			}
			fill = fb[0]
		}
		if width <= len(x) {
			return x, true
		}
		pad := width - len(x)
		switch name {
		case "ljust":
			return append(append([]byte{}, x...),
				[]byte(strings.Repeat(string(fill), pad))...), true
		case "rjust":
			return append([]byte(strings.Repeat(string(fill), pad)),
				x...), true
		default:
			left := pad/2 + (pad & width & 1)
			out := []byte(strings.Repeat(string(fill), left))
			out = append(out, x...)
			out = append(out,
				[]byte(strings.Repeat(string(fill), pad-left))...)
			return out, true
		}
	case "removeprefix":
		return []byte(strings.TrimPrefix(string(x),
			string(pyToBytes(args[0])))), true
	case "removesuffix":
		return []byte(strings.TrimSuffix(string(x),
			string(pyToBytes(args[0])))), true
	case "partition", "rpartition":
		sep := pyToBytes(args[0])
		var idx int
		if name == "partition" {
			idx = strings.Index(string(x), string(sep))
			if idx < 0 {
				return &pyTuple{items: []any{x, []byte{}, []byte{}}}, true
			}
		} else {
			idx = strings.LastIndex(string(x), string(sep))
			if idx < 0 {
				return &pyTuple{items: []any{[]byte{}, []byte{}, x}}, true
			}
		}
		return &pyTuple{items: []any{x[:idx], sep,
			x[idx+len(sep):]}}, true
	case "splitlines":
		keep := len(args) > 0 && pyTruthy(args[0])
		parts := pySplitLines(string(x), keep)
		items := make([]any, len(parts))
		for i, p := range parts {
			items[i] = []byte(p)
		}
		return &pyList{items: items}, true
	case "isalpha", "isdigit", "isalnum", "isspace", "islower",
		"isupper", "istitle", "isascii":
		return pyStrPredicate(string(x), name), true
	}
	return nil, false
}
func splitBytes(x, sep []byte) [][]byte {
	if len(sep) == 0 {
		panic(pyExc("ValueError", "empty separator"))
	}
	parts := strings.Split(string(x), string(sep))
	out := make([][]byte, len(parts))
	for i, p := range parts {
		out[i] = []byte(p)
	}
	return out
}
func splitBytesN(x, sep []byte, n int) [][]byte {
	parts := strings.SplitN(string(x), string(sep), n)
	out := make([][]byte, len(parts))
	for i, p := range parts {
		out[i] = []byte(p)
	}
	return out
}
func pyBytesFromHex(s string) []byte {
	s = strings.ReplaceAll(s, " ", "")
	if len(s)%2 != 0 {
		panic(pyExc("ValueError",
			"non-hexadecimal number found in fromhex() arg"))
	}
	out := make([]byte, len(s)/2)
	for i := 0; i < len(out); i++ {
		v, err := fmt.Sscanf(s[i*2:i*2+2], "%02x", &out[i])
		if err != nil || v != 1 {
			panic(pyExc("ValueError",
				"non-hexadecimal number found in fromhex() arg"))
		}
	}
	return out
}
func pyByteArrayMethod(x *pyByteArray, name string, args []any,
	kwargs map[string]any) (any, bool) {
	switch name {
	case "append":
		n := pyToInt64(args[0])
		if n < 0 || n > 255 {
			panic(pyExc("ValueError", "byte must be in range(0, 256)"))
		}
		x.data = append(x.data, byte(n))
		return nil, true
	case "extend":
		x.data = append(x.data, pyToBytes(args[0])...)
		return nil, true
	case "insert":
		i := int(pyToInt64(args[0]))
		n := pyToInt64(args[1])
		if i < 0 {
			i += len(x.data)
			if i < 0 {
				i = 0
			}
		}
		if i > len(x.data) {
			i = len(x.data)
		}
		x.data = append(x.data, 0)
		copy(x.data[i+1:], x.data[i:])
		x.data[i] = byte(n)
		return nil, true
	case "pop":
		if len(x.data) == 0 {
			panic(pyExc("IndexError", "pop from empty bytearray"))
		}
		i := len(x.data) - 1
		if len(args) > 0 {
			i = pyIndexInt(args[0], len(x.data), "bytearray")
		}
		v := x.data[i]
		x.data = append(x.data[:i], x.data[i+1:]...)
		return pyInt(int64(v)), true
	case "clear":
		x.data = nil
		return nil, true
	case "copy":
		return &pyByteArray{data: append([]byte{}, x.data...)}, true
	case "remove":
		n := byte(pyToInt64(args[0]))
		for i, c := range x.data {
			if c == n {
				x.data = append(x.data[:i], x.data[i+1:]...)
				return nil, true
			}
		}
		panic(pyExc("ValueError", "value not found in bytearray"))
	case "reverse":
		for i, j := 0, len(x.data)-1; i < j; i, j = i+1, j-1 {
			x.data[i], x.data[j] = x.data[j], x.data[i]
		}
		return nil, true
	}
	if r, ok := pyBytesMethod(x.data, name, args, kwargs); ok {
		if data, ok := r.([]byte); ok {
			// 💡 変換系はbytearrayを返す
			switch name {
			case "strip", "lstrip", "rstrip", "replace", "upper",
				"lower", "title", "capitalize", "zfill", "center",
				"ljust", "rjust", "removeprefix", "removesuffix":
				return &pyByteArray{data: data}, true
			}
		}
		return r, true
	}
	return nil, false
}

// 📌 int / float属性
func pyIntAttr(x *big.Int, name string) any {
	switch name {
	case "bit_length":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyInt(int64(x.BitLen()))
		})
	case "bit_count":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			// 💡 Pythonのbit_countは絶対値の1の数
			n := new(big.Int).Abs(x)
			count := 0
			for _, word := range n.Bits() {
				for word != 0 {
					count += int(word & 1)
					word >>= 1
				}
			}
			return pyInt(int64(count))
		})
	case "to_bytes":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			length := 1
			byteorder := "big"
			signed := false
			if len(args) > 0 {
				length = int(pyToInt64(args[0]))
			}
			if len(args) > 1 {
				byteorder = pyArgStr(args, 1, name)
			}
			if v, ok := kwargs["length"]; ok {
				length = int(pyToInt64(v))
			}
			if v, ok := kwargs["byteorder"]; ok {
				byteorder = v.(string)
			}
			if v, ok := kwargs["signed"]; ok {
				signed = pyTruthy(v)
			}
			return pyIntToBytes(x, length, byteorder, signed)
		})
	case "from_bytes":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			byteorder := "big"
			signed := false
			if len(args) > 1 {
				byteorder = pyArgStr(args, 1, name)
			}
			if v, ok := kwargs["byteorder"]; ok {
				byteorder = v.(string)
			}
			if v, ok := kwargs["signed"]; ok {
				signed = pyTruthy(v)
			}
			return pyIntFromBytes(pyToBytes(args[0]), byteorder, signed)
		})
	case "as_integer_ratio":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return &pyTuple{items: []any{new(big.Int).Set(x),
				big.NewInt(1)}}
		})
	case "is_integer":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return true
		})
	case "real":
		return new(big.Int).Set(x)
	case "imag":
		return pyInt(0)
	case "numerator":
		return new(big.Int).Set(x)
	case "denominator":
		return pyInt(1)
	}
	pyAttrError(x, name)
	return nil
}
func pyIntToBytes(x *big.Int, length int, byteorder string,
	signed bool) []byte {
	if length < 0 {
		panic(pyExc("ValueError", "length argument must be non-negative"))
	}
	v := new(big.Int).Set(x)
	if v.Sign() < 0 {
		if !signed {
			panic(pyExc("OverflowError",
				"can't convert negative int to unsigned"))
		}
		// 💡 2の補数
		mod := new(big.Int).Lsh(big.NewInt(1), uint(length*8))
		v.Add(v, mod)
		if v.Sign() < 0 {
			panic(pyExc("OverflowError", "int too large to convert"))
		}
	}
	bytes := v.Bytes()
	if len(bytes) > length {
		panic(pyExc("OverflowError", "int too large to convert"))
	}
	out := make([]byte, length)
	copy(out[length-len(bytes):], bytes)
	if byteorder == "little" {
		for i, j := 0, len(out)-1; i < j; i, j = i+1, j-1 {
			out[i], out[j] = out[j], out[i]
		}
	} else if byteorder != "big" {
		panic(pyExc("ValueError",
			"byteorder must be either 'little' or 'big'"))
	}
	return out
}
func pyIntFromBytes(data []byte, byteorder string, signed bool) *big.Int {
	bytes := append([]byte{}, data...)
	if byteorder == "little" {
		for i, j := 0, len(bytes)-1; i < j; i, j = i+1, j-1 {
			bytes[i], bytes[j] = bytes[j], bytes[i]
		}
	} else if byteorder != "big" {
		panic(pyExc("ValueError",
			"byteorder must be either 'little' or 'big'"))
	}
	v := new(big.Int).SetBytes(bytes)
	if signed && len(bytes) > 0 && bytes[0]&0x80 != 0 {
		mod := new(big.Int).Lsh(big.NewInt(1), uint(len(bytes)*8))
		v.Sub(v, mod)
	}
	return v
}
func pyFloatAttr(x float64, name string) any {
	switch name {
	case "is_integer":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return !math.IsInf(x, 0) && !math.IsNaN(x) &&
				x == math.Trunc(x)
		})
	case "as_integer_ratio":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			if math.IsInf(x, 0) {
				panic(pyExc("OverflowError",
					"cannot convert Infinity to integer ratio"))
			}
			if math.IsNaN(x) {
				panic(pyExc("ValueError",
					"cannot convert NaN to integer ratio"))
			}
			r := new(big.Rat).SetFloat64(x)
			return &pyTuple{items: []any{r.Num(), r.Denom()}}
		})
	case "hex":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyFloatHex(x)
		})
	case "fromhex":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyFloatFromHex(pyArgStr(args, 0, name))
		})
	case "real":
		return x
	case "imag":
		return 0.0
	}
	pyAttrError(x, name)
	return nil
}
func pyFloatHex(f float64) string {
	if math.IsNaN(f) {
		return "nan"
	}
	if math.IsInf(f, 1) {
		return "inf"
	}
	if math.IsInf(f, -1) {
		return "-inf"
	}
	sign := ""
	if math.Signbit(f) {
		sign = "-"
		f = -f
	}
	if f == 0 {
		return sign + "0x0.0p+0"
	}
	frac, exp := math.Frexp(f)
	// 💡 fracは[0.5,1)なので2倍して[1,2)にする
	mant := frac * 2
	exp--
	// 💡 仮数を16進13桁で書く
	bits := math.Float64bits(mant)
	mantissa := bits & ((1 << 52) - 1)
	hexPart := fmt.Sprintf("%013x", mantissa)
	hexPart = strings.TrimRight(hexPart, "0")
	if hexPart == "" {
		hexPart = "0"
	}
	expSign := "+"
	if exp < 0 {
		expSign = "-"
	}
	return fmt.Sprintf("%s0x1.%sp%s%d", sign, hexPart, expSign,
		absInt(exp))
}
func pyFloatFromHex(s string) float64 {
	orig := s
	s = strings.TrimSpace(s)
	neg := false
	if strings.HasPrefix(s, "+") {
		s = s[1:]
	} else if strings.HasPrefix(s, "-") {
		neg = true
		s = s[1:]
	}
	lower := strings.ToLower(s)
	if lower == "inf" || lower == "infinity" {
		if neg {
			return math.Inf(-1)
		}
		return math.Inf(1)
	}
	if lower == "nan" {
		return math.NaN()
	}
	s = strings.TrimPrefix(lower, "0x")
	mantPart, expPart, hasExp := strings.Cut(s, "p")
	exp := 0
	if hasExp {
		fmt.Sscanf(expPart, "%d", &exp)
	}
	intPart, fracPart, _ := strings.Cut(mantPart, ".")
	value := 0.0
	for _, c := range intPart {
		value = value*16 + float64(pyHexDigit(byte(c)))
	}
	scale := 1.0 / 16
	for _, c := range fracPart {
		value += float64(pyHexDigit(byte(c))) * scale
		scale /= 16
	}
	result := value * math.Pow(2, float64(exp))
	if neg {
		result = -result
	}
	_ = orig
	return result
}
func pyHexDigit(c byte) int {
	switch {
	case c >= '0' && c <= '9':
		return int(c - '0')
	case c >= 'a' && c <= 'f':
		return int(c-'a') + 10
	case c >= 'A' && c <= 'F':
		return int(c-'A') + 10
	}
	panic(pyExc("ValueError", "invalid hexadecimal digit"))
}

// 📌 Decimal属性
func pyDecimalAttr(x *pyDecimal, name string) any {
	switch name {
	case "quantize":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			target, ok := args[0].(*pyDecimal)
			if !ok {
				panic(pyExc("TypeError", "quantize argument must be Decimal"))
			}
			rounding := "ROUND_HALF_EVEN"
			if v, ok := kwargs["rounding"]; ok {
				rounding = pyStr(v)
			}
			return x.quantize(target, rounding)
		})
	case "scaleb":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.scaleb(int(pyToInt64(args[0])))
		})
	case "adjusted":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyInt(int64(x.adjusted()))
		})
	case "as_tuple":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			digits := x.digits()
			items := make([]any, len(digits))
			for i, c := range digits {
				items[i] = pyInt(int64(c - '0'))
			}
			sign := 0
			if x.neg {
				sign = 1
			}
			return &pyNamedTuple{typeName: "DecimalTuple",
				names: []string{"sign", "digits", "exponent"},
				items: []any{pyInt(int64(sign)),
					&pyTuple{items: items},
					pyInt(int64(x.exp))}}
		})
	case "as_integer_ratio":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			r := x.toRat()
			return &pyTuple{items: []any{r.Num(), r.Denom()}}
		})
	case "normalize":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			coeff := new(big.Int).Set(x.coeff)
			exp := x.exp
			for coeff.Sign() != 0 &&
				new(big.Int).Mod(coeff, big.NewInt(10)).Sign() == 0 {
				coeff.Quo(coeff, big.NewInt(10))
				exp++
			}
			return &pyDecimal{neg: x.neg, coeff: coeff, exp: exp}
		})
	case "is_finite":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return !x.inf && !x.nan
		})
	case "is_infinite":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.inf
		})
	case "is_nan":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.nan
		})
	case "is_zero":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.coeff.Sign() == 0
		})
	case "copy_abs":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return &pyDecimal{coeff: new(big.Int).Set(x.coeff),
				exp: x.exp, inf: x.inf, nan: x.nan}
		})
	case "copy_negate":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.negated()
		})
	}
	pyAttrError(x, name)
	return nil
}

// 📌 日時属性
func pyDateTimeAttr(x *pyDateTime, name string) any {
	switch name {
	case "year":
		return pyInt(int64(x.year))
	case "month":
		return pyInt(int64(x.month))
	case "day":
		return pyInt(int64(x.day))
	case "hour":
		return pyInt(int64(x.hour))
	case "minute":
		return pyInt(int64(x.minute))
	case "second":
		return pyInt(int64(x.second))
	case "microsecond":
		return pyInt(int64(x.microsecond))
	case "tzinfo":
		if x.tzOffsetMinutes == nil {
			return nil
		}
		return &pyTimezone{offsetMinutes: *x.tzOffsetMinutes}
	case "weekday":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyInt(int64(x.weekday()))
		})
	case "isoweekday":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyInt(int64(x.weekday() + 1))
		})
	case "isocalendar":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			y, w, wd := x.isocalendar()
			return &pyTuple{items: []any{pyInt(int64(y)),
				pyInt(int64(w)), pyInt(int64(wd))}}
		})
	case "isoformat":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.isoformat()
		})
	case "strftime":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.strftime(pyArgStr(args, 0, name))
		})
	case "date":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return &pyDateTime{year: x.year, month: x.month,
				day: x.day, dateOnly: true}
		})
	case "time":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return &pyDateTime{hour: x.hour, minute: x.minute,
				second: x.second, microsecond: x.microsecond,
				timeOnly: true, tzOffsetMinutes: x.tzOffsetMinutes}
		})
	case "replace":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			out := *x
			for k, v := range kwargs {
				switch k {
				case "year":
					out.year = int(pyToInt64(v))
				case "month":
					out.month = int(pyToInt64(v))
				case "day":
					out.day = int(pyToInt64(v))
				case "hour":
					out.hour = int(pyToInt64(v))
				case "minute":
					out.minute = int(pyToInt64(v))
				case "second":
					out.second = int(pyToInt64(v))
				case "microsecond":
					out.microsecond = int(pyToInt64(v))
				case "tzinfo":
					if v == nil {
						out.tzOffsetMinutes = nil
					} else if tz, ok := v.(*pyTimezone); ok {
						off := tz.offsetMinutes
						out.tzOffsetMinutes = &off
					}
				}
			}
			if !out.timeOnly {
				pyMakeDate(out.year, out.month, out.day)
			}
			if !out.dateOnly {
				if out.hour < 0 || out.hour > 23 ||
					out.minute < 0 || out.minute > 59 ||
					out.second < 0 || out.second > 59 ||
					out.microsecond < 0 || out.microsecond > 999999 {
					panic(pyExc("ValueError", "time value out of range"))
				}
			}
			return &out
		})
	case "timetuple":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			yday := int(pyDaysFromCivil(x.year, x.month, x.day) -
				pyDaysFromCivil(x.year, 1, 1) + 1)
			return &pyTimeTuple{items: []any{
				pyInt(int64(x.year)), pyInt(int64(x.month)),
				pyInt(int64(x.day)), pyInt(int64(x.hour)),
				pyInt(int64(x.minute)), pyInt(int64(x.second)),
				pyInt(int64(x.weekday())), pyInt(int64(yday)),
				pyInt(-1)}}
		})
	case "timestamp":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			t := time.Date(x.year, time.Month(x.month), x.day,
				x.hour, x.minute, x.second, x.microsecond*1000,
				time.Local)
			if x.tzOffsetMinutes != nil {
				loc := time.FixedZone("",
					*x.tzOffsetMinutes*60)
				t = time.Date(x.year, time.Month(x.month), x.day,
					x.hour, x.minute, x.second, x.microsecond*1000,
					loc)
			}
			return float64(t.Unix()) +
				float64(x.microsecond)/1000000
		})
	case "astimezone":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			// 💡 ローカル時刻へ変換する
			var t time.Time
			if x.tzOffsetMinutes != nil {
				loc := time.FixedZone("", *x.tzOffsetMinutes*60)
				t = time.Date(x.year, time.Month(x.month), x.day,
					x.hour, x.minute, x.second, x.microsecond*1000,
					loc)
			} else {
				t = time.Date(x.year, time.Month(x.month), x.day,
					x.hour, x.minute, x.second, x.microsecond*1000,
					time.Local)
			}
			local := t.Local()
			_, offset := local.Zone()
			offMin := offset / 60
			return &pyDateTime{year: local.Year(),
				month: int(local.Month()), day: local.Day(),
				hour: local.Hour(), minute: local.Minute(),
				second:          local.Second(),
				microsecond:     local.Nanosecond() / 1000,
				tzOffsetMinutes: &offMin}
		})
	case "toordinal":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyInt(x.ordinal())
		})
	case "ctime":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x.strftime("%a %b %e %H:%M:%S %Y")
		})
	}
	pyAttrError(x, name)
	return nil
}

type pyTimezone struct{ offsetMinutes int }
type pyTimeTuple struct{ items []any }

// 📌 Path属性
func pyPathAttr(x *pyPath, name string) any {
	switch name {
	case "name":
		return x.name()
	case "suffix":
		return x.suffix()
	case "suffixes":
		return pyStrList(x.suffixes())
	case "stem":
		return x.stem()
	case "parent":
		return x.parent()
	case "parents":
		var out []any
		cur := x.parent()
		for {
			out = append(out, cur)
			next := cur.parent()
			if next.s == cur.s {
				break
			}
			cur = next
		}
		return &pyTuple{items: out}
	case "parts":
		return &pyTuple{items: pyStrList(x.parts()).items}
	case "anchor":
		return x.anchor()
	case "drive":
		return x.drive()
	case "root":
		return x.root()
	}
	return pyBoundMethod(name, func(args []any,
		kwargs map[string]any) any {
		switch name {
		case "is_absolute":
			return x.isAbsolute()
		case "with_name":
			return x.withName(pyArgStr(args, 0, name))
		case "with_suffix":
			return x.withSuffix(pyArgStr(args, 0, name))
		case "with_stem":
			return x.withStem(pyArgStr(args, 0, name))
		case "joinpath":
			out := x
			for _, a := range args {
				switch v := a.(type) {
				case string:
					out = pyPathJoin(out, v)
				case *pyPath:
					out = pyPathJoin(out, v.s)
				}
			}
			return out
		case "relative_to":
			other := pyToPath(args[0])
			return x.relativeTo(other)
		case "is_relative_to":
			other := pyToPath(args[0])
			parts, otherParts := x.parts(), other.parts()
			if len(parts) < len(otherParts) {
				return false
			}
			for i, p := range otherParts {
				if parts[i] != p {
					return false
				}
			}
			return true
		case "resolve":
			return x.resolve()
		case "absolute":
			if x.isAbsolute() {
				return x
			}
			cwd, _ := os.Getwd()
			return pyPathJoin(&pyPath{s: cwd}, x.s)
		case "exists":
			_, err := os.Stat(x.s)
			return err == nil
		case "is_dir":
			info, err := os.Stat(x.s)
			return err == nil && info.IsDir()
		case "is_file":
			info, err := os.Stat(x.s)
			return err == nil && info.Mode().IsRegular()
		case "is_symlink":
			info, err := os.Lstat(x.s)
			return err == nil && info.Mode()&os.ModeSymlink != 0
		case "stat":
			return pyStatOf(x.s, true)
		case "lstat":
			return pyStatOf(x.s, false)
		case "iterdir":
			entries, err := os.ReadDir(x.s)
			if err != nil {
				panic(pyOSError(err, x.s))
			}
			items := make([]any, len(entries))
			for i, e := range entries {
				items[i] = pyPathJoin(x, e.Name())
			}
			return &pyList{items: items}
		case "mkdir":
			parents := false
			existOk := false
			if v, ok := kwargs["parents"]; ok {
				parents = pyTruthy(v)
			}
			if v, ok := kwargs["exist_ok"]; ok {
				existOk = pyTruthy(v)
			}
			var err error
			if parents {
				err = os.MkdirAll(x.s, 0o777)
			} else {
				err = os.Mkdir(x.s, 0o777)
			}
			if err != nil {
				if existOk && os.IsExist(err) {
					return nil
				}
				panic(pyOSError(err, x.s))
			}
			return nil
		case "rmdir":
			if err := os.Remove(x.s); err != nil {
				panic(pyOSError(err, x.s))
			}
			return nil
		case "unlink":
			missingOk := false
			if v, ok := kwargs["missing_ok"]; ok {
				missingOk = pyTruthy(v)
			}
			if err := os.Remove(x.s); err != nil {
				if missingOk && os.IsNotExist(err) {
					return nil
				}
				panic(pyOSError(err, x.s))
			}
			return nil
		case "touch":
			existOk := true
			if v, ok := kwargs["exist_ok"]; ok {
				existOk = pyTruthy(v)
			}
			f, err := os.OpenFile(x.s,
				os.O_CREATE|os.O_WRONLY, 0o666)
			if err != nil {
				panic(pyOSError(err, x.s))
			}
			f.Close()
			if !existOk {
				// 💡 既存判定は簡略化（作成直後のため）
			}
			now := time.Now()
			os.Chtimes(x.s, now, now)
			return nil
		case "read_text":
			encoding := "utf-8"
			errors := "strict"
			if v, ok := kwargs["encoding"]; ok && v != nil {
				encoding = v.(string)
			}
			if v, ok := kwargs["errors"]; ok && v != nil {
				errors = v.(string)
			}
			data, err := os.ReadFile(x.s)
			if err != nil {
				panic(pyOSError(err, x.s))
			}
			text := pyDecodeBytes(data, encoding, errors)
			text = strings.ReplaceAll(text, "\r\n", "\n")
			text = strings.ReplaceAll(text, "\r", "\n")
			return text
		case "read_bytes":
			data, err := os.ReadFile(x.s)
			if err != nil {
				panic(pyOSError(err, x.s))
			}
			return data
		case "write_text":
			encoding := "utf-8"
			errors := "strict"
			if v, ok := kwargs["encoding"]; ok && v != nil {
				encoding = v.(string)
			}
			if v, ok := kwargs["errors"]; ok && v != nil {
				errors = v.(string)
			}
			data := pyEncodeStr(pyArgStr(args, 0, name),
				encoding, errors)
			if err := os.WriteFile(x.s, data, 0o666); err != nil {
				panic(pyOSError(err, x.s))
			}
			return pyInt(int64(len([]rune(args[0].(string)))))
		case "write_bytes":
			data := pyToBytes(args[0])
			if err := os.WriteFile(x.s, data, 0o666); err != nil {
				panic(pyOSError(err, x.s))
			}
			return pyInt(int64(len(data)))
		case "open":
			mode := "r"
			encoding := ""
			errors := ""
			var newline *string
			if len(args) > 0 {
				mode = pyArgStr(args, 0, name)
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
			return pyOpenFile(x.s, mode, encoding, errors, newline)
		case "rename", "replace":
			target := pyToPath(args[0])
			if err := os.Rename(x.s, target.s); err != nil {
				panic(pyOSError(err, x.s))
			}
			return target
		case "samefile":
			other := pyToPath(args[0])
			a := pyStatOf(x.s, true)
			b := pyStatOf(other.s, true)
			return a.dev == b.dev && a.ino == b.ino
		case "expanduser":
			if strings.HasPrefix(x.s, "~") {
				home, _ := os.UserHomeDir()
				rest := x.s[1:]
				if rest == "" || strings.HasPrefix(rest, pyPathSep()) {
					return pyNewPath(home + rest)
				}
			}
			return x
		case "glob", "rglob":
			pattern := pyArgStr(args, 0, name)
			if name == "rglob" {
				pattern = "**/" + pattern
			}
			return pyPathGlob(x, pattern)
		case "home":
			home, _ := os.UserHomeDir()
			return &pyPath{s: home}
		case "cwd":
			cwd, _ := os.Getwd()
			return &pyPath{s: cwd}
		}
		pyAttrError(x, name)
		return nil
	})
}
func pyToPath(v any) *pyPath {
	switch x := v.(type) {
	case *pyPath:
		return x
	case string:
		return pyNewPath(x)
	}
	panic(pyExc("TypeError", "expected str or Path, not "+pyTypeName(v)))
}
func pyPathGlob(base *pyPath, pattern string) *pyList {
	// 💡 **を含む簡単なグロブ
	var out []any
	recursive := strings.Contains(pattern, "**")
	parts := strings.Split(pattern, "/")
	var walk func(dir string, idx int)
	walk = func(dir string, idx int) {
		if idx == len(parts) {
			out = append(out, &pyPath{s: dir})
			return
		}
		part := parts[idx]
		if part == "**" {
			// 💡 0階層以上
			walk(dir, idx+1)
			entries, err := os.ReadDir(dir)
			if err != nil {
				return
			}
			for _, e := range entries {
				if e.IsDir() {
					walk(dir+pyPathSep()+e.Name(), idx)
				}
			}
			return
		}
		entries, err := os.ReadDir(dir)
		if err != nil {
			return
		}
		for _, e := range entries {
			if pyFnMatch(e.Name(), part) {
				walk(dir+pyPathSep()+e.Name(), idx+1)
			}
		}
	}
	_ = recursive
	walk(base.s, 0)
	return &pyList{items: out}
}

// 💡 fnmatch相当（* ? [seq] [!seq]）
func pyFnMatch(name, pattern string) bool {
	// 💡 正規表現へ変換して照合する
	re := "^"
	runes := []rune(pattern)
	for i := 0; i < len(runes); i++ {
		switch runes[i] {
		case '*':
			re += ".*"
		case '?':
			re += "."
		case '[':
			j := i + 1
			if j < len(runes) && runes[j] == '!' {
				j++
			}
			if j < len(runes) && runes[j] == ']' {
				j++
			}
			for j < len(runes) && runes[j] != ']' {
				j++
			}
			if j >= len(runes) {
				re += "\\["
			} else {
				inner := string(runes[i+1 : j])
				if strings.HasPrefix(inner, "!") {
					inner = "^" + inner[1:]
				}
				re += "[" + inner + "]"
				i = j
			}
		default:
			re += pyReEscape(string(runes[i]))
		}
	}
	re += "$"
	compiled := pyReCompile(re, 0)
	return pyReSearch(compiled, name, 0) != nil
}

// 📌 ファイル属性
func pyFileAttr(x *pyFile, name string) any {
	switch name {
	case "closed":
		return x.closed
	case "name":
		return x.name
	case "mode":
		return x.mode
	case "encoding":
		if x.binary {
			return nil
		}
		return x.encoding
	case "buffer":
		if x.buffer != nil {
			return x.buffer
		}
		pyAttrError(x, name)
	}
	return pyBoundMethod(name, func(args []any,
		kwargs map[string]any) any {
		switch name {
		case "read":
			n := -1
			if len(args) > 0 && args[0] != nil {
				n = int(pyToInt64(args[0]))
			}
			if x.binary {
				return x.readBytes(n)
			}
			return x.readText(n)
		case "readline":
			line, ok := x.readLine()
			if !ok {
				if x.binary {
					return []byte{}
				}
				return ""
			}
			return line
		case "readlines":
			var out []any
			for {
				line, ok := x.readLine()
				if !ok {
					break
				}
				out = append(out, line)
			}
			return &pyList{items: out}
		case "write":
			if x.binary {
				return pyInt(int64(x.writeBytes(pyToBytes(args[0]))))
			}
			return pyInt(int64(x.writeText(pyArgStr(args, 0, name))))
		case "writelines":
			for _, line := range pyIterItems(args[0]) {
				if x.binary {
					x.writeBytes(pyToBytes(line))
				} else {
					x.writeText(line.(string))
				}
			}
			return nil
		case "flush":
			x.flush()
			return nil
		case "close":
			x.close()
			return nil
		case "seek":
			offset := pyToInt64(args[0])
			whence := 0
			if len(args) > 1 {
				whence = int(pyToInt64(args[1]))
			}
			if x.isMem {
				switch whence {
				case 0:
					x.memPos = int(offset)
				case 1:
					x.memPos += int(offset)
				case 2:
					x.memPos = len(x.memData) + int(offset)
				}
				return pyInt(int64(x.memPos))
			}
			x.flush()
			pos, err := x.file.Seek(offset, whence)
			if err != nil {
				panic(pyOSError(err, x.name))
			}
			x.reader.Reset(x.file)
			return pyInt(pos)
		case "tell":
			if x.isMem {
				return pyInt(int64(x.memPos))
			}
			pos, err := x.file.Seek(0, 1)
			if err != nil {
				panic(pyOSError(err, x.name))
			}
			// 💡 バッファ分を差し引く
			pos -= int64(x.reader.Buffered())
			return pyInt(pos)
		case "truncate":
			size := int64(-1)
			if len(args) > 0 && args[0] != nil {
				size = pyToInt64(args[0])
			}
			if x.isMem {
				if size < 0 {
					size = int64(x.memPos)
				}
				if int(size) < len(x.memData) {
					x.memData = x.memData[:size]
				}
				return pyInt(size)
			}
			x.flush()
			if size < 0 {
				pos, _ := x.file.Seek(0, 1)
				size = pos
			}
			if err := x.file.Truncate(size); err != nil {
				panic(pyOSError(err, x.name))
			}
			return pyInt(size)
		case "readable":
			return strings.Contains(x.mode, "r") ||
				strings.Contains(x.mode, "+")
		case "writable":
			return strings.ContainsAny(x.mode, "wax+")
		case "seekable":
			return !x.isStdin && !x.isStdout && !x.isStderr
		case "isatty":
			if x.file == nil {
				return false
			}
			info, err := x.file.Stat()
			return err == nil &&
				info.Mode()&os.ModeCharDevice != 0
		case "reconfigure":
			if v, ok := kwargs["encoding"]; ok && v != nil {
				x.encoding = v.(string)
			}
			if v, ok := kwargs["errors"]; ok && v != nil {
				x.errors = v.(string)
			}
			if v, ok := kwargs["newline"]; ok {
				if v == nil {
					n := ""
					x.newline = &n
				} else {
					n := v.(string)
					x.newline = &n
				}
			}
			return nil
		case "getvalue":
			if x.binary {
				return append([]byte{}, x.memData...)
			}
			return pyDecodeBytes(x.memData, x.encoding, x.errors)
		case "__enter__":
			return x
		case "__exit__":
			x.close()
			return false
		}
		pyAttrError(x, name)
		return nil
	})
}

// 📌 stat属性
func pyStatAttr(x *pyStat, name string) any {
	info := x.info
	switch name {
	case "st_size":
		return pyInt(info.Size())
	case "st_mtime":
		return float64(info.ModTime().Unix()) +
			float64(info.ModTime().Nanosecond())/1e9
	case "st_atime":
		return float64(info.ModTime().Unix())
	case "st_ctime":
		return float64(info.ModTime().Unix())
	case "st_dev":
		return pyInt(x.dev)
	case "st_ino":
		return pyInt(x.ino)
	case "st_mode":
		return pyInt(int64(info.Mode()))
	case "st_nlink":
		return pyInt(1)
	case "st_uid", "st_gid":
		return pyInt(0)
	}
	pyAttrError(x, name)
	return nil
}

// 💡 os.environのメソッド
func pyEnvironMethod(name string) any {
	return pyBoundMethod(name, func(args []any,
		kwargs map[string]any) any {
		d := pyEnvironDict()
		if r, ok := pyDictMethod(d, name, args, kwargs); ok {
			// 💡 書き換え系は実環境へ反映する
			switch name {
			case "pop", "clear", "update", "setdefault":
				for _, kv := range os.Environ() {
					k, _, _ := strings.Cut(kv, "=")
					os.Unsetenv(k)
				}
				for _, k := range d.keys {
					os.Setenv(k.(string),
						d.vals[pyKeyID(k)].(string))
				}
			}
			return r
		}
		if name == "copy" {
			return d
		}
		pyAttrError(nil, name)
		return nil
	})
}

// 💡 組み込み型のクラスメソッド
func pyTypeAttr(typeName, name string) (any, bool) {
	switch typeName {
	case "int":
		if name == "from_bytes" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				byteorder := "big"
				signed := false
				if len(args) > 1 {
					byteorder = pyArgStr(args, 1, name)
				}
				if v, ok := kwargs["byteorder"]; ok {
					byteorder = v.(string)
				}
				if v, ok := kwargs["signed"]; ok {
					signed = pyTruthy(v)
				}
				return pyIntFromBytes(pyToBytes(args[0]),
					byteorder, signed)
			}), true
		}
	case "float":
		if name == "fromhex" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				return pyFloatFromHex(pyArgStr(args, 0, name))
			}), true
		}
	case "bytes", "bytearray":
		if name == "fromhex" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				data := pyBytesFromHex(pyArgStr(args, 0, name))
				if typeName == "bytearray" {
					return &pyByteArray{data: data}
				}
				return data
			}), true
		}
	case "dict":
		if name == "fromkeys" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				out := pyNewDict()
				var def any
				if len(args) > 1 {
					def = args[1]
				}
				for _, k := range pyIterItems(args[0]) {
					pyDictSet(out, k, def)
				}
				return out
			}), true
		}
	case "str":
		if name == "maketrans" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				return pyStrMaketrans(args, kwargs)
			}), true
		}
	}
	return nil, false
}
func pyStrMaketrans(args []any, kwargs map[string]any) *pyDict {
	out := pyNewDict()
	if len(args) == 1 {
		if d, ok := args[0].(*pyDict); ok {
			for _, k := range d.keys {
				key := k
				if s, ok := k.(string); ok && len([]rune(s)) == 1 {
					key = pyInt(int64([]rune(s)[0]))
				}
				pyDictSet(out, key, d.vals[pyKeyID(k)])
			}
			return out
		}
	}
	if len(args) >= 2 {
		from := []rune(args[0].(string))
		to := []rune(args[1].(string))
		if len(from) != len(to) {
			panic(pyExc("ValueError",
				"the first two maketrans arguments must have equal length"))
		}
		for i := range from {
			pyDictSet(out, pyInt(int64(from[i])), pyInt(int64(to[i])))
		}
	}
	if len(args) >= 3 {
		for _, r := range args[2].(string) {
			pyDictSet(out, pyInt(int64(r)), nil)
		}
	}
	return out
}
