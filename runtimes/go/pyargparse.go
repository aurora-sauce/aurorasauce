// 📌 argparse相当（cli.pyが使う範囲をPython版の表示に合わせる）
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type pyNamespace struct {
	attrs map[string]any
	order []string
}

func (ns *pyNamespace) set(name string, value any) {
	if _, ok := ns.attrs[name]; !ok {
		ns.order = append(ns.order, name)
	}
	ns.attrs[name] = value
}

type pyArgAction struct {
	dest          string
	help          string
	nargs         string // 💡 "" / "+" / "*" / "?" / "..."（REMAINDER）
	action        string // 💡 store / store_true / version / help
	version       string
	optionStrings []string
	choices       []string
	required      bool
	isSubparsers  bool
	subParsers    map[string]*pyArgParser
	subOrder      []string
	mutexGroup    int // 💡 -1: なし
}

type pyArgParser struct {
	prog        string
	description string
	helpText    string // 💡 親の一覧表示用（descriptionとは別）
	epilog      string
	actions     []*pyArgAction // 💡 定義順（-h含む）
	mutexCount  int
}

type pySubparsersAction struct {
	parser *pyArgParser
	action *pyArgAction
}
type pyMutexGroup struct {
	parser *pyArgParser
	index  int
}

func pyNewArgParser(prog, description, epilog string) *pyArgParser {
	p := &pyArgParser{prog: prog, description: description,
		epilog: epilog}
	// 💡 -h/--helpは最初に定義される
	p.actions = append(p.actions, &pyArgAction{
		dest: "help", action: "help",
		optionStrings: []string{"-h", "--help"},
		help:          "show this help message and exit",
		mutexGroup:    -1,
	})
	return p
}

func (p *pyArgParser) addArgument(args []any,
	kwargs map[string]any, mutexGroup int) *pyArgAction {
	action := &pyArgAction{action: "store", mutexGroup: mutexGroup}
	var names []string
	for _, a := range args {
		names = append(names, a.(string))
	}
	if len(names) > 0 && strings.HasPrefix(names[0], "-") {
		action.optionStrings = names
		// 💡 destは長い名前から作る
		for _, n := range names {
			if strings.HasPrefix(n, "--") {
				action.dest = strings.ReplaceAll(n[2:], "-", "_")
			}
		}
		if action.dest == "" {
			action.dest = names[0][1:]
		}
	} else if len(names) > 0 {
		action.dest = names[0]
	}
	if v, ok := kwargs["dest"]; ok {
		action.dest = v.(string)
	}
	if v, ok := kwargs["help"]; ok && v != nil {
		action.help = v.(string)
	}
	if v, ok := kwargs["action"]; ok {
		action.action = v.(string)
	}
	if v, ok := kwargs["version"]; ok {
		action.version = v.(string)
	}
	if v, ok := kwargs["nargs"]; ok {
		switch x := v.(type) {
		case string:
			action.nargs = x
		default:
			action.nargs = fmt.Sprint(pyToInt64(v))
		}
	}
	if v, ok := kwargs["required"]; ok {
		action.required = pyTruthy(v)
	}
	if v, ok := kwargs["choices"]; ok && v != nil {
		for _, e := range pyIterItems(v) {
			action.choices = append(action.choices, pyStr(e))
		}
	}
	p.actions = append(p.actions, action)
	return action
}

func (p *pyArgParser) positionals() []*pyArgAction {
	var out []*pyArgAction
	for _, a := range p.actions {
		if len(a.optionStrings) == 0 {
			out = append(out, a)
		}
	}
	return out
}
func (p *pyArgParser) optionals() []*pyArgAction {
	var out []*pyArgAction
	for _, a := range p.actions {
		if len(a.optionStrings) > 0 {
			out = append(out, a)
		}
	}
	return out
}

// 📌 使用法（usage）の組み立て
func (a *pyArgAction) metavar() string {
	if a.isSubparsers {
		return "{" + strings.Join(a.subOrder, ",") + "}"
	}
	return a.dest
}
func (a *pyArgAction) usagePart() string {
	if len(a.optionStrings) > 0 {
		// 💡 使用法では最初の名前を使う（-h等）
		name := a.optionStrings[0]
		part := name
		if a.action == "store" {
			if len(a.choices) > 0 {
				part += " {" + strings.Join(a.choices, ",") + "}"
			} else {
				part += " " + strings.ToUpper(a.dest)
			}
		}
		if a.required {
			return part
		}
		return "[" + part + "]"
	}
	switch a.nargs {
	case "+":
		return a.metavar() + " [" + a.metavar() + " ...]"
	case "*":
		return "[" + a.metavar() + " ...]"
	case "?":
		return "[" + a.metavar() + "]"
	case "...":
		return "..."
	}
	if a.isSubparsers {
		part := a.metavar() + " ..."
		if a.required {
			return part
		}
		return "[" + part + "]"
	}
	return a.metavar()
}

