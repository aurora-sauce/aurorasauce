// 📌 Aurora Sauce Language 単体実行系（Go、標準ライブラリのみ）
// Python版（src/asl）を正とし、言語コアを移植したもの。
// 対応範囲・未対応範囲は README.md を参照。
package main

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"sort"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

const version = "0.1.0"

// 📌 字句解析
type tokKind int

const (
	tEOF tokKind = iota
	tIdent
	tNumber
	tString
	tSymbol
	tKeyword
)

type token struct {
	kind tokKind
	text string
	line int
}

var keywords = map[string]bool{
	"say": true, "add": true, "if": true, "else": true,
	"repeat": true, "recipe": true, "serve": true, "ask": true,
	"try": true, "rescue": true, "while": true, "break": true,
	"continue": true, "import": true, "true": true, "false": true,
}

func lex(src string) ([]token, error) {
	src = strings.TrimPrefix(src, "\ufeff")
	runes := []rune(src)
	var toks []token
	line := 1
	i := 0
	for i < len(runes) {
		c := runes[i]
		if unicode.IsSpace(c) {
			if c == '\n' {
				line++
			}
			i++
			continue
		}
		if c == '#' {
			for i < len(runes) && runes[i] != '\n' {
				i++
			}
			continue
		}
		if i+1 < len(runes) {
			pair := string(runes[i : i+2])
			if pair == "==" || pair == "!=" || pair == "<=" || pair == ">=" {
				toks = append(toks, token{tSymbol, pair, line})
				i += 2
				continue
			}
		}
		if strings.ContainsRune(";+-*/%=<>(){}[],:", c) {
			toks = append(toks, token{tSymbol, string(c), line})
			i++
			continue
		}
		if c == '"' {
			startLine := line
			i++
			start := i
			for i < len(runes) && runes[i] != '"' {
				if runes[i] == '\n' {
					line++
				}
				i++
			}
			if i >= len(runes) {
				return nil, fmt.Errorf("line %d: unterminated string", startLine)
			}
			toks = append(toks, token{tString, string(runes[start:i]), startLine})
			i++
			continue
		}
		if c >= '0' && c <= '9' {
			start := i
			for i < len(runes) && runes[i] >= '0' && runes[i] <= '9' {
				i++
			}
			if i+1 < len(runes) && runes[i] == '.' &&
				runes[i+1] >= '0' && runes[i+1] <= '9' {
				i++
				for i < len(runes) && runes[i] >= '0' && runes[i] <= '9' {
					i++
				}
			}
			toks = append(toks, token{tNumber, string(runes[start:i]), line})
			continue
		}
		if unicode.IsLetter(c) || c == '_' {
			start := i
			for i < len(runes) &&
				(unicode.IsLetter(runes[i]) || unicode.IsDigit(runes[i]) ||
					runes[i] == '_') {
				i++
			}
			word := string(runes[start:i])
			kind := tIdent
			if keywords[word] {
				kind = tKeyword
			}
			toks = append(toks, token{kind, word, line})
			continue
		}
		return nil, fmt.Errorf("line %d: 使えない文字 '%c' があります", line, c)
	}
	toks = append(toks, token{tEOF, "", line})
	return toks, nil
}

// 📌 構文木
type node struct {
	kind string
	text string
	line int
	kids []*node
	// 💡 辞書リテラルのキー（kidsと対応）
	keys []string
}

// 📌 構文解析
type parser struct {
	toks []token
	pos  int
}

func (p *parser) peek() token { return p.toks[p.pos] }
func (p *parser) next() token { t := p.toks[p.pos]; p.pos++; return t }
func (p *parser) at(s string) bool {
	t := p.peek()
	return t.text == s && (t.kind == tSymbol || t.kind == tKeyword)
}
func (p *parser) expect(s string) (token, error) {
	if !p.at(s) {
		t := p.peek()
		return t, fmt.Errorf("line %d: '%s' が必要です（'%s' がありました）",
			t.line, s, t.text)
	}
	return p.next(), nil
}

func parseProgram(toks []token) ([]*node, error) {
	p := &parser{toks: toks}
	var stmts []*node
	for p.peek().kind != tEOF {
		s, err := p.statement()
		if err != nil {
			return nil, err
		}
		stmts = append(stmts, s)
	}
	return stmts, nil
}

func (p *parser) block() ([]*node, error) {
	if _, err := p.expect("{"); err != nil {
		return nil, err
	}
	var stmts []*node
	for !p.at("}") {
		if p.peek().kind == tEOF {
			return nil, fmt.Errorf("line %d: '}' が必要です", p.peek().line)
		}
		s, err := p.statement()
		if err != nil {
			return nil, err
		}
		stmts = append(stmts, s)
	}
	p.next()
	return stmts, nil
}

