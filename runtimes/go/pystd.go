// 📌 Python標準ライブラリ相当のモジュール群
package main

import (
	"crypto/rand"
	"encoding/base64"
	"encoding/hex"
	"fmt"
	"hash/adler32"
	"hash/crc32"
	"html"
	"math"
	"math/big"
	"net/url"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"time"
)

var pyModules = map[string]*pyModule{}

func pyModuleOf(name string) *pyModule {
	if m, ok := pyModules[name]; ok {
		return m
	}
	m := &pyModule{name: name, attrs: map[string]any{}}
	pyModules[name] = m
	return m
}
func pyModFunc(m *pyModule, name string,
	fn func(args []any, kwargs map[string]any) any) {
	m.attrs[name] = &pyFunc{name: name, fn: fn}
}

func init() {
	pyInitMathModule()
	pyInitDatetimeModule()
	pyInitOSModule()
	pyInitSysModule()
	pyInitReModule()
	pyInitJSONModule()
	pyInitEncodingModules()
	pyInitMiscModules()
}

// 📌 math
func pyInitMathModule() {
	m := pyModuleOf("math")
	m.attrs["pi"] = math.Pi
	m.attrs["e"] = math.E
	m.attrs["tau"] = 2 * math.Pi
	m.attrs["inf"] = math.Inf(1)
	m.attrs["nan"] = math.NaN()
	unary := func(name string, fn func(float64) float64) {
		pyModFunc(m, name, func(args []any,
			kwargs map[string]any) any {
			x := pyToFloat(args[0])
			r := fn(x)
			if math.IsNaN(r) && !math.IsNaN(x) {
				panic(pyExc("ValueError", "math domain error"))
			}
			return r
		})
	}
	unary("sqrt", func(x float64) float64 {
		if x < 0 {
			panic(pyExc("ValueError", "math domain error"))
		}
		return math.Sqrt(x)
	})
	unary("sin", pySin)
	unary("cos", pyCos)
	unary("tan", pyTan)
	unary("asin", pyAsin)
	unary("acos", pyAcos)
	unary("atan", pyAtan)
	unary("sinh", pySinh)
	unary("cosh", pyCosh)
	unary("tanh", pyTanh)
	unary("exp", pyExp)
	unary("expm1", pyExpm1)
	unary("log1p", pyLog1p)
	unary("log2", pyLog2)
	unary("log10", pyLog10)
	unary("degrees", func(x float64) float64 { return x * 180 / math.Pi })
	unary("radians", func(x float64) float64 { return x * math.Pi / 180 })
	unary("erf", pyErf)
	unary("erfc", pyErfc)
	unary("gamma", pyGamma)
	unary("lgamma", pyLgamma)
	pyModFunc(m, "log", func(args []any, kwargs map[string]any) any {
		x := pyToFloat(args[0])
		if x <= 0 {
			panic(pyExc("ValueError", "math domain error"))
		}
		if len(args) > 1 {
			base := pyToFloat(args[1])
			// 💡 CPythonは底に応じてlog2/log10を使う
			if base == 2 {
				return pyLog2(x)
			}
			if base == 10 {
				return pyLog10(x)
			}
			return pyLog(x) / pyLog(base)
		}
		return pyLog(x)
	})
	pyModFunc(m, "atan2", func(args []any, kwargs map[string]any) any {
		return pyAtan2(pyToFloat(args[0]), pyToFloat(args[1]))
	})
	pyModFunc(m, "hypot", func(args []any, kwargs map[string]any) any {
		coords := make([]float64, len(args))
		for i, a := range args {
			coords[i] = pyToFloat(a)
		}
		return pyHypot(coords)
	})
	pyModFunc(m, "pow", func(args []any, kwargs map[string]any) any {
		x, y := pyToFloat(args[0]), pyToFloat(args[1])
		return pyPowFloat(x, y)
	})
	pyModFunc(m, "floor", func(args []any, kwargs map[string]any) any {
		if n, ok := args[0].(*big.Int); ok {
			return new(big.Int).Set(n)
		}
		x := pyToFloat(args[0])
		if math.IsInf(x, 0) {
			panic(pyExc("OverflowError",
				"cannot convert float infinity to integer"))
		}
		if math.IsNaN(x) {
			panic(pyExc("ValueError",
				"cannot convert float NaN to integer"))
		}
		n, _ := new(big.Float).SetFloat64(math.Floor(x)).Int(nil)
		return n
	})
	pyModFunc(m, "ceil", func(args []any, kwargs map[string]any) any {
		if n, ok := args[0].(*big.Int); ok {
			return new(big.Int).Set(n)
		}
		x := pyToFloat(args[0])
		if math.IsInf(x, 0) {
			panic(pyExc("OverflowError",
				"cannot convert float infinity to integer"))
		}
		if math.IsNaN(x) {
			panic(pyExc("ValueError",
				"cannot convert float NaN to integer"))
		}
		n, _ := new(big.Float).SetFloat64(math.Ceil(x)).Int(nil)
		return n
	})
	pyModFunc(m, "trunc", func(args []any, kwargs map[string]any) any {
		return pyToIntValue(args[0], 10)
	})
	pyModFunc(m, "fabs", func(args []any, kwargs map[string]any) any {
		return math.Abs(pyToFloat(args[0]))
	})
	pyModFunc(m, "isfinite", func(args []any, kwargs map[string]any) any {
		if _, ok := args[0].(*big.Int); ok {
			return true
		}
		x := pyToFloat(args[0])
		return !math.IsInf(x, 0) && !math.IsNaN(x)
	})
	pyModFunc(m, "isinf", func(args []any, kwargs map[string]any) any {
		if _, ok := args[0].(*big.Int); ok {
			return false
		}
		return math.IsInf(pyToFloat(args[0]), 0)
	})
	pyModFunc(m, "isnan", func(args []any, kwargs map[string]any) any {
		if _, ok := args[0].(*big.Int); ok {
			return false
		}
		return math.IsNaN(pyToFloat(args[0]))
	})
	pyModFunc(m, "isclose", func(args []any, kwargs map[string]any) any {
		a, b := pyToFloat(args[0]), pyToFloat(args[1])
		relTol, absTol := 1e-09, 0.0
		if v, ok := kwargs["rel_tol"]; ok {
			relTol = pyToFloat(v)
		}
		if v, ok := kwargs["abs_tol"]; ok {
			absTol = pyToFloat(v)
		}
		if a == b {
			return true
		}
		if math.IsInf(a, 0) || math.IsInf(b, 0) {
			return false
		}
		diff := math.Abs(a - b)
		return diff <= math.Max(relTol*math.Max(math.Abs(a),
			math.Abs(b)), absTol)
	})
	pyModFunc(m, "fsum", func(args []any, kwargs map[string]any) any {
		// 💡 正確な有理数和から最近接floatへ丸める
		sum := new(big.Rat)
		for _, e := range pyIterItems(args[0]) {
			switch x := e.(type) {
			case *big.Int:
				sum.Add(sum, new(big.Rat).SetInt(x))
			case float64:
				if math.IsInf(x, 0) || math.IsNaN(x) {
					// 💡 inf/nanは通常の加算に倒す
					f := 0.0
					for _, e2 := range pyIterItems(args[0]) {
						f += pyToFloat(e2)
					}
					return f
				}
				sum.Add(sum, new(big.Rat).SetFloat64(x))
			case bool:
				if x {
					sum.Add(sum, big.NewRat(1, 1))
				}
			}
		}
		f, _ := sum.Float64()
		return f
	})
	pyModFunc(m, "gcd", func(args []any, kwargs map[string]any) any {
		result := big.NewInt(0)
		for _, a := range args {
			result = new(big.Int).GCD(nil, nil, result,
				new(big.Int).Abs(pyToBig(a)))
		}
		return result
	})
	pyModFunc(m, "lcm", func(args []any, kwargs map[string]any) any {
		result := big.NewInt(1)
		for _, a := range args {
			n := new(big.Int).Abs(pyToBig(a))
			if n.Sign() == 0 {
				return big.NewInt(0)
			}
			g := new(big.Int).GCD(nil, nil, result, n)
			result = new(big.Int).Quo(
				new(big.Int).Mul(result, n), g)
		}
		return result
	})
	pyModFunc(m, "isqrt", func(args []any, kwargs map[string]any) any {
		n := pyToBig(args[0])
		if n.Sign() < 0 {
			panic(pyExc("ValueError",
				"isqrt() argument must be nonnegative"))
		}
		return new(big.Int).Sqrt(n)
	})
	pyModFunc(m, "factorial", func(args []any, kwargs map[string]any) any {
		n := pyToBig(args[0])
		if n.Sign() < 0 {
			panic(pyExc("ValueError",
				"factorial() not defined for negative values"))
		}
		result := big.NewInt(1)
		for i := int64(2); pyInt(i).Cmp(n) <= 0; i++ {
			result.Mul(result, pyInt(i))
		}
		return result
	})
	pyModFunc(m, "comb", func(args []any, kwargs map[string]any) any {
		n, k := pyToBig(args[0]), pyToBig(args[1])
		if n.Sign() < 0 || k.Sign() < 0 {
			panic(pyExc("ValueError",
				"comb() arguments must be nonnegative"))
		}
		if k.Cmp(n) > 0 {
			return big.NewInt(0)
		}
		// 💡 小さい方で計算する
		kk := new(big.Int).Set(k)
		if new(big.Int).Sub(n, k).Cmp(kk) < 0 {
			kk = new(big.Int).Sub(n, k)
		}
		result := big.NewInt(1)
		for i := int64(1); pyInt(i).Cmp(kk) <= 0; i++ {
			result.Mul(result,
				new(big.Int).Sub(n, pyInt(i-1)))
			result.Quo(result, pyInt(i))
		}
		return result
	})
	pyModFunc(m, "perm", func(args []any, kwargs map[string]any) any {
		n := pyToBig(args[0])
		k := n
		if len(args) > 1 && args[1] != nil {
			k = pyToBig(args[1])
		}
		if n.Sign() < 0 || k.Sign() < 0 {
			panic(pyExc("ValueError",
				"perm() arguments must be nonnegative"))
		}
		if k.Cmp(n) > 0 {
			return big.NewInt(0)
		}
		result := big.NewInt(1)
		for i := int64(0); pyInt(i).Cmp(k) < 0; i++ {
			result.Mul(result, new(big.Int).Sub(n, pyInt(i)))
		}
		return result
	})
	pyModFunc(m, "copysign", func(args []any, kwargs map[string]any) any {
		return math.Copysign(pyToFloat(args[0]), pyToFloat(args[1]))
	})
	pyModFunc(m, "nextafter", func(args []any, kwargs map[string]any) any {
		return math.Nextafter(pyToFloat(args[0]), pyToFloat(args[1]))
	})
	pyModFunc(m, "fmod", func(args []any, kwargs map[string]any) any {
		x, y := pyToFloat(args[0]), pyToFloat(args[1])
		if y == 0 {
			panic(pyExc("ValueError", "math domain error"))
		}
		return math.Mod(x, y)
	})
	pyModFunc(m, "remainder", func(args []any, kwargs map[string]any) any {
		return math.Remainder(pyToFloat(args[0]), pyToFloat(args[1]))
	})
	pyModFunc(m, "dist", func(args []any, kwargs map[string]any) any {
		p := pyIterItems(args[0])
		q := pyIterItems(args[1])
		sum := 0.0
		for i := range p {
			d := pyToFloat(p[i]) - pyToFloat(q[i])
			sum += d * d
		}
		return math.Sqrt(sum)
	})
	pyModFunc(m, "prod", func(args []any, kwargs map[string]any) any {
		var start any = pyInt(1)
		if v, ok := kwargs["start"]; ok {
			start = v
		}
		result := start
		for _, e := range pyIterItems(args[0]) {
			result = pyBinOp("*", result, e)
		}
		return result
	})
}

