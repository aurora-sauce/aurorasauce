// 📌 asl-go 単体実行系の基本動作テスト
package main

import (
	"bufio"
	"bytes"
	"strings"
	"testing"
)

func run(t *testing.T, src, stdin string) string {
	t.Helper()
	var buf bytes.Buffer
	out := bufio.NewWriter(&buf)
	if err := runSource(src, bufio.NewReader(strings.NewReader(stdin)),
		out); err != nil {
		t.Fatalf("runSource: %v", err)
	}
	out.Flush()
	return buf.String()
}

func TestCore(t *testing.T) {
	got := run(t, `
add total = 0;
repeat 5 { total = total + 2; }
say total;
say 10 / 4;
if total == 10 { say "ok"; } else { say "ng"; }
recipe double(n) { serve n * 2; }
say double(21);
add xs = [3, 1, 2];
say sort(xs);
say count(xs);
add d = {"卵": 2};
d["牛乳"] = 1;
say keys(d);
say d;
add i = 0;
while i < 3 { i = i + 1; if i == 2 { continue; } say i; }
try { say missing; } rescue problem { say "rescued"; }
say upper(trim("  aurora "));
say join(split("a,b", ","), "-");
`, "")
	want := "AURORA: 10\nAURORA: 2.5\nAURORA: ok\nAURORA: 42\n" +
		"AURORA: [1, 2, 3]\nAURORA: 3\nAURORA: [\"卵\", \"牛乳\"]\n" +
		"AURORA: {\"卵\": 2, \"牛乳\": 1}\nAURORA: 1\nAURORA: 3\n" +
		"AURORA: rescued\nAURORA: AURORA\nAURORA: a-b\n"
	if got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestAsk(t *testing.T) {
	got := run(t, `add n = number(ask "個数は？ "); say n * 50;`, "3\n")
	if got != "個数は？ AURORA: 150\n" {
		t.Fatalf("got %q", got)
	}
}