func (p *parser) statement() (*node, error) {
	t := p.peek()
	switch {
	case p.at("say"):
		p.next()
		e, err := p.expression()
		if err != nil {
			return nil, err
		}
		if _, err := p.expect(";"); err != nil {
			return nil, err
		}
		return &node{kind: "say", line: t.line, kids: []*node{e}}, nil
	case p.at("add"):
		p.next()
		name := p.next()
		if name.kind != tIdent {
			return nil, fmt.Errorf("line %d: 変数名が必要です", name.line)
		}
		if _, err := p.expect("="); err != nil {
			return nil, err
		}
		e, err := p.expression()
		if err != nil {
			return nil, err
		}
		if _, err := p.expect(";"); err != nil {
			return nil, err
		}
		return &node{kind: "add", text: name.text, line: t.line,
			kids: []*node{e}}, nil
	case p.at("if"):
		p.next()
		cond, err := p.expression()
		if err != nil {
			return nil, err
		}
		then, err := p.block()
		if err != nil {
			return nil, err
		}
		n := &node{kind: "if", line: t.line, kids: []*node{cond}}
		n.kids = append(n.kids, &node{kind: "block", kids: then})
		if p.at("else") {
			p.next()
			els, err := p.block()
			if err != nil {
				return nil, err
			}
			n.kids = append(n.kids, &node{kind: "block", kids: els})
		}
		return n, nil
	case p.at("repeat"):
		p.next()
		count, err := p.expression()
		if err != nil {
			return nil, err
		}
		body, err := p.block()
		if err != nil {
			return nil, err
		}
		return &node{kind: "repeat", line: t.line,
			kids: []*node{count, {kind: "block", kids: body}}}, nil
	case p.at("while"):
		p.next()
		cond, err := p.expression()
		if err != nil {
			return nil, err
		}
		body, err := p.block()
		if err != nil {
			return nil, err
		}
		return &node{kind: "while", line: t.line,
			kids: []*node{cond, {kind: "block", kids: body}}}, nil
	case p.at("break"), p.at("continue"):
		p.next()
		if _, err := p.expect(";"); err != nil {
			return nil, err
		}
		return &node{kind: t.text, line: t.line}, nil
	case p.at("recipe"):
		p.next()
		name := p.next()
		if name.kind != tIdent {
			return nil, fmt.Errorf("line %d: レシピ名が必要です", name.line)
		}
		if _, err := p.expect("("); err != nil {
			return nil, err
		}
		var params []string
		if !p.at(")") {
			for {
				param := p.next()
				if param.kind != tIdent {
					return nil, fmt.Errorf("line %d: 引数名が必要です", param.line)
				}
				params = append(params, param.text)
				if !p.at(",") {
					break
				}
				p.next()
			}
		}
		if _, err := p.expect(")"); err != nil {
			return nil, err
		}
		body, err := p.block()
		if err != nil {
			return nil, err
		}
		return &node{kind: "recipe", text: name.text, line: t.line,
			keys: params, kids: body}, nil
	case p.at("serve"):
		p.next()
		e, err := p.expression()
		if err != nil {
			return nil, err
		}
		if _, err := p.expect(";"); err != nil {
			return nil, err
		}
		return &node{kind: "serve", line: t.line, kids: []*node{e}}, nil
	case p.at("try"):
		p.next()
		body, err := p.block()
		if err != nil {
			return nil, err
		}
		if _, err := p.expect("rescue"); err != nil {
			return nil, err
		}
		n := &node{kind: "try", line: t.line,
			kids: []*node{{kind: "block", kids: body}}}
		if p.peek().kind == tIdent {
			n.text = p.next().text
		}
		rescue, err := p.block()
		if err != nil {
			return nil, err
		}
		n.kids = append(n.kids, &node{kind: "block", kids: rescue})
		return n, nil
	case p.at("import"):
		return nil, fmt.Errorf("line %d: import はGo実行系では未対応です", t.line)
	case t.kind == tIdent:
		// 💡 代入・添字代入・呼び出し文を先読みで切り分ける
		save := p.pos
		name := p.next()
		if p.at("=") {
			p.next()
			e, err := p.expression()
			if err != nil {
				return nil, err
			}
			if _, err := p.expect(";"); err != nil {
				return nil, err
			}
			return &node{kind: "assign", text: name.text, line: t.line,
				kids: []*node{e}}, nil
		}
		if p.at("[") {
			p.next()
			idx, err := p.expression()
			if err != nil {
				return nil, err
			}
			if _, err := p.expect("]"); err != nil {
				return nil, err
			}
			if p.at("=") {
				p.next()
				e, err := p.expression()
				if err != nil {
					return nil, err
				}
				if _, err := p.expect(";"); err != nil {
					return nil, err
				}
				return &node{kind: "indexAssign", text: name.text,
					line: t.line, kids: []*node{idx, e}}, nil
			}
		}
		p.pos = save
		e, err := p.expression()
		if err != nil {
			return nil, err
		}
		if _, err := p.expect(";"); err != nil {
			return nil, err
		}
		return &node{kind: "exprStmt", line: t.line, kids: []*node{e}}, nil
	default:
		return nil, fmt.Errorf("line %d: 文の始まりとして使えません: '%s'",
			t.line, t.text)
	}
}