// 📌 datetime
func pyInitDatetimeModule() {
	m := pyModuleOf("datetime")
	// 💡 datetime.datetime / date / time / timedelta / timezone
	datetimeClass := &pyClass{name: "datetime",
		methods: map[string]*pyMethod{}, classVars: map[string]any{}}
	dateClass := &pyClass{name: "date",
		methods: map[string]*pyMethod{}, classVars: map[string]any{}}
	timeClass := &pyClass{name: "time",
		methods: map[string]*pyMethod{}, classVars: map[string]any{}}
	timedeltaClass := &pyClass{name: "timedelta",
		methods: map[string]*pyMethod{}, classVars: map[string]any{}}
	// 💡 クラス経由の生成はpyConstructで特別扱いするため、
	// ここでは関数として登録する
	m.attrs["datetime"] = &pyFunc{name: "datetime",
		fn: func(args []any, kwargs map[string]any) any {
			parts := make([]int, 7)
			for i, a := range args {
				if i < 7 {
					parts[i] = int(pyToInt64(a))
				}
			}
			names := []string{"year", "month", "day", "hour",
				"minute", "second", "microsecond"}
			for i, name := range names {
				if v, ok := kwargs[name]; ok {
					parts[i] = int(pyToInt64(v))
				}
			}
			dt := pyMakeDateTime(parts[0], parts[1], parts[2],
				parts[3], parts[4], parts[5], parts[6])
			if v, ok := kwargs["tzinfo"]; ok && v != nil {
				if tz, ok := v.(*pyTimezone); ok {
					off := tz.offsetMinutes
					dt.tzOffsetMinutes = &off
				}
			}
			return dt
		}}
	m.attrs["date"] = &pyFunc{name: "date",
		fn: func(args []any, kwargs map[string]any) any {
			return pyMakeDate(int(pyToInt64(args[0])),
				int(pyToInt64(args[1])), int(pyToInt64(args[2])))
		}}
	m.attrs["time"] = &pyFunc{name: "time",
		fn: func(args []any, kwargs map[string]any) any {
			parts := make([]int, 4)
			for i, a := range args {
				if i < 4 {
					parts[i] = int(pyToInt64(a))
				}
			}
			return &pyDateTime{hour: parts[0], minute: parts[1],
				second: parts[2], microsecond: parts[3],
				timeOnly: true}
		}}
	m.attrs["timedelta"] = &pyFunc{name: "timedelta",
		fn: func(args []any, kwargs map[string]any) any {
			var days, seconds, micros float64
			names := []string{"days", "seconds", "microseconds",
				"milliseconds", "minutes", "hours", "weeks"}
			values := map[string]float64{}
			for i, a := range args {
				if i < 3 {
					values[names[i]] = pyToFloat(a)
				}
			}
			for k, v := range kwargs {
				values[k] = pyToFloat(v)
			}
			days = values["days"] + values["weeks"]*7
			seconds = values["seconds"] + values["minutes"]*60 +
				values["hours"]*3600
			micros = values["microseconds"] +
				values["milliseconds"]*1000
			total := (days*86400+seconds)*1000000 + micros
			rounded := math.RoundToEven(total)
			return &pyDelta{micros: pyInt(int64(rounded))}
		}}
	m.attrs["timezone"] = &pyFunc{name: "timezone",
		fn: func(args []any, kwargs map[string]any) any {
			if delta, ok := args[0].(*pyDelta); ok {
				minutes := delta.micros.Int64() / 60000000
				return &pyTimezone{offsetMinutes: int(minutes)}
			}
			return &pyTimezone{}
		}}
	// 💡 クラスメソッド相当は属性アクセスで振り分ける
	_ = datetimeClass
	_ = dateClass
	_ = timeClass
	_ = timedeltaClass
}

