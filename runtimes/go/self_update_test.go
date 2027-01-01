// 📌 asl-go 自己更新（self-update）の単体テスト
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestSelfUpdateSemver(t *testing.T) {
	if !aslIsNewerVersion("v2.72.0", "2.71.0") {
		t.Fatal("expected v2.72.0 > 2.71.0")
	}
	if !aslIsNewerVersion("3.0.0", "2.99.9") {
		t.Fatal("expected 3.0.0 > 2.99.9")
	}
	if aslIsNewerVersion("v2.71.0", "2.71.0") {
		t.Fatal("expected v2.71.0 == 2.71.0")
	}
	if aslIsNewerVersion("v2.70.9", "2.71.0") {
		t.Fatal("expected v2.70.9 < 2.71.0")
	}
}

func TestSelfUpdateAssetName(t *testing.T) {
	name, err := aslBinaryAssetName("go", "linux", "amd64")
	if err != nil || name != "asl-go-linux-amd64" {
		t.Fatalf("got %q, %v", name, err)
	}
	name, err = aslBinaryAssetName("rust", "darwin", "arm64")
	if err != nil || name != "asl-rust-darwin-arm64" {
		t.Fatalf("got %q, %v", name, err)
	}
	name, err = aslBinaryAssetName("go", "windows", "amd64")
	if err != nil || name != "asl-go-windows-amd64.exe" {
		t.Fatalf("got %q, %v", name, err)
	}
	if _, err := aslBinaryAssetName("go", "darwin", "amd64"); err == nil {
		t.Fatal("expected error for darwin/amd64")
	}
}

func TestSelfUpdateFindChecksum(t *testing.T) {
	hash := "e7073c9a7e33bb35abecc55df6cee598517dec3ca74c2557f1ae28cfcd3db017"
	sums := hash + "  asl-go-linux-amd64\n" + hash + " *asl-rust-linux-amd64\n"
	if got, ok := aslFindChecksum(sums, "asl-go-linux-amd64"); !ok || got != hash {
		t.Fatalf("got %q, %v", got, ok)
	}
	if got, ok := aslFindChecksum(sums, "asl-rust-linux-amd64"); !ok || got != hash {
		t.Fatalf("got %q, %v", got, ok)
	}
	if _, ok := aslFindChecksum(sums, "missing"); ok {
		t.Fatal("expected missing to fail")
	}
}

func TestSelfUpdateReplaceExecutable(t *testing.T) {
	dir := t.TempDir()
	target := filepath.Join(dir, "asl")
	if err := os.WriteFile(target, []byte("old"), 0o755); err != nil {
		t.Fatal(err)
	}

	newBin := []byte("new-binary")
	wrongSHA := strings.Repeat("0", 64)
	if err := aslReplaceExecutable(target, newBin, wrongSHA, false); err == nil {
		t.Fatal("expected checksum mismatch error")
	}
	got, _ := os.ReadFile(target)
	if string(got) != "old" {
		t.Fatalf("target modified on mismatch: %q", string(got))
	}

	sum := sha256.Sum256(newBin)
	goodSHA := hex.EncodeToString(sum[:])
	if err := aslReplaceExecutable(target, newBin, goodSHA, false); err != nil {
		t.Fatal(err)
	}
	got, _ = os.ReadFile(target)
	if string(got) != "new-binary" {
		t.Fatalf("unexpected target content: %q", string(got))
	}

	// 💡 Windows 方式（.old 退避）の動作確認
	winTarget := filepath.Join(dir, "asl.exe")
	if err := os.WriteFile(winTarget, []byte("old-exe"), 0o755); err != nil {
		t.Fatal(err)
	}
	nextBin := []byte("new-exe")
	nextSum := sha256.Sum256(nextBin)
	if err := aslReplaceExecutable(winTarget, nextBin, hex.EncodeToString(nextSum[:]), true); err != nil {
		t.Fatal(err)
	}
	if b, _ := os.ReadFile(winTarget); string(b) != "new-exe" {
		t.Fatalf("unexpected win target: %q", string(b))
	}
	if b, _ := os.ReadFile(winTarget + ".old"); string(b) != "old-exe" {
		t.Fatalf("unexpected win backup: %q", string(b))
	}
}

func TestSelfUpdateCheckWithMockServer(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"tag_name":"v9.9.9"}`))
	}))
	defer server.Close()
	t.Setenv("ASL_RELEASE_API_URL", server.URL)

	code, out, errOut := runCLICapture(t, "", "self-update", "--check")
	if code != 0 {
		t.Fatalf("code=%d err=%q", code, errOut)
	}
	if !strings.Contains(out, "9.9.9") {
		t.Fatalf("expected 9.9.9 in %q", out)
	}

	code, _, errOut = runCLICapture(t, "", "self-update", "--runtime", "invalid")
	if code != 2 || !strings.Contains(errOut, "invalid choice") {
		t.Fatalf("expected choice error, got code=%d err=%q", code, errOut)
	}
}