func (p *parser) expression() (*node, error) { return p.comparison() }

func (p *parser) comparison() (*node, error) {
	left, err := p.additive()
	if err != nil {
		return nil, err
	}
	for {
		t := p.peek()
		if t.text != "==" && t.text != "!=" && t.text != "<" &&
			t.text != "<=" && t.text != ">" && t.text != ">=" {
			return left, nil
		}
		p.next()
		right, err := p.additive()
		if err != nil {
			return nil, err
		}
		left = &node{kind: "binary", text: t.text, line: t.line,
			kids: []*node{left, right}}
	}
}

func (p *parser) additive() (*node, error) {
	left, err := p.multiplicative()
	if err != nil {
		return nil, err
	}
	for p.at("+") || p.at("-") {
		t := p.next()
		right, err := p.multiplicative()
		if err != nil {
			return nil, err
		}
		left = &node{kind: "binary", text: t.text, line: t.line,
			kids: []*node{left, right}}
	}
	return left, nil
}

func (p *parser) multiplicative() (*node, error) {
	left, err := p.factor()
	if err != nil {
		return nil, err
	}
	for p.at("*") || p.at("/") || p.at("%") {
		t := p.next()
		right, err := p.factor()
		if err != nil {
			return nil, err
		}
		left = &node{kind: "binary", text: t.text, line: t.line,
			kids: []*node{left, right}}
	}
	return left, nil
}

func (p *parser) factor() (*node, error) {
	if p.at("-") {
		t := p.next()
		e, err := p.factor()
		if err != nil {
			return nil, err
		}
		return &node{kind: "negate", line: t.line, kids: []*node{e}}, nil
	}
	return p.primary()
}

func (p *parser) primary() (*node, error) {
	t := p.next()
	var n *node
	switch {
	case t.kind == tNumber:
		n = &node{kind: "number", text: t.text, line: t.line}
	case t.kind == tString:
		n = &node{kind: "string", text: t.text, line: t.line}
	case t.kind == tKeyword && (t.text == "true" || t.text == "false"):
		n = &node{kind: "bool", text: t.text, line: t.line}
	case t.kind == tKeyword && t.text == "ask":
		e, err := p.primary()
		if err != nil {
			return nil, err
		}
		n = &node{kind: "ask", line: t.line, kids: []*node{e}}
	case t.kind == tSymbol && t.text == "(":
		e, err := p.expression()
		if err != nil {
			return nil, err
		}
		if _, err := p.expect(")"); err != nil {
			return nil, err
		}
		n = e
	case t.kind == tSymbol && t.text == "[":
		n = &node{kind: "list", line: t.line}
		if !p.at("]") {
			for {
				e, err := p.expression()
				if err != nil {
					return nil, err
				}
				n.kids = append(n.kids, e)
				if !p.at(",") {
					break
				}
				p.next()
			}
		}
		if _, err := p.expect("]"); err != nil {
			return nil, err
		}
	case t.kind == tSymbol && t.text == "{":
		n = &node{kind: "dict", line: t.line}
		if !p.at("}") {
			for {
				key := p.next()
				if key.kind != tString {
					return nil, fmt.Errorf(
						"line %d: 辞書のキーは文字列が必要です", key.line)
				}
				if _, err := p.expect(":"); err != nil {
					return nil, err
				}
				e, err := p.expression()
				if err != nil {
					return nil, err
				}
				n.keys = append(n.keys, key.text)
				n.kids = append(n.kids, e)
				if !p.at(",") {
					break
				}
				p.next()
			}
		}
		if _, err := p.expect("}"); err != nil {
			return nil, err
		}
	case t.kind == tIdent:
		if p.at("(") {
			p.next()
			n = &node{kind: "call", text: t.text, line: t.line}
			if !p.at(")") {
				for {
					e, err := p.expression()
					if err != nil {
						return nil, err
					}
					n.kids = append(n.kids, e)
					if !p.at(",") {
						break
					}
					p.next()
				}
			}
			if _, err := p.expect(")"); err != nil {
				return nil, err
			}
		} else {
			n = &node{kind: "ident", text: t.text, line: t.line}
		}
	default:
		return nil, fmt.Errorf("line %d: 式として読めません: '%s'", t.line, t.text)
	}
	// 💡 添字参照の連鎖
	for p.at("[") {
		p.next()
		idx, err := p.expression()
		if err != nil {
			return nil, err
		}
		if _, err := p.expect("]"); err != nil {
			return nil, err
		}
		n = &node{kind: "index", line: t.line, kids: []*node{n, idx}}
	}
	return n, nil
}

// 📌 値
type value struct {
	kind  string // number, string, bool, list, dict, none
	num   float64
	isInt bool
	str   string
	b     bool
	list  *[]value
	dict  *dictVal
}

type dictVal struct {
	keys []string
	vals map[string]value
}

