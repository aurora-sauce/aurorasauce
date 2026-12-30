// 📌 正規表現（Pythonのre相当をGoのregexpへ変換）
// 後方参照・先読み等は評価器側で弾かれるため、RE2で扱える範囲へ
// 変換する。\d \w \s はUnicode意味へ広げる。
package main

import (
	"fmt"
	"regexp"
	"sort"
	"strings"
	"unicode/utf8"
)

const (
	pyReIgnoreCase = 2
	pyReMultiline  = 8
	pyReDotAll     = 16
	pyReVerbose    = 64
	pyReASCII      = 256
)

type pyPattern struct {
	source string
	flags  int
	re     *regexp.Regexp
	groups int
	names  map[string]int
	// 💡 末尾の先読み（RE2で扱えないため後段で確認する）
	lookahead    *regexp.Regexp
	lookaheadNeg bool
}

// 💡 末尾の先読みグループを取り出す
func pyExtractLookahead(pattern string) (string, string, bool, bool) {
	runes := []rune(pattern)
	// 💡 末尾が ) で、対応する ( が (?= か (?! かを見る
	if len(runes) == 0 || runes[len(runes)-1] != ')' {
		return pattern, "", false, false
	}
	depth := 0
	inClass := false
	start := -1
	for i := len(runes) - 1; i >= 0; i-- {
		c := runes[i]
		if i > 0 && runes[i-1] == '\\' {
			continue
		}
		switch c {
		case ']':
			inClass = true
		case '[':
			inClass = false
		case ')':
			if !inClass {
				depth++
			}
		case '(':
			if !inClass {
				depth--
				if depth == 0 {
					start = i
					i = -1
				}
			}
		}
	}
	if start < 0 || start+2 >= len(runes) || runes[start+1] != '?' ||
		(runes[start+2] != '=' && runes[start+2] != '!') {
		return pattern, "", false, false
	}
	inner := string(runes[start+3 : len(runes)-1])
	return string(runes[:start]), inner, runes[start+2] == '!', true
}

// 💡 先読みの確認（一致の終わり位置で見る）
func (p *pyPattern) checkLookahead(text string, endByte int) bool {
	if p.lookahead == nil {
		return true
	}
	matched := p.lookahead.MatchString(text[endByte:])
	if p.lookaheadNeg {
		return !matched
	}
	return matched
}

type pyMatch struct {
	pattern *pyPattern
	text    string
	indexes []int // 💡 バイト位置の組（グループ0..）
}

func pyReError(msg string, pos int) *pyObj {
	o := pyNewExc(pyExcClasses["ValueError"], []any{msg})
	// 💡 re.errorはExceptionのサブクラスとして扱う
	o.class = pySharedExcClass("re.error", "error", "Exception")
	o.fields["msg"] = msg
	o.fields["pos"] = pyInt(int64(pos))
	o.fields["pattern"] = nil
	o.fields["__str__"] = fmt.Sprintf("%s at position %d", msg, pos)
	return o
}

