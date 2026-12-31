// 📌 Pythonの文字列メソッドと書式化
package main

import (
	"fmt"
	"math"
	"math/big"
	"strconv"
	"strings"
	"unicode/utf8"
)

// 💡 引数の取り出し補助
func pyArgStr(args []any, i int, method string) string {
	if i >= len(args) {
		panic(pyExc("TypeError", method+"() missing argument"))
	}
	s, ok := args[i].(string)
	if !ok {
		panic(pyExc("TypeError", method+"() argument must be str, not "+
			pyTypeName(args[i])))
	}
	return s
}
func pyArgInt(args []any, i int, method string) int {
	if i >= len(args) {
		panic(pyExc("TypeError", method+"() missing argument"))
	}
	if !pyIsInt(args[i]) {
		panic(pyExc("TypeError", method+"() argument must be int, not "+
			pyTypeName(args[i])))
	}
	return int(pyToInt64(args[i]))
}
func pyOptInt(args []any, i int, def int, method string) int {
	if i >= len(args) || args[i] == nil {
		return def
	}
	return pyArgInt(args, i, method)
}

func pyRunes(s string) []rune { return []rune(s) }

// 💡 部分文字列の開始・終了位置をPython流に丸める
func pyAdjustIndices(start, end, length int) (int, int) {
	if end > length {
		end = length
	} else if end < 0 {
		end += length
		if end < 0 {
			end = 0
		}
	}
	if start < 0 {
		start += length
		if start < 0 {
			start = 0
		}
	}
	return start, end
}

