// 📌 JSON / CSV / TOML（Python標準ライブラリ相当）
package main

import (
	"fmt"
	"math"
	"math/big"
	"sort"
	"strconv"
	"strings"
	"unicode/utf8"
)

// 📌 JSON読み込み
type pyJSONParser struct {
	text string
	pos  int
}

func pyJSONError(msg string, text string, pos int) *pyObj {
	line := 1 + strings.Count(text[:min(pos, len(text))], "\n")
	lastNL := strings.LastIndex(text[:min(pos, len(text))], "\n")
	col := pos - lastNL
	o := pyNewExc(pyExcClasses["ValueError"], []any{msg})
	o.class = pySharedExcClass("json.JSONDecodeError",
		"JSONDecodeError", "ValueError")
	o.fields["msg"] = msg
	o.fields["doc"] = text
	o.fields["pos"] = pyInt(int64(pos))
	o.fields["lineno"] = pyInt(int64(line))
	o.fields["colno"] = pyInt(int64(col))
	o.fields["__str__"] = fmt.Sprintf("%s: line %d column %d (char %d)",
		msg, line, col, pos)
	return o
}
func min(a, b int) int {
	if a < b {
		return a
	}
	return b
}

func pyJSONLoads(text string) any {
	p := &pyJSONParser{text: text}
	p.skipWS()
	v := p.parseValue()
	p.skipWS()
	if p.pos != len(p.text) {
		panic(pyJSONError("Extra data", text, p.pos))
	}
	return v
}
func (p *pyJSONParser) skipWS() {
	for p.pos < len(p.text) {
		c := p.text[p.pos]
		if c == ' ' || c == '\t' || c == '\n' || c == '\r' {
			p.pos++
		} else {
			break
		}
	}
}
func (p *pyJSONParser) parseValue() any {
	if p.pos >= len(p.text) {
		panic(pyJSONError("Expecting value", p.text, p.pos))
	}
	switch c := p.text[p.pos]; {
	case c == '{':
		return p.parseObject()
	case c == '[':
		return p.parseArray()
	case c == '"':
		return p.parseString()
	case strings.HasPrefix(p.text[p.pos:], "true"):
		p.pos += 4
		return true
	case strings.HasPrefix(p.text[p.pos:], "false"):
		p.pos += 5
		return false
	case strings.HasPrefix(p.text[p.pos:], "null"):
		p.pos += 4
		return nil
	case strings.HasPrefix(p.text[p.pos:], "NaN"):
		p.pos += 3
		return math.NaN()
	case strings.HasPrefix(p.text[p.pos:], "Infinity"):
		p.pos += 8
		return math.Inf(1)
	case strings.HasPrefix(p.text[p.pos:], "-Infinity"):
		p.pos += 9
		return math.Inf(-1)
	default:
		return p.parseNumber()
	}
}
func (p *pyJSONParser) parseObject() any {
	p.pos++ // 💡 {
	d := pyNewDict()
	p.skipWS()
	if p.pos < len(p.text) && p.text[p.pos] == '}' {
		p.pos++
		return d
	}
	for {
		p.skipWS()
		if p.pos >= len(p.text) || p.text[p.pos] != '"' {
			panic(pyJSONError(
				"Expecting property name enclosed in double quotes",
				p.text, p.pos))
		}
		key := p.parseString()
		p.skipWS()
		if p.pos >= len(p.text) || p.text[p.pos] != ':' {
			panic(pyJSONError("Expecting ':' delimiter", p.text, p.pos))
		}
		p.pos++
		p.skipWS()
		value := p.parseValue()
		pyDictSet(d, key, value)
		p.skipWS()
		if p.pos < len(p.text) && p.text[p.pos] == ',' {
			p.pos++
			continue
		}
		if p.pos < len(p.text) && p.text[p.pos] == '}' {
			p.pos++
			return d
		}
		panic(pyJSONError("Expecting ',' delimiter", p.text, p.pos))
	}
}
func (p *pyJSONParser) parseArray() any {
	p.pos++ // 💡 [
	var items []any
	p.skipWS()
	if p.pos < len(p.text) && p.text[p.pos] == ']' {
		p.pos++
		return &pyList{items: items}
	}
	for {
		p.skipWS()
		items = append(items, p.parseValue())
		p.skipWS()
		if p.pos < len(p.text) && p.text[p.pos] == ',' {
			p.pos++
			continue
		}
		if p.pos < len(p.text) && p.text[p.pos] == ']' {
			p.pos++
			return &pyList{items: items}
		}
		panic(pyJSONError("Expecting ',' delimiter", p.text, p.pos))
	}
}
func (p *pyJSONParser) parseString() string {
	start := p.pos
	p.pos++ // 💡 "
	var b strings.Builder
	for p.pos < len(p.text) {
		c := p.text[p.pos]
		if c == '"' {
			p.pos++
			return b.String()
		}
		if c == '\\' {
			if p.pos+1 >= len(p.text) {
				break
			}
			esc := p.text[p.pos+1]
			switch esc {
			case '"':
				b.WriteByte('"')
				p.pos += 2
			case '\\':
				b.WriteByte('\\')
				p.pos += 2
			case '/':
				b.WriteByte('/')
				p.pos += 2
			case 'b':
				b.WriteByte('\b')
				p.pos += 2
			case 'f':
				b.WriteByte('\f')
				p.pos += 2
			case 'n':
				b.WriteByte('\n')
				p.pos += 2
			case 'r':
				b.WriteByte('\r')
				p.pos += 2
			case 't':
				b.WriteByte('\t')
				p.pos += 2
			case 'u':
				if p.pos+5 >= len(p.text) {
					panic(pyJSONError("Invalid \\uXXXX escape",
						p.text, p.pos))
				}
				code, err := strconv.ParseInt(
					p.text[p.pos+2:p.pos+6], 16, 32)
				if err != nil {
					panic(pyJSONError("Invalid \\uXXXX escape",
						p.text, p.pos))
				}
				p.pos += 6
				// 💡 サロゲートペア
				if code >= 0xD800 && code <= 0xDBFF &&
					p.pos+5 < len(p.text) &&
					p.text[p.pos] == '\\' && p.text[p.pos+1] == 'u' {
					code2, err := strconv.ParseInt(
						p.text[p.pos+2:p.pos+6], 16, 32)
					if err == nil && code2 >= 0xDC00 &&
						code2 <= 0xDFFF {
						b.WriteRune(rune(0x10000 +
							((code - 0xD800) << 10) +
							(code2 - 0xDC00)))
						p.pos += 6
						continue
					}
				}
				b.WriteRune(rune(code))
			default:
				panic(pyJSONError("Invalid \\escape", p.text, p.pos))
			}
			continue
		}
		if c < 0x20 {
			panic(pyJSONError("Invalid control character at",
				p.text, p.pos))
		}
		// 💡 UTF-8をそのまま写す
		_, size := utf8.DecodeRuneInString(p.text[p.pos:])
		b.WriteString(p.text[p.pos : p.pos+size])
		p.pos += size
	}
	panic(pyJSONError("Unterminated string starting at", p.text, start))
}
func (p *pyJSONParser) parseNumber() any {
	start := p.pos
	if p.pos < len(p.text) && p.text[p.pos] == '-' {
		p.pos++
	}
	digits := 0
	for p.pos < len(p.text) && p.text[p.pos] >= '0' &&
		p.text[p.pos] <= '9' {
		p.pos++
		digits++
	}
	isFloat := false
	if p.pos < len(p.text) && p.text[p.pos] == '.' {
		isFloat = true
		p.pos++
		frac := 0
		for p.pos < len(p.text) && p.text[p.pos] >= '0' &&
			p.text[p.pos] <= '9' {
			p.pos++
			frac++
		}
		if frac == 0 {
			panic(pyJSONError("Expecting value", p.text, start))
		}
	}
	if p.pos < len(p.text) &&
		(p.text[p.pos] == 'e' || p.text[p.pos] == 'E') {
		isFloat = true
		p.pos++
		if p.pos < len(p.text) &&
			(p.text[p.pos] == '+' || p.text[p.pos] == '-') {
			p.pos++
		}
		exp := 0
		for p.pos < len(p.text) && p.text[p.pos] >= '0' &&
			p.text[p.pos] <= '9' {
			p.pos++
			exp++
		}
		if exp == 0 {
			panic(pyJSONError("Expecting value", p.text, start))
		}
	}
	if digits == 0 {
		panic(pyJSONError("Expecting value", p.text, start))
	}
	text := p.text[start:p.pos]
	if isFloat {
		f, _ := strconv.ParseFloat(text, 64)
		return f
	}
	n, _ := new(big.Int).SetString(text, 10)
	return n
}