// 💡 PythonパターンをRE2パターンへ変換する
func pyTranslatePattern(pattern string, flags int) (string, error) {
	var out strings.Builder
	runes := []rune(pattern)
	ascii := flags&pyReASCII != 0
	verbose := flags&pyReVerbose != 0
	i := 0
	// 💡 先頭の全体フラグ (?imsx) を読み取る
	for i < len(runes) {
		if i+2 < len(runes) && runes[i] == '(' && runes[i+1] == '?' {
			j := i + 2
			flagChars := ""
			for j < len(runes) && strings.ContainsRune("aiLmsux-",
				runes[j]) {
				flagChars += string(runes[j])
				j++
			}
			if j < len(runes) && runes[j] == ')' && flagChars != "" {
				for _, c := range flagChars {
					switch c {
					case 'i':
						flags |= pyReIgnoreCase
					case 'm':
						flags |= pyReMultiline
					case 's':
						flags |= pyReDotAll
					case 'x':
						verbose = true
					case 'a':
						ascii = true
					}
				}
				i = j + 1
				continue
			}
		}
		break
	}
	// 💡 フラグをRE2の先頭指定へ
	prefix := ""
	if flags&pyReIgnoreCase != 0 {
		prefix += "i"
	}
	if flags&pyReMultiline != 0 {
		prefix += "m"
	}
	if flags&pyReDotAll != 0 {
		prefix += "s"
	}
	if prefix != "" {
		out.WriteString("(?" + prefix + ")")
	}
	inClass := false
	for i < len(runes) {
		c := runes[i]
		if verbose && !inClass {
			if c == '#' {
				for i < len(runes) && runes[i] != '\n' {
					i++
				}
				continue
			}
			if c == ' ' || c == '\t' || c == '\n' || c == '\r' ||
				c == '\f' || c == '\v' {
				i++
				continue
			}
		}
		if c == '\\' && i+1 < len(runes) {
			next := runes[i+1]
			switch next {
			case 'd':
				if ascii {
					out.WriteString("[0-9]")
				} else {
					out.WriteString(`[\p{Nd}]`)
				}
				i += 2
				continue
			case 'D':
				if ascii {
					out.WriteString("[^0-9]")
				} else {
					out.WriteString(`[^\p{Nd}]`)
				}
				i += 2
				continue
			case 'w':
				if ascii {
					out.WriteString("[a-zA-Z0-9_]")
				} else {
					out.WriteString(`[\p{L}\p{M}\p{N}\p{Pc}_]`)
				}
				i += 2
				continue
			case 'W':
				if ascii {
					out.WriteString("[^a-zA-Z0-9_]")
				} else {
					out.WriteString(`[^\p{L}\p{M}\p{N}\p{Pc}_]`)
				}
				i += 2
				continue
			case 's':
				if ascii {
					out.WriteString(`[\t\n\f\r ]`)
				} else {
					out.WriteString(`[\p{Z}\t\n\f\r\x0b\x1c-\x1f\x85]`)
				}
				i += 2
				continue
			case 'S':
				if ascii {
					out.WriteString(`[^\t\n\f\r ]`)
				} else {
					out.WriteString(`[^\p{Z}\t\n\f\r\x0b\x1c-\x1f\x85]`)
				}
				i += 2
				continue
			case 'Z':
				out.WriteString(`\z`)
				i += 2
				continue
			case 'A':
				out.WriteString(`\A`)
				i += 2
				continue
			case 'b', 'B':
				if inClass {
					// 💡 文字クラス内の\bはバックスペース
					if next == 'b' {
						out.WriteString(`\x08`)
						i += 2
						continue
					}
				}
				out.WriteRune('\\')
				out.WriteRune(next)
				i += 2
				continue
			case 'x':
				// 💡 \xhh
				if i+3 < len(runes) && isHexRune(runes[i+2]) &&
					isHexRune(runes[i+3]) {
					out.WriteString(string(runes[i : i+4]))
					i += 4
					continue
				}
				return "", fmt.Errorf("incomplete escape \\x")
			case 'u':
				if i+5 < len(runes) {
					out.WriteString(`\x{` +
						string(runes[i+2:i+6]) + `}`)
					i += 6
					continue
				}
				return "", fmt.Errorf("incomplete escape \\u")
			case 'U':
				if i+9 < len(runes) {
					out.WriteString(`\x{` +
						string(runes[i+2:i+10]) + `}`)
					i += 10
					continue
				}
				return "", fmt.Errorf("incomplete escape \\U")
			case 'N':
				// 💡 \N{name} は未対応（名前表を持たない）
				return "", fmt.Errorf("undefined character name")
			default:
				if next >= '0' && next <= '7' {
					// 💡 8進エスケープ（後方参照は評価器で弾かれる）
					j := i + 1
					value := 0
					count := 0
					for j < len(runes) && count < 3 &&
						runes[j] >= '0' && runes[j] <= '7' {
						value = value*8 + int(runes[j]-'0')
						j++
						count++
					}
					if count == 1 && next != '0' {
						// 💡 \1-\7は後方参照（内部パターン用に残す）
						out.WriteString(string(runes[i:j]))
						i = j
						continue
					}
					out.WriteString(fmt.Sprintf(`\x{%x}`, value))
					i = j
					continue
				}
				out.WriteRune('\\')
				out.WriteRune(next)
				i += 2
				continue
			}
		}
		if c == '[' && !inClass {
			inClass = true
			out.WriteRune(c)
			i++
			// 💡 [^] や []] の先頭処理
			if i < len(runes) && runes[i] == '^' {
				out.WriteRune(runes[i])
				i++
			}
			if i < len(runes) && runes[i] == ']' {
				out.WriteRune(runes[i])
				i++
			}
			continue
		}
		if c == ']' && inClass {
			inClass = false
			out.WriteRune(c)
			i++
			continue
		}
		if c == '(' && !inClass {
			// 💡 (?P<name>...) はRE2も対応、(?>...)は(?:...)へ、
			// (?flags:...) のx/aは取り除く
			if i+2 < len(runes) && runes[i+1] == '?' {
				if runes[i+2] == '>' {
					out.WriteString("(?:")
					i += 3
					continue
				}
				if runes[i+2] == '#' {
					// 💡 コメントは読み飛ばす
					j := i + 3
					for j < len(runes) && runes[j] != ')' {
						j++
					}
					i = j + 1
					continue
				}
				j := i + 2
				flagChars := ""
				for j < len(runes) &&
					strings.ContainsRune("aiLmsux-", runes[j]) {
					flagChars += string(runes[j])
					j++
				}
				if j < len(runes) && runes[j] == ':' &&
					flagChars != "" {
					kept := ""
					for _, fc := range flagChars {
						if strings.ContainsRune("ims-", fc) {
							kept += string(fc)
						}
					}
					if kept == "" || kept == "-" {
						out.WriteString("(?:")
					} else {
						out.WriteString("(?" + kept + ":")
					}
					i = j + 1
					continue
				}
				if j < len(runes) && runes[j] == ')' &&
					flagChars != "" {
					// 💡 途中の全体フラグはその範囲指定へ寄せる
					kept := ""
					for _, fc := range flagChars {
						if strings.ContainsRune("ims", fc) {
							kept += string(fc)
						}
					}
					if kept != "" {
						out.WriteString("(?" + kept + ")")
					}
					i = j + 1
					continue
				}
			}
			out.WriteRune(c)
			i++
			continue
		}
		// 💡 所有格量指定子 a++ / a*+ / a?+ / a{n,m}+ の+を落とす
		if c == '+' && i > 0 {
			prev := runes[i-1]
			if prev == '+' || prev == '*' || prev == '?' ||
				prev == '}' {
				i++
				continue
			}
		}
		out.WriteRune(c)
		i++
	}
	return out.String(), nil
}
func isHexRune(r rune) bool {
	return r >= '0' && r <= '9' || r >= 'a' && r <= 'f' ||
		r >= 'A' && r <= 'F'
}