// 📌 文字列メソッド
func pyStrMethod(s, name string, args []any, kwargs map[string]any) (any, bool) {
	runes := pyRunes(s)
	switch name {
	case "upper":
		return pyStrUpper(s), true
	case "lower":
		return pyStrLower(s), true
	case "casefold":
		return pyStrCasefold(s), true
	case "title":
		return pyStrTitle(s), true
	case "capitalize":
		if len(runes) == 0 {
			return s, true
		}
		return pyCharTitle(runes[0]) + pyStrLower(string(runes[1:])), true
	case "swapcase":
		var b strings.Builder
		for _, r := range runes {
			if pyIsLowerRune(r) {
				b.WriteString(pyCharUpper(r))
			} else if pyIsUpperRune(r) {
				b.WriteString(pyCharLower(r))
			} else {
				b.WriteRune(r)
			}
		}
		return b.String(), true
	case "strip", "lstrip", "rstrip":
		var chars map[rune]bool
		if len(args) > 0 && args[0] != nil {
			chars = map[rune]bool{}
			for _, r := range pyArgStr(args, 0, name) {
				chars[r] = true
			}
		}
		match := func(r rune) bool {
			if chars != nil {
				return chars[r]
			}
			return pyIsSpaceRune(r)
		}
		lo, hi := 0, len(runes)
		if name != "rstrip" {
			for lo < hi && match(runes[lo]) {
				lo++
			}
		}
		if name != "lstrip" {
			for hi > lo && match(runes[hi-1]) {
				hi--
			}
		}
		return string(runes[lo:hi]), true
	case "split", "rsplit":
		maxsplit := -1
		var sep *string
		if len(args) > 0 && args[0] != nil {
			v := pyArgStr(args, 0, name)
			if v == "" {
				panic(pyExc("ValueError", "empty separator"))
			}
			sep = &v
		}
		if len(args) > 1 {
			maxsplit = pyArgInt(args, 1, name)
		}
		if v, ok := kwargs["maxsplit"]; ok {
			maxsplit = int(pyToInt64(v))
		}
		parts := pySplitStr(s, sep, maxsplit, name == "rsplit")
		return pyStrList(parts), true
	case "splitlines":
		keep := len(args) > 0 && pyTruthy(args[0])
		return pyStrList(pySplitLines(s, keep)), true
	case "join":
		if len(args) < 1 {
			panic(pyExc("TypeError", "join() missing argument"))
		}
		items := pyIterItems(args[0])
		parts := make([]string, len(items))
		for i, e := range items {
			str, ok := e.(string)
			if !ok {
				panic(pyExc("TypeError", fmt.Sprintf(
					"sequence item %d: expected str instance, %s found",
					i, pyTypeName(e))))
			}
			parts[i] = str
		}
		return strings.Join(parts, s), true
	case "replace":
		old := pyArgStr(args, 0, name)
		newStr := pyArgStr(args, 1, name)
		count := -1
		if len(args) > 2 {
			count = pyArgInt(args, 2, name)
		}
		if old == "" {
			// 💡 空文字列の置換は各文字の間へ挿入する
			var b strings.Builder
			done := 0
			for _, r := range runes {
				if count < 0 || done < count {
					b.WriteString(newStr)
					done++
				}
				b.WriteRune(r)
			}
			if count < 0 || done < count {
				b.WriteString(newStr)
			}
			return b.String(), true
		}
		if count < 0 {
			return strings.ReplaceAll(s, old, newStr), true
		}
		return strings.Replace(s, old, newStr, count), true
	case "startswith", "endswith":
		start := pyOptInt(args, 1, 0, name)
		end := pyOptInt(args, 2, len(runes), name)
		start, end = pyAdjustIndices(start, end, len(runes))
		if start > end {
			// 💡 Pythonは空の範囲として扱い、空文字列だけ一致する
			sub := ""
			_ = sub
			return pyHasAffix("", args[0], name == "startswith"), true
		}
		sub := string(runes[start:end])
		return pyHasAffix(sub, args[0], name == "startswith"), true
	case "find", "rfind", "index", "rindex", "count":
		sub := pyArgStr(args, 0, name)
		start := pyOptInt(args, 1, 0, name)
		end := pyOptInt(args, 2, len(runes), name)
		start, end = pyAdjustIndices(start, end, len(runes))
		hay := ""
		if start <= end {
			hay = string(runes[start:end])
		}
		switch name {
		case "count":
			if sub == "" {
				if start > end {
					return pyInt(0), true
				}
				return pyInt(int64(utf8.RuneCountInString(hay) + 1)), true
			}
			return pyInt(int64(strings.Count(hay, sub))), true
		case "find", "index":
			idx := strings.Index(hay, sub)
			if idx < 0 {
				if name == "index" {
					panic(pyExc("ValueError", "substring not found"))
				}
				return pyInt(-1), true
			}
			return pyInt(int64(start + utf8.RuneCountInString(hay[:idx]))), true
		default:
			idx := strings.LastIndex(hay, sub)
			if idx < 0 {
				if name == "rindex" {
					panic(pyExc("ValueError", "substring not found"))
				}
				return pyInt(-1), true
			}
			return pyInt(int64(start + utf8.RuneCountInString(hay[:idx]))), true
		}
	case "partition", "rpartition":
		sep := pyArgStr(args, 0, name)
		if sep == "" {
			panic(pyExc("ValueError", "empty separator"))
		}
		var idx int
		if name == "partition" {
			idx = strings.Index(s, sep)
			if idx < 0 {
				return &pyTuple{items: []any{s, "", ""}}, true
			}
		} else {
			idx = strings.LastIndex(s, sep)
			if idx < 0 {
				return &pyTuple{items: []any{"", "", s}}, true
			}
		}
		return &pyTuple{items: []any{s[:idx], sep, s[idx+len(sep):]}}, true
	case "removeprefix":
		p := pyArgStr(args, 0, name)
		return strings.TrimPrefix(s, p), true
	case "removesuffix":
		p := pyArgStr(args, 0, name)
		return strings.TrimSuffix(s, p), true
	case "center", "ljust", "rjust":
		width := pyArgInt(args, 0, name)
		fill := " "
		if len(args) > 1 {
			fill = pyArgStr(args, 1, name)
			if utf8.RuneCountInString(fill) != 1 {
				panic(pyExc("TypeError",
					"The fill character must be exactly one character long"))
			}
		}
		n := len(runes)
		if width <= n {
			return s, true
		}
		pad := width - n
		switch name {
		case "ljust":
			return s + strings.Repeat(fill, pad), true
		case "rjust":
			return strings.Repeat(fill, pad) + s, true
		default:
			left := pad/2 + (pad & width & 1)
			return strings.Repeat(fill, left) + s +
				strings.Repeat(fill, pad-left), true
		}
	case "zfill":
		width := pyArgInt(args, 0, name)
		n := len(runes)
		if width <= n {
			return s, true
		}
		if n > 0 && (runes[0] == '+' || runes[0] == '-') {
			return string(runes[0]) + strings.Repeat("0", width-n) +
				string(runes[1:]), true
		}
		return strings.Repeat("0", width-n) + s, true
	case "expandtabs":
		tabsize := 8
		if len(args) > 0 {
			tabsize = pyArgInt(args, 0, name)
		}
		var b strings.Builder
		col := 0
		for _, r := range runes {
			switch r {
			case '\t':
				if tabsize > 0 {
					n := tabsize - col%tabsize
					b.WriteString(strings.Repeat(" ", n))
					col += n
				}
			case '\n', '\r':
				b.WriteRune(r)
				col = 0
			default:
				b.WriteRune(r)
				col++
			}
		}
		return b.String(), true
	case "isalpha", "isdigit", "isdecimal", "isnumeric", "isalnum",
		"isspace", "islower", "isupper", "istitle", "isidentifier",
		"isprintable", "isascii":
		return pyStrPredicate(s, name), true
	case "encode":
		enc := "utf-8"
		if len(args) > 0 {
			enc = pyArgStr(args, 0, name)
		}
		errors := "strict"
		if len(args) > 1 {
			errors = pyArgStr(args, 1, name)
		}
		return pyEncodeStr(s, enc, errors), true
	case "format":
		return pyStrFormat(s, args, kwargs), true
	case "format_map":
		if len(args) < 1 {
			panic(pyExc("TypeError", "format_map() missing argument"))
		}
		d, ok := args[0].(*pyDict)
		if !ok {
			panic(pyExc("TypeError", "format_map() argument must be a dict"))
		}
		kw := map[string]any{}
		for _, k := range d.keys {
			if ks, ok := k.(string); ok {
				kw[ks] = d.vals[pyKeyID(k)]
			}
		}
		return pyStrFormat(s, nil, kw), true
	}
	return nil, false
}

