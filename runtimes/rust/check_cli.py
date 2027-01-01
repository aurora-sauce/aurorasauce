#!/usr/bin/env python3
"""📌 CLIケースでPython版と対象バイナリ（--bin）の出力を比べる検証

使い方:
  python3 runtimes/rust/check_cli.py --bin /path/to/asl-rust
  python3 runtimes/rust/check_cli.py --bin ./asl-rust --only run_args,repl_help
  python3 runtimes/rust/check_cli.py --list

--bin には引数付きコマンドも渡せる（自己比較の確認用）:
  python3 runtimes/rust/check_cli.py --bin "python3 -m asl.cli"

各ケースを別々の一時フォルダで実行し、標準出力・標準誤差・
終了コード・フォルダ内の全ファイル（入力ファイルの書き換えと
生成ファイルの両方）を比べる。あわせて、Python版側の終了
コードと代表的な出力が想定どおりかも確かめる（ケース自体が
成立していることの確認）。不一致・不成立があれば終了コード
1で終わる。
"""

import argparse
import concurrent.futures
import dataclasses
import json
import os
import pathlib
import shlex
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]


# 📌 1ケースの定義（filesの値がNoneならフォルダを作る）
@dataclasses.dataclass(frozen=True)
class Case:
    name: str
    argv: tuple
    files: dict = dataclasses.field(default_factory=dict)
    stdin: object = ""
    expect_exit: object = None
    stdout_contains: tuple = ()
    stderr_contains: tuple = ()
    stdout_exact: object = None


# 💡 ケース定義を短く書くための補助
def case(name, argv, **kwargs):
    return Case(name=name, argv=tuple(argv), **kwargs)


# 💡 LSPのContent-Length付きメッセージ列を作る
def lsp_input(*messages):
    frames = b""
    for message in messages:
        body = json.dumps(message, ensure_ascii=False).encode("utf-8")
        frames += b"Content-Length: %d\r\n\r\n" % len(body) + body
    return frames


# 💡 LSPのinitialize要求
def lsp_initialize():
    return {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {"capabilities": {}},
    }


# 💡 LSPのshutdown要求とexit通知
def lsp_shutdown_exit():
    return (
        {"jsonrpc": "2.0", "id": 99, "method": "shutdown"},
        {"jsonrpc": "2.0", "method": "exit"},
    )


# 💡 LSPのdidOpen通知
def lsp_did_open(text):
    return {
        "jsonrpc": "2.0",
        "method": "textDocument/didOpen",
        "params": {
            "textDocument": {
                "uri": "file:///case.asl",
                "languageId": "asl",
                "version": 1,
                "text": text,
            }
        },
    }


UNFORMATTED = "if true {\nsay 1;\n}\n"
FORMATTED = "if true {\n  say 1;\n}\n"