// 📌 JSON書き出し
func pyJSONDumps(v any, ensureASCII bool, indent any, sortKeys bool,
	separators []string) string {
	var b strings.Builder
	pyJSONWrite(&b, v, ensureASCII, indent, sortKeys, separators, 0)
	return b.String()
}
func pyJSONWrite(b *strings.Builder, v any, ensureASCII bool,
	indent any, sortKeys bool, separators []string, level int) {
	itemSep, keySep := ", ", ": "
	if indent != nil {
		itemSep = ","
	}
	if separators != nil {
		itemSep, keySep = separators[0], separators[1]
	}
	newline := func() {
		if indent != nil {
			b.WriteString("\n")
			switch ind := indent.(type) {
			case *big.Int:
				b.WriteString(strings.Repeat(" ",
					int(ind.Int64())*(level+1)))
			case string:
				b.WriteString(strings.Repeat(ind, level+1))
			}
		}
	}
	closeNewline := func() {
		if indent != nil {
			b.WriteString("\n")
			switch ind := indent.(type) {
			case *big.Int:
				b.WriteString(strings.Repeat(" ",
					int(ind.Int64())*level))
			case string:
				b.WriteString(strings.Repeat(ind, level))
			}
		}
	}
	switch x := v.(type) {
	case nil:
		b.WriteString("null")
	case bool:
		if x {
			b.WriteString("true")
		} else {
			b.WriteString("false")
		}
	case *big.Int:
		b.WriteString(pyIntToStr(x))
	case float64:
		if math.IsNaN(x) {
			b.WriteString("NaN")
		} else if math.IsInf(x, 1) {
			b.WriteString("Infinity")
		} else if math.IsInf(x, -1) {
			b.WriteString("-Infinity")
		} else {
			b.WriteString(pyFloatRepr(x))
		}
	case string:
		b.WriteString(pyJSONString(x, ensureASCII))
	case *pyList:
		pyJSONWriteList(b, x.items, ensureASCII, indent, sortKeys,
			separators, level, itemSep, newline, closeNewline)
	case *pyTuple:
		pyJSONWriteList(b, x.items, ensureASCII, indent, sortKeys,
			separators, level, itemSep, newline, closeNewline)
	case *pyDict:
		keys := append([]any{}, x.keys...)
		if sortKeys {
			sort.SliceStable(keys, func(i, j int) bool {
				return pyCompare(keys[i], keys[j]) < 0
			})
		}
		if len(keys) == 0 {
			b.WriteString("{}")
			return
		}
		b.WriteString("{")
		for i, k := range keys {
			if i > 0 {
				b.WriteString(itemSep)
			}
			newline()
			b.WriteString(pyJSONString(pyJSONKey(k), ensureASCII))
			b.WriteString(keySep)
			pyJSONWrite(b, x.vals[pyKeyID(k)], ensureASCII, indent,
				sortKeys, separators, level+1)
		}
		closeNewline()
		b.WriteString("}")
	default:
		panic(pyExc("TypeError",
			"Object of type "+pyTypeName(v)+" is not JSON serializable"))
	}
}
func pyJSONWriteList(b *strings.Builder, items []any,
	ensureASCII bool, indent any, sortKeys bool,
	separators []string, level int, itemSep string,
	newline, closeNewline func()) {
	if len(items) == 0 {
		b.WriteString("[]")
		return
	}
	b.WriteString("[")
	for i, e := range items {
		if i > 0 {
			b.WriteString(itemSep)
		}
		newline()
		pyJSONWrite(b, e, ensureASCII, indent, sortKeys,
			separators, level+1)
	}
	closeNewline()
	b.WriteString("]")
}
func pyJSONKey(k any) string {
	switch x := k.(type) {
	case string:
		return x
	case *big.Int:
		return x.String()
	case float64:
		return pyFloatRepr(x)
	case bool:
		if x {
			return "true"
		}
		return "false"
	case nil:
		return "null"
	}
	panic(pyExc("TypeError",
		"keys must be str, int, float, bool or None, not "+
			pyTypeName(k)))
}
func pyJSONString(s string, ensureASCII bool) string {
	var b strings.Builder
	b.WriteByte('"')
	for _, r := range s {
		switch r {
		case '"':
			b.WriteString("\\\"")
		case '\\':
			b.WriteString("\\\\")
		case '\n':
			b.WriteString("\\n")
		case '\r':
			b.WriteString("\\r")
		case '\t':
			b.WriteString("\\t")
		case '\b':
			b.WriteString("\\b")
		case '\f':
			b.WriteString("\\f")
		default:
			if r < 0x20 {
				fmt.Fprintf(&b, "\\u%04x", r)
			} else if ensureASCII && r > 127 {
				if r > 0xFFFF {
					r -= 0x10000
					fmt.Fprintf(&b, "\\u%04x\\u%04x",
						0xD800+(r>>10), 0xDC00+(r&0x3FF))
				} else {
					fmt.Fprintf(&b, "\\u%04x", r)
				}
			} else {
				b.WriteRune(r)
			}
		}
	}
	b.WriteByte('"')
	return b.String()
}