func pyHasAffix(sub string, affix any, prefix bool) bool {
	switch a := affix.(type) {
	case string:
		if prefix {
			return strings.HasPrefix(sub, a)
		}
		return strings.HasSuffix(sub, a)
	case *pyTuple:
		for _, e := range a.items {
			if pyHasAffix(sub, e, prefix) {
				return true
			}
		}
		return false
	}
	panic(pyExc("TypeError", "startswith first arg must be str or a tuple of str"))
}

func pyStrList(parts []string) *pyList {
	items := make([]any, len(parts))
	for i, p := range parts {
		items[i] = p
	}
	return &pyList{items: items}
}

// 💡 Pythonのsplit（区切りなしは空白列で分割し空要素を除く）
func pySplitStr(s string, sep *string, maxsplit int, right bool) []string {
	if sep == nil {
		// 💡 空白分割
		runes := pyRunes(s)
		if !right {
			var parts []string
			i := 0
			for i < len(runes) {
				for i < len(runes) && pyIsSpaceRune(runes[i]) {
					i++
				}
				if i >= len(runes) {
					break
				}
				if maxsplit >= 0 && len(parts) == maxsplit {
					parts = append(parts, string(runes[i:]))
					return parts
				}
				j := i
				for j < len(runes) && !pyIsSpaceRune(runes[j]) {
					j++
				}
				parts = append(parts, string(runes[i:j]))
				i = j
			}
			return parts
		}
		var parts []string
		i := len(runes)
		for i > 0 {
			for i > 0 && pyIsSpaceRune(runes[i-1]) {
				i--
			}
			if i <= 0 {
				break
			}
			if maxsplit >= 0 && len(parts) == maxsplit {
				parts = append([]string{string(runes[:i])}, parts...)
				return parts
			}
			j := i
			for j > 0 && !pyIsSpaceRune(runes[j-1]) {
				j--
			}
			parts = append([]string{string(runes[j:i])}, parts...)
			i = j
		}
		return parts
	}
	if maxsplit < 0 {
		return strings.Split(s, *sep)
	}
	if right {
		parts := strings.Split(s, *sep)
		if len(parts) <= maxsplit+1 {
			return parts
		}
		head := strings.Join(parts[:len(parts)-maxsplit], *sep)
		return append([]string{head}, parts[len(parts)-maxsplit:]...)
	}
	return strings.SplitN(s, *sep, maxsplit+1)
}

// 💡 Pythonのsplitlines（多種の行境界）
func pySplitLines(s string, keep bool) []string {
	runes := pyRunes(s)
	var parts []string
	start := 0
	i := 0
	for i < len(runes) {
		r := runes[i]
		if r == '\r' || r == '\n' || r == '\v' || r == '\f' ||
			r == 0x1c || r == 0x1d || r == 0x1e || r == 0x85 ||
			r == 0x2028 || r == 0x2029 {
			end := i + 1
			if r == '\r' && end < len(runes) && runes[end] == '\n' {
				end++
			}
			if keep {
				parts = append(parts, string(runes[start:end]))
			} else {
				parts = append(parts, string(runes[start:i]))
			}
			start = end
			i = end
			continue
		}
		i++
	}
	if start < len(runes) {
		parts = append(parts, string(runes[start:]))
	}
	return parts
}