func (p *pyArgParser) usage() string {
	parts := []string{"usage:", p.prog}
	seenMutex := map[int]bool{}
	for _, a := range p.optionals() {
		if a.mutexGroup >= 0 {
			if seenMutex[a.mutexGroup] {
				continue
			}
			seenMutex[a.mutexGroup] = true
			var names []string
			for _, b := range p.optionals() {
				if b.mutexGroup == a.mutexGroup {
					names = append(names,
						strings.Trim(b.usagePart(), "[]"))
				}
			}
			parts = append(parts,
				"["+strings.Join(names, " | ")+"]")
			continue
		}
		parts = append(parts, a.usagePart())
	}
	for _, a := range p.positionals() {
		parts = append(parts, a.usagePart())
	}
	line := strings.Join(parts, " ")
	// 💡 長い場合は折り返す（argparseと同じ字下げ）
	width := pyTermWidth() - 2
	if len([]rune(line)) <= width {
		return line + "\n"
	}
	indent := strings.Repeat(" ", len("usage: ")+len(p.prog)+1)
	wrapped := pyTextWrap(strings.Join(parts[2:], " "),
		width-len(indent))
	var out []string
	out = append(out, "usage: "+p.prog+" "+wrapped[0])
	for _, l := range wrapped[1:] {
		out = append(out, indent+l)
	}
	return strings.Join(out, "\n") + "\n"
}

// 💡 textwrap相当の折り返し（空白区切り・長い語は分割）
func pyTextWrap(text string, width int) []string {
	if width < 1 {
		width = 1
	}
	words := strings.Fields(text)
	var lines []string
	current := ""
	for _, word := range words {
		for len([]rune(word)) > width {
			if current != "" {
				lines = append(lines, current)
				current = ""
			}
			runes := []rune(word)
			lines = append(lines, string(runes[:width]))
			word = string(runes[width:])
		}
		if current == "" {
			current = word
		} else if len([]rune(current))+1+len([]rune(word)) <= width {
			current += " " + word
		} else {
			lines = append(lines, current)
			current = word
		}
	}
	if current != "" || len(lines) == 0 {
		lines = append(lines, current)
	}
	return lines
}

func pyTermWidth() int {
	if v := os.Getenv("COLUMNS"); v != "" {
		if n, err := strconv.Atoi(v); err == nil && n > 0 {
			return n
		}
	}
	if n := pyTermWidthOS(); n > 0 {
		return n
	}
	return 80
}

// 📌 ヘルプ本文
func (p *pyArgParser) formatHelp() string {
	width := pyTermWidth() - 2
	var b strings.Builder
	b.WriteString(p.usage())
	if p.description != "" {
		b.WriteString("\n")
		for _, l := range pyTextWrap(p.description, width) {
			b.WriteString(l + "\n")
		}
	}
	// 💡 見出し位置の計算（argparse: 最大24）
	actionMax := 0
	measure := func(header string) {
		if len([]rune(header)) > actionMax {
			actionMax = len([]rune(header))
		}
	}
	for _, a := range p.positionals() {
		measure("  " + a.metavar())
		if a.isSubparsers {
			for _, name := range a.subOrder {
				measure("    " + name)
			}
		}
	}
	for _, a := range p.optionals() {
		header := strings.Join(a.optionStrings, ", ")
		if a.action == "store" && len(a.choices) > 0 {
			header += " {" + strings.Join(a.choices, ",") + "}"
		}
		measure("  " + header)
	}
	helpPosition := actionMax + 2
	if helpPosition > 24 {
		helpPosition = 24
	}
	writeAction := func(header, help string) {
		if help == "" {
			b.WriteString(header + "\n")
			return
		}
		textWidth := width - helpPosition
		lines := pyTextWrap(help, textWidth)
		if len([]rune(header)) <= helpPosition-2 {
			b.WriteString(header +
				strings.Repeat(" ",
					helpPosition-len([]rune(header))) +
				lines[0] + "\n")
			lines = lines[1:]
		} else {
			b.WriteString(header + "\n")
		}
		for _, l := range lines {
			b.WriteString(strings.Repeat(" ", helpPosition) +
				l + "\n")
		}
	}
	if len(p.positionals()) > 0 {
		b.WriteString("\npositional arguments:\n")
		for _, a := range p.positionals() {
			writeAction("  "+a.metavar(), a.help)
			if a.isSubparsers {
				for _, name := range a.subOrder {
					sub := a.subParsers[name]
					writeAction("    "+name, sub.helpText)
				}
			}
		}
	}
	if len(p.optionals()) > 0 {
		b.WriteString("\noptions:\n")
		for _, a := range p.optionals() {
			help := a.help
			if a.action == "version" && help == "" {
				help = "show program's version number and exit"
			}
			header := strings.Join(a.optionStrings, ", ")
			if a.action == "store" && len(a.choices) > 0 {
				header += " {" + strings.Join(a.choices, ",") + "}"
			}
			writeAction("  "+header, help)
		}
	}
	if p.epilog != "" {
		b.WriteString("\n")
		for _, l := range pyTextWrap(p.epilog, width) {
			b.WriteString(l + "\n")
		}
	}
	return b.String()
}

