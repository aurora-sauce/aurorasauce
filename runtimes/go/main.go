// 📌 asl-go 単体実行系の入口
// Python版（src/asl）を gen.py で変換した gen_*.go を、
// 標準ライブラリのみのランタイム（py*.go）の上で実行する。
// Pythonは不要で、単体バイナリとして配布できる。
package main

import (
	"bufio"
	"fmt"
	"os"
)

// 💡 モジュールの初期化（依存順）
func aslInitAll() {
	aslInit_init()
	aslInit_tokens()
	aslInit_ast()
	aslInit_suggestions()
	aslInit_lexer()
	aslInit_parser()
	aslInit_formatter()
	aslInit__evaluator_common()
	aslInit__evaluator_arity()
	aslInit__evaluator_builtin_groups()
	aslInit__evaluator_builtin()
	aslInit__evaluator_collection()
	aslInit__evaluator_data_format()
	aslInit__evaluator_date()
	aslInit__evaluator_dict()
	aslInit__evaluator_dict_expansion()
	aslInit__evaluator_encoding()
	aslInit__evaluator_file()
	aslInit__evaluator_file_expansion()
	aslInit__evaluator_json_csv()
	aslInit__evaluator_list()
	aslInit__evaluator_list_expansion()
	aslInit__evaluator_numeric()
	aslInit__evaluator_numeric_expansion()
	aslInit__evaluator_pattern()
	aslInit__evaluator_random()
	aslInit__evaluator_random_distribution()
	aslInit__evaluator_statistics()
	aslInit__evaluator_statistics_calc()
	aslInit__evaluator_string()
	aslInit_evaluator()
	aslInit_lsp()
	aslInitSelfUpdate()
	aslInit_cli()
}

func main() {
	os.Exit(runCLI(os.Args))
}

// 💡 CLI本体（終了コードを返す）
func runCLI(argv []string) (code int) {
	pyInitStdio()
	pySysArgv = make([]any, len(argv))
	for i, a := range argv {
		pySysArgv[i] = a
	}
	// 💡 sys.argvを差し替える
	pyModuleOf("sys").attrs["argv"] = &pyList{items: pySysArgv}
	defer func() {
		pyFlushStdio()
		if r := recover(); r != nil {
			code = handleTopLevel(r)
		}
	}()
	aslInitAll()
	// 💡 asl.cli:main(argv[1:]) 相当
	args := make([]any, 0, len(argv)-1)
	for _, a := range argv[1:] {
		args = append(args, a)
	}
	result := pyCall(pyLoadGlobal(asl_cli_main, "main"),
		[]any{&pyList{items: args}}, nil)
	if result == nil {
		return 0
	}
	return int(pyToInt64(result))
}

// 💡 最上位の例外処理（SystemExit・未捕捉例外）
func handleTopLevel(r any) int {
	if o, ok := r.(*pyObj); ok {
		if o.class.name == "SystemExit" {
			exitCode := o.fields["code"]
			if exitCode == nil {
				return 0
			}
			if pyIsInt(exitCode) {
				return int(pyToInt64(exitCode))
			}
			fmt.Fprintln(os.Stderr, pyStr(exitCode))
			return 1
		}
		if o.class.name == "KeyboardInterrupt" {
			fmt.Fprintln(os.Stderr, "KeyboardInterrupt")
			return 130
		}
		// 💡 Python版のトレースバック相当（最終行のみ）
		msg := pyExcMsg(o)
		if msg != "" {
			fmt.Fprintf(os.Stderr, "%s: %s\n", o.class.name, msg)
		} else {
			fmt.Fprintln(os.Stderr, o.class.name)
		}
		return 1
	}
	// 💡 想定外のpanicはそのまま出す
	panic(r)
}

// 💡 テスト用: ソース文字列を実行する
func runSource(src string, reader *bufio.Reader,
	writer *bufio.Writer) (err error) {
	pyInitStdio()
	oldStdin, oldStdout := pyStdinFile, pyStdoutFile
	pyStdinFile = &pyFile{encoding: "utf-8", errors: "strict",
		isStdin: true, name: "<stdin>", mode: "r", reader: reader}
	pyStdoutFile = &pyFile{encoding: "utf-8", errors: "strict",
		isStdout: true, name: "<stdout>", mode: "w", writer: writer}
	pyModuleOf("sys").attrs["stdin"] = pyStdinFile
	pyModuleOf("sys").attrs["stdout"] = pyStdoutFile
	defer func() {
		writer.Flush()
		pyStdinFile, pyStdoutFile = oldStdin, oldStdout
		pyModuleOf("sys").attrs["stdin"] = oldStdin
		pyModuleOf("sys").attrs["stdout"] = oldStdout
		if r := recover(); r != nil {
			if o, ok := r.(*pyObj); ok {
				err = fmt.Errorf("%s: %s", o.class.name, pyExcMsg(o))
				return
			}
			panic(r)
		}
	}()
	aslInitAll()
	lexer := pyCall(pyLoadGlobal(asl_lexer_Lexer, "Lexer"),
		[]any{src}, nil)
	tokens := pyCall(pyAttr(lexer, "tokenize"), nil, nil)
	parser := pyCall(pyLoadGlobal(asl_parser_Parser, "Parser"),
		[]any{tokens}, nil)
	program := pyCall(pyAttr(parser, "parse"), nil, nil)
	evaluator := pyCall(pyLoadGlobal(asl_evaluator_Evaluator,
		"Evaluator"), nil, nil)
	pyCall(pyAttr(evaluator, "evaluate"), []any{program}, nil)
	return nil
}