CASES = [
    # 📌 ヘルプ・バージョン・引数エラー（argparse相当）
    case("help", ["--help"], expect_exit=0,
         stdout_contains=("usage: asl", "{run,repl,check,format,lsp,self-update}")),
    case("help_short", ["-h"], expect_exit=0,
         stdout_contains=("usage: asl",)),
    case("help_run", ["run", "--help"], expect_exit=0,
         stdout_contains=("usage: asl run", "args()")),
    case("help_repl", ["repl", "--help"], expect_exit=0,
         stdout_contains=("usage: asl repl", "args()")),
    case("help_check", ["check", "--help"], expect_exit=0,
         stdout_contains=("usage: asl check",)),
    case("help_format", ["format", "--help"], expect_exit=0,
         stdout_contains=("usage: asl format", "--check", "--write")),
    case("help_lsp", ["lsp", "--help"], expect_exit=0,
         stdout_contains=("usage: asl lsp",)),
    case("help_self_update", ["self-update", "--help"], expect_exit=0,
         stdout_contains=("usage: asl self-update", "--check", "--runtime")),
    case("version", ["--version"], expect_exit=0,
         stdout_exact="asl 2.71.3\n"),
    case("no_args", [], expect_exit=2,
         stderr_contains=("the following arguments are required: command",)),
    case("invalid_subcommand", ["bogus"], expect_exit=2,
         stderr_contains=("invalid choice: 'bogus'",)),
    case("invalid_option", ["--bogus"], expect_exit=2,
         stderr_contains=("usage: asl",)),
    case("run_no_file", ["run"], expect_exit=2,
         stderr_contains=("the following arguments are required: file",)),
    case("check_no_files", ["check"], expect_exit=2,
         stderr_contains=("the following arguments are required: files",)),
    case("format_no_files", ["format"], expect_exit=2,
         stderr_contains=("the following arguments are required: files",)),
    case("format_unknown_option", ["format", "--bogus", "a.asl"],
         files={"a.asl": "say 1;\n"}, expect_exit=2,
         stderr_contains=("unrecognized arguments: --bogus",)),
    case("lsp_extra_arg", ["lsp", "extra"], expect_exit=2,
         stderr_contains=("unrecognized arguments: extra",)),
    # 📌 run（引数・欠落・構文エラー・実行時エラー・候補・入出力）
    case("run_basic", ["run", "a.asl"],
         files={"a.asl": 'say "Hello, Aurora!";\n'}, expect_exit=0,
         stdout_exact="AURORA: Hello, Aurora!\n"),
    case("run_args", ["run", "a.asl", "卵", "牛乳"],
         files={"a.asl": "say args();\n"}, expect_exit=0,
         stdout_contains=('["卵", "牛乳"]',)),
    case("run_args_separator", ["run", "a.asl", "--", "-x", "--y"],
         files={"a.asl": "say args();\n"}, expect_exit=0,
         stdout_contains=('["-x", "--y"]',)),
    case("run_missing_file", ["run", "nope.asl"], expect_exit=1,
         stderr_contains=("ファイルが見つかりません: nope.asl",)),
    case("run_syntax_error", ["run", "a.asl"],
         files={"a.asl": 'say "Hello"\n'}, expect_exit=1,
         stderr_contains=("構文エラー",)),
    case("run_runtime_error", ["run", "a.asl"],
         files={"a.asl": "say 1 / 0;\n"}, expect_exit=1,
         stderr_contains=("実行エラー", "0 で割ることはできません")),
    case("run_suggestion", ["run", "a.asl"],
         files={"a.asl": "add sugar = 1;\nsay sugarr;\n"}, expect_exit=1,
         stderr_contains=("もしかして", "sugar")),
    case("run_ask", ["run", "a.asl"],
         files={"a.asl": 'add name = ask "名前は？ ";\n'
                          'say "こんにちは、" + name + "！";\n'},
         stdin="まぶ\n", expect_exit=0,
         stdout_contains=("名前は？ ", "こんにちは、まぶ！")),
    case("run_ask_eof", ["run", "a.asl"],
         files={"a.asl": 'add name = ask "名前は？ ";\nsay name;\n'},
         stdin="", expect_exit=1,
         stderr_contains=("入力が終わりました",)),
    case("run_writes_file", ["run", "a.asl"],
         files={"a.asl": 'write_file("out.txt", "卵 2個\\n");\n'
                          'say "書きました";\n'},
         expect_exit=0, stdout_contains=("書きました",)),
    case("run_directory", ["run", "sub"],
         files={"sub": None}, expect_exit=1,
         stderr_contains=("ディレクトリです",)),
    case("run_non_utf8", ["run", "a.asl"],
         files={"a.asl": b"\xff\xfe\x00"}, expect_exit=1,
         stderr_contains=("UTF-8 ではありません",)),
    # 📌 check（正常・異常・欠落・複数）
    case("check_ok", ["check", "good.asl"],
         files={"good.asl": "say 1;\n"}, expect_exit=0,
         stdout_exact="✅ good.asl\n"),
    case("check_syntax_error", ["check", "bad.asl"],
         files={"bad.asl": "add = ;\n"}, expect_exit=1,
         stderr_contains=("bad.asl", "構文エラー")),
    case("check_missing_file", ["check", "nope.asl"], expect_exit=1,
         stderr_contains=("ファイルが見つかりません: nope.asl",)),
    case("check_multiple",
         ["check", "good.asl", "bad.asl", "nope.asl", "good2.asl"],
         files={"good.asl": "say 1;\n", "bad.asl": "add = ;\n",
                "good2.asl": "say 2;\n"},
         expect_exit=1,
         stdout_contains=("✅ good.asl", "✅ good2.asl"),
         stderr_contains=("bad.asl", "nope.asl")),
    # 📌 format（標準出力・--check・--write・排他・欠落・複数）
    case("format_stdout", ["format", "a.asl"],
         files={"a.asl": UNFORMATTED}, expect_exit=0,
         stdout_exact=FORMATTED),
    case("format_check_unformatted", ["format", "--check", "a.asl"],
         files={"a.asl": UNFORMATTED}, expect_exit=1,
         stderr_contains=("整形が必要です: a.asl",)),
    case("format_check_formatted", ["format", "--check", "a.asl"],
         files={"a.asl": FORMATTED}, expect_exit=0,
         stdout_exact="✅ a.asl\n"),
    case("format_write", ["format", "--write", "a.asl"],
         files={"a.asl": UNFORMATTED}, expect_exit=0,
         stdout_exact="✅ a.asl\n"),
    case("format_exclusive", ["format", "--check", "--write", "a.asl"],
         files={"a.asl": UNFORMATTED}, expect_exit=2,
         stderr_contains=("not allowed with",)),
    case("format_missing_file", ["format", "nope.asl"], expect_exit=1,
         stderr_contains=("ファイルを開けません: nope.asl",)),
    case("format_multiple_write",
         ["format", "--write", "a.asl", "b.asl"],
         files={"a.asl": UNFORMATTED, "b.asl": FORMATTED},
         expect_exit=0,
         stdout_contains=("✅ a.asl", "✅ b.asl")),
    # 📌 repl（式・複数行・:help・:quit・エラー継続・引数・import）
    case("repl_expression", ["repl"],
         stdin="add x = 3;\nsay x * 2;\n1 + 2\n:quit\n", expect_exit=0,
         stdout_contains=("AURORA: 6", "asl> 3")),
    case("repl_help", ["repl"],
         stdin=":help\n:quit\n", expect_exit=0,
         stdout_contains=(":quit で終了", "式だけ")),
    case("repl_quit", ["repl"],
         stdin=":quit\n", expect_exit=0,
         stdout_contains=("対話モード",)),
    case("repl_eof", ["repl"],
         stdin='say "こんにちは";\n', expect_exit=0,
         stdout_contains=("AURORA: こんにちは",)),
    case("repl_multiline_recipe", ["repl"],
         stdin="recipe double(n) {\n  serve n * 2;\n}\ndouble(21)\n:quit\n",
         expect_exit=0, stdout_contains=("asl> 42",)),
    case("repl_multiline_if", ["repl"],
         stdin="if true {\nsay 1;\n}\n\n:quit\n", expect_exit=0,
         stdout_contains=("AURORA: 1",)),
    case("repl_error_continues", ["repl"],
         stdin='say missing;\nadd = ;\nsay "ok";\n:quit\n', expect_exit=0,
         stdout_contains=("AURORA: ok",),
         stderr_contains=("実行エラー", "構文エラー")),
    case("repl_args", ["repl", "卵", "牛乳"],
         stdin="args()\n:quit\n", expect_exit=0,
         stdout_contains=('["卵", "牛乳"]',)),
    case("repl_incomplete_eof", ["repl"],
         stdin="if true {\nsay 1;\n", expect_exit=1,
         stderr_contains=("入力が途中で終わりました",)),
    case("repl_import", ["repl"],
         files={"book.asl": "recipe double(x) { serve x * 2; }\n"},
         stdin='import "book";\ndouble(21)\n:quit\n', expect_exit=0,
         stdout_contains=("asl> 42",)),
    # 📌 lsp（initialize・shutdown・exit・didOpen診断ほか）
    case("lsp_initialize_shutdown_exit", ["lsp"],
         stdin=lsp_input(lsp_initialize(), *lsp_shutdown_exit()),
         expect_exit=0,
         stdout_contains=("capabilities", "textDocumentSync")),
    case("lsp_didopen_diagnostics", ["lsp"],
         stdin=lsp_input(
             lsp_initialize(),
             lsp_did_open("add = ;\n"),
             *lsp_shutdown_exit(),
         ),
         expect_exit=0,
         stdout_contains=("publishDiagnostics", '"severity": 1')),
    case("lsp_didopen_ok_didclose", ["lsp"],
         stdin=lsp_input(
             lsp_initialize(),
             lsp_did_open("say 1;\n"),
             {"jsonrpc": "2.0", "method": "textDocument/didClose",
              "params": {"textDocument": {"uri": "file:///case.asl"}}},
             *lsp_shutdown_exit(),
         ),
         expect_exit=0,
         stdout_contains=('"diagnostics": []',)),
    case("lsp_completion_hover_symbol_formatting", ["lsp"],
         stdin=lsp_input(
             lsp_initialize(),
             lsp_did_open(
                 "add sugar = 1;\n"
                 "recipe double(n) {\n"
                 "serve n * 2;\n"
                 "}\n"
                 "say double(sugar);\n"
             ),
             {"jsonrpc": "2.0", "id": 2,
              "method": "textDocument/completion",
              "params": {"textDocument": {"uri": "file:///case.asl"},
                         "position": {"line": 4, "character": 4}}},
             {"jsonrpc": "2.0", "id": 3,
              "method": "textDocument/hover",
              "params": {"textDocument": {"uri": "file:///case.asl"},
                         "position": {"line": 0, "character": 5}}},
             {"jsonrpc": "2.0", "id": 4,
              "method": "textDocument/documentSymbol",
              "params": {"textDocument": {"uri": "file:///case.asl"}}},
             {"jsonrpc": "2.0", "id": 5,
              "method": "textDocument/formatting",
              "params": {"textDocument": {"uri": "file:///case.asl"},
                         "options": {"tabSize": 2,
                                     "insertSpaces": True}}},
             *lsp_shutdown_exit(),
         ),
         expect_exit=0,
         stdout_contains=('"label": "say"', '"label": "sugar"',
                          "**sugar**", '"name": "double"', "newText")),
    case("lsp_eof", ["lsp"], stdin=b"", expect_exit=0,
         stdout_exact=""),
    # 📌 import（正常・循環・欠落・二重防止・相対・エラー位置）
    case("import_basic", ["run", "a.asl"],
         files={"a.asl": 'import "b";\nsay x;\n',
                "b.asl": "add x = 42;\n"},
         expect_exit=0, stdout_exact="AURORA: 42\n"),
    case("import_recipe_with_extension", ["run", "a.asl"],
         files={"a.asl": 'import "book.asl";\nsay double(21);\n',
                "book.asl": "recipe double(x) { serve x * 2; }\n"},
         expect_exit=0, stdout_exact="AURORA: 42\n"),
    case("import_circular", ["run", "c.asl"],
         files={"c.asl": 'import "d";\n', "d.asl": 'import "c";\n'},
         expect_exit=1, stderr_contains=("循環しています",)),
    case("import_missing", ["run", "a.asl"],
         files={"a.asl": 'import "nope.asl";\n'}, expect_exit=1,
         stderr_contains=("取り込むファイルが見つかりません: nope.asl",)),
    case("import_once", ["run", "a.asl"],
         files={"a.asl": 'import "book";\nimport "book.asl";\n'
                          'import "./book.asl";\n',
                "book.asl": 'say "本";\n'},
         expect_exit=0, stdout_exact="AURORA: 本\n"),
    case("import_subdir_relative", ["run", "a.asl"],
         files={"a.asl": 'import "sub/book.asl";\nsay y;\n',
                "sub/book.asl": 'import "helper.asl";\nadd y = x * 6;\n',
                "sub/helper.asl": "add x = 7;\n"},
         expect_exit=0, stdout_exact="AURORA: 42\n"),
    case("import_syntax_error", ["run", "a.asl"],
         files={"a.asl": 'import "book.asl";\n',
                "book.asl": 'say "ok";\nadd = 1;\n'},
         expect_exit=1,
         stderr_contains=("構文エラー", "book.asl:2:")),
    case("import_runtime_error", ["run", "a.asl"],
         files={"a.asl": 'import "book.asl";\n',
                "book.asl": 'say "ok";\nsay missing;\n'},
         expect_exit=1,
         stderr_contains=("実行エラー", "book.asl:2:")),
]


