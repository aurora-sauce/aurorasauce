// 📌 CLI相当・拡張組み込みのテスト（期待値はPython版と一致確認済み）
package main

import (
	"bufio"
	"bytes"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

// 💡 標準入出力を差し替えてCLIを実行する
func runCLICapture(t *testing.T, stdin string,
	argv ...string) (int, string, string) {
	t.Helper()
	pyInitStdio()
	oldIn, oldOut, oldErr := pyStdinFile, pyStdoutFile, pyStderrFile
	var outBuf, errBuf bytes.Buffer
	outW := bufio.NewWriter(&outBuf)
	errW := bufio.NewWriter(&errBuf)
	stdinReader := bufio.NewReader(strings.NewReader(stdin))
	pyStdinFile = &pyFile{encoding: "utf-8", errors: "strict",
		isStdin: true, name: "<stdin>", mode: "r",
		reader: stdinReader}
	pyStdinFile.buffer = &pyFile{binary: true, isStdin: true,
		name: "<stdin>", mode: "rb", reader: stdinReader}
	pyStdoutFile = &pyFile{encoding: "utf-8", errors: "strict",
		isStdout: true, name: "<stdout>", mode: "w", writer: outW}
	pyStdoutFile.buffer = &pyFile{binary: true, isStdout: true,
		name: "<stdout>", mode: "wb", writer: outW}
	pyStderrFile = &pyFile{encoding: "utf-8", errors: "strict",
		isStderr: true, name: "<stderr>", mode: "w", writer: errW}
	pyStderrFile.buffer = &pyFile{binary: true, isStderr: true,
		name: "<stderr>", mode: "wb", writer: errW}
	sysMod := pyModuleOf("sys")
	sysMod.attrs["stdin"] = pyStdinFile
	sysMod.attrs["stdout"] = pyStdoutFile
	sysMod.attrs["stderr"] = pyStderrFile
	defer func() {
		pyStdinFile, pyStdoutFile, pyStderrFile = oldIn, oldOut, oldErr
		sysMod.attrs["stdin"] = oldIn
		sysMod.attrs["stdout"] = oldOut
		sysMod.attrs["stderr"] = oldErr
	}()
	code := runCLI(append([]string{"asl"}, argv...))
	outW.Flush()
	errW.Flush()
	return code, outBuf.String(), errBuf.String()
}

func writeFile(t *testing.T, dir, name, content string) string {
	t.Helper()
	path := filepath.Join(dir, name)
	if err := os.WriteFile(path, []byte(content), 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

func TestVersion(t *testing.T) {
	code, out, _ := runCLICapture(t, "", "--version")
	if code != 0 || out != "asl 2.71.3\n" {
		t.Fatalf("code=%d out=%q", code, out)
	}
}

func TestNoArgs(t *testing.T) {
	code, _, errOut := runCLICapture(t, "")
	if code != 2 || !strings.Contains(errOut,
		"asl: error: the following arguments are required: command") {
		t.Fatalf("code=%d err=%q", code, errOut)
	}
}

func TestRunWithArgs(t *testing.T) {
	dir := t.TempDir()
	file := writeFile(t, dir, "a.asl", "say args();\n")
	code, out, _ := runCLICapture(t, "", "run", file, "卵", "牛乳")
	if code != 0 || out != "AURORA: [\"卵\", \"牛乳\"]\n" {
		t.Fatalf("code=%d out=%q", code, out)
	}
}

func TestRunMissingFile(t *testing.T) {
	code, _, errOut := runCLICapture(t, "", "run", "nope.asl")
	if code != 1 || !strings.Contains(errOut, "nope.asl") {
		t.Fatalf("code=%d err=%q", code, errOut)
	}
}

func TestCheck(t *testing.T) {
	dir := t.TempDir()
	good := writeFile(t, dir, "good.asl", "say 1;\n")
	bad := writeFile(t, dir, "bad.asl", "add = ;\n")
	code, out, _ := runCLICapture(t, "", "check", good)
	if code != 0 || out != "✅ "+good+"\n" {
		t.Fatalf("code=%d out=%q", code, out)
	}
	code, _, errOut := runCLICapture(t, "", "check", good, bad)
	if code == 0 || !strings.Contains(errOut, "bad.asl") {
		t.Fatalf("code=%d err=%q", code, errOut)
	}
}

func TestFormat(t *testing.T) {
	dir := t.TempDir()
	file := writeFile(t, dir, "a.asl", "if true {\nsay 1;\n}\n")
	code, out, _ := runCLICapture(t, "", "format", file)
	if code != 0 || out != "if true {\n  say 1;\n}\n" {
		t.Fatalf("code=%d out=%q", code, out)
	}
	code, _, _ = runCLICapture(t, "", "format", "--check", file)
	if code == 0 {
		t.Fatalf("--check should fail for unformatted file")
	}
	code, _, _ = runCLICapture(t, "", "format", "--write", file)
	if code != 0 {
		t.Fatalf("--write code=%d", code)
	}
	data, err := os.ReadFile(file)
	if err != nil || string(data) != "if true {\n  say 1;\n}\n" {
		t.Fatalf("written=%q err=%v", data, err)
	}
	code, _, _ = runCLICapture(t, "", "format", "--check", file)
	if code != 0 {
		t.Fatalf("--check after --write code=%d", code)
	}
	// 💡 --checkと--writeは排他
	code, _, errOut := runCLICapture(t, "", "format",
		"--check", "--write", file)
	if code != 2 || !strings.Contains(errOut, "not allowed with") {
		t.Fatalf("code=%d err=%q", code, errOut)
	}
}

func TestRepl(t *testing.T) {
	code, out, _ := runCLICapture(t,
		"add x = 3;\nsay x * 2;\n1 + 2\n:quit\n", "repl")
	if code != 0 {
		t.Fatalf("code=%d out=%q", code, out)
	}
	if !strings.Contains(out, "AURORA: 6") ||
		!strings.Contains(out, "3") {
		t.Fatalf("out=%q", out)
	}
}

func TestImport(t *testing.T) {
	dir := t.TempDir()
	writeFile(t, dir, "b.asl", "add x = 42;\n")
	main := writeFile(t, dir, "a.asl", "import \"b\";\nsay x;\n")
	code, out, _ := runCLICapture(t, "", "run", main)
	if code != 0 || out != "AURORA: 42\n" {
		t.Fatalf("code=%d out=%q", code, out)
	}
	// 💡 循環取り込みは日本語エラー
	writeFile(t, dir, "c.asl", "import \"d\";\n")
	writeFile(t, dir, "d.asl", "import \"c\";\n")
	code, _, errOut := runCLICapture(t, "", "run",
		filepath.Join(dir, "c.asl"))
	if code != 1 || !strings.Contains(errOut, "循環") {
		t.Fatalf("code=%d err=%q", code, errOut)
	}
}

func TestLspInitialize(t *testing.T) {
	body := `{"jsonrpc": "2.0", "id": 1, "method": "initialize",` +
		` "params": {"capabilities": {}}}`
	shutdown := `{"jsonrpc": "2.0", "id": 2, "method": "shutdown"}`
	exit := `{"jsonrpc": "2.0", "method": "exit"}`
	inp := ""
	for _, m := range []string{body, shutdown, exit} {
		inp += "Content-Length: " + strconv.Itoa(len(m)) +
			"\r\n\r\n" + m
	}
	code, out, _ := runCLICapture(t, inp, "lsp")
	if code != 0 || !strings.Contains(out, "capabilities") {
		t.Fatalf("code=%d out=%q", code, out)
	}
}

// 💡 拡張組み込みの代表ケース（乱数・符号化・ハッシュ・統計・
// パターン・Unicode・数学・データ形式）
func TestExtendedBuiltins(t *testing.T) {
	t.Setenv("ASL_TEST_ENV", "あり")
	got := run(t, `
seed(42);
say random_discrete_uniform(1, 100);
say average([10, 20, 30]);
say median([3, 1, 2]);
say to_json({"卵": 2});
say encode_base64("卵");
say decode_base64(encode_base64("卵"));
say hash_sha256("卵");
say pattern_sort_matches("a12b345", "[0-9]+");
say env("ASL_TEST_ENV", "なし");
say upper("straße");
say normalize_text("ｶﾀｶﾅ", "NFKC");
say log(1.6);
say sqrt(2);
say parse_toml("a = 1");
`, "")
	want := "AURORA: 14\n" +
		"AURORA: 20.0\n" +
		"AURORA: 2\n" +
		"AURORA: {\"卵\": 2}\n" +
		"AURORA: 5Y21\n" +
		"AURORA: 卵\n" +
		"AURORA: d9ac2c62ddd765e253c7f9d73bdd636603d5d8424551a1bb90d73a2c6e1ddd71\n" +
		"AURORA: [\"12\", \"345\"]\n" +
		"AURORA: あり\n" +
		"AURORA: STRASSE\n" +
		"AURORA: カタカナ\n" +
		"AURORA: 0.47000362924573563\n" +
		"AURORA: 1.4142135623730951\n" +
		"AURORA: {\"a\": 1}\n"
	if got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

// 💡 エラー文言（もしかして候補付き）
func TestErrorSuggestion(t *testing.T) {
	dir := t.TempDir()
	file := writeFile(t, dir, "a.asl", "add sugar = 1;\nsay sugarr;\n")
	code, _, errOut := runCLICapture(t, "", "run", file)
	if code != 1 || !strings.Contains(errOut, "sugar") {
		t.Fatalf("code=%d err=%q", code, errOut)
	}
}