// 📌 書式化（format() / f-string / str.format の共通部）
// 💡 書式指定 [[fill]align][sign][#][0][width][grouping][.prec][type]
func pyFormatValue(v any, spec string) string {
	if spec == "" {
		return pyStr(v)
	}
	// 💡 日時・Decimalは専用処理
	if d, ok := v.(*pyDateTime); ok {
		return d.strftime(spec)
	}
	if d, ok := v.(*pyDecimal); ok {
		return d.format(spec)
	}
	fill, align, sign, alt, zero, width, grouping, prec, typ :=
		pyParseFormatSpec(spec)
	_ = grouping
	switch typ {
	case "s", "":
		if typ == "s" || typ == "" {
			if _, isStr := v.(string); isStr || typ == "s" {
				text := pyStr(v)
				if prec >= 0 {
					r := pyRunes(text)
					if prec < len(r) {
						text = string(r[:prec])
					}
				}
				if align == 0 {
					align = '<'
				}
				return pyPad(text, width, fill, align, "")
			}
		}
	}
	// 💡 数値書式
	if pyIsNumber(v) {
		return pyFormatNumber(v, fill, align, sign, alt, zero, width,
			grouping, prec, typ)
	}
	panic(pyExc("ValueError", "Unknown format code '"+typ+
		"' for object of type '"+pyTypeName(v)+"'"))
}

func pyParseFormatSpec(spec string) (fill rune, align byte, sign byte,
	alt, zero bool, width int, grouping byte, prec int, typ string) {
	runes := pyRunes(spec)
	i := 0
	fill = ' '
	prec = -1
	// 💡 [[fill]align]
	if len(runes) >= 2 && strings.ContainsRune("<>^=", runes[1]) {
		fill = runes[0]
		align = byte(runes[1])
		i = 2
	} else if len(runes) >= 1 && strings.ContainsRune("<>^=", runes[0]) {
		align = byte(runes[0])
		i = 1
	}
	if i < len(runes) && strings.ContainsRune("+- ", runes[i]) {
		sign = byte(runes[i])
		i++
	}
	if i < len(runes) && runes[i] == '#' {
		alt = true
		i++
	}
	if i < len(runes) && runes[i] == '0' {
		zero = true
		i++
	}
	start := i
	for i < len(runes) && runes[i] >= '0' && runes[i] <= '9' {
		i++
	}
	if i > start {
		width, _ = strconv.Atoi(string(runes[start:i]))
	}
	if i < len(runes) && (runes[i] == ',' || runes[i] == '_') {
		grouping = byte(runes[i])
		i++
	}
	if i < len(runes) && runes[i] == '.' {
		i++
		start = i
		for i < len(runes) && runes[i] >= '0' && runes[i] <= '9' {
			i++
		}
		if i == start {
			panic(pyExc("ValueError", "Format specifier missing precision"))
		}
		prec, _ = strconv.Atoi(string(runes[start:i]))
	}
	if i < len(runes) {
		typ = string(runes[i:])
		if utf8.RuneCountInString(typ) != 1 {
			panic(pyExc("ValueError", "Invalid format specifier '"+spec+"'"))
		}
	}
	return
}

func pyPad(text string, width int, fill rune, align byte, signPart string) string {
	n := utf8.RuneCountInString(text) + utf8.RuneCountInString(signPart)
	if width <= n {
		return signPart + text
	}
	pad := width - n
	switch align {
	case '<':
		return signPart + text + strings.Repeat(string(fill), pad)
	case '^':
		left := pad / 2
		return strings.Repeat(string(fill), left) + signPart + text +
			strings.Repeat(string(fill), pad-left)
	case '=':
		return signPart + strings.Repeat(string(fill), pad) + text
	default: // 💡 '>'
		return strings.Repeat(string(fill), pad) + signPart + text
	}
}

func pyGroupDigits(intPart string, grouping byte) string {
	if grouping == 0 {
		return intPart
	}
	// 💡 指数表記・16進などは対象外として呼び出し側で分ける
	n := len(intPart)
	if n <= 3 {
		return intPart
	}
	var parts []string
	for n > 3 {
		parts = append([]string{intPart[n-3 : n]}, parts...)
		n -= 3
	}
	parts = append([]string{intPart[:n]}, parts...)
	return strings.Join(parts, string(grouping))
}