# 💡 作業フォルダ内の全ファイルとフォルダを写し取る
def snapshot(workdir, normalize):
    files = {}
    for path in sorted(workdir.rglob("*")):
        name = str(path.relative_to(workdir))
        if path.is_dir():
            files[name + "/"] = None
        elif path.is_file():
            try:
                files[name] = normalize(path.read_bytes())
            except OSError:
                files[name] = "<読めない>".encode()
    return files


# 💡 1ケースを1つのコマンドで実行して結果を返す
def run_one(command, entry, workdir, timeout):
    for name, content in entry.files.items():
        path = workdir / name
        if content is None:
            path.mkdir(parents=True, exist_ok=True)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            if isinstance(content, bytes):
                path.write_bytes(content)
            else:
                path.write_text(content, encoding="utf-8")
    env = dict(os.environ)
    env["PYTHONPATH"] = str(ROOT / "src")
    env["TZ"] = "Asia/Tokyo"
    env["COLUMNS"] = "80"
    stdin = entry.stdin
    if isinstance(stdin, str):
        stdin = stdin.encode("utf-8")
    # 💡 一時フォルダの絶対パスが出力に混ざっても比べられるようにする
    marker = str(workdir).encode("utf-8")

    def normalize(data):
        return data.replace(marker, b"<WORKDIR>")

    try:
        proc = subprocess.run(
            command + list(entry.argv),
            input=stdin, capture_output=True,
            cwd=workdir, env=env, timeout=timeout,
        )
        result = (proc.returncode, normalize(proc.stdout),
                  normalize(proc.stderr))
    except subprocess.TimeoutExpired as error:
        result = ("timeout", normalize(error.stdout or b""),
                  normalize(error.stderr or b""))
    except OSError as error:
        result = ("起動失敗", b"", str(error).encode("utf-8"))
    return result, snapshot(workdir, normalize)