// 💡 datetimeクラスの属性（now / today / fromtimestamp等）
// pyAttrでpyFuncの属性として扱うため、登録時に包む
func pyDatetimeClassAttr(name string) (any, bool) {
	switch name {
	case "now":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			dt := pyNowDateTime()
			if len(args) > 0 && args[0] != nil {
				if tz, ok := args[0].(*pyTimezone); ok {
					// 💡 指定tzの現在時刻
					loc := time.FixedZone("",
						tz.offsetMinutes*60)
					t := time.Now().In(loc)
					off := tz.offsetMinutes
					return &pyDateTime{year: t.Year(),
						month: int(t.Month()), day: t.Day(),
						hour: t.Hour(), minute: t.Minute(),
						second:          t.Second(),
						microsecond:     t.Nanosecond() / 1000,
						tzOffsetMinutes: &off}
				}
			}
			return dt
		}), true
	case "today":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			dt := pyNowDateTime()
			dt.dateOnly = true
			dt.hour, dt.minute, dt.second, dt.microsecond = 0, 0, 0, 0
			return dt
		}), true
	case "fromtimestamp":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyDateTimeFromTimestamp(pyToFloat(args[0]))
		}), true
	case "fromisocalendar":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyDateFromIsoCalendar(int(pyToInt64(args[0])),
				int(pyToInt64(args[1])), int(pyToInt64(args[2])))
		}), true
	case "fromordinal":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			ordinal := pyToInt64(args[0])
			y, m, d := pyCivilFromDays(ordinal - 1)
			return pyMakeDate(y, m, d)
		}), true
	case "fromisoformat":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			s := pyArgStr(args, 0, name)
			if dt, ok := pyTOMLParseDateTime(s); ok {
				return dt
			}
			panic(pyExc("ValueError",
				"Invalid isoformat string: "+pyStrRepr(s)))
		}), true
	case "utcnow":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			t := time.Now().UTC()
			return &pyDateTime{year: t.Year(),
				month: int(t.Month()), day: t.Day(),
				hour: t.Hour(), minute: t.Minute(),
				second:      t.Second(),
				microsecond: t.Nanosecond() / 1000}
		}), true
	case "min":
		return pyMakeDateTime(1, 1, 1, 0, 0, 0, 0), true
	case "max":
		return pyMakeDateTime(9999, 12, 31, 23, 59, 59, 999999), true
	case "resolution":
		return &pyDelta{micros: pyInt(1)}, true
	}
	return nil, false
}

// 📌 os
func pyInitOSModule() {
	m := pyModuleOf("os")
	if runtime.GOOS == "windows" {
		m.attrs["name"] = "nt"
		m.attrs["sep"] = "\\"
		m.attrs["devnull"] = "nul"
	} else {
		m.attrs["name"] = "posix"
		m.attrs["sep"] = "/"
		m.attrs["devnull"] = "/dev/null"
	}
	m.attrs["linesep"] = "\n"
	m.attrs["environ"] = &pyModule{name: "environ",
		attrs: map[string]any{}}
	m.attrs["R_OK"] = pyInt(4)
	m.attrs["W_OK"] = pyInt(2)
	m.attrs["X_OK"] = pyInt(1)
	m.attrs["F_OK"] = pyInt(0)
	pyModFunc(m, "getcwd", func(args []any, kwargs map[string]any) any {
		cwd, err := os.Getwd()
		if err != nil {
			panic(pyOSError(err, ""))
		}
		return cwd
	})
	pyModFunc(m, "chdir", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		if err := os.Chdir(path); err != nil {
			panic(pyOSError(err, path))
		}
		return nil
	})
	pyModFunc(m, "listdir", func(args []any, kwargs map[string]any) any {
		path := "."
		if len(args) > 0 && args[0] != nil {
			path = pyToPath(args[0]).s
		}
		entries, err := os.ReadDir(path)
		if err != nil {
			panic(pyOSError(err, path))
		}
		items := make([]any, len(entries))
		for i, e := range entries {
			items[i] = e.Name()
		}
		return &pyList{items: items}
	})
	pyModFunc(m, "walk", func(args []any, kwargs map[string]any) any {
		top := pyToPath(args[0]).s
		topdown := true
		if v, ok := kwargs["topdown"]; ok {
			topdown = pyTruthy(v)
		}
		var onerror any
		if v, ok := kwargs["onerror"]; ok {
			onerror = v
		}
		var out []any
		var walkFn func(dir string)
		walkFn = func(dir string) {
			entries, err := os.ReadDir(dir)
			if err != nil {
				if onerror != nil {
					pyCall(onerror, []any{pyOSError(err, dir)}, nil)
				}
				return
			}
			var dirs, files []any
			for _, e := range entries {
				if e.IsDir() {
					dirs = append(dirs, e.Name())
				} else {
					files = append(files, e.Name())
				}
			}
			entry := &pyTuple{items: []any{dir,
				&pyList{items: dirs}, &pyList{items: files}}}
			if topdown {
				out = append(out, entry)
			}
			for _, d := range dirs {
				walkFn(dir + pyPathSep() + d.(string))
			}
			if !topdown {
				out = append(out, entry)
			}
		}
		walkFn(top)
		return &pyList{items: out}
	})
	pyModFunc(m, "access", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		mode := int(pyToInt64(args[1]))
		info, err := os.Stat(path)
		if err != nil {
			return false
		}
		if mode == 0 {
			return true
		}
		if runtime.GOOS == "windows" {
			// 💡 Windowsは読み書き可否だけを見る
			if mode&2 != 0 && info.Mode()&0o200 == 0 {
				return false
			}
			return true
		}
		perm := info.Mode().Perm()
		// 💡 所有者権限で判定する（簡略化）
		if mode&4 != 0 && perm&0o400 == 0 {
			return false
		}
		if mode&2 != 0 && perm&0o200 == 0 {
			return false
		}
		if mode&1 != 0 && perm&0o100 == 0 {
			return false
		}
		return true
	})
	pyModFunc(m, "link", func(args []any, kwargs map[string]any) any {
		src := pyToPath(args[0]).s
		dst := pyToPath(args[1]).s
		if err := os.Link(src, dst); err != nil {
			panic(pyOSError(err, src))
		}
		return nil
	})
	pyModFunc(m, "symlink", func(args []any, kwargs map[string]any) any {
		src := pyToPath(args[0]).s
		dst := pyToPath(args[1]).s
		if err := os.Symlink(src, dst); err != nil {
			panic(pyOSError(err, src))
		}
		return nil
	})
	pyModFunc(m, "readlink", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		target, err := os.Readlink(path)
		if err != nil {
			panic(pyOSError(err, path))
		}
		return target
	})
	pyModFunc(m, "replace", func(args []any, kwargs map[string]any) any {
		src := pyToPath(args[0]).s
		dst := pyToPath(args[1]).s
		if err := os.Rename(src, dst); err != nil {
			panic(pyOSError(err, src))
		}
		return nil
	})
	pyModFunc(m, "rename", func(args []any, kwargs map[string]any) any {
		src := pyToPath(args[0]).s
		dst := pyToPath(args[1]).s
		if err := os.Rename(src, dst); err != nil {
			panic(pyOSError(err, src))
		}
		return nil
	})
	pyModFunc(m, "remove", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		if err := os.Remove(path); err != nil {
			panic(pyOSError(err, path))
		}
		return nil
	})
	pyModFunc(m, "unlink", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		if err := os.Remove(path); err != nil {
			panic(pyOSError(err, path))
		}
		return nil
	})
	pyModFunc(m, "mkdir", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		if err := os.Mkdir(path, 0o777); err != nil {
			panic(pyOSError(err, path))
		}
		return nil
	})
	pyModFunc(m, "makedirs", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		existOk := false
		if v, ok := kwargs["exist_ok"]; ok {
			existOk = pyTruthy(v)
		}
		if err := os.MkdirAll(path, 0o777); err != nil {
			if existOk && os.IsExist(err) {
				return nil
			}
			panic(pyOSError(err, path))
		}
		return nil
	})
	pyModFunc(m, "rmdir", func(args []any, kwargs map[string]any) any {
		path := pyToPath(args[0]).s
		if err := os.Remove(path); err != nil {
			panic(pyOSError(err, path))
		}
		return nil
	})
	pyModFunc(m, "stat", func(args []any, kwargs map[string]any) any {
		return pyStatOf(pyToPath(args[0]).s, true)
	})
	pyModFunc(m, "lstat", func(args []any, kwargs map[string]any) any {
		return pyStatOf(pyToPath(args[0]).s, false)
	})
	pyModFunc(m, "getenv", func(args []any, kwargs map[string]any) any {
		name := args[0].(string)
		if v, ok := os.LookupEnv(name); ok {
			return v
		}
		if len(args) > 1 {
			return args[1]
		}
		return nil
	})
	pyModFunc(m, "putenv", func(args []any, kwargs map[string]any) any {
		os.Setenv(args[0].(string), args[1].(string))
		return nil
	})
	pyModFunc(m, "unsetenv", func(args []any, kwargs map[string]any) any {
		os.Unsetenv(args[0].(string))
		return nil
	})
	// 💡 os.path
	pathMod := pyModuleOf("os.path")
	m.attrs["path"] = pathMod
	pyModFunc(pathMod, "normpath", func(args []any,
		kwargs map[string]any) any {
		return pyNormPath(pyToPath(args[0]).s)
	})
	pyModFunc(pathMod, "abspath", func(args []any,
		kwargs map[string]any) any {
		return pyAbsPath(pyToPath(args[0]).s)
	})
	pyModFunc(pathMod, "relpath", func(args []any,
		kwargs map[string]any) any {
		start := "."
		if len(args) > 1 {
			start = pyToPath(args[1]).s
		}
		return pyRelPath(pyToPath(args[0]).s, start)
	})
	pyModFunc(pathMod, "commonpath", func(args []any,
		kwargs map[string]any) any {
		var paths []string
		for _, e := range pyIterItems(args[0]) {
			paths = append(paths, pyToPath(e).s)
		}
		return pyCommonPath(paths)
	})
	pyModFunc(pathMod, "join", func(args []any,
		kwargs map[string]any) any {
		result := pyToPath(args[0])
		for _, a := range args[1:] {
			result = pyPathJoin(result, pyToPath(a).s)
		}
		return result.s
	})
	pyModFunc(pathMod, "dirname", func(args []any,
		kwargs map[string]any) any {
		p := pyToPath(args[0])
		parent := p.parent()
		if parent.s == "." && !strings.Contains(p.s, pyPathSep()) {
			return ""
		}
		return parent.s
	})
	pyModFunc(pathMod, "basename", func(args []any,
		kwargs map[string]any) any {
		return pyToPath(args[0]).name()
	})
	pyModFunc(pathMod, "split", func(args []any,
		kwargs map[string]any) any {
		p := pyToPath(args[0])
		parent := p.parent()
		head := parent.s
		if head == "." && !strings.Contains(p.s, pyPathSep()) {
			head = ""
		}
		return &pyTuple{items: []any{head, p.name()}}
	})
	pyModFunc(pathMod, "splitext", func(args []any,
		kwargs map[string]any) any {
		s := pyToPath(args[0]).s
		p := pyToPath(args[0])
		suffix := p.suffix()
		return &pyTuple{items: []any{
			s[:len(s)-len(suffix)], suffix}}
	})
	pyModFunc(pathMod, "exists", func(args []any,
		kwargs map[string]any) any {
		_, err := os.Stat(pyToPath(args[0]).s)
		return err == nil
	})
	pyModFunc(pathMod, "isdir", func(args []any,
		kwargs map[string]any) any {
		info, err := os.Stat(pyToPath(args[0]).s)
		return err == nil && info.IsDir()
	})
	pyModFunc(pathMod, "isfile", func(args []any,
		kwargs map[string]any) any {
		info, err := os.Stat(pyToPath(args[0]).s)
		return err == nil && info.Mode().IsRegular()
	})
	pyModFunc(pathMod, "islink", func(args []any,
		kwargs map[string]any) any {
		info, err := os.Lstat(pyToPath(args[0]).s)
		return err == nil && info.Mode()&os.ModeSymlink != 0
	})
	pyModFunc(pathMod, "isabs", func(args []any,
		kwargs map[string]any) any {
		return pyToPath(args[0]).isAbsolute()
	})
	pyModFunc(pathMod, "getsize", func(args []any,
		kwargs map[string]any) any {
		return pyInt(pyStatOf(pyToPath(args[0]).s, true).info.Size())
	})
	pyModFunc(pathMod, "getmtime", func(args []any,
		kwargs map[string]any) any {
		info := pyStatOf(pyToPath(args[0]).s, true).info
		return float64(info.ModTime().Unix()) +
			float64(info.ModTime().Nanosecond())/1e9
	})
	pyModFunc(pathMod, "samefile", func(args []any,
		kwargs map[string]any) any {
		a := pyStatOf(pyToPath(args[0]).s, true)
		b := pyStatOf(pyToPath(args[1]).s, true)
		return a.dev == b.dev && a.ino == b.ino
	})
	pyModFunc(pathMod, "expanduser", func(args []any,
		kwargs map[string]any) any {
		s := pyToPath(args[0]).s
		if strings.HasPrefix(s, "~") {
			home, _ := os.UserHomeDir()
			rest := s[1:]
			if rest == "" || strings.HasPrefix(rest, pyPathSep()) {
				return home + rest
			}
		}
		return s
	})
	pyModFunc(pathMod, "realpath", func(args []any,
		kwargs map[string]any) any {
		return pyToPath(args[0]).resolve().s
	})
	var _ = filepath.Separator
}