func numVal(f float64) value {
	return value{kind: "number", num: f, isInt: f == math.Trunc(f) &&
		!math.IsInf(f, 0)}
}
func intVal(i int64) value {
	return value{kind: "number", num: float64(i), isInt: true}
}
func strVal(s string) value { return value{kind: "string", str: s} }
func boolVal(b bool) value  { return value{kind: "bool", b: b} }
func noneVal() value        { return value{kind: "none"} }

// 💡 Python版の表示形式に合わせる
func display(v value) string {
	switch v.kind {
	case "number":
		if v.isInt {
			return strconv.FormatInt(int64(v.num), 10)
		}
		return strconv.FormatFloat(v.num, 'g', -1, 64)
	case "string":
		return v.str
	case "bool":
		if v.b {
			return "true"
		}
		return "false"
	case "list":
		parts := make([]string, len(*v.list))
		for i, e := range *v.list {
			parts[i] = displayNested(e)
		}
		return "[" + strings.Join(parts, ", ") + "]"
	case "dict":
		parts := make([]string, 0, len(v.dict.keys))
		for _, k := range v.dict.keys {
			parts = append(parts,
				strconv.Quote(k)+": "+displayNested(v.dict.vals[k]))
		}
		return "{" + strings.Join(parts, ", ") + "}"
	default:
		return ""
	}
}

func displayNested(v value) string {
	if v.kind == "string" {
		return strconv.Quote(v.str)
	}
	return display(v)
}

func typeName(v value) string {
	switch v.kind {
	case "number":
		return "数値"
	case "string":
		return "文字列"
	case "bool":
		return "真偽値"
	case "list":
		return "リスト"
	case "dict":
		return "辞書"
	default:
		return "なし"
	}
}

func valuesEqual(a, b value) bool {
	if a.kind != b.kind {
		return false
	}
	switch a.kind {
	case "number":
		return a.num == b.num
	case "string":
		return a.str == b.str
	case "bool":
		return a.b == b.b
	case "list":
		if len(*a.list) != len(*b.list) {
			return false
		}
		for i := range *a.list {
			if !valuesEqual((*a.list)[i], (*b.list)[i]) {
				return false
			}
		}
		return true
	case "dict":
		if len(a.dict.keys) != len(b.dict.keys) {
			return false
		}
		for _, k := range a.dict.keys {
			bv, ok := b.dict.vals[k]
			if !ok || !valuesEqual(a.dict.vals[k], bv) {
				return false
			}
		}
		return true
	default:
		return true
	}
}

// 📌 評価
type flowSignal int

const (
	flowNone flowSignal = iota
	flowBreak
	flowContinue
	flowServe
)

type recipe struct {
	params []string
	body   []*node
}

type interp struct {
	globals map[string]value
	locals  []map[string]value
	recipes map[string]recipe
	in      *bufio.Reader
	out     *bufio.Writer
	serve   value
}

func (in *interp) lookup(name string) (value, bool) {
	for i := len(in.locals) - 1; i >= 0; i-- {
		if v, ok := in.locals[i][name]; ok {
			return v, true
		}
	}
	v, ok := in.globals[name]
	return v, ok
}

func (in *interp) declare(name string, v value) {
	if len(in.locals) > 0 {
		in.locals[len(in.locals)-1][name] = v
	} else {
		in.globals[name] = v
	}
}

func (in *interp) assign(name string, v value, line int) error {
	for i := len(in.locals) - 1; i >= 0; i-- {
		if _, ok := in.locals[i][name]; ok {
			in.locals[i][name] = v
			return nil
		}
	}
	if len(in.locals) > 0 {
		// 💡 レシピ内から外の変数は書き換えられない（Python版仕様）
		if _, ok := in.globals[name]; ok {
			return fmt.Errorf(
				"line %d: レシピの中から外の変数 '%s' は書き換えられません",
				line, name)
		}
		return fmt.Errorf("line %d: 変数 '%s' はまだありません", line, name)
	}
	if _, ok := in.globals[name]; !ok {
		return fmt.Errorf("line %d: 変数 '%s' はまだありません", line, name)
	}
	in.globals[name] = v
	return nil
}

func (in *interp) execBlock(stmts []*node) (flowSignal, error) {
	for _, s := range stmts {
		flow, err := in.exec(s)
		if err != nil || flow != flowNone {
			return flow, err
		}
	}
	return flowNone, nil
}