# 💡 Python版側の結果がケースの想定どおりか確かめる
def check_expectation(entry, result):
    problems = []
    code, stdout, stderr = result
    if entry.expect_exit is not None and code != entry.expect_exit:
        problems.append(f"終了コード {code} != 想定 {entry.expect_exit}")
    text_out = stdout.decode("utf-8", errors="replace")
    text_err = stderr.decode("utf-8", errors="replace")
    if entry.stdout_exact is not None and text_out != entry.stdout_exact:
        problems.append(f"stdout {text_out!r} != 想定 {entry.stdout_exact!r}")
    for needle in entry.stdout_contains:
        if needle not in text_out:
            problems.append(f"stdoutに {needle!r} がない: {text_out[:200]!r}")
    for needle in entry.stderr_contains:
        if needle not in text_err:
            problems.append(f"stderrに {needle!r} がない: {text_err[:200]!r}")
    return problems


# 💡 2つの結果の違いを人が読める行の列にする
def describe_diff(py_result, py_files, bin_result, bin_files):
    lines = []
    if py_result[0] != bin_result[0]:
        lines.append(f"  exit: python={py_result[0]} bin={bin_result[0]}")
    for index, label in ((1, "stdout"), (2, "stderr")):
        if py_result[index] == bin_result[index]:
            continue
        py_lines = py_result[index].decode(
            "utf-8", errors="replace").splitlines()
        bin_lines = bin_result[index].decode(
            "utf-8", errors="replace").splitlines()
        for i in range(max(len(py_lines), len(bin_lines))):
            p = py_lines[i] if i < len(py_lines) else "<なし>"
            b = bin_lines[i] if i < len(bin_lines) else "<なし>"
            if p != b:
                lines.append(f"  {label}[{i}] python: {p[:160]}")
                lines.append(f"  {label}[{i}] bin   : {b[:160]}")
                break
        else:
            lines.append(
                f"  {label}: 末尾の改行などが違う "
                f"python={py_result[index][-40:]!r} "
                f"bin={bin_result[index][-40:]!r}")
    if py_files != bin_files:
        lines.append(f"  files python: {sorted(py_files)}")
        lines.append(f"  files bin   : {sorted(bin_files)}")
        for name in sorted(set(py_files) & set(bin_files)):
            if py_files[name] != bin_files[name]:
                lines.append(f"  file {name} differs")
    return lines