// 📌 sys
var pySysArgv []any
var pyVersion = "2.71.1"

func pyInitSysModule() {
	pyInitStdio()
	m := pyModuleOf("sys")
	m.attrs["stdin"] = pyStdinFile
	m.attrs["stdout"] = pyStdoutFile
	m.attrs["stderr"] = pyStderrFile
	m.attrs["argv"] = &pyList{items: pySysArgv}
	m.attrs["version"] = "3.12.0"
	m.attrs["platform"] = runtime.GOOS
	m.attrs["maxsize"] = pyInt(9223372036854775807)
	pyModFunc(m, "exit", func(args []any, kwargs map[string]any) any {
		var code any
		if len(args) > 0 {
			code = args[0]
		}
		o := pyNewExc(pyExcClasses["SystemExit"], []any{code})
		o.fields["code"] = code
		panic(o)
	})
	pyModFunc(m, "getrecursionlimit", func(args []any,
		kwargs map[string]any) any {
		return pyInt(1000)
	})
}

// 📌 re
func pyInitReModule() {
	m := pyModuleOf("re")
	m.attrs["IGNORECASE"] = pyInt(pyReIgnoreCase)
	m.attrs["I"] = pyInt(pyReIgnoreCase)
	m.attrs["MULTILINE"] = pyInt(pyReMultiline)
	m.attrs["M"] = pyInt(pyReMultiline)
	m.attrs["DOTALL"] = pyInt(pyReDotAll)
	m.attrs["S"] = pyInt(pyReDotAll)
	m.attrs["VERBOSE"] = pyInt(pyReVerbose)
	m.attrs["X"] = pyInt(pyReVerbose)
	m.attrs["ASCII"] = pyInt(pyReASCII)
	m.attrs["A"] = pyInt(pyReASCII)
	m.attrs["Pattern"] = pyTypeObj("Pattern")
	m.attrs["Match"] = pyTypeObj("Match")
	// 💡 re.errorクラス
	errClass := pySharedExcClass("re.error", "error", "Exception")
	m.attrs["error"] = errClass
	pyModFunc(m, "compile", func(args []any, kwargs map[string]any) any {
		pattern := pyArgStr(args, 0, "compile")
		flags := 0
		if len(args) > 1 {
			flags = int(pyToInt64(args[1]))
		}
		if v, ok := kwargs["flags"]; ok {
			flags = int(pyToInt64(v))
		}
		return pyReCompile(pattern, flags)
	})
	pyModFunc(m, "escape", func(args []any, kwargs map[string]any) any {
		return pyReEscape(pyArgStr(args, 0, "escape"))
	})
	for _, name := range []string{"search", "match", "fullmatch",
		"finditer", "findall", "split", "sub", "subn"} {
		n := name
		pyModFunc(m, n, func(args []any, kwargs map[string]any) any {
			pattern := pyArgStr(args, 0, n)
			flags := 0
			// 💡 sub/subn/splitは引数の並びが違う
			var rest []any
			// 💡 flagsはメソッドへ渡さない（posと誤認するため）
			switch n {
			case "sub", "subn":
				// 💡 re.sub(pattern, repl, string, count, flags)
				if len(args) > 4 {
					flags = int(pyToInt64(args[4]))
				}
				rest = args[1:]
				if len(rest) > 3 {
					rest = rest[:3]
				}
				if v, ok := kwargs["count"]; ok && len(rest) < 3 {
					rest = append(append([]any{}, rest...), v)
				}
				if v, ok := kwargs["flags"]; ok {
					flags = int(pyToInt64(v))
				}
			case "split":
				// 💡 re.split(pattern, string, maxsplit, flags)
				if len(args) > 3 {
					flags = int(pyToInt64(args[3]))
				}
				rest = args[1:]
				if len(rest) > 2 {
					rest = rest[:2]
				}
				if v, ok := kwargs["flags"]; ok {
					flags = int(pyToInt64(v))
				}
			default:
				if len(args) > 2 {
					flags = int(pyToInt64(args[2]))
				}
				if v, ok := kwargs["flags"]; ok {
					flags = int(pyToInt64(v))
				}
				rest = args[1:2]
			}
			compiled := pyReCompile(pattern, flags)
			return pyCall(pyPatternAttr(compiled, n), rest, nil)
		})
	}
}