func pyReCompile(pattern string, flags int) *pyPattern {
	mainPattern, lookaheadSrc, lookaheadNeg, hasLookahead :=
		pyExtractLookahead(pattern)
	translated, err := pyTranslatePattern(mainPattern, flags)
	if err != nil {
		panic(pyReError(err.Error(), 0))
	}
	re, err := regexp.Compile(translated)
	if err != nil {
		msg, pos := pyReErrorMessage(pattern, err)
		panic(pyReError(msg, pos))
	}
	names := map[string]int{}
	for i, name := range re.SubexpNames() {
		if name != "" {
			names[name] = i
		}
	}
	p := &pyPattern{source: pattern, flags: flags, re: re,
		groups: re.NumSubexp(), names: names}
	if hasLookahead {
		laTranslated, err := pyTranslatePattern(lookaheadSrc, flags)
		if err != nil {
			panic(pyReError(err.Error(), 0))
		}
		la, err := regexp.Compile(`\A(?:` + laTranslated + `)`)
		if err != nil {
			msg, pos := pyReErrorMessage(pattern, err)
			panic(pyReError(msg, pos))
		}
		p.lookahead = la
		p.lookaheadNeg = lookaheadNeg
	}
	return p
}

// 💡 RE2のエラーをPythonのre.error文言へ寄せる（代表例）
func pyReErrorMessage(pattern string, err error) (string, int) {
	msg := err.Error()
	switch {
	case strings.Contains(msg, "missing closing )"):
		return "missing ), unterminated subpattern", len([]rune(pattern)) - 1
	case strings.Contains(msg, "missing closing ]"):
		return "unterminated character set",
			strings.LastIndex(pattern, "[")
	case strings.Contains(msg, "missing argument to repetition operator"):
		// 💡 位置は演算子の場所を探す
		for i, r := range pattern {
			if strings.ContainsRune("*+?", r) {
				return "nothing to repeat", i
			}
		}
		return "nothing to repeat", 0
	case strings.Contains(msg, "invalid escape sequence"):
		return "bad escape", 0
	case strings.Contains(msg, "invalid repeat count"):
		return "min repeat greater than max repeat", 0
	case strings.Contains(msg, "trailing backslash"):
		return "bad escape (end of pattern)", len([]rune(pattern)) - 1
	}
	// 💡 その他はRE2の文言をそのまま使う（差異として残る）
	return msg, 0
}