func (in *interp) exec(n *node) (flowSignal, error) {
	switch n.kind {
	case "say":
		v, err := in.eval(n.kids[0])
		if err != nil {
			return flowNone, err
		}
		fmt.Fprintf(in.out, "AURORA: %s\n", display(v))
		return flowNone, nil
	case "add":
		v, err := in.eval(n.kids[0])
		if err != nil {
			return flowNone, err
		}
		in.declare(n.text, v)
		return flowNone, nil
	case "assign":
		v, err := in.eval(n.kids[0])
		if err != nil {
			return flowNone, err
		}
		return flowNone, in.assign(n.text, v, n.line)
	case "indexAssign":
		target, ok := in.lookup(n.text)
		if !ok {
			return flowNone, fmt.Errorf(
				"line %d: 変数 '%s' はまだありません", n.line, n.text)
		}
		idx, err := in.eval(n.kids[0])
		if err != nil {
			return flowNone, err
		}
		v, err := in.eval(n.kids[1])
		if err != nil {
			return flowNone, err
		}
		switch target.kind {
		case "list":
			i, err := indexInt(idx, len(*target.list), n.line)
			if err != nil {
				return flowNone, err
			}
			(*target.list)[i] = v
		case "dict":
			if idx.kind != "string" {
				return flowNone, fmt.Errorf(
					"line %d: 辞書のキーは文字列が必要です", n.line)
			}
			if _, exists := target.dict.vals[idx.str]; !exists {
				target.dict.keys = append(target.dict.keys, idx.str)
			}
			target.dict.vals[idx.str] = v
		default:
			return flowNone, fmt.Errorf(
				"line %d: %sの要素は書き換えられません", n.line, typeName(target))
		}
		return flowNone, nil
	case "if":
		cond, err := in.eval(n.kids[0])
		if err != nil {
			return flowNone, err
		}
		if cond.kind != "bool" {
			return flowNone, fmt.Errorf(
				"line %d: 条件は真偽値が必要です（%sがありました）",
				n.line, typeName(cond))
		}
		if cond.b {
			return in.execBlock(n.kids[1].kids)
		}
		if len(n.kids) > 2 {
			return in.execBlock(n.kids[2].kids)
		}
		return flowNone, nil
	case "repeat":
		count, err := in.eval(n.kids[0])
		if err != nil {
			return flowNone, err
		}
		if count.kind != "number" || !count.isInt || count.num < 0 {
			return flowNone, fmt.Errorf(
				"line %d: repeat の回数は0以上の整数が必要です", n.line)
		}
		for i := int64(0); i < int64(count.num); i++ {
			flow, err := in.execBlock(n.kids[1].kids)
			if err != nil {
				return flowNone, err
			}
			if flow == flowBreak {
				break
			}
			if flow == flowServe {
				return flowServe, nil
			}
		}
		return flowNone, nil
	case "while":
		for {
			cond, err := in.eval(n.kids[0])
			if err != nil {
				return flowNone, err
			}
			if cond.kind != "bool" {
				return flowNone, fmt.Errorf(
					"line %d: 条件は真偽値が必要です（%sがありました）",
					n.line, typeName(cond))
			}
			if !cond.b {
				break
			}
			flow, err := in.execBlock(n.kids[1].kids)
			if err != nil {
				return flowNone, err
			}
			if flow == flowBreak {
				break
			}
			if flow == flowServe {
				return flowServe, nil
			}
		}
		return flowNone, nil
	case "break":
		return flowBreak, nil
	case "continue":
		return flowContinue, nil
	case "recipe":
		in.recipes[n.text] = recipe{params: n.keys, body: n.kids}
		return flowNone, nil
	case "serve":
		v, err := in.eval(n.kids[0])
		if err != nil {
			return flowNone, err
		}
		in.serve = v
		return flowServe, nil
	case "try":
		flow, err := in.execBlock(n.kids[0].kids)
		if err == nil {
			return flow, nil
		}
		if n.text != "" {
			in.declare(n.text, strVal(err.Error()))
		}
		return in.execBlock(n.kids[1].kids)
	case "exprStmt":
		_, err := in.eval(n.kids[0])
		return flowNone, err
	default:
		return flowNone, fmt.Errorf("line %d: 未対応の文です: %s", n.line, n.kind)
	}
}

func indexInt(idx value, length int, line int) (int, error) {
	if idx.kind != "number" || !idx.isInt {
		return 0, fmt.Errorf("line %d: 添字は整数が必要です", line)
	}
	i := int(idx.num)
	if i < 0 || i >= length {
		return 0, fmt.Errorf("line %d: 添字 %d は範囲外です", line, i)
	}
	return i, nil
}