func (p *pyArgParser) exitWith(status int, message string) {
	if message != "" {
		if status == 0 {
			pyWriteStdout(message)
		} else {
			pyWriteStderr(message)
		}
	}
	o := pyNewExc(pyExcClasses["SystemExit"],
		[]any{pyInt(int64(status))})
	o.fields["code"] = pyInt(int64(status))
	panic(o)
}
func (p *pyArgParser) errorExit(message string) {
	pyWriteStderr(p.usage())
	pyWriteStderr(fmt.Sprintf("%s: error: %s\n", p.prog, message))
	p.exitWith(2, "")
}

func pyWriteStdout(s string) {
	pyCall(pyAttr(pyStdoutFile, "write"), []any{s}, nil)
	pyCall(pyAttr(pyStdoutFile, "flush"), nil, nil)
}
func pyWriteStderr(s string) {
	pyCall(pyAttr(pyStderrFile, "write"), []any{s}, nil)
	pyCall(pyAttr(pyStderrFile, "flush"), nil, nil)
}

// 📌 解析
func (p *pyArgParser) parseArgs(argv []string) *pyNamespace {
	ns := &pyNamespace{attrs: map[string]any{}}
	extras := p.parseInto(argv, ns)
	if len(extras) > 0 {
		p.errorExit("unrecognized arguments: " +
			strings.Join(extras, " "))
	}
	return ns
}

// 💡 既定値を入れる
func (p *pyArgParser) setDefaults(ns *pyNamespace) {
	for _, a := range p.actions {
		if a.action == "help" || a.action == "version" {
			continue
		}
		if _, ok := ns.attrs[a.dest]; ok {
			continue
		}
		switch {
		case a.action == "store_true":
			ns.set(a.dest, false)
		case a.action == "store_false":
			ns.set(a.dest, true)
		default:
			ns.set(a.dest, nil)
		}
	}
}