// 📌 json / csv / tomllib
func pyInitJSONModule() {
	m := pyModuleOf("json")
	errClass := pySharedExcClass("json.JSONDecodeError",
		"JSONDecodeError", "ValueError")
	m.attrs["JSONDecodeError"] = errClass
	pyModFunc(m, "loads", func(args []any, kwargs map[string]any) any {
		switch x := args[0].(type) {
		case string:
			return pyJSONLoads(x)
		case []byte:
			return pyJSONLoads(pyDecodeBytes(x, "utf-8", "strict"))
		}
		panic(pyExc("TypeError",
			"the JSON object must be str, bytes or bytearray"))
	})
	pyModFunc(m, "dumps", func(args []any, kwargs map[string]any) any {
		ensureASCII := true
		var indent any
		sortKeys := false
		var separators []string
		if v, ok := kwargs["ensure_ascii"]; ok {
			ensureASCII = pyTruthy(v)
		}
		if v, ok := kwargs["indent"]; ok {
			indent = v
		}
		if v, ok := kwargs["sort_keys"]; ok {
			sortKeys = pyTruthy(v)
		}
		if v, ok := kwargs["separators"]; ok && v != nil {
			items := pyIterItems(v)
			separators = []string{items[0].(string),
				items[1].(string)}
		}
		return pyJSONDumps(args[0], ensureASCII, indent, sortKeys,
			separators)
	})
	pyModFunc(m, "load", func(args []any, kwargs map[string]any) any {
		text := pyCall(pyAttr(args[0], "read"), nil, nil)
		return pyJSONLoads(pyStr(text))
	})
	pyModFunc(m, "dump", func(args []any, kwargs map[string]any) any {
		text := pyCall(m.attrs["dumps"], []any{args[0]}, kwargs)
		pyCall(pyAttr(args[1], "write"), []any{text}, nil)
		return nil
	})

	csvMod := pyModuleOf("csv")
	csvErr := pySharedExcClass("csv.Error", "Error", "Exception")
	csvMod.attrs["Error"] = csvErr
	pyModFunc(csvMod, "reader", func(args []any,
		kwargs map[string]any) any {
		delimiter := ','
		if v, ok := kwargs["delimiter"]; ok {
			delimiter = []rune(v.(string))[0]
		}
		// 💡 入力は文字列の反復かファイル
		var text string
		if f, ok := args[0].(*pyFile); ok {
			text = f.readText(-1)
			// 💡 newline=""で開かれている前提のため変換しない
		} else {
			var lines []string
			for _, line := range pyIterItems(args[0]) {
				lines = append(lines, line.(string))
			}
			text = strings.Join(lines, "")
		}
		return &pyCSVReader{text: text, delimiter: delimiter}
	})
	pyModFunc(csvMod, "writer", func(args []any,
		kwargs map[string]any) any {
		return &pyCSVWriter{file: args[0], kwargs: kwargs}
	})

	tomlMod := pyModuleOf("tomllib")
	tomlErr := pySharedExcClass("tomllib.TOMLDecodeError",
		"TOMLDecodeError", "ValueError")
	tomlMod.attrs["TOMLDecodeError"] = tomlErr
	pyModFunc(tomlMod, "loads", func(args []any,
		kwargs map[string]any) any {
		return pyTOMLLoads(pyArgStr(args, 0, "loads"))
	})
	pyModFunc(tomlMod, "load", func(args []any,
		kwargs map[string]any) any {
		data := pyCall(pyAttr(args[0], "read"), nil, nil)
		return pyTOMLLoads(pyDecodeBytes(pyToBytes(data),
			"utf-8", "strict"))
	})
}

type pyCSVWriter struct {
	file   any
	kwargs map[string]any
}