func pyFormatNumber(v any, fill rune, align, sign byte, alt, zero bool,
	width int, grouping byte, prec int, typ string) string {
	isFloatVal := false
	if _, ok := v.(float64); ok {
		isFloatVal = true
	}
	if typ == "" {
		if isFloatVal {
			typ = "g"
			if prec < 0 {
				// 💡 既定のfloat書式はrepr相当（ただし指数は2桁）
				text := pyFloatRepr(v.(float64))
				signPart := ""
				if strings.HasPrefix(text, "-") {
					signPart = "-"
					text = text[1:]
				} else if sign == '+' {
					signPart = "+"
				} else if sign == ' ' {
					signPart = " "
				}
				if grouping != 0 {
					text = pyGroupFloatText(text, grouping)
				}
				if zero && align == 0 {
					align = '='
					fill = '0'
				}
				if align == 0 {
					align = '>'
				}
				return pyPad(text, width, fill, align, signPart)
			}
		} else {
			typ = "d"
		}
	}
	neg := false
	var body, prefix string
	switch typ {
	case "d", "b", "o", "x", "X", "c":
		if isFloatVal {
			panic(pyExc("ValueError", "Unknown format code '"+typ+
				"' for object of type 'float'"))
		}
		n := pyToBig(v)
		if typ == "c" {
			if n.Sign() < 0 || n.Cmp(pyInt(0x110000)) >= 0 {
				panic(pyExc("OverflowError",
					"%c arg not in range(0x110000)"))
			}
			body = string(rune(n.Int64()))
			if align == 0 {
				align = '>'
			}
			return pyPad(body, width, fill, align, "")
		}
		neg = n.Sign() < 0
		mag := new(big.Int).Abs(n)
		base := map[string]int{"d": 10, "b": 2, "o": 8, "x": 16, "X": 16}[typ]
		body = mag.Text(base)
		if typ == "X" {
			body = strings.ToUpper(body)
		}
		if prec >= 0 {
			panic(pyExc("ValueError",
				"Precision not allowed in integer format specifier"))
		}
		if alt {
			switch typ {
			case "b":
				prefix = "0b"
			case "o":
				prefix = "0o"
			case "x":
				prefix = "0x"
			case "X":
				prefix = "0X"
			}
		}
		if grouping != 0 && typ == "d" {
			body = pyGroupDigits(body, grouping)
		} else if grouping == '_' && typ != "d" {
			body = pyGroupBase(body, '_')
		}
	case "e", "E", "f", "F", "g", "G", "%":
		f := pyToFloat(v)
		neg = math.Signbit(f) && f != 0 || f < 0
		if math.IsNaN(f) {
			body = "nan"
			neg = false
		} else if math.IsInf(f, 0) {
			body = "inf"
		} else {
			p := prec
			switch typ {
			case "e", "E":
				if p < 0 {
					p = 6
				}
				body = pyFormatExp(math.Abs(f), p, typ == "E")
			case "f", "F":
				if p < 0 {
					p = 6
				}
				body = pyFormatFixed(math.Abs(f), p)
			case "%":
				if p < 0 {
					p = 6
				}
				body = pyFormatFixed(math.Abs(f)*100, p) + "%"
			case "g", "G":
				if p < 0 {
					p = 6
				}
				if p == 0 {
					p = 1
				}
				body = pyFormatGeneral(math.Abs(f), p, alt, typ == "G")
			}
			if grouping != 0 {
				body = pyGroupFloatText(body, grouping)
			}
		}
		if typ == "E" || typ == "F" || typ == "G" {
			body = strings.ToUpper(body)
		}
	default:
		panic(pyExc("ValueError", "Unknown format code '"+typ+
			"' for object of type '"+pyTypeName(v)+"'"))
	}
	signPart := ""
	if neg {
		signPart = "-"
	} else if sign == '+' {
		signPart = "+"
	} else if sign == ' ' {
		signPart = " "
	}
	signPart += prefix
	if zero && align == 0 {
		align = '='
		fill = '0'
	}
	if align == 0 {
		align = '>'
	}
	return pyPad(body, width, fill, align, signPart)
}

func pyGroupBase(body string, sep byte) string {
	n := len(body)
	if n <= 4 {
		return body
	}
	var parts []string
	for n > 4 {
		parts = append([]string{body[n-4 : n]}, parts...)
		n -= 4
	}
	parts = append([]string{body[:n]}, parts...)
	return strings.Join(parts, string(sep))
}
func pyGroupFloatText(text string, grouping byte) string {
	// 💡 整数部だけに桁区切りを入れる
	suffix := ""
	if strings.HasSuffix(text, "%") {
		suffix = "%"
		text = text[:len(text)-1]
	}
	expPart := ""
	if idx := strings.IndexAny(text, "eE"); idx >= 0 {
		expPart = text[idx:]
		text = text[:idx]
	}
	intPart, fracPart, hasFrac := strings.Cut(text, ".")
	intPart = pyGroupDigits(intPart, grouping)
	if hasFrac {
		return intPart + "." + fracPart + expPart + suffix
	}
	return intPart + expPart + suffix
}