func pyReSearch(p *pyPattern, text string, pos int) *pyMatch {
	// 💡 posは文字位置。バイト位置へ直して部分文字列で探すが、
	// ^ の意味を保つため先頭からの検索で位置以降の一致を選ぶ
	bytePos := pyRuneToByte(text, pos)
	if p.lookahead != nil {
		// 💡 先読みを満たす一致を位置をずらしながら探す
		for start := bytePos; start <= len(text); {
			loc := p.re.FindStringSubmatchIndex(text[start:])
			if loc == nil {
				return nil
			}
			adjusted := make([]int, len(loc))
			for i, v := range loc {
				if v >= 0 {
					adjusted[i] = v + start
				} else {
					adjusted[i] = -1
				}
			}
			if p.checkLookahead(text, adjusted[1]) {
				return &pyMatch{pattern: p, text: text,
					indexes: adjusted}
			}
			// 💡 一致開始の次文字から探し直す
			if adjusted[0] >= len(text) {
				return nil
			}
			_, size := utf8.DecodeRuneInString(text[adjusted[0]:])
			start = adjusted[0] + size
		}
		return nil
	}
	locs := p.re.FindAllStringSubmatchIndex(text, -1)
	for _, loc := range locs {
		if loc[0] >= bytePos {
			return &pyMatch{pattern: p, text: text, indexes: loc}
		}
	}
	// 💡 pos以降で始まる一致がFindAllの並びに無い場合（重なる一致）
	if bytePos > 0 && bytePos <= len(text) {
		loc := p.re.FindStringSubmatchIndex(text[bytePos:])
		if loc != nil {
			adjusted := make([]int, len(loc))
			for i, v := range loc {
				if v >= 0 {
					adjusted[i] = v + bytePos
				} else {
					adjusted[i] = -1
				}
			}
			return &pyMatch{pattern: p, text: text, indexes: adjusted}
		}
	}
	return nil
}
func pyReMatchAt(p *pyPattern, text string, pos int) *pyMatch {
	bytePos := pyRuneToByte(text, pos)
	if bytePos > len(text) {
		return nil
	}
	// 💡 先頭固定で照合する
	anchored, err := regexp.Compile(`\A(?:` +
		mustTranslate(p) + `)`)
	if err != nil {
		return nil
	}
	loc := anchored.FindStringSubmatchIndex(text[bytePos:])
	if loc == nil {
		return nil
	}
	adjusted := make([]int, len(loc))
	for i, v := range loc {
		if v >= 0 {
			adjusted[i] = v + bytePos
		} else {
			adjusted[i] = -1
		}
	}
	if !p.checkLookahead(text, adjusted[1]) {
		return nil
	}
	return &pyMatch{pattern: p, text: text, indexes: adjusted}
}
func mustTranslate(p *pyPattern) string {
	mainPattern, _, _, _ := pyExtractLookahead(p.source)
	translated, _ := pyTranslatePattern(mainPattern, p.flags)
	return translated
}
func pyReFullMatch(p *pyPattern, text string, pos, endpos int) *pyMatch {
	if endpos < 0 {
		endpos = utf8.RuneCountInString(text)
	}
	bytePos := pyRuneToByte(text, pos)
	byteEnd := pyRuneToByte(text, endpos)
	anchored, err := regexp.Compile(`\A(?:` + mustTranslate(p) + `)\z`)
	if err != nil {
		return nil
	}
	loc := anchored.FindStringSubmatchIndex(text[bytePos:byteEnd])
	if loc == nil {
		return nil
	}
	adjusted := make([]int, len(loc))
	for i, v := range loc {
		if v >= 0 {
			adjusted[i] = v + bytePos
		} else {
			adjusted[i] = -1
		}
	}
	return &pyMatch{pattern: p, text: text, indexes: adjusted}
}
func pyRuneToByte(s string, runePos int) int {
	if runePos <= 0 {
		return 0
	}
	count := 0
	for i := range s {
		if count == runePos {
			return i
		}
		count++
	}
	return len(s)
}
func pyByteToRune(s string, bytePos int) int {
	if bytePos <= 0 {
		return 0
	}
	return utf8.RuneCountInString(s[:bytePos])
}