// 📌 符号化・ハッシュ系
func pyInitEncodingModules() {
	base64Mod := pyModuleOf("base64")
	pyModFunc(base64Mod, "b64encode", func(args []any,
		kwargs map[string]any) any {
		return []byte(base64.StdEncoding.EncodeToString(
			pyToBytes(args[0])))
	})
	pyModFunc(base64Mod, "b64decode", func(args []any,
		kwargs map[string]any) any {
		data := pyToBytesOrStr(args[0])
		validate := false
		if v, ok := kwargs["validate"]; ok {
			validate = pyTruthy(v)
		}
		if !validate {
			// 💡 Base64でない文字を除く
			var cleaned []byte
			for _, c := range data {
				if c >= 'A' && c <= 'Z' || c >= 'a' && c <= 'z' ||
					c >= '0' && c <= '9' || c == '+' || c == '/' ||
					c == '=' {
					cleaned = append(cleaned, c)
				}
			}
			data = cleaned
		}
		out, err := base64.StdEncoding.DecodeString(string(data))
		if err != nil {
			panic(pyExc("ValueError", "Invalid base64-encoded string"))
		}
		return out
	})
	pyModFunc(base64Mod, "urlsafe_b64encode", func(args []any,
		kwargs map[string]any) any {
		return []byte(base64.URLEncoding.EncodeToString(
			pyToBytes(args[0])))
	})
	pyModFunc(base64Mod, "urlsafe_b64decode", func(args []any,
		kwargs map[string]any) any {
		data := string(pyToBytesOrStr(args[0]))
		out, err := base64.URLEncoding.DecodeString(data)
		if err != nil {
			panic(pyExc("ValueError", "Invalid base64-encoded string"))
		}
		return out
	})
	pyModFunc(base64Mod, "b32encode", func(args []any,
		kwargs map[string]any) any {
		return []byte(base64.StdEncoding.WithPadding(
			base64.StdPadding).EncodeToString(pyToBytes(args[0])))
	})
	// 💡 Base32は専用エンコーディングで上書きする
	base64Mod.attrs["b32encode"] = &pyFunc{name: "b32encode",
		fn: func(args []any, kwargs map[string]any) any {
			return []byte(base32Std.EncodeToString(
				pyToBytes(args[0])))
		}}
	pyModFunc(base64Mod, "b32decode", func(args []any,
		kwargs map[string]any) any {
		data := string(pyToBytesOrStr(args[0]))
		out, err := base32Std.DecodeString(data)
		if err != nil {
			panic(pyExc("ValueError", "Incorrect padding"))
		}
		return out
	})
	pyModFunc(base64Mod, "b32hexencode", func(args []any,
		kwargs map[string]any) any {
		return []byte(base32Hex.EncodeToString(pyToBytes(args[0])))
	})
	pyModFunc(base64Mod, "b32hexdecode", func(args []any,
		kwargs map[string]any) any {
		out, err := base32Hex.DecodeString(
			string(pyToBytesOrStr(args[0])))
		if err != nil {
			panic(pyExc("ValueError", "Incorrect padding"))
		}
		return out
	})
	pyModFunc(base64Mod, "b85encode", func(args []any,
		kwargs map[string]any) any {
		return []byte(pyBase85Encode(pyToBytes(args[0]), false))
	})
	pyModFunc(base64Mod, "b85decode", func(args []any,
		kwargs map[string]any) any {
		return pyBase85Decode(pyToBytesOrStr(args[0]), false)
	})
	pyModFunc(base64Mod, "a85encode", func(args []any,
		kwargs map[string]any) any {
		foldSpaces := false
		if v, ok := kwargs["foldspaces"]; ok {
			foldSpaces = pyTruthy(v)
		}
		return []byte(pyAscii85Encode(pyToBytes(args[0]), foldSpaces))
	})
	pyModFunc(base64Mod, "a85decode", func(args []any,
		kwargs map[string]any) any {
		return pyAscii85Decode(pyToBytesOrStr(args[0]))
	})
	pyModFunc(base64Mod, "encodebytes", func(args []any,
		kwargs map[string]any) any {
		encoded := base64.StdEncoding.EncodeToString(
			pyToBytes(args[0]))
		var out []string
		for len(encoded) > 76 {
			out = append(out, encoded[:76])
			encoded = encoded[76:]
		}
		out = append(out, encoded)
		return []byte(strings.Join(out, "\n") + "\n")
	})
	pyModFunc(base64Mod, "decodebytes", func(args []any,
		kwargs map[string]any) any {
		data := strings.ReplaceAll(string(pyToBytesOrStr(args[0])),
			"\n", "")
		out, err := base64.StdEncoding.DecodeString(data)
		if err != nil {
			panic(pyExc("ValueError", "Invalid base64-encoded string"))
		}
		return out
	})

	binasciiMod := pyModuleOf("binascii")
	binErr := pySharedExcClass("binascii.Error", "Error", "ValueError")
	binasciiMod.attrs["Error"] = binErr
	pyModFunc(binasciiMod, "hexlify", func(args []any,
		kwargs map[string]any) any {
		return []byte(hex.EncodeToString(pyToBytes(args[0])))
	})
	pyModFunc(binasciiMod, "unhexlify", func(args []any,
		kwargs map[string]any) any {
		out, err := hex.DecodeString(string(pyToBytesOrStr(args[0])))
		if err != nil {
			panic(pyExc("ValueError", "Non-hexadecimal digit found"))
		}
		return out
	})
	pyModFunc(binasciiMod, "crc32", func(args []any,
		kwargs map[string]any) any {
		value := crc32.ChecksumIEEE(pyToBytes(args[0]))
		if len(args) > 1 {
			// 💡 続きの計算は簡略化（初期値との合成）
			value = crc32.Update(uint32(pyToInt64(args[1])),
				crc32.IEEETable, pyToBytes(args[0]))
		}
		return pyInt(int64(value))
	})
	pyModFunc(binasciiMod, "a2b_base64", func(args []any,
		kwargs map[string]any) any {
		out, err := base64.StdEncoding.DecodeString(
			string(pyToBytesOrStr(args[0])))
		if err != nil {
			panic(pyExc("ValueError", "Invalid base64-encoded string"))
		}
		return out
	})
	pyModFunc(binasciiMod, "b2a_base64", func(args []any,
		kwargs map[string]any) any {
		return []byte(base64.StdEncoding.EncodeToString(
			pyToBytes(args[0])) + "\n")
	})

	hashlibMod := pyModuleOf("hashlib")
	for _, name := range []string{
		"md5", "sha1", "sha224", "sha256", "sha384", "sha512",
		"sha3_224", "sha3_256", "sha3_384", "sha3_512",
		"shake_128", "shake_256", "blake2b", "blake2s",
	} {
		n := name
		pyModFunc(hashlibMod, n, func(args []any,
			kwargs map[string]any) any {
			var data []byte
			if len(args) > 0 && args[0] != nil {
				data = pyToBytes(args[0])
			}
			if v, ok := kwargs["data"]; ok {
				data = pyToBytes(v)
			}
			return &pyHashObj{name: n, data: data}
		})
	}
	pyModFunc(hashlibMod, "new", func(args []any,
		kwargs map[string]any) any {
		name := strings.ToLower(args[0].(string))
		var data []byte
		if len(args) > 1 && args[1] != nil {
			data = pyToBytes(args[1])
		}
		// 💡 対応確認
		pyHashDigest(name, nil, 1)
		return &pyHashObj{name: name, data: data}
	})
	pyModFunc(hashlibMod, "pbkdf2_hmac", func(args []any,
		kwargs map[string]any) any {
		name := args[0].(string)
		password := pyToBytes(args[1])
		salt := pyToBytes(args[2])
		iterations := int(pyToInt64(args[3]))
		dklen := pyHashDigestSize(name)
		if len(args) > 4 && args[4] != nil {
			dklen = int(pyToInt64(args[4]))
		}
		return pyPBKDF2(name, password, salt, iterations, dklen)
	})

	hmacMod := pyModuleOf("hmac")
	pyModFunc(hmacMod, "new", func(args []any,
		kwargs map[string]any) any {
		key := pyToBytes(args[0])
		var msg []byte
		if len(args) > 1 && args[1] != nil {
			msg = pyToBytes(args[1])
		}
		digestmod := "md5"
		if len(args) > 2 && args[2] != nil {
			if s, ok := args[2].(string); ok {
				digestmod = s
			} else if fn, ok := args[2].(*pyFunc); ok {
				// 💡 hashlib.sha256やlambda等のcallable
				probe := pyCall(fn, []any{[]byte{}}, nil)
				if h, ok := probe.(*pyHashObj); ok {
					digestmod = h.name
				} else {
					digestmod = fn.name
				}
			}
		}
		return &pyHMACObj{key: key, msg: msg, name: digestmod}
	})
	pyModFunc(hmacMod, "digest", func(args []any,
		kwargs map[string]any) any {
		key := pyToBytes(args[0])
		msg := pyToBytes(args[1])
		name := args[2].(string)
		return pyHMACDigest(key, msg, name)
	})
	pyModFunc(hmacMod, "compare_digest", func(args []any,
		kwargs map[string]any) any {
		a, b := args[0], args[1]
		if sa, ok := a.(string); ok {
			sb, ok := b.(string)
			if !ok {
				panic(pyExc("TypeError",
					"unsupported operand types(s) or combination of types"))
			}
			// 💡 ASCIIでない文字列はエラー
			for _, r := range sa + sb {
				if r > 127 {
					panic(pyExc("TypeError",
						"comparing strings with non-ASCII characters is not supported"))
				}
			}
			return sa == sb
		}
		return string(pyToBytes(a)) == string(pyToBytes(b))
	})

	zlibMod := pyModuleOf("zlib")
	pyModFunc(zlibMod, "crc32", func(args []any,
		kwargs map[string]any) any {
		value := crc32.ChecksumIEEE(pyToBytes(args[0]))
		if len(args) > 1 {
			value = crc32.Update(uint32(pyToInt64(args[1])),
				crc32.IEEETable, pyToBytes(args[0]))
		}
		return pyInt(int64(value))
	})
	pyModFunc(zlibMod, "adler32", func(args []any,
		kwargs map[string]any) any {
		value := adler32.Checksum(pyToBytes(args[0]))
		if len(args) > 1 {
			// 💡 続きの計算は簡略化
			value = adler32.Checksum(
				append([]byte{}, pyToBytes(args[0])...))
		}
		return pyInt(int64(value))
	})
	pyModFunc(zlibMod, "compress", func(args []any,
		kwargs map[string]any) any {
		return pyZlibCompress(pyToBytes(args[0]))
	})
	pyModFunc(zlibMod, "decompress", func(args []any,
		kwargs map[string]any) any {
		return pyZlibDecompress(pyToBytes(args[0]))
	})
}

type pyHMACObj struct {
	key, msg []byte
	name     string
}

func pyToBytesOrStr(v any) []byte {
	if s, ok := v.(string); ok {
		return []byte(s)
	}
	return pyToBytes(v)
}
func pyPBKDF2(name string, password, salt []byte, iterations,
	dklen int) []byte {
	hashLen := pyHashDigestSize(name)
	var out []byte
	block := 1
	for len(out) < dklen {
		msg := append(append([]byte{}, salt...),
			byte(block>>24), byte(block>>16), byte(block>>8),
			byte(block))
		u := pyHMACDigest(password, msg, name)
		t := append([]byte{}, u...)
		for i := 1; i < iterations; i++ {
			u = pyHMACDigest(password, u, name)
			for j := range t {
				t[j] ^= u[j]
			}
		}
		out = append(out, t...)
		block++
		_ = hashLen
	}
	return out[:dklen]
}