// 💡 指数表記（Pythonは指数を符号＋2桁以上で書く）
func pyFormatExp(f float64, prec int, upper bool) string {
	s := strconv.FormatFloat(f, 'e', prec, 64)
	mant, expStr, _ := strings.Cut(s, "e")
	exp, _ := strconv.Atoi(expStr)
	e := "e"
	if upper {
		e = "E"
	}
	sign := "+"
	if exp < 0 {
		sign = "-"
	}
	return fmt.Sprintf("%s%s%s%02d", mant, e, sign, absInt(exp))
}
func pyFormatFixed(f float64, prec int) string {
	// 💡 GoのFormatFloatは最近接偶数丸めでPythonと一致する
	return strconv.FormatFloat(f, 'f', prec, 64)
}

// 💡 g書式（有効桁数・末尾ゼロ除去・指数閾値）
func pyFormatGeneral(f float64, prec int, alt, upper bool) string {
	if f == 0 {
		if alt {
			return "0." + strings.Repeat("0", prec-1)
		}
		return "0"
	}
	exp := int(math.Floor(math.Log10(f)))
	// 💡 丸めで桁が繰り上がる場合に備え指数表記から求め直す
	s := strconv.FormatFloat(f, 'e', prec-1, 64)
	_, expStr, _ := strings.Cut(s, "e")
	exp, _ = strconv.Atoi(expStr)
	if exp < -4 || exp >= prec {
		body := pyFormatExp(f, prec-1, upper)
		if !alt {
			mant, rest, _ := strings.Cut(body, "e")
			if upper {
				mant, rest, _ = strings.Cut(body, "E")
				rest = "E" + rest
			} else {
				rest = "e" + rest
			}
			mant = strings.TrimRight(mant, "0")
			mant = strings.TrimSuffix(mant, ".")
			body = mant + rest
		}
		return body
	}
	decimals := prec - 1 - exp
	body := pyFormatFixed(f, decimals)
	if !alt {
		body = strings.TrimRight(body, "0")
		body = strings.TrimSuffix(body, ".")
	}
	return body
}

// 📌 str.format（{} {0} {name} {0.attr} {0[key]} !r !s !a 変換）
func pyStrFormat(format string, args []any, kwargs map[string]any) string {
	var b strings.Builder
	runes := pyRunes(format)
	autoIndex := 0
	manual := false
	auto := false
	i := 0
	for i < len(runes) {
		c := runes[i]
		if c == '{' {
			if i+1 < len(runes) && runes[i+1] == '{' {
				b.WriteRune('{')
				i += 2
				continue
			}
			// 💡 対応する } を探す（書式指定内の入れ子 {} に対応）
			depth := 1
			j := i + 1
			for j < len(runes) && depth > 0 {
				if runes[j] == '{' {
					depth++
				} else if runes[j] == '}' {
					depth--
				}
				j++
			}
			if depth != 0 {
				panic(pyExc("ValueError",
					"Single '{' encountered in format string"))
			}
			field := string(runes[i+1 : j-1])
			b.WriteString(pyFormatField(field, args, kwargs,
				&autoIndex, &manual, &auto))
			i = j
			continue
		}
		if c == '}' {
			if i+1 < len(runes) && runes[i+1] == '}' {
				b.WriteRune('}')
				i += 2
				continue
			}
			panic(pyExc("ValueError",
				"Single '}' encountered in format string"))
		}
		b.WriteRune(c)
		i++
	}
	return b.String()
}