// 💡 finditer相当（空一致の進み方をPythonに合わせる）
func pyReFindIter(p *pyPattern, text string, pos int) []*pyMatch {
	var out []*pyMatch
	bytePos := pyRuneToByte(text, pos)
	searchFrom := bytePos
	for searchFrom <= len(text) {
		loc := p.re.FindStringSubmatchIndex(text[searchFrom:])
		if loc == nil {
			break
		}
		adjusted := make([]int, len(loc))
		for i, v := range loc {
			if v >= 0 {
				adjusted[i] = v + searchFrom
			} else {
				adjusted[i] = -1
			}
		}
		if !p.checkLookahead(text, adjusted[1]) {
			if adjusted[0] >= len(text) {
				break
			}
			_, size := utf8.DecodeRuneInString(text[adjusted[0]:])
			searchFrom = adjusted[0] + size
			continue
		}
		out = append(out, &pyMatch{pattern: p, text: text,
			indexes: adjusted})
		if adjusted[1] == adjusted[0] {
			// 💡 空一致は1文字進める
			if adjusted[1] >= len(text) {
				break
			}
			_, size := utf8.DecodeRuneInString(text[adjusted[1]:])
			searchFrom = adjusted[1] + size
		} else {
			searchFrom = adjusted[1]
		}
	}
	return out
}

// 💡 置換文字列の展開（\1 \g<name> \\）
func pyReExpand(m *pyMatch, template string) string {
	var b strings.Builder
	runes := []rune(template)
	for i := 0; i < len(runes); i++ {
		if runes[i] != '\\' || i+1 >= len(runes) {
			b.WriteRune(runes[i])
			continue
		}
		next := runes[i+1]
		switch {
		case next == '\\':
			b.WriteRune('\\')
			i++
		case next == 'g':
			if i+2 < len(runes) && runes[i+2] == '<' {
				end := i + 3
				for end < len(runes) && runes[end] != '>' {
					end++
				}
				name := string(runes[i+3 : end])
				if isAllDigits(name) {
					n := 0
					fmt.Sscanf(name, "%d", &n)
					b.WriteString(m.group(n))
				} else {
					b.WriteString(m.groupByName(name))
				}
				i = end
			} else {
				panic(pyReError("missing < in \\g", i))
			}
		case next >= '0' && next <= '9':
			// 💡 2桁までグループ番号として読む
			n := int(next - '0')
			consumed := 1
			if i+2 < len(runes) && runes[i+2] >= '0' &&
				runes[i+2] <= '9' {
				two := n*10 + int(runes[i+2]-'0')
				if two <= m.pattern.groups {
					n = two
					consumed = 2
				}
			}
			if n > m.pattern.groups {
				panic(pyReError(
					fmt.Sprintf("invalid group reference %d", n), i))
			}
			b.WriteString(m.group(n))
			i += consumed
		case next == 'n':
			b.WriteRune('\n')
			i++
		case next == 'r':
			b.WriteRune('\r')
			i++
		case next == 't':
			b.WriteRune('\t')
			i++
		case next == 'a':
			b.WriteRune('\a')
			i++
		case next == 'f':
			b.WriteRune('\f')
			i++
		case next == 'v':
			b.WriteRune('\v')
			i++
		default:
			panic(pyReError("bad escape \\"+string(next), i))
		}
	}
	return b.String()
}

