// 📌 標準ライブラリ由来の値の属性
package main

import (
	"encoding/hex"
	"os"
	"strings"
)

// 💡 pyAttrの後段で使う追加属性
func pyAttrExtra(obj any, name string) (any, bool) {
	switch x := obj.(type) {
	case *pyHashObj:
		return pyHashAttr(x, name)
	case *pyHMACObj:
		return pyHMACAttr(x, name)
	case *pyCSVReader:
		return pyCSVReaderAttr(x, name)
	case *pyCSVWriter:
		return pyCSVWriterAttr(x, name)
	case *pyLocalContext:
		switch name {
		case "prec":
			return pyInt(int64(pyDecimalPrec)), true
		case "__enter__":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				x.prevPrec = pyDecimalPrec
				return x
			}), true
		case "__exit__":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				if !x.isGlobal {
					pyDecimalPrec = x.prevPrec
				}
				return false
			}), true
		}
	case *pySeqMatcher:
		switch name {
		case "ratio":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				return pySeqRatio(x.a, x.b)
			}), true
		case "quick_ratio":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				// 💡 文字種の重なりによる上限近似
				counts := map[rune]int{}
				for _, r := range x.b {
					counts[r]++
				}
				matches := 0
				for _, r := range x.a {
					if counts[r] > 0 {
						counts[r]--
						matches++
					}
				}
				total := len([]rune(x.a)) + len([]rune(x.b))
				if total == 0 {
					return 1.0
				}
				return 2.0 * float64(matches) / float64(total)
			}), true
		case "real_quick_ratio":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				la, lb := len([]rune(x.a)), len([]rune(x.b))
				if la+lb == 0 {
					return 1.0
				}
				shorter := la
				if lb < shorter {
					shorter = lb
				}
				return 2.0 * float64(shorter) / float64(la+lb)
			}), true
		case "set_seqs", "set_seq1", "set_seq2":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				if name != "set_seq2" && len(args) > 0 {
					x.a = pyStr(args[0])
				}
				if name == "set_seqs" && len(args) > 1 {
					x.b = pyStr(args[1])
				}
				if name == "set_seq2" && len(args) > 0 {
					x.b = pyStr(args[0])
				}
				return nil
			}), true
		}
	case *pyTimeTuple:
		names := []string{"tm_year", "tm_mon", "tm_mday", "tm_hour",
			"tm_min", "tm_sec", "tm_wday", "tm_yday", "tm_isdst"}
		for i, n := range names {
			if n == name && i < len(x.items) {
				return x.items[i], true
			}
		}
	case *pyTimezone:
		switch name {
		case "utcoffset":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				return &pyDelta{
					micros: pyInt(int64(x.offsetMinutes) * 60000000)}
			}), true
		case "tzname":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				if x.offsetMinutes == 0 {
					return "UTC"
				}
				sign := "+"
				minutes := x.offsetMinutes
				if minutes < 0 {
					sign = "-"
					minutes = -minutes
				}
				return "UTC" + sign +
					pad2(minutes/60) + ":" + pad2(minutes%60)
			}), true
		case "dst":
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				return nil
			}), true
		}
	case *pyNamedTuple:
		for i, n := range x.names {
			if n == name {
				return x.items[i], true
			}
		}
		if name == "count" || name == "index" {
			return pyAttr(&pyTuple{items: x.items}, name), true
		}
	case *pyNamespace:
		if v, ok := x.attrs[name]; ok {
			return v, true
		}
	case *pyArgParser:
		return pyArgParserAttr(x, name)
	case *pySubparsersAction:
		if name == "add_parser" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				subName := args[0].(string)
				help := ""
				if v, ok := kwargs["help"]; ok && v != nil {
					help = v.(string)
				}
				epilog := ""
				if v, ok := kwargs["epilog"]; ok && v != nil {
					epilog = v.(string)
				}
				description := ""
				if v, ok := kwargs["description"]; ok && v != nil {
					description = v.(string)
				}
				sub := pyNewArgParser(
					x.parser.prog+" "+subName, description, epilog)
				// 💡 一覧表示にはhelpを使う（descriptionとは別）
				sub.helpText = help
				x.action.subParsers[subName] = sub
				x.action.subOrder = append(x.action.subOrder, subName)
				return sub
			}), true
		}
	case *pyMutexGroup:
		if name == "add_argument" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				x.parser.addArgument(args, kwargs, x.index)
				return nil
			}), true
		}
	case *pyFunc:
		// 💡 datetime / date / timeクラスのクラスメソッド
		if x.name == "datetime" || x.name == "date" ||
			x.name == "time" {
			if v, ok := pyDatetimeClassAttr(name); ok {
				// 💡 date.todayは日付のみ、datetime.todayは日時
				if name == "today" && x.name == "datetime" {
					return pyBoundMethod(name, func(args []any,
						kwargs map[string]any) any {
						return pyNowDateTime()
					}), true
				}
				return v, true
			}
		}
		if x.name == "Path" {
			switch name {
			case "cwd":
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					cwd, err := os.Getwd()
					if err != nil {
						panic(pyOSError(err, ""))
					}
					return &pyPath{s: cwd}
				}), true
			case "home":
				return pyBoundMethod(name, func(args []any,
					kwargs map[string]any) any {
					home, err := os.UserHomeDir()
					if err != nil {
						panic(pyOSError(err, ""))
					}
					return &pyPath{s: home}
				}), true
			}
		}
		if x.name == "Decimal" && name == "from_float" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				return pyDecimalFromFloat(pyToFloat(args[0]))
			}), true
		}
		if name == "__name__" {
			return x.name, true
		}
	case *pyIter:
		if name == "__next__" || name == "__iter__" {
			return pyBoundMethod(name, func(args []any,
				kwargs map[string]any) any {
				if name == "__iter__" {
					return x
				}
				return pyNext(x)
			}), true
		}
	}
	return nil, false
}