func pyFormatField(field string, args []any, kwargs map[string]any,
	autoIndex *int, manual, auto *bool) string {
	// 💡 変換 !r と書式指定 :... を分ける
	namePart := field
	conv := byte(0)
	spec := ""
	// 💡 最初の ! または : の位置（[] の中は除く）
	depth := 0
	for idx, r := range field {
		switch r {
		case '[':
			depth++
		case ']':
			depth--
		case '!':
			if depth == 0 && conv == 0 && spec == "" {
				namePart = field[:idx]
				rest := field[idx+1:]
				if len(rest) > 0 {
					conv = rest[0]
					rest = rest[1:]
				}
				if strings.HasPrefix(rest, ":") {
					spec = rest[1:]
				} else if rest != "" {
					panic(pyExc("ValueError", "expected ':' after conversion type"))
				}
				goto resolved
			}
		case ':':
			if depth == 0 {
				namePart = field[:idx]
				spec = field[idx+1:]
				goto resolved
			}
		}
	}
resolved:
	// 💡 書式指定内の入れ子フィールドを先に解決する
	if strings.Contains(spec, "{") {
		spec = pyStrFormat(spec, args, kwargs)
	}
	// 💡 名前部: 空 / 数値 / キーワード ＋ .attr / [key] の連鎖
	var value any
	rest := namePart
	// 💡 最初の . または [ までが先頭
	head := rest
	tail := ""
	for idx, r := range rest {
		if r == '.' || r == '[' {
			head = rest[:idx]
			tail = rest[idx:]
			break
		}
	}
	if head == "" {
		if *manual {
			panic(pyExc("ValueError",
				"cannot switch from manual field specification to automatic field numbering"))
		}
		*auto = true
		idx := *autoIndex
		*autoIndex++
		if idx >= len(args) {
			panic(pyExc("IndexError",
				"Replacement index "+strconv.Itoa(idx)+" out of range for positional args tuple"))
		}
		value = args[idx]
	} else if isAllDigits(head) {
		if *auto {
			panic(pyExc("ValueError",
				"cannot switch from automatic field numbering to manual field specification"))
		}
		*manual = true
		idx, _ := strconv.Atoi(head)
		if idx >= len(args) {
			panic(pyExc("IndexError",
				"Replacement index "+head+" out of range for positional args tuple"))
		}
		value = args[idx]
	} else {
		v, ok := kwargs[head]
		if !ok {
			e := pyExc("KeyError", "")
			e.fields["args"] = &pyTuple{items: []any{head}}
			e.fields["__str__"] = pyRepr(head)
			panic(e)
		}
		value = v
	}
	for tail != "" {
		if tail[0] == '.' {
			end := 1
			for end < len(tail) && tail[end] != '.' && tail[end] != '[' {
				end++
			}
			value = pyAttr(value, tail[1:end])
			tail = tail[end:]
		} else {
			end := strings.Index(tail, "]")
			if end < 0 {
				panic(pyExc("ValueError", "expected ']' before end of string"))
			}
			key := tail[1:end]
			if isAllDigits(key) {
				n, _ := strconv.Atoi(key)
				value = pySubscript(value, pyInt(int64(n)))
			} else {
				value = pySubscript(value, key)
			}
			tail = tail[end+1:]
		}
	}
	switch conv {
	case 'r':
		value = pyRepr(value)
	case 's':
		value = pyStr(value)
	case 'a':
		value = pyAsciiRepr(value)
	case 0:
	default:
		panic(pyExc("ValueError", "Unknown conversion specifier "+string(conv)))
	}
	return pyFormatValue(value, spec)
}
func isAllDigits(s string) bool {
	if s == "" {
		return false
	}
	for _, r := range s {
		if r < '0' || r > '9' {
			return false
		}
	}
	return true
}
func pyAsciiRepr(v any) string {
	r := pyRepr(v)
	var b strings.Builder
	for _, c := range r {
		if c < 128 {
			b.WriteRune(c)
		} else if c <= 0xffff {
			fmt.Fprintf(&b, "\\u%04x", c)
		} else {
			fmt.Fprintf(&b, "\\U%08x", c)
		}
	}
	return b.String()
}