func (in *interp) eval(n *node) (value, error) {
	switch n.kind {
	case "number":
		if strings.Contains(n.text, ".") {
			f, err := strconv.ParseFloat(n.text, 64)
			if err != nil {
				return noneVal(), fmt.Errorf("line %d: 数値を読めません", n.line)
			}
			return value{kind: "number", num: f}, nil
		}
		i, err := strconv.ParseInt(n.text, 10, 64)
		if err != nil {
			f, ferr := strconv.ParseFloat(n.text, 64)
			if ferr != nil {
				return noneVal(), fmt.Errorf("line %d: 数値を読めません", n.line)
			}
			return numVal(f), nil
		}
		return intVal(i), nil
	case "string":
		return strVal(n.text), nil
	case "bool":
		return boolVal(n.text == "true"), nil
	case "ident":
		v, ok := in.lookup(n.text)
		if !ok {
			return noneVal(), fmt.Errorf(
				"line %d: 変数 '%s' はまだありません", n.line, n.text)
		}
		return v, nil
	case "list":
		items := make([]value, 0, len(n.kids))
		for _, kid := range n.kids {
			v, err := in.eval(kid)
			if err != nil {
				return noneVal(), err
			}
			items = append(items, v)
		}
		return value{kind: "list", list: &items}, nil
	case "dict":
		d := &dictVal{vals: map[string]value{}}
		for i, kid := range n.kids {
			v, err := in.eval(kid)
			if err != nil {
				return noneVal(), err
			}
			key := n.keys[i]
			if _, exists := d.vals[key]; !exists {
				d.keys = append(d.keys, key)
			}
			d.vals[key] = v
		}
		return value{kind: "dict", dict: d}, nil
	case "index":
		target, err := in.eval(n.kids[0])
		if err != nil {
			return noneVal(), err
		}
		idx, err := in.eval(n.kids[1])
		if err != nil {
			return noneVal(), err
		}
		switch target.kind {
		case "list":
			i, err := indexInt(idx, len(*target.list), n.line)
			if err != nil {
				return noneVal(), err
			}
			return (*target.list)[i], nil
		case "string":
			runes := []rune(target.str)
			i, err := indexInt(idx, len(runes), n.line)
			if err != nil {
				return noneVal(), err
			}
			return strVal(string(runes[i])), nil
		case "dict":
			if idx.kind != "string" {
				return noneVal(), fmt.Errorf(
					"line %d: 辞書のキーは文字列が必要です", n.line)
			}
			v, ok := target.dict.vals[idx.str]
			if !ok {
				return noneVal(), fmt.Errorf(
					"line %d: キー '%s' は辞書にありません", n.line, idx.str)
			}
			return v, nil
		default:
			return noneVal(), fmt.Errorf(
				"line %d: %sに添字は使えません", n.line, typeName(target))
		}
	case "negate":
		v, err := in.eval(n.kids[0])
		if err != nil {
			return noneVal(), err
		}
		if v.kind != "number" {
			return noneVal(), fmt.Errorf(
				"line %d: - は数値にだけ使えます", n.line)
		}
		return value{kind: "number", num: -v.num, isInt: v.isInt}, nil
	case "ask":
		prompt, err := in.eval(n.kids[0])
		if err != nil {
			return noneVal(), err
		}
		fmt.Fprint(in.out, display(prompt))
		in.out.Flush()
		text, err := in.in.ReadString('\n')
		if err != nil && text == "" {
			return noneVal(), fmt.Errorf("line %d: 入力が終わりました", n.line)
		}
		return strVal(strings.TrimRight(text, "\r\n")), nil
	case "binary":
		return in.evalBinary(n)
	case "call":
		return in.evalCall(n)
	default:
		return noneVal(), fmt.Errorf("line %d: 未対応の式です: %s", n.line, n.kind)
	}
}

func (in *interp) evalBinary(n *node) (value, error) {
	left, err := in.eval(n.kids[0])
	if err != nil {
		return noneVal(), err
	}
	right, err := in.eval(n.kids[1])
	if err != nil {
		return noneVal(), err
	}
	switch n.text {
	case "==":
		return boolVal(valuesEqual(left, right)), nil
	case "!=":
		return boolVal(!valuesEqual(left, right)), nil
	case "<", "<=", ">", ">=":
		if left.kind == "number" && right.kind == "number" {
			switch n.text {
			case "<":
				return boolVal(left.num < right.num), nil
			case "<=":
				return boolVal(left.num <= right.num), nil
			case ">":
				return boolVal(left.num > right.num), nil
			default:
				return boolVal(left.num >= right.num), nil
			}
		}
		if left.kind == "string" && right.kind == "string" {
			switch n.text {
			case "<":
				return boolVal(left.str < right.str), nil
			case "<=":
				return boolVal(left.str <= right.str), nil
			case ">":
				return boolVal(left.str > right.str), nil
			default:
				return boolVal(left.str >= right.str), nil
			}
		}
		return noneVal(), fmt.Errorf(
			"line %d: %sと%sは比べられません", n.line,
			typeName(left), typeName(right))
	case "+":
		if left.kind == "string" || right.kind == "string" {
			return strVal(display(left) + display(right)), nil
		}
		if left.kind == "list" && right.kind == "list" {
			items := append(append([]value{}, *left.list...), *right.list...)
			return value{kind: "list", list: &items}, nil
		}
		if left.kind == "dict" && right.kind == "dict" {
			d := &dictVal{vals: map[string]value{}}
			for _, src := range []*dictVal{left.dict, right.dict} {
				for _, k := range src.keys {
					if _, exists := d.vals[k]; !exists {
						d.keys = append(d.keys, k)
					}
					d.vals[k] = src.vals[k]
				}
			}
			return value{kind: "dict", dict: d}, nil
		}
		if left.kind == "number" && right.kind == "number" {
			return value{kind: "number", num: left.num + right.num,
				isInt: left.isInt && right.isInt}, nil
		}
	case "-", "*", "/", "%":
		if left.kind == "number" && right.kind == "number" {
			switch n.text {
			case "-":
				return value{kind: "number", num: left.num - right.num,
					isInt: left.isInt && right.isInt}, nil
			case "*":
				return value{kind: "number", num: left.num * right.num,
					isInt: left.isInt && right.isInt}, nil
			case "/":
				if right.num == 0 {
					return noneVal(), fmt.Errorf(
						"line %d: 0では割れません", n.line)
				}
				return numVal(left.num / right.num), nil
			case "%":
				if right.num == 0 {
					return noneVal(), fmt.Errorf(
						"line %d: 0では割れません", n.line)
				}
				return value{kind: "number",
					num:   math.Mod(left.num, right.num),
					isInt: left.isInt && right.isInt}, nil
			}
		}
	}
	return noneVal(), fmt.Errorf("line %d: %s %s %s は計算できません",
		n.line, typeName(left), n.text, typeName(right))
}