// 📌 CSV読み込み（csv.reader相当、strict）
type pyCSVReader struct {
	text      string
	delimiter rune
	pos       int
	lineNum   int
}

func pyCSVError(msg string) *pyObj {
	o := pyNewExc(pyExcClasses["Exception"], []any{msg})
	o.class = pySharedExcClass("csv.Error", "Error", "Exception")
	return o
}

// 💡 1行分を読む（終わりならnil）
func (r *pyCSVReader) readRow() []string {
	if r.pos >= len(r.text) {
		return nil
	}
	runes := []rune(r.text[r.pos:])
	// 💡 空行は空リスト
	if len(runes) > 0 && (runes[0] == '\n' || runes[0] == '\r') {
		// 💡 改行を消費する
		consumed := 1
		if runes[0] == '\r' && len(runes) > 1 && runes[1] == '\n' {
			consumed = 2
		}
		r.pos += len(string(runes[:consumed]))
		r.lineNum++
		return []string{}
	}
	var fields []string
	var field strings.Builder
	i := 0
	inQuotes := false
	fieldStart := true
	for i < len(runes) {
		c := runes[i]
		if inQuotes {
			if c == '"' {
				if i+1 < len(runes) && runes[i+1] == '"' {
					field.WriteRune('"')
					i += 2
					continue
				}
				inQuotes = false
				i++
				continue
			}
			if c == '\n' {
				r.lineNum++
			}
			field.WriteRune(c)
			i++
			continue
		}
		switch {
		case c == '"' && fieldStart:
			inQuotes = true
			fieldStart = false
			i++
		case c == r.delimiter:
			fields = append(fields, field.String())
			field.Reset()
			fieldStart = true
			i++
		case c == '\r' || c == '\n':
			fields = append(fields, field.String())
			consumed := i + 1
			if c == '\r' && i+1 < len(runes) && runes[i+1] == '\n' {
				consumed = i + 2
			}
			r.pos += len(string(runes[:consumed]))
			r.lineNum++
			return fields
		case c == '"':
			// 💡 strictでは引用符の後の文字をエラーにする場合があるが、
			// 値の途中の"はそのまま扱う（Pythonの既定に寄せる）
			field.WriteRune(c)
			fieldStart = false
			i++
		default:
			field.WriteRune(c)
			fieldStart = false
			i++
		}
	}
	if inQuotes {
		r.lineNum++
		panic(pyCSVError("unexpected end of data"))
	}
	fields = append(fields, field.String())
	r.pos = len(r.text)
	r.lineNum++
	return fields
}