// 💡 %書式（printf形式）
func pyPercentFormat(format string, arg any) string {
	var args []any
	var mapping map[string]any
	if d, ok := arg.(*pyDict); ok {
		mapping = map[string]any{}
		for _, k := range d.keys {
			if ks, ok := k.(string); ok {
				mapping[ks] = d.vals[pyKeyID(k)]
			}
		}
		args = []any{arg}
	} else if t, ok := arg.(*pyTuple); ok {
		args = t.items
	} else {
		args = []any{arg}
	}
	var b strings.Builder
	runes := pyRunes(format)
	argIndex := 0
	i := 0
	for i < len(runes) {
		if runes[i] != '%' {
			b.WriteRune(runes[i])
			i++
			continue
		}
		i++
		if i < len(runes) && runes[i] == '%' {
			b.WriteRune('%')
			i++
			continue
		}
		// 💡 %(name)s 形式
		var value any
		haveValue := false
		if i < len(runes) && runes[i] == '(' {
			end := i + 1
			for end < len(runes) && runes[end] != ')' {
				end++
			}
			if end >= len(runes) {
				panic(pyExc("ValueError", "incomplete format key"))
			}
			key := string(runes[i+1 : end])
			if mapping == nil {
				panic(pyExc("TypeError", "format requires a mapping"))
			}
			v, ok := mapping[key]
			if !ok {
				e := pyExc("KeyError", "")
				e.fields["args"] = &pyTuple{items: []any{key}}
				e.fields["__str__"] = pyRepr(key)
				panic(e)
			}
			value = v
			haveValue = true
			i = end + 1
		}
		// 💡 フラグ・幅・精度
		flags := ""
		for i < len(runes) && strings.ContainsRune("#0- +", runes[i]) {
			flags += string(runes[i])
			i++
		}
		width := -1
		if i < len(runes) && runes[i] == '*' {
			i++
			if argIndex >= len(args) {
				panic(pyExc("TypeError", "not enough arguments for format string"))
			}
			width = int(pyToInt64(args[argIndex]))
			argIndex++
		} else {
			start := i
			for i < len(runes) && runes[i] >= '0' && runes[i] <= '9' {
				i++
			}
			if i > start {
				width, _ = strconv.Atoi(string(runes[start:i]))
			}
		}
		prec := -1
		if i < len(runes) && runes[i] == '.' {
			i++
			if i < len(runes) && runes[i] == '*' {
				i++
				prec = int(pyToInt64(args[argIndex]))
				argIndex++
			} else {
				start := i
				for i < len(runes) && runes[i] >= '0' && runes[i] <= '9' {
					i++
				}
				if i > start {
					prec, _ = strconv.Atoi(string(runes[start:i]))
				} else {
					prec = 0
				}
			}
		}
		// 💡 長さ修飾子は読み飛ばす
		for i < len(runes) && strings.ContainsRune("hlL", runes[i]) {
			i++
		}
		if i >= len(runes) {
			panic(pyExc("ValueError", "incomplete format"))
		}
		conv := runes[i]
		i++
		if !haveValue {
			if argIndex >= len(args) {
				panic(pyExc("TypeError", "not enough arguments for format string"))
			}
			value = args[argIndex]
			argIndex++
		}
		b.WriteString(pyPercentConvert(conv, value, flags, width, prec))
	}
	if mapping == nil && argIndex < len(args) {
		panic(pyExc("TypeError",
			"not all arguments converted during string formatting"))
	}
	return b.String()
}

func pyPercentConvert(conv rune, value any, flags string, width, prec int) string {
	// 💡 format()の書式指定へ変換して共通処理を使う
	spec := ""
	align := ""
	if strings.Contains(flags, "-") {
		align = "<"
	}
	sign := ""
	if strings.Contains(flags, "+") {
		sign = "+"
	} else if strings.Contains(flags, " ") {
		sign = " "
	}
	alt := ""
	if strings.Contains(flags, "#") {
		alt = "#"
	}
	zero := ""
	if strings.Contains(flags, "0") && align == "" {
		zero = "0"
	}
	widthStr := ""
	if width > 0 {
		widthStr = strconv.Itoa(width)
	}
	precStr := ""
	if prec >= 0 {
		precStr = "." + strconv.Itoa(prec)
	}
	switch conv {
	case 's':
		spec = align + widthStr + precStr + "s"
		return pyFormatValue(pyStr(value), spec)
	case 'r':
		spec = align + widthStr + precStr + "s"
		return pyFormatValue(pyRepr(value), spec)
	case 'a':
		spec = align + widthStr + precStr + "s"
		return pyFormatValue(pyAsciiRepr(value), spec)
	case 'd', 'i', 'u':
		if f, ok := value.(float64); ok {
			value = pyInt(int64(f))
		}
		spec = align + sign + zero + widthStr + "d"
		return pyFormatValue(value, spec)
	case 'x', 'X', 'o':
		spec = align + sign + alt + zero + widthStr + string(conv)
		return pyFormatValue(value, spec)
	case 'e', 'E', 'f', 'F', 'g', 'G':
		spec = align + sign + alt + zero + widthStr + precStr + string(conv)
		return pyFormatValue(value, spec)
	case 'c':
		spec = align + widthStr + "c"
		if s, ok := value.(string); ok {
			if utf8.RuneCountInString(s) != 1 {
				panic(pyExc("TypeError", "%c requires int or char"))
			}
			return pyFormatValue(pyInt(int64([]rune(s)[0])), spec)
		}
		return pyFormatValue(value, spec)
	}
	panic(pyExc("ValueError",
		"unsupported format character '"+string(conv)+"'"))
}