func (m *pyMatch) group(n int) string {
	if n < 0 || n*2+1 >= len(m.indexes) {
		panic(pyExc("IndexError", "no such group"))
	}
	start, end := m.indexes[n*2], m.indexes[n*2+1]
	if start < 0 {
		return ""
	}
	return m.text[start:end]
}
func (m *pyMatch) groupOrNone(n int) any {
	if n < 0 || n*2+1 >= len(m.indexes) {
		panic(pyExc("IndexError", "no such group"))
	}
	start, end := m.indexes[n*2], m.indexes[n*2+1]
	if start < 0 {
		return nil
	}
	return m.text[start:end]
}
func (m *pyMatch) groupByName(name string) string {
	n, ok := m.pattern.names[name]
	if !ok {
		panic(pyExc("IndexError", "no such group"))
	}
	return m.group(n)
}

func pyReEscape(s string) string {
	var b strings.Builder
	for _, r := range s {
		if strings.ContainsRune(`()[]{}?*+-|^$\\.&~# \t\n\r\v\f`, r) {
			b.WriteRune('\\')
		}
		b.WriteRune(r)
	}
	return b.String()
}

// 📌 Pattern / Match属性
func pyPatternAttr(p *pyPattern, name string) any {
	switch name {
	case "pattern":
		return p.source
	case "flags":
		return pyInt(int64(p.flags))
	case "groups":
		return pyInt(int64(p.groups))
	case "groupindex":
		d := pyNewDict()
		for k, v := range p.names {
			pyDictSet(d, k, pyInt(int64(v)))
		}
		return d
	}
	return pyBoundMethod(name, func(args []any,
		kwargs map[string]any) any {
		text := ""
		pos, endpos := 0, -1
		// 💡 sub/subnは第1引数が置換（文字列か関数）
		if len(args) > 0 && name != "sub" && name != "subn" {
			text = pyArgStr(args, 0, name)
		}
		if len(args) > 1 && name != "sub" && name != "subn" &&
			name != "split" {
			pos = int(pyToInt64(args[1]))
		}
		if len(args) > 2 && name != "sub" && name != "subn" &&
			name != "split" {
			endpos = int(pyToInt64(args[2]))
		}
		if endpos >= 0 && endpos < utf8.RuneCountInString(text) {
			text = string([]rune(text)[:endpos])
		}
		switch name {
		case "search":
			if m := pyReSearch(p, text, pos); m != nil {
				return m
			}
			return nil
		case "match":
			if m := pyReMatchAt(p, text, pos); m != nil {
				return m
			}
			return nil
		case "fullmatch":
			if m := pyReFullMatch(p, text, pos, -1); m != nil {
				return m
			}
			return nil
		case "finditer":
			matches := pyReFindIter(p, text, pos)
			items := make([]any, len(matches))
			for i, m := range matches {
				items[i] = m
			}
			return &pyList{items: items}
		case "findall":
			var out []any
			for _, m := range pyReFindIter(p, text, pos) {
				if p.groups == 0 {
					out = append(out, m.group(0))
				} else if p.groups == 1 {
					out = append(out, m.group(1))
				} else {
					tuple := make([]any, p.groups)
					for g := 1; g <= p.groups; g++ {
						tuple[g-1] = m.group(g)
					}
					out = append(out, &pyTuple{items: tuple})
				}
			}
			return &pyList{items: out}
		case "split":
			maxsplit := 0
			if len(args) > 1 {
				maxsplit = int(pyToInt64(args[1]))
			}
			return pyReSplit(p, text, maxsplit)
		case "sub", "subn":
			repl := args[0]
			text = pyArgStr(args, 1, name)
			count := 0
			if len(args) > 2 {
				count = int(pyToInt64(args[2]))
			}
			result, n := pyReSub(p, repl, text, count)
			if name == "subn" {
				return &pyTuple{items: []any{result, pyInt(int64(n))}}
			}
			return result
		}
		pyAttrError(p, name)
		return nil
	})
}
func pyReSplit(p *pyPattern, text string, maxsplit int) *pyList {
	var out []any
	matches := pyReFindIter(p, text, 0)
	last := 0
	done := 0
	for _, m := range matches {
		if maxsplit > 0 && done >= maxsplit {
			break
		}
		out = append(out, text[last:m.indexes[0]])
		for g := 1; g <= p.groups; g++ {
			out = append(out, m.groupOrNone(g))
		}
		last = m.indexes[1]
		done++
	}
	out = append(out, text[last:])
	return &pyList{items: out}
}
func pyReSub(p *pyPattern, repl any, text string, count int) (string, int) {
	matches := pyReFindIter(p, text, 0)
	var b strings.Builder
	last := 0
	done := 0
	for _, m := range matches {
		if count > 0 && done >= count {
			break
		}
		b.WriteString(text[last:m.indexes[0]])
		if s, ok := repl.(string); ok {
			b.WriteString(pyReExpand(m, s))
		} else {
			b.WriteString(pyStr(pyCall(repl, []any{m}, nil)))
		}
		last = m.indexes[1]
		done++
	}
	b.WriteString(text[last:])
	return b.String(), done
}