// 📌 その他のモジュール
func pyInitMiscModules() {
	// 💡 html
	htmlMod := pyModuleOf("html")
	pyModFunc(htmlMod, "escape", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "escape")
		quote := true
		if len(args) > 1 {
			quote = pyTruthy(args[1])
		}
		s = strings.ReplaceAll(s, "&", "&amp;")
		s = strings.ReplaceAll(s, "<", "&lt;")
		s = strings.ReplaceAll(s, ">", "&gt;")
		if quote {
			s = strings.ReplaceAll(s, "\"", "&quot;")
			s = strings.ReplaceAll(s, "'", "&#x27;")
		}
		return s
	})
	pyModFunc(htmlMod, "unescape", func(args []any,
		kwargs map[string]any) any {
		return html.UnescapeString(pyArgStr(args, 0, "unescape"))
	})

	// 💡 io
	ioMod := pyModuleOf("io")
	pyModFunc(ioMod, "StringIO", func(args []any,
		kwargs map[string]any) any {
		var data []byte
		newline := "\n"
		if len(args) > 0 && args[0] != nil {
			data = []byte(args[0].(string))
		}
		if len(args) > 1 && args[1] != nil {
			newline = args[1].(string)
		}
		if v, ok := kwargs["newline"]; ok && v != nil {
			newline = v.(string)
		}
		f := &pyFile{isMem: true, memData: data, encoding: "utf-8",
			errors: "strict", name: "<StringIO>", mode: "r+"}
		if newline == "" {
			n := ""
			f.newline = &n
		}
		return f
	})
	pyModFunc(ioMod, "BytesIO", func(args []any,
		kwargs map[string]any) any {
		var data []byte
		if len(args) > 0 && args[0] != nil {
			data = pyToBytes(args[0])
		}
		return &pyFile{isMem: true, memData: data, binary: true,
			name: "<BytesIO>", mode: "rb+"}
	})

	// 💡 secrets
	secretsMod := pyModuleOf("secrets")
	pyModFunc(secretsMod, "randbits", func(args []any,
		kwargs map[string]any) any {
		n := int(pyToInt64(args[0]))
		if n < 0 {
			panic(pyExc("ValueError",
				"number of bits must be non-negative"))
		}
		if n == 0 {
			return pyInt(0)
		}
		bytes := make([]byte, (n+7)/8)
		rand.Read(bytes)
		// 💡 余分なビットを落とす
		excess := len(bytes)*8 - n
		if excess > 0 {
			bytes[0] &= 0xFF >> excess
		}
		return new(big.Int).SetBytes(bytes)
	})
	pyModFunc(secretsMod, "token_bytes", func(args []any,
		kwargs map[string]any) any {
		n := 32
		if len(args) > 0 && args[0] != nil {
			n = int(pyToInt64(args[0]))
		}
		bytes := make([]byte, n)
		rand.Read(bytes)
		return bytes
	})
	pyModFunc(secretsMod, "token_hex", func(args []any,
		kwargs map[string]any) any {
		n := 32
		if len(args) > 0 && args[0] != nil {
			n = int(pyToInt64(args[0]))
		}
		bytes := make([]byte, n)
		rand.Read(bytes)
		return hex.EncodeToString(bytes)
	})
	pyModFunc(secretsMod, "choice", func(args []any,
		kwargs map[string]any) any {
		items := pyIterItems(args[0])
		bytes := make([]byte, 8)
		rand.Read(bytes)
		idx := int(new(big.Int).SetBytes(bytes).Int64()) %
			len(items)
		if idx < 0 {
			idx = -idx
		}
		return items[idx]
	})

	// 💡 time
	timeMod := pyModuleOf("time")
	pyModFunc(timeMod, "sleep", func(args []any,
		kwargs map[string]any) any {
		secs := pyToFloat(args[0])
		if secs < 0 {
			panic(pyExc("ValueError",
				"sleep length must be non-negative"))
		}
		// 💡 Ctrl-Cで中断できるよう細かく待つ
		deadline := time.Now().Add(
			time.Duration(secs * float64(time.Second)))
		for time.Now().Before(deadline) {
			if pyInterrupted() {
				panic(pyExc("KeyboardInterrupt", ""))
			}
			remaining := time.Until(deadline)
			if remaining > 50*time.Millisecond {
				remaining = 50 * time.Millisecond
			}
			time.Sleep(remaining)
		}
		return nil
	})
	pyModFunc(timeMod, "time", func(args []any,
		kwargs map[string]any) any {
		return float64(time.Now().UnixNano()) / 1e9
	})
	pyModFunc(timeMod, "monotonic", func(args []any,
		kwargs map[string]any) any {
		return float64(time.Now().UnixNano()) / 1e9
	})

	// 💡 unicodedata
	uniMod := pyModuleOf("unicodedata")
	uniMod.attrs["unidata_version"] = "15.0.0"
	pyModFunc(uniMod, "category", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "category")
		runes := []rune(s)
		if len(runes) != 1 {
			panic(pyExc("TypeError",
				"category() argument must be a unicode character"))
		}
		return pyCategory(runes[0])
	})
	pyModFunc(uniMod, "normalize", func(args []any,
		kwargs map[string]any) any {
		form := pyArgStr(args, 0, "normalize")
		if form != "NFC" && form != "NFD" && form != "NFKC" &&
			form != "NFKD" {
			panic(pyExc("ValueError", "invalid normalization form"))
		}
		return pyNormalize(form, pyArgStr(args, 1, "normalize"))
	})
	pyModFunc(uniMod, "combining", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "combining")
		return pyInt(int64(pyCombiningClass[[]rune(s)[0]]))
	})
	pyModFunc(uniMod, "is_normalized", func(args []any,
		kwargs map[string]any) any {
		form := pyArgStr(args, 0, "is_normalized")
		s := pyArgStr(args, 1, "is_normalized")
		return pyNormalize(form, s) == s
	})
	pyModFunc(uniMod, "decomposition", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "decomposition")
		r := []rune(s)[0]
		if d, ok := pyDecompCanonical[r]; ok {
			parts := make([]string, len(d))
			for i, e := range d {
				parts[i] = fmt.Sprintf("%04X", e)
			}
			return strings.Join(parts, " ")
		}
		if d, ok := pyDecompCompat[r]; ok {
			parts := make([]string, len(d))
			for i, e := range d {
				parts[i] = fmt.Sprintf("%04X", e)
			}
			return "<compat> " + strings.Join(parts, " ")
		}
		return ""
	})

	// 💡 urllib.parse
	parseMod := pyModuleOf("urllib.parse")
	pyModFunc(parseMod, "quote", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "quote")
		safe := "/"
		if len(args) > 1 {
			safe = pyArgStr(args, 1, "quote")
		}
		return pyURLQuote(s, safe, false)
	})
	pyModFunc(parseMod, "quote_plus", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "quote_plus")
		safe := ""
		if len(args) > 1 {
			safe = pyArgStr(args, 1, "quote_plus")
		}
		return pyURLQuote(s, safe, true)
	})
	pyModFunc(parseMod, "unquote", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "unquote")
		out, err := url.PathUnescape(s)
		if err != nil {
			return s
		}
		return out
	})
	pyModFunc(parseMod, "unquote_plus", func(args []any,
		kwargs map[string]any) any {
		s := pyArgStr(args, 0, "unquote_plus")
		out, err := url.QueryUnescape(s)
		if err != nil {
			return s
		}
		return out
	})

	// 💡 decimal
	decimalMod := pyModuleOf("decimal")
	for _, name := range []string{
		"ROUND_HALF_UP", "ROUND_HALF_DOWN", "ROUND_HALF_EVEN",
		"ROUND_UP", "ROUND_DOWN", "ROUND_CEILING", "ROUND_FLOOR",
		"ROUND_05UP",
	} {
		decimalMod.attrs[name] = name
	}
	decimalMod.attrs["Decimal"] = &pyFunc{name: "Decimal",
		fn: func(args []any, kwargs map[string]any) any {
			if len(args) == 0 {
				return &pyDecimal{coeff: big.NewInt(0)}
			}
			switch x := args[0].(type) {
			case string:
				return pyDecimalFromString(x)
			case *big.Int:
				return pyDecimalFromInt(x)
			case float64:
				return pyDecimalFromFloat(x)
			case bool:
				if x {
					return pyDecimalFromInt(big.NewInt(1))
				}
				return pyDecimalFromInt(big.NewInt(0))
			case *pyDecimal:
				return x
			case *pyTuple:
				// 💡 (sign, digits, exponent)
				sign := pyToInt64(x.items[0])
				digits := pyIterItems(x.items[1])
				coeff := big.NewInt(0)
				for _, d := range digits {
					coeff.Mul(coeff, big.NewInt(10))
					coeff.Add(coeff, pyToBig(d))
				}
				exp := int(pyToInt64(x.items[2]))
				return &pyDecimal{neg: sign != 0, coeff: coeff,
					exp: exp}
			}
			panic(pyExc("TypeError",
				"conversion from "+pyTypeName(args[0])+
					" to Decimal is not supported"))
		}}
	decimalMod.attrs["localcontext"] = &pyFunc{
		name: "localcontext",
		fn: func(args []any, kwargs map[string]any) any {
			return &pyLocalContext{prevPrec: pyDecimalPrec}
		}}
	decimalMod.attrs["getcontext"] = &pyFunc{
		name: "getcontext",
		fn: func(args []any, kwargs map[string]any) any {
			return &pyLocalContext{prevPrec: pyDecimalPrec,
				isGlobal: true}
		}}

	// 💡 pathlib
	pathlibMod := pyModuleOf("pathlib")
	pathlibMod.attrs["Path"] = &pyFunc{name: "Path",
		fn: func(args []any, kwargs map[string]any) any {
			if len(args) == 0 {
				return &pyPath{s: "."}
			}
			result := pyToPath(args[0])
			for _, a := range args[1:] {
				result = pyPathJoin(result, pyToPath(a).s)
			}
			return result
		}}
	pathlibMod.attrs["PosixPath"] = pathlibMod.attrs["Path"]
	pathlibMod.attrs["PurePath"] = pathlibMod.attrs["Path"]
	pathlibMod.attrs["PurePosixPath"] = pathlibMod.attrs["Path"]

	// 💡 difflib
	difflibMod := pyModuleOf("difflib")
	difflibMod.attrs["SequenceMatcher"] = &pyFunc{
		name: "SequenceMatcher",
		fn: func(args []any, kwargs map[string]any) any {
			// 💡 (isjunk, a, b)
			var a, b string
			if len(args) > 1 {
				a = pyStr(args[1])
			}
			if len(args) > 2 {
				b = pyStr(args[2])
			}
			return &pySeqMatcher{a: a, b: b}
		}}
	pyModFunc(difflibMod, "get_close_matches", func(args []any,
		kwargs map[string]any) any {
		word := pyArgStr(args, 0, "get_close_matches")
		var out []any
		for _, e := range pyIterItems(args[1]) {
			s := e.(string)
			ratio := pySeqRatio(word, s)
			if ratio >= 0.6 {
				out = append(out, s)
			}
		}
		return &pyList{items: out}
	})

	// 💡 型注釈用モジュール（実体は使われない）
	for _, name := range []string{
		"collections.abc", "typing", "dataclasses", "enum",
	} {
		pyModuleOf(name)
	}
	// 💡 importlib.metadata（版数は単体実行系の版を返す）
	metadataMod := pyModuleOf("importlib.metadata")
	metadataMod.attrs["PackageNotFoundError"] = func() *pyClass {
		if c, ok := pyExcClasses["PackageNotFoundError"]; ok {
			return c
		}
		return pyDefineExc("PackageNotFoundError", "ModuleNotFoundError")
	}()
	pyModFunc(metadataMod, "version", func(args []any,
		kwargs map[string]any) any {
		return pyVersion
	})
}