// 📌 TOML読み込み（tomllib相当の必要範囲）
func pyTOMLError(msg string) *pyObj {
	o := pyNewExc(pyExcClasses["ValueError"], []any{msg})
	o.class = pySharedExcClass("tomllib.TOMLDecodeError",
		"TOMLDecodeError", "ValueError")
	return o
}

func pyTOMLLoads(text string) *pyDict {
	root := pyNewDict()
	current := root
	lines := strings.Split(text, "\n")
	i := 0
	for i < len(lines) {
		line := strings.TrimSpace(lines[i])
		i++
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if strings.HasPrefix(line, "[[") {
			if !strings.HasSuffix(line, "]]") {
				panic(pyTOMLError("Invalid statement"))
			}
			path := pyTOMLKeyPath(strings.TrimSpace(line[2 : len(line)-2]))
			current = pyTOMLArrayTable(root, path)
			continue
		}
		if strings.HasPrefix(line, "[") {
			if !strings.HasSuffix(line, "]") {
				panic(pyTOMLError("Invalid statement"))
			}
			path := pyTOMLKeyPath(strings.TrimSpace(line[1 : len(line)-1]))
			current = pyTOMLTable(root, path)
			continue
		}
		// 💡 key = value（複数行の配列・文字列に対応）
		eq := pyTOMLFindEquals(line)
		if eq < 0 {
			panic(pyTOMLError("Invalid statement"))
		}
		keyPart := strings.TrimSpace(line[:eq])
		valuePart := strings.TrimSpace(line[eq+1:])
		for !pyTOMLValueComplete(valuePart) && i < len(lines) {
			valuePart += "\n" + lines[i]
			i++
		}
		value := pyTOMLParseValue(valuePart)
		path := pyTOMLKeyPath(keyPart)
		target := current
		for _, p := range path[:len(path)-1] {
			target = pyTOMLTable(target, []string{p})
		}
		last := path[len(path)-1]
		if _, exists := target.vals[pyKeyID(last)]; exists {
			panic(pyTOMLError("Cannot mutate immutable namespace"))
		}
		pyDictSet(target, last, value)
	}
	return root
}
func pyTOMLTable(root *pyDict, path []string) *pyDict {
	current := root
	for _, p := range path {
		if v, ok := current.vals[pyKeyID(p)]; ok {
			switch t := v.(type) {
			case *pyDict:
				current = t
			case *pyList:
				if len(t.items) > 0 {
					if d, ok := t.items[len(t.items)-1].(*pyDict); ok {
						current = d
						continue
					}
				}
				panic(pyTOMLError("Cannot mutate immutable namespace"))
			default:
				panic(pyTOMLError("Cannot mutate immutable namespace"))
			}
		} else {
			d := pyNewDict()
			pyDictSet(current, p, d)
			current = d
		}
	}
	return current
}
func pyTOMLArrayTable(root *pyDict, path []string) *pyDict {
	parent := pyTOMLTable(root, path[:len(path)-1])
	last := path[len(path)-1]
	var list *pyList
	if v, ok := parent.vals[pyKeyID(last)]; ok {
		l, ok := v.(*pyList)
		if !ok {
			panic(pyTOMLError("Cannot mutate immutable namespace"))
		}
		list = l
	} else {
		list = &pyList{}
		pyDictSet(parent, last, list)
	}
	d := pyNewDict()
	list.items = append(list.items, d)
	return d
}
func pyTOMLKeyPath(s string) []string {
	var parts []string
	var cur strings.Builder
	inQuote := byte(0)
	for i := 0; i < len(s); i++ {
		c := s[i]
		if inQuote != 0 {
			if c == inQuote {
				inQuote = 0
			} else {
				cur.WriteByte(c)
			}
			continue
		}
		switch c {
		case '"', '\'':
			inQuote = c
		case '.':
			parts = append(parts, strings.TrimSpace(cur.String()))
			cur.Reset()
		default:
			cur.WriteByte(c)
		}
	}
	parts = append(parts, strings.TrimSpace(cur.String()))
	for _, p := range parts {
		if p == "" {
			panic(pyTOMLError("Invalid statement"))
		}
	}
	return parts
}
func pyTOMLFindEquals(line string) int {
	inQuote := byte(0)
	for i := 0; i < len(line); i++ {
		c := line[i]
		if inQuote != 0 {
			if c == inQuote {
				inQuote = 0
			}
			continue
		}
		if c == '"' || c == '\'' {
			inQuote = c
		} else if c == '=' {
			return i
		}
	}
	return -1
}
func pyTOMLValueComplete(s string) bool {
	// 💡 括弧と三重引用符の対応を見る
	depth := 0
	inStr := byte(0)
	for i := 0; i < len(s); i++ {
		c := s[i]
		if inStr != 0 {
			if c == inStr && (i == 0 || s[i-1] != '\\') {
				inStr = 0
			}
			continue
		}
		switch c {
		case '"', '\'':
			if i+2 < len(s) && s[i+1] == c && s[i+2] == c {
				// 💡 三重引用符
				end := strings.Index(s[i+3:], strings.Repeat(string(c), 3))
				if end < 0 {
					return false
				}
				i += 3 + end + 2
				continue
			}
			inStr = c
		case '[', '{':
			depth++
		case ']', '}':
			depth--
		}
	}
	return depth <= 0 && inStr == 0
}
func pyTOMLParseValue(s string) any {
	s = strings.TrimSpace(s)
	// 💡 行末コメントを除く（文字列の外）
	s = pyTOMLStripComment(s)
	s = strings.TrimSpace(s)
	if s == "" {
		panic(pyTOMLError("Invalid value"))
	}
	switch {
	case strings.HasPrefix(s, `"""`) || strings.HasPrefix(s, "'''"):
		quote := s[:3]
		body := s[3:]
		body = strings.TrimPrefix(body, "\n")
		end := strings.Index(body, quote)
		if end < 0 {
			panic(pyTOMLError("Unterminated string"))
		}
		content := body[:end]
		if quote == `"""` {
			content = pyTOMLUnescape(content)
		}
		return content
	case s[0] == '"':
		// 💡 JSON文字列として読む
		end := 1
		for end < len(s) {
			if s[end] == '\\' {
				end += 2
				continue
			}
			if s[end] == '"' {
				break
			}
			end++
		}
		if end >= len(s) {
			panic(pyTOMLError("Unterminated string"))
		}
		return pyTOMLUnescape(s[1:end])
	case s[0] == '\'':
		end := strings.Index(s[1:], "'")
		if end < 0 {
			panic(pyTOMLError("Unterminated string"))
		}
		return s[1 : 1+end]
	case s[0] == '[':
		if !strings.HasSuffix(s, "]") {
			panic(pyTOMLError("Invalid array"))
		}
		inner := strings.TrimSpace(s[1 : len(s)-1])
		var items []any
		for _, part := range pyTOMLSplitTop(inner) {
			part = strings.TrimSpace(pyTOMLStripComment(part))
			if part == "" {
				continue
			}
			items = append(items, pyTOMLParseValue(part))
		}
		return &pyList{items: items}
	case s[0] == '{':
		if !strings.HasSuffix(s, "}") {
			panic(pyTOMLError("Invalid inline table"))
		}
		d := pyNewDict()
		inner := strings.TrimSpace(s[1 : len(s)-1])
		for _, part := range pyTOMLSplitTop(inner) {
			part = strings.TrimSpace(part)
			if part == "" {
				continue
			}
			eq := pyTOMLFindEquals(part)
			if eq < 0 {
				panic(pyTOMLError("Invalid inline table"))
			}
			path := pyTOMLKeyPath(strings.TrimSpace(part[:eq]))
			value := pyTOMLParseValue(strings.TrimSpace(part[eq+1:]))
			target := d
			for _, p := range path[:len(path)-1] {
				target = pyTOMLTable(target, []string{p})
			}
			pyDictSet(target, path[len(path)-1], value)
		}
		return d
	case s == "true":
		return true
	case s == "false":
		return false
	}
	// 💡 日時
	if dt, ok := pyTOMLParseDateTime(s); ok {
		return dt
	}
	// 💡 数値
	numText := strings.ReplaceAll(s, "_", "")
	if strings.HasPrefix(numText, "0x") {
		n, ok := new(big.Int).SetString(numText[2:], 16)
		if !ok {
			panic(pyTOMLError("Invalid number"))
		}
		return n
	}
	if strings.HasPrefix(numText, "0o") {
		n, ok := new(big.Int).SetString(numText[2:], 8)
		if !ok {
			panic(pyTOMLError("Invalid number"))
		}
		return n
	}
	if strings.HasPrefix(numText, "0b") {
		n, ok := new(big.Int).SetString(numText[2:], 2)
		if !ok {
			panic(pyTOMLError("Invalid number"))
		}
		return n
	}
	switch numText {
	case "inf", "+inf":
		return math.Inf(1)
	case "-inf":
		return math.Inf(-1)
	case "nan", "+nan", "-nan":
		return math.NaN()
	}
	if strings.ContainsAny(numText, ".eE") {
		f, err := strconv.ParseFloat(numText, 64)
		if err != nil {
			panic(pyTOMLError("Invalid number"))
		}
		return f
	}
	n, ok := new(big.Int).SetString(numText, 10)
	if !ok {
		panic(pyTOMLError("Invalid value"))
	}
	return n
}
func pyTOMLStripComment(s string) string {
	inStr := byte(0)
	for i := 0; i < len(s); i++ {
		c := s[i]
		if inStr != 0 {
			if c == inStr && (i == 0 || s[i-1] != '\\') {
				inStr = 0
			}
			continue
		}
		if c == '"' || c == '\'' {
			inStr = c
		} else if c == '#' {
			return s[:i]
		}
	}
	return s
}
func pyTOMLSplitTop(s string) []string {
	var parts []string
	depth := 0
	inStr := byte(0)
	start := 0
	for i := 0; i < len(s); i++ {
		c := s[i]
		if inStr != 0 {
			if c == inStr && (i == 0 || s[i-1] != '\\') {
				inStr = 0
			}
			continue
		}
		switch c {
		case '"', '\'':
			inStr = c
		case '[', '{':
			depth++
		case ']', '}':
			depth--
		case ',':
			if depth == 0 {
				parts = append(parts, s[start:i])
				start = i + 1
			}
		}
	}
	parts = append(parts, s[start:])
	return parts
}
func pyTOMLUnescape(s string) string {
	var b strings.Builder
	for i := 0; i < len(s); i++ {
		if s[i] != '\\' || i+1 >= len(s) {
			b.WriteByte(s[i])
			continue
		}
		i++
		switch s[i] {
		case 'n':
			b.WriteByte('\n')
		case 't':
			b.WriteByte('\t')
		case 'r':
			b.WriteByte('\r')
		case 'b':
			b.WriteByte('\b')
		case 'f':
			b.WriteByte('\f')
		case 'e':
			b.WriteByte(0x1b)
		case '"':
			b.WriteByte('"')
		case '\\':
			b.WriteByte('\\')
		case 'u':
			if i+4 < len(s) {
				code, _ := strconv.ParseInt(s[i+1:i+5], 16, 32)
				b.WriteRune(rune(code))
				i += 4
			}
		case 'U':
			if i+8 < len(s) {
				code, _ := strconv.ParseInt(s[i+1:i+9], 16, 32)
				b.WriteRune(rune(code))
				i += 8
			}
		case '\n':
			// 💡 行継続（次の非空白まで飛ばす）
			for i+1 < len(s) &&
				(s[i+1] == ' ' || s[i+1] == '\t' || s[i+1] == '\n') {
				i++
			}
		default:
			panic(pyTOMLError("Invalid escape sequence"))
		}
	}
	return b.String()
}
func pyTOMLParseDateTime(s string) (any, bool) {
	// 💡 2026-12-23 / 13:05:09 / 2026-12-23T13:05:09+09:00 等
	isDigit := func(c byte) bool { return c >= '0' && c <= '9' }
	if len(s) >= 10 && isDigit(s[0]) && s[4] == '-' && s[7] == '-' {
		year, _ := strconv.Atoi(s[0:4])
		month, _ := strconv.Atoi(s[5:7])
		day, _ := strconv.Atoi(s[8:10])
		rest := s[10:]
		if rest == "" {
			return pyMakeDate(year, month, day), true
		}
		if rest[0] == 'T' || rest[0] == ' ' {
			timePart := rest[1:]
			hour, minute, second, micro, offset :=
				pyTOMLParseTime(timePart)
			dt := pyMakeDateTime(year, month, day, hour, minute,
				second, micro)
			dt.tzOffsetMinutes = offset
			return dt, true
		}
		return nil, false
	}
	if len(s) >= 5 && isDigit(s[0]) && s[2] == ':' {
		hour, minute, second, micro, _ := pyTOMLParseTime(s)
		return &pyDateTime{hour: hour, minute: minute,
			second: second, microsecond: micro, timeOnly: true}, true
	}
	return nil, false
}
func pyTOMLParseTime(s string) (hour, minute, second, micro int,
	offset *int) {
	// 💡 HH:MM[:SS[.fraction]][Z|+HH:MM]
	if strings.HasSuffix(s, "Z") || strings.HasSuffix(s, "z") {
		off := 0
		offset = &off
		s = s[:len(s)-1]
	} else if idx := strings.LastIndexAny(s, "+-"); idx > 0 {
		tz := s[idx:]
		s = s[:idx]
		sign := 1
		if tz[0] == '-' {
			sign = -1
		}
		parts := strings.Split(tz[1:], ":")
		h, _ := strconv.Atoi(parts[0])
		m := 0
		if len(parts) > 1 {
			m, _ = strconv.Atoi(parts[1])
		}
		off := sign * (h*60 + m)
		offset = &off
	}
	parts := strings.Split(s, ":")
	hour, _ = strconv.Atoi(parts[0])
	if len(parts) > 1 {
		minute, _ = strconv.Atoi(parts[1])
	}
	if len(parts) > 2 {
		secPart := parts[2]
		if idx := strings.Index(secPart, "."); idx >= 0 {
			frac := secPart[idx+1:]
			for len(frac) < 6 {
				frac += "0"
			}
			micro, _ = strconv.Atoi(frac[:6])
			secPart = secPart[:idx]
		}
		second, _ = strconv.Atoi(secPart)
	}
	return
}