func pad2(n int) string {
	s := itoa(n)
	if len(s) < 2 {
		return "0" + s
	}
	return s
}
func itoa(n int) string {
	if n == 0 {
		return "0"
	}
	neg := n < 0
	if neg {
		n = -n
	}
	var digits []byte
	for n > 0 {
		digits = append([]byte{byte('0' + n%10)}, digits...)
		n /= 10
	}
	if neg {
		return "-" + string(digits)
	}
	return string(digits)
}

// 📌 ハッシュオブジェクト
func pyHashAttr(x *pyHashObj, name string) (any, bool) {
	switch name {
	case "name":
		return x.name, true
	case "digest_size":
		return pyInt(int64(pyHashDigestSize(x.name))), true
	case "block_size":
		return pyInt(int64(pyHashBlockSize(x.name))), true
	case "update":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			x.data = append(x.data, pyToBytes(args[0])...)
			return nil
		}), true
	case "digest":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			length := 0
			if len(args) > 0 {
				length = int(pyToInt64(args[0]))
			}
			return x.digest(length)
		}), true
	case "hexdigest":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			length := 0
			if len(args) > 0 {
				length = int(pyToInt64(args[0]))
			}
			return hex.EncodeToString(x.digest(length))
		}), true
	case "copy":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return &pyHashObj{name: x.name,
				data: append([]byte{}, x.data...)}
		}), true
	}
	return nil, false
}
func pyHMACAttr(x *pyHMACObj, name string) (any, bool) {
	switch name {
	case "name":
		return "hmac-" + x.name, true
	case "digest_size":
		return pyInt(int64(pyHashDigestSize(x.name))), true
	case "block_size":
		return pyInt(int64(pyHashBlockSize(x.name))), true
	case "update":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			x.msg = append(x.msg, pyToBytes(args[0])...)
			return nil
		}), true
	case "digest":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyHMACDigest(x.key, x.msg, x.name)
		}), true
	case "hexdigest":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return hex.EncodeToString(
				pyHMACDigest(x.key, x.msg, x.name))
		}), true
	case "copy":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return &pyHMACObj{key: x.key,
				msg: append([]byte{}, x.msg...), name: x.name}
		}), true
	}
	return nil, false
}

// 📌 CSV
func pyCSVReaderAttr(x *pyCSVReader, name string) (any, bool) {
	switch name {
	case "line_num":
		return pyInt(int64(x.lineNum)), true
	case "__iter__":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return x
		}), true
	case "__next__":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return pyCSVNext(x)
		}), true
	}
	return nil, false
}
func pyCSVWriterAttr(x *pyCSVWriter, name string) (any, bool) {
	delimiter := ","
	lineterminator := "\r\n"
	quoting := 0 // 💡 QUOTE_MINIMAL
	if v, ok := x.kwargs["delimiter"]; ok {
		delimiter = v.(string)
	}
	if v, ok := x.kwargs["lineterminator"]; ok {
		lineterminator = v.(string)
	}
	if v, ok := x.kwargs["quoting"]; ok {
		quoting = int(pyToInt64(v))
	}
	formatRow := func(row any) string {
		var fields []string
		for _, e := range pyIterItems(row) {
			if e == nil {
				fields = append(fields, "")
				continue
			}
			s := pyStr(e)
			needQuote := quoting == 1 ||
				strings.Contains(s, delimiter) ||
				strings.ContainsAny(s, "\"\r\n")
			if quoting == 3 {
				needQuote = false
			}
			if needQuote {
				s = "\"" + strings.ReplaceAll(s, "\"", "\"\"") + "\""
			}
			fields = append(fields, s)
		}
		return strings.Join(fields, delimiter) + lineterminator
	}
	switch name {
	case "writerow":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			text := formatRow(args[0])
			pyCall(pyAttr(x.file, "write"), []any{text}, nil)
			return pyInt(int64(len(text)))
		}), true
	case "writerows":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			for _, row := range pyIterItems(args[0]) {
				text := formatRow(row)
				pyCall(pyAttr(x.file, "write"), []any{text}, nil)
			}
			return nil
		}), true
	}
	return nil, false
}