type pyLocalContext struct {
	prevPrec int
	isGlobal bool
}
type pySeqMatcher struct{ a, b string }

func pyURLQuote(s, safe string, plus bool) string {
	var b strings.Builder
	for _, c := range []byte(s) {
		switch {
		case c >= 'A' && c <= 'Z' || c >= 'a' && c <= 'z' ||
			c >= '0' && c <= '9' || c == '_' || c == '.' ||
			c == '-' || c == '~':
			b.WriteByte(c)
		case c == ' ' && plus:
			b.WriteByte('+')
		case strings.ContainsRune(safe, rune(c)):
			b.WriteByte(c)
		default:
			fmt.Fprintf(&b, "%%%02X", c)
		}
	}
	return b.String()
}

// 💡 Base85 / Ascii85
const pyB85Alphabet = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ" +
	"abcdefghijklmnopqrstuvwxyz!#$%&()*+-;<=>?@^_`{|}~"

func pyBase85Encode(data []byte, _ bool) string {
	var out []byte
	for i := 0; i < len(data); i += 4 {
		chunk := data[i:]
		n := len(chunk)
		if n > 4 {
			n = 4
		}
		var value uint32
		for j := 0; j < 4; j++ {
			value <<= 8
			if j < n {
				value |= uint32(chunk[j])
			}
		}
		var encoded [5]byte
		for j := 4; j >= 0; j-- {
			encoded[j] = pyB85Alphabet[value%85]
			value /= 85
		}
		out = append(out, encoded[:n+1]...)
	}
	return string(out)
}
func pyBase85Decode(data []byte, _ bool) []byte {
	// 💡 空白を除く
	var cleaned []byte
	for _, c := range data {
		if c != ' ' && c != '\t' && c != '\n' && c != '\r' {
			cleaned = append(cleaned, c)
		}
	}
	var out []byte
	for i := 0; i < len(cleaned); i += 5 {
		chunk := cleaned[i:]
		n := len(chunk)
		if n > 5 {
			n = 5
		}
		if n == 1 {
			panic(pyExc("ValueError", "b85decode error"))
		}
		var value uint64
		for j := 0; j < 5; j++ {
			value *= 85
			if j < n {
				idx := strings.IndexByte(pyB85Alphabet, chunk[j])
				if idx < 0 {
					panic(pyExc("ValueError", "b85decode error"))
				}
				value += uint64(idx)
			} else {
				value += 84
			}
		}
		if value > 0xFFFFFFFF {
			panic(pyExc("ValueError", "b85decode error"))
		}
		var decoded [4]byte
		for j := 3; j >= 0; j-- {
			decoded[j] = byte(value)
			value >>= 8
		}
		out = append(out, decoded[:n-1]...)
	}
	return out
}
func pyAscii85Encode(data []byte, foldSpaces bool) string {
	var out []byte
	for i := 0; i < len(data); i += 4 {
		chunk := data[i:]
		n := len(chunk)
		if n > 4 {
			n = 4
		}
		var value uint32
		for j := 0; j < 4; j++ {
			value <<= 8
			if j < n {
				value |= uint32(chunk[j])
			}
		}
		if n == 4 && value == 0 {
			out = append(out, 'z')
			continue
		}
		if foldSpaces && n == 4 && value == 0x20202020 {
			out = append(out, 'y')
			continue
		}
		var encoded [5]byte
		for j := 4; j >= 0; j-- {
			encoded[j] = byte(value%85) + 33
			value /= 85
		}
		out = append(out, encoded[:n+1]...)
	}
	return string(out)
}
func pyAscii85Decode(data []byte) []byte {
	var cleaned []byte
	for _, c := range data {
		if c != ' ' && c != '\t' && c != '\n' && c != '\r' {
			cleaned = append(cleaned, c)
		}
	}
	var out []byte
	i := 0
	for i < len(cleaned) {
		if cleaned[i] == 'z' {
			out = append(out, 0, 0, 0, 0)
			i++
			continue
		}
		if cleaned[i] == 'y' {
			out = append(out, ' ', ' ', ' ', ' ')
			i++
			continue
		}
		chunk := cleaned[i:]
		n := len(chunk)
		if n > 5 {
			n = 5
		}
		if n == 1 {
			panic(pyExc("ValueError", "a85decode error"))
		}
		var value uint64
		for j := 0; j < 5; j++ {
			value *= 85
			if j < n {
				if chunk[j] < 33 || chunk[j] > 117 {
					panic(pyExc("ValueError", "a85decode error"))
				}
				value += uint64(chunk[j] - 33)
			} else {
				value += 84
			}
		}
		if value > 0xFFFFFFFF {
			panic(pyExc("ValueError", "a85decode error"))
		}
		var decoded [4]byte
		for j := 3; j >= 0; j-- {
			decoded[j] = byte(value)
			value >>= 8
		}
		out = append(out, decoded[:n-1]...)
		i += n
	}
	return out
}