// 💡 解析本体。認識できなかった引数を返す
func (p *pyArgParser) parseInto(argv []string,
	ns *pyNamespace) []string {
	p.setDefaults(ns)
	positionals := p.positionals()
	posIndex := 0
	seenMutex := map[int]*pyArgAction{}
	var extras []string
	onlyPositional := false
	i := 0
	assignPositional := func(value string) bool {
		// 💡 位置引数へ割り当てる。割り当て先が無ければfalse
		for posIndex < len(positionals) {
			a := positionals[posIndex]
			switch {
			case a.isSubparsers:
				sub, ok := a.subParsers[value]
				if !ok {
					choices := make([]string, len(a.subOrder))
					for j, c := range a.subOrder {
						choices[j] = "'" + c + "'"
					}
					p.errorExit(fmt.Sprintf(
						"argument %s: invalid choice: '%s' "+
							"(choose from %s)",
						a.dest, value,
						strings.Join(choices, ", ")))
				}
				ns.set(a.dest, value)
				rest := argv[i+1:]
				subExtras := sub.parseInto(rest, ns)
				extras = append(extras, subExtras...)
				i = len(argv)
				posIndex++
				return true
			case a.nargs == "...":
				// 💡 残り全部を取り込む
				rest := argv[i:]
				items := make([]any, len(rest))
				for j, v := range rest {
					items[j] = v
				}
				ns.set(a.dest, &pyList{items: items})
				i = len(argv)
				posIndex++
				return true
			case a.nargs == "+" || a.nargs == "*":
				// 💡 後続の位置引数とオプションを残して取り込む
				var values []string
				values = append(values, value)
				j := i + 1
				for j < len(argv) {
					next := argv[j]
					if !onlyPositional && next == "--" {
						j++
						onlyPositional = true
						continue
					}
					if !onlyPositional && isOptionLike(next) &&
						p.findOptional(next) != nil {
						break
					}
					values = append(values, next)
					j++
				}
				items := make([]any, len(values))
				for k, v := range values {
					items[k] = v
				}
				ns.set(a.dest, &pyList{items: items})
				i = j - 1
				posIndex++
				return true
			default:
				ns.set(a.dest, value)
				posIndex++
				return true
			}
		}
		return false
	}
	for i = 0; i < len(argv); i++ {
		arg := argv[i]
		if !onlyPositional && arg == "--" {
			onlyPositional = true
			continue
		}
		if !onlyPositional && isOptionLike(arg) {
			name, explicit, hasExplicit := splitOption(arg)
			action := p.findOptional(name)
			if action == nil {
				// 💡 認識できないオプションは余りとして扱う
				extras = append(extras, arg)
				continue
			}
			if action.mutexGroup >= 0 {
				if prev, ok := seenMutex[action.mutexGroup]; ok &&
					prev != action {
					p.errorExit(fmt.Sprintf(
						"argument %s: not allowed with argument %s",
						action.optionStrings[len(action.optionStrings)-1],
						prev.optionStrings[len(prev.optionStrings)-1]))
				}
				seenMutex[action.mutexGroup] = action
			}
			switch action.action {
			case "help":
				pyWriteStdout(p.formatHelp())
				p.exitWith(0, "")
			case "version":
				version := strings.ReplaceAll(action.version,
					"%(prog)s", p.prog)
				pyWriteStdout(version + "\n")
				p.exitWith(0, "")
			case "store_true", "store_false":
				if hasExplicit {
					p.errorExit(fmt.Sprintf(
						"argument %s: ignored explicit argument '%s'",
						action.optionStrings[len(action.optionStrings)-1],
						explicit))
				}
				ns.set(action.dest, action.action == "store_true")
			default: // 💡 store
				var value string
				if hasExplicit {
					value = explicit
				} else if i+1 < len(argv) {
					i++
					value = argv[i]
				} else {
					p.errorExit(fmt.Sprintf(
						"argument %s: expected one argument",
						action.optionStrings[len(action.optionStrings)-1]))
				}
				if len(action.choices) > 0 {
					matched := false
					for _, c := range action.choices {
						if c == value {
							matched = true
							break
						}
					}
					if !matched {
						quoted := make([]string, len(action.choices))
						for j, c := range action.choices {
							quoted[j] = "'" + c + "'"
						}
						p.errorExit(fmt.Sprintf(
							"argument %s: invalid choice: '%s' (choose from %s)",
							strings.Join(action.optionStrings, "/"),
							value,
							strings.Join(quoted, ", ")))
					}
				}
				ns.set(action.dest, value)
			}
			continue
		}
		if !assignPositional(arg) {
			extras = append(extras, arg)
		}
	}
	// 💡 必須の確認
	var missing []string
	for idx, a := range positionals {
		if a.isSubparsers {
			if a.required && ns.attrs[a.dest] == nil {
				missing = append(missing, a.dest)
			}
			continue
		}
		if idx < posIndex {
			continue
		}
		// 💡 REMAINDERは直前の位置引数が埋まっていれば空でよい
		if a.nargs == "..." && idx == posIndex {
			ns.set(a.dest, &pyList{})
			continue
		}
		if a.nargs == "*" {
			ns.set(a.dest, &pyList{})
			continue
		}
		missing = append(missing, a.dest)
	}
	if len(missing) > 0 {
		p.errorExit("the following arguments are required: " +
			strings.Join(missing, ", "))
	}
	return extras
}