# 💡 1ケースを両方で実行して（不成立の理由, 不一致の説明）を返す
def run_case(entry, bin_command, timeout):
    with tempfile.TemporaryDirectory() as py_dir, \
            tempfile.TemporaryDirectory() as bin_dir:
        py_result, py_files = run_one(
            [sys.executable, "-m", "asl.cli"], entry,
            pathlib.Path(py_dir), timeout)
        bin_result, bin_files = run_one(
            bin_command, entry, pathlib.Path(bin_dir), timeout)
    problems = check_expectation(entry, py_result)
    diff = []
    if py_result != bin_result or py_files != bin_files:
        diff = describe_diff(py_result, py_files, bin_result, bin_files)
    return problems, diff


# 💡 --binの文字列をコマンド列にする（相対パスは今のフォルダ基準）
def parse_bin(text):
    command = shlex.split(text)
    if not command:
        raise ValueError("--bin が空です")
    head = os.path.expanduser(command[0])
    if os.sep in head and not os.path.isabs(head):
        head = os.path.abspath(head)
    return [head] + command[1:]


def main():
    parser = argparse.ArgumentParser(
        description="CLIケースでPython版と対象バイナリを比べる")
    parser.add_argument("--bin", default=str(ROOT / "asl-rust"),
                        help="対象バイナリ（引数付きコマンドも可）")
    parser.add_argument("--only", default="",
                        help="実行するケース名（カンマ区切り）")
    parser.add_argument("--list", action="store_true",
                        help="ケース名の一覧だけ表示する")
    parser.add_argument("--jobs", type=int, default=1,
                        help="並行実行数（既定1）")
    parser.add_argument("--timeout", type=float, default=30,
                        help="1ケース1実行の制限秒数（既定30）")
    args = parser.parse_args()

    cases = CASES
    if args.only:
        wanted = set(args.only.split(","))
        cases = [entry for entry in CASES if entry.name in wanted]
        unknown = wanted - {entry.name for entry in cases}
        if unknown:
            print("知らないケース:", ", ".join(sorted(unknown)))
            return 2
    if args.list:
        for entry in cases:
            print(entry.name)
        print(f"全{len(cases)}ケース")
        return 0

    try:
        bin_command = parse_bin(args.bin)
    except ValueError as error:
        print(error)
        return 2

    if args.jobs > 1:
        with concurrent.futures.ThreadPoolExecutor(
                max_workers=args.jobs) as pool:
            outcomes = list(pool.map(
                lambda entry: run_case(entry, bin_command, args.timeout),
                cases))
    else:
        outcomes = [run_case(entry, bin_command, args.timeout)
                    for entry in cases]

    matched = []
    mismatched = []
    invalid = []
    for entry, (problems, diff) in zip(cases, outcomes, strict=True):
        if problems:
            invalid.append(entry.name)
            print(f"=== {entry.name}（Python側ケース不成立）")
            for problem in problems:
                print(f"  {problem}")
        if diff:
            mismatched.append(entry.name)
            print(f"=== {entry.name}")
            for line in diff:
                print(line)
        if not problems and not diff:
            matched.append(entry.name)
    print(f"\n一致 {len(matched)} / {len(cases)}")
    if mismatched:
        print("不一致:", ", ".join(mismatched))
    if invalid:
        print("Python側ケース不成立:", ", ".join(invalid))
    return 0 if not mismatched and not invalid else 1


if __name__ == "__main__":
    sys.exit(main())