// 📌 組み込みレシピ（コア範囲）
func (in *interp) evalCall(n *node) (value, error) {
	args := make([]value, 0, len(n.kids))
	for _, kid := range n.kids {
		v, err := in.eval(kid)
		if err != nil {
			return noneVal(), err
		}
		args = append(args, v)
	}
	if r, ok := in.recipes[n.text]; ok {
		if len(args) != len(r.params) {
			return noneVal(), fmt.Errorf(
				"line %d: レシピ '%s' の引数は%d個です（%d個ありました）",
				n.line, n.text, len(r.params), len(args))
		}
		scope := map[string]value{}
		for i, param := range r.params {
			scope[param] = args[i]
		}
		in.locals = append(in.locals, scope)
		flow, err := in.execBlock(r.body)
		in.locals = in.locals[:len(in.locals)-1]
		if err != nil {
			return noneVal(), err
		}
		if flow == flowServe {
			return in.serve, nil
		}
		return noneVal(), nil
	}
	return builtin(n.text, args, n.line)
}

func needArgs(name string, args []value, count int, line int) error {
	if len(args) != count {
		return fmt.Errorf("line %d: %s の引数は%d個です（%d個ありました）",
			line, name, count, len(args))
	}
	return nil
}

func builtin(name string, args []value, line int) (value, error) {
	switch name {
	case "count":
		if err := needArgs(name, args, 1, line); err != nil {
			return noneVal(), err
		}
		switch args[0].kind {
		case "list":
			return intVal(int64(len(*args[0].list))), nil
		case "dict":
			return intVal(int64(len(args[0].dict.keys))), nil
		case "string":
			return intVal(int64(utf8.RuneCountInString(args[0].str))), nil
		}
	case "push":
		if err := needArgs(name, args, 2, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "list" {
			*args[0].list = append(*args[0].list, args[1])
			return noneVal(), nil
		}
	case "pop":
		if err := needArgs(name, args, 1, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "list" {
			if len(*args[0].list) == 0 {
				return noneVal(), fmt.Errorf(
					"line %d: 空のリストからは取り出せません", line)
			}
			last := (*args[0].list)[len(*args[0].list)-1]
			*args[0].list = (*args[0].list)[:len(*args[0].list)-1]
			return last, nil
		}
	case "number":
		if err := needArgs(name, args, 1, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "number" {
			return args[0], nil
		}
		if args[0].kind == "string" {
			text := strings.TrimSpace(args[0].str)
			if i, err := strconv.ParseInt(text, 10, 64); err == nil {
				return intVal(i), nil
			}
			if f, err := strconv.ParseFloat(text, 64); err == nil {
				return numVal(f), nil
			}
			return noneVal(), fmt.Errorf(
				"line %d: '%s' は数値にできません", line, args[0].str)
		}
	case "text":
		if err := needArgs(name, args, 1, line); err != nil {
			return noneVal(), err
		}
		return strVal(display(args[0])), nil
	case "contains":
		if err := needArgs(name, args, 2, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "string" && args[1].kind == "string" {
			return boolVal(strings.Contains(args[0].str, args[1].str)), nil
		}
		if args[0].kind == "list" {
			for _, e := range *args[0].list {
				if valuesEqual(e, args[1]) {
					return boolVal(true), nil
				}
			}
			return boolVal(false), nil
		}
	case "replace":
		if err := needArgs(name, args, 3, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "string" && args[1].kind == "string" &&
			args[2].kind == "string" {
			return strVal(strings.ReplaceAll(
				args[0].str, args[1].str, args[2].str)), nil
		}
	case "slice":
		if err := needArgs(name, args, 3, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "string" && args[1].kind == "number" &&
			args[2].kind == "number" {
			runes := []rune(args[0].str)
			start, end := int(args[1].num), int(args[2].num)
			if start < 0 {
				start = 0
			}
			if end > len(runes) {
				end = len(runes)
			}
			if start > end {
				start = end
			}
			return strVal(string(runes[start:end])), nil
		}
		if args[0].kind == "list" && args[1].kind == "number" &&
			args[2].kind == "number" {
			items := *args[0].list
			start, end := int(args[1].num), int(args[2].num)
			if start < 0 {
				start = 0
			}
			if end > len(items) {
				end = len(items)
			}
			if start > end {
				start = end
			}
			sliced := append([]value{}, items[start:end]...)
			return value{kind: "list", list: &sliced}, nil
		}
	case "trim":
		if err := needArgs(name, args, 1, line); err == nil &&
			args[0].kind == "string" {
			return strVal(strings.TrimSpace(args[0].str)), nil
		}
	case "upper":
		if err := needArgs(name, args, 1, line); err == nil &&
			args[0].kind == "string" {
			return strVal(strings.ToUpper(args[0].str)), nil
		}
	case "lower":
		if err := needArgs(name, args, 1, line); err == nil &&
			args[0].kind == "string" {
			return strVal(strings.ToLower(args[0].str)), nil
		}
	case "split":
		if err := needArgs(name, args, 2, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "string" && args[1].kind == "string" {
			parts := strings.Split(args[0].str, args[1].str)
			items := make([]value, len(parts))
			for i, part := range parts {
				items[i] = strVal(part)
			}
			return value{kind: "list", list: &items}, nil
		}
	case "join":
		if err := needArgs(name, args, 2, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "list" && args[1].kind == "string" {
			parts := make([]string, len(*args[0].list))
			for i, e := range *args[0].list {
				parts[i] = display(e)
			}
			return strVal(strings.Join(parts, args[1].str)), nil
		}
	case "keys":
		if err := needArgs(name, args, 1, line); err == nil &&
			args[0].kind == "dict" {
			items := make([]value, len(args[0].dict.keys))
			for i, k := range args[0].dict.keys {
				items[i] = strVal(k)
			}
			return value{kind: "list", list: &items}, nil
		}
	case "values":
		if err := needArgs(name, args, 1, line); err == nil &&
			args[0].kind == "dict" {
			items := make([]value, len(args[0].dict.keys))
			for i, k := range args[0].dict.keys {
				items[i] = args[0].dict.vals[k]
			}
			return value{kind: "list", list: &items}, nil
		}
	case "has":
		if err := needArgs(name, args, 2, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "dict" && args[1].kind == "string" {
			_, ok := args[0].dict.vals[args[1].str]
			return boolVal(ok), nil
		}
	case "remove":
		if err := needArgs(name, args, 2, line); err != nil {
			return noneVal(), err
		}
		if args[0].kind == "dict" && args[1].kind == "string" {
			v, ok := args[0].dict.vals[args[1].str]
			if !ok {
				return noneVal(), fmt.Errorf(
					"line %d: キー '%s' は辞書にありません", line, args[1].str)
			}
			delete(args[0].dict.vals, args[1].str)
			keys := args[0].dict.keys[:0]
			for _, k := range args[0].dict.keys {
				if k != args[1].str {
					keys = append(keys, k)
				}
			}
			args[0].dict.keys = keys
			return v, nil
		}
	case "sort":
		if err := needArgs(name, args, 1, line); err == nil &&
			args[0].kind == "list" {
			items := append([]value{}, *args[0].list...)
			sort.SliceStable(items, func(i, j int) bool {
				if items[i].kind == "number" && items[j].kind == "number" {
					return items[i].num < items[j].num
				}
				return display(items[i]) < display(items[j])
			})
			return value{kind: "list", list: &items}, nil
		}
	}
	return noneVal(), fmt.Errorf(
		"line %d: レシピ '%s' はGo実行系では未対応か、まだありません",
		line, name)
}

// 📌 CLI
func runSource(src string, in *bufio.Reader, out *bufio.Writer) error {
	toks, err := lex(src)
	if err != nil {
		return err
	}
	stmts, err := parseProgram(toks)
	if err != nil {
		return err
	}
	interp := &interp{
		globals: map[string]value{},
		recipes: map[string]recipe{},
		in:      in,
		out:     out,
	}
	_, err = interp.execBlock(stmts)
	out.Flush()
	return err
}

func main() {
	args := os.Args[1:]
	if len(args) == 1 && (args[0] == "--version" || args[0] == "-v") {
		fmt.Printf("asl-go %s\n", version)
		return
	}
	if len(args) == 2 && args[0] == "run" {
		data, err := os.ReadFile(args[1])
		if err != nil {
			fmt.Fprintf(os.Stderr, "ファイルを読めません: %s\n", args[1])
			os.Exit(1)
		}
		out := bufio.NewWriter(os.Stdout)
		if err := runSource(string(data),
			bufio.NewReader(os.Stdin), out); err != nil {
			out.Flush()
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
		return
	}
	fmt.Fprintln(os.Stderr, "使い方: asl-go run <file.asl> | asl-go --version")
	os.Exit(2)
}