func pyMatchAttr(m *pyMatch, name string) any {
	switch name {
	case "re":
		return m.pattern
	case "string":
		return m.text
	case "pos":
		return pyInt(0)
	case "endpos":
		return pyInt(int64(utf8.RuneCountInString(m.text)))
	case "lastindex":
		for g := m.pattern.groups; g >= 1; g-- {
			if m.indexes[g*2] >= 0 {
				return pyInt(int64(g))
			}
		}
		return nil
	case "lastgroup":
		for g := m.pattern.groups; g >= 1; g-- {
			if m.indexes[g*2] >= 0 {
				for n, idx := range m.pattern.names {
					if idx == g {
						return n
					}
				}
				return nil
			}
		}
		return nil
	}
	return pyBoundMethod(name, func(args []any,
		kwargs map[string]any) any {
		groupIndex := func(v any) int {
			if s, ok := v.(string); ok {
				n, ok := m.pattern.names[s]
				if !ok {
					panic(pyExc("IndexError", "no such group"))
				}
				return n
			}
			return int(pyToInt64(v))
		}
		switch name {
		case "group":
			if len(args) == 0 {
				return m.group(0)
			}
			if len(args) == 1 {
				return m.groupOrNone(groupIndex(args[0]))
			}
			items := make([]any, len(args))
			for i, a := range args {
				items[i] = m.groupOrNone(groupIndex(a))
			}
			return &pyTuple{items: items}
		case "groups":
			var def any
			if len(args) > 0 {
				def = args[0]
			}
			items := make([]any, m.pattern.groups)
			for g := 1; g <= m.pattern.groups; g++ {
				v := m.groupOrNone(g)
				if v == nil {
					v = def
				}
				items[g-1] = v
			}
			return &pyTuple{items: items}
		case "groupdict":
			var def any
			if len(args) > 0 {
				def = args[0]
			}
			d := pyNewDict()
			// 💡 グループ番号順に並べる
			type nameIdx struct {
				name string
				idx  int
			}
			var ordered []nameIdx
			for n, idx := range m.pattern.names {
				ordered = append(ordered, nameIdx{n, idx})
			}
			sort.Slice(ordered, func(i, j int) bool {
				return ordered[i].idx < ordered[j].idx
			})
			for _, e := range ordered {
				v := m.groupOrNone(e.idx)
				if v == nil {
					v = def
				}
				pyDictSet(d, e.name, v)
			}
			return d
		case "start", "end", "span":
			g := 0
			if len(args) > 0 {
				g = groupIndex(args[0])
			}
			start := m.indexes[g*2]
			end := m.indexes[g*2+1]
			if start >= 0 {
				start = pyByteToRune(m.text, start)
				end = pyByteToRune(m.text, end)
			}
			switch name {
			case "start":
				return pyInt(int64(start))
			case "end":
				return pyInt(int64(end))
			default:
				return &pyTuple{items: []any{pyInt(int64(start)),
					pyInt(int64(end))}}
			}
		case "expand":
			return pyReExpand(m, pyArgStr(args, 0, name))
		}
		pyAttrError(m, name)
		return nil
	})
}