func isOptionLike(arg string) bool {
	if len(arg) < 2 || arg[0] != '-' {
		return false
	}
	// 💡 負数は位置引数として扱う
	if arg[1] >= '0' && arg[1] <= '9' {
		return false
	}
	return true
}
func splitOption(arg string) (name, explicit string, has bool) {
	if strings.HasPrefix(arg, "--") {
		if idx := strings.Index(arg, "="); idx >= 0 {
			return arg[:idx], arg[idx+1:], true
		}
	}
	return arg, "", false
}

// 💡 省略形も含めてオプションを探す
func (p *pyArgParser) findOptional(name string) *pyArgAction {
	for _, a := range p.optionals() {
		for _, n := range a.optionStrings {
			if n == name {
				return a
			}
		}
	}
	if strings.HasPrefix(name, "--") {
		var matches []*pyArgAction
		var matchNames []string
		for _, a := range p.optionals() {
			for _, n := range a.optionStrings {
				if strings.HasPrefix(n, name) {
					matches = append(matches, a)
					matchNames = append(matchNames, n)
				}
			}
		}
		if len(matches) == 1 {
			return matches[0]
		}
		if len(matches) > 1 {
			p.errorExit(fmt.Sprintf(
				"ambiguous option: %s could match %s",
				name, strings.Join(matchNames, ", ")))
		}
	}
	return nil
}

// 📌 モジュール登録と属性
func init() {
	m := pyModuleOf("argparse")
	m.attrs["REMAINDER"] = "..."
	m.attrs["SUPPRESS"] = "==SUPPRESS=="
	m.attrs["ArgumentParser"] = &pyFunc{name: "ArgumentParser",
		fn: func(args []any, kwargs map[string]any) any {
			prog := ""
			if v, ok := kwargs["prog"]; ok && v != nil {
				prog = v.(string)
			}
			description := ""
			if v, ok := kwargs["description"]; ok && v != nil {
				description = v.(string)
			}
			epilog := ""
			if v, ok := kwargs["epilog"]; ok && v != nil {
				epilog = v.(string)
			}
			if prog == "" && len(pySysArgv) > 0 {
				prog = pyStr(pySysArgv[0])
			}
			return pyNewArgParser(prog, description, epilog)
		}}
	m.attrs["Namespace"] = &pyFunc{name: "Namespace",
		fn: func(args []any, kwargs map[string]any) any {
			ns := &pyNamespace{attrs: map[string]any{}}
			for k, v := range kwargs {
				ns.set(k, v)
			}
			return ns
		}}
}

func pyArgParserAttr(p *pyArgParser, name string) (any, bool) {
	switch name {
	case "add_argument":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			p.addArgument(args, kwargs, -1)
			return nil
		}), true
	case "add_subparsers":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			action := &pyArgAction{isSubparsers: true,
				mutexGroup: -1, subParsers: map[string]*pyArgParser{}}
			if v, ok := kwargs["dest"]; ok {
				action.dest = v.(string)
			}
			if v, ok := kwargs["required"]; ok {
				action.required = pyTruthy(v)
			}
			p.actions = append(p.actions, action)
			return &pySubparsersAction{parser: p, action: action}
		}), true
	case "add_mutually_exclusive_group":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			idx := p.mutexCount
			p.mutexCount++
			return &pyMutexGroup{parser: p, index: idx}
		}), true
	case "parse_args":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			var argv []string
			if len(args) > 0 && args[0] != nil {
				for _, e := range pyIterItems(args[0]) {
					argv = append(argv, e.(string))
				}
			} else {
				for _, e := range pySysArgv[1:] {
					argv = append(argv, e.(string))
				}
			}
			return p.parseArgs(argv)
		}), true
	case "print_help":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			pyWriteStdout(p.formatHelp())
			return nil
		}), true
	case "format_help":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return p.formatHelp()
		}), true
	case "print_usage":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			pyWriteStdout(p.usage())
			return nil
		}), true
	case "format_usage":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			return p.usage()
		}), true
	case "error":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			p.errorExit(pyArgStr(args, 0, name))
			return nil
		}), true
	case "exit":
		return pyBoundMethod(name, func(args []any,
			kwargs map[string]any) any {
			status := 0
			if len(args) > 0 && args[0] != nil {
				status = int(pyToInt64(args[0]))
			}
			message := ""
			if len(args) > 1 && args[1] != nil {
				message = args[1].(string)
			}
			p.exitWith(status, message)
			return nil
		}), true
	case "prog":
		return p.prog, true
	}
	return nil, false
}
