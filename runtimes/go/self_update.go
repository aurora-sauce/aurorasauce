// 📌 asl-go 自己更新（self-update）のネイティブ実装
// 💡 GitHub Release から SHA256SUMS と対象バイナリを取得し、
// SHA-256 を検証したうえで実行ファイルを原子的に差し替える。
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"time"
)

const (
	aslDefaultRepo           = "aurora-sauce/aurorasauce"
	aslDefaultReleaseAPIURL  = "https://api.github.com/repos/" + aslDefaultRepo + "/releases/latest"
	aslDefaultReleaseBaseURL = "https://github.com/" + aslDefaultRepo + "/releases/download"
)

// var asl_self_update_run_self_update は gen_cli.go から参照される入口。
var asl_self_update_run_self_update any = pyUnbound

// 💡 モジュール初期化（main.go の aslInitAll から呼ぶ）
func aslInitSelfUpdate() {
	asl_self_update_run_self_update = &pyFunc{
		name: "run_self_update",
		fn: func(args []any, kwargs map[string]any) any {
			check := false
			if v, ok := kwargs["check"]; ok {
				check = pyTruthy(v)
			} else if len(args) >= 1 {
				check = pyTruthy(args[0])
			}
			runtimeName := ""
			if v, ok := kwargs["runtime"]; ok && v != nil {
				runtimeName = pyStr(v)
			} else if len(args) >= 2 && args[1] != nil {
				runtimeName = pyStr(args[1])
			}
			return pyInt(int64(aslSelfUpdate(check, runtimeName)))
		},
	}
}

// 💡 "v2.71.0" のような版表記を比較用の [3]int へ変換する
func aslParseSemver(raw string) ([3]int, bool) {
	s := strings.TrimSpace(raw)
	s = strings.TrimPrefix(s, "v")
	if idx := strings.IndexAny(s, "-+"); idx >= 0 {
		s = s[:idx]
	}
	parts := strings.Split(s, ".")
	if len(parts) != 3 {
		return [3]int{}, false
	}
	var out [3]int
	for i, part := range parts {
		n, err := strconv.Atoi(part)
		if err != nil || n < 0 {
			return [3]int{}, false
		}
		out[i] = n
	}
	return out, true
}

// 💡 latest が current より新しい版かを判定する
func aslIsNewerVersion(latest, current string) bool {
	lt, okL := aslParseSemver(latest)
	ct, okC := aslParseSemver(current)
	if okL && okC {
		for i := 0; i < 3; i++ {
			if lt[i] != ct[i] {
				return lt[i] > ct[i]
			}
		}
		return false
	}
	return strings.TrimPrefix(strings.TrimSpace(latest), "v") !=
		strings.TrimPrefix(strings.TrimSpace(current), "v")
}

// 💡 OS/アーキテクチャとランタイム種別から配布アセット名を返す
func aslBinaryAssetName(runtimeName, goos, goarch string) (string, error) {
	if runtimeName != "go" && runtimeName != "rust" {
		return "", fmt.Errorf("未対応のランタイムです: %s（go または rust を指定してください）", runtimeName)
	}
	key := goos + "-" + goarch
	switch key {
	case "linux-amd64", "linux-arm64", "darwin-arm64":
		return fmt.Sprintf("asl-%s-%s", runtimeName, key), nil
	case "windows-amd64":
		return fmt.Sprintf("asl-%s-windows-amd64.exe", runtimeName), nil
	default:
		return "", fmt.Errorf(
			"%s/%s 向けの単体バイナリは現在配布していません（PyPI 版を検討してください: python -m pip install -U aurora-sauce-language）",
			goos, goarch,
		)
	}
}

// 💡 SHA256SUMS から対象アセットのハッシュを取り出す
func aslFindChecksum(sumsText, asset string) (string, bool) {
	for _, line := range strings.Split(sumsText, "\n") {
		fields := strings.Fields(strings.TrimSpace(line))
		if len(fields) < 2 {
			continue
		}
		hash := strings.ToLower(fields[0])
		name := strings.TrimPrefix(fields[1], "*")
		if len(hash) == 64 && name == asset {
			return hash, true
		}
	}
	return "", false
}

func aslReleaseAPIURL() string {
	if v := strings.TrimSpace(os.Getenv("ASL_RELEASE_API_URL")); v != "" {
		return v
	}
	return aslDefaultReleaseAPIURL
}

func aslReleaseBaseURL() string {
	if v := strings.TrimSpace(os.Getenv("ASL_RELEASE_BASE_URL")); v != "" {
		return strings.TrimRight(v, "/")
	}
	return aslDefaultReleaseBaseURL
}

func aslHTTPClient() *http.Client {
	return &http.Client{Timeout: 60 * time.Second}
}

func aslHTTPGetBytes(client *http.Client, url, accept string) ([]byte, error) {
	req, err := http.NewRequest(http.MethodGet, url, nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("User-Agent", "asl-self-update/"+aslCurrentVersion())
	if accept != "" {
		req.Header.Set("Accept", accept)
	}
	resp, err := client.Do(req)
	if err != nil {
		return nil, fmt.Errorf("通信エラー: %w", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("HTTP %d（%s）", resp.StatusCode, url)
	}
	data, err := io.ReadAll(resp.Body)
	if err != nil {
		return nil, fmt.Errorf("応答の読み込みに失敗しました: %w", err)
	}
	return data, nil
}

func aslCurrentVersion() string {
	if asl_init___version__ == nil || asl_init___version__ == pyUnbound {
		return "0.0.0"
	}
	return pyStr(asl_init___version__)
}

func aslFetchLatestTag(client *http.Client, apiURL string) (string, error) {
	body, err := aslHTTPGetBytes(client, apiURL, "application/vnd.github+json")
	if err != nil {
		return "", fmt.Errorf("最新バージョンの確認に失敗しました（%w）", err)
	}
	var payload struct {
		TagName string `json:"tag_name"`
	}
	if err := json.Unmarshal(body, &payload); err != nil {
		return "", fmt.Errorf("最新バージョンの応答を読み取れませんでした（%w）", err)
	}
	tag := strings.TrimSpace(payload.TagName)
	if tag == "" {
		return "", fmt.Errorf("最新バージョンの情報（tag_name）が見つかりません")
	}
	return tag, nil
}

// 💡 ダウンロード済みデータを検証し、targetPath を安全に差し替える
func aslReplaceExecutable(targetPath string, newData []byte, expectedSHA string, isWindows bool) error {
	sum := sha256.Sum256(newData)
	actualSHA := hex.EncodeToString(sum[:])
	if actualSHA != strings.ToLower(expectedSHA) {
		return fmt.Errorf("SHA-256 の検証に失敗しました（期待: %s / 実際: %s）", expectedSHA, actualSHA)
	}

	dir := filepath.Dir(targetPath)
	mode := os.FileMode(0o755)
	if info, err := os.Stat(targetPath); err == nil {
		mode = info.Mode().Perm()
		if !isWindows && mode&0o111 == 0 {
			mode = 0o755
		}
	}

	tmpFile, err := os.CreateTemp(dir, ".asl-update-*")
	if err != nil {
		return fmt.Errorf("一時ファイルを作成できません（%w）。配置先の書込み権限を確認してください", err)
	}
	tmpPath := tmpFile.Name()
	cleanupTmp := true
	defer func() {
		if cleanupTmp {
			_ = os.Remove(tmpPath)
		}
	}()

	if _, err := tmpFile.Write(newData); err != nil {
		_ = tmpFile.Close()
		return fmt.Errorf("一時ファイルへ書き込めません: %w", err)
	}
	if err := tmpFile.Chmod(mode); err != nil && !isWindows {
		_ = tmpFile.Close()
		return fmt.Errorf("実行権限の設定に失敗しました: %w", err)
	}
	if err := tmpFile.Close(); err != nil {
		return fmt.Errorf("一時ファイルを閉じられませんでした: %w", err)
	}

	if isWindows {
		// 💡 Windows では実行中のバイナリを直接上書きできないため .old へ退避する
		backupPath := targetPath + ".old"
		_ = os.Remove(backupPath)
		if _, err := os.Stat(targetPath); err == nil {
			if err := os.Rename(targetPath, backupPath); err != nil {
				return fmt.Errorf("既存バイナリの退避に失敗しました: %w", err)
			}
			if err := os.Rename(tmpPath, targetPath); err != nil {
				_ = os.Rename(backupPath, targetPath)
				return fmt.Errorf("新しいバイナリの配置に失敗しました: %w", err)
			}
		} else {
			if err := os.Rename(tmpPath, targetPath); err != nil {
				return fmt.Errorf("新しいバイナリの配置に失敗しました: %w", err)
			}
		}
		cleanupTmp = false
		return nil
	}

	if err := os.Rename(tmpPath, targetPath); err != nil {
		return fmt.Errorf("バイナリの差し替えに失敗しました: %w", err)
	}
	cleanupTmp = false
	return nil
}

// 💡 自己更新の本体（終了コードを返す）
func aslSelfUpdate(check bool, runtimeName string) int {
	current := aslCurrentVersion()
	targetRuntime := runtimeName
	switchingRuntime := targetRuntime != "" && targetRuntime != "go"
	if targetRuntime == "" {
		targetRuntime = "go"
	}

	client := aslHTTPClient()
	latestTag, err := aslFetchLatestTag(client, aslReleaseAPIURL())
	if err != nil {
		pyWriteStderr(fmt.Sprintf("❌ %s\n", err.Error()))
		return 1
	}

	latestVersion := strings.TrimPrefix(latestTag, "v")
	hasNewer := aslIsNewerVersion(latestTag, current)

	if !hasNewer && !switchingRuntime {
		pyWriteStdout(fmt.Sprintf("✅ すでに最新版です（asl %s / go 版）\n", current))
		return 0
	}

	if hasNewer {
		pyWriteStdout(fmt.Sprintf("🆕 新しいバージョンが利用可能です: asl %s → %s\n", current, latestVersion))
	} else {
		pyWriteStdout(fmt.Sprintf("🔄 ランタイムを切り替えます: go 版 → %s 版（%s）\n", targetRuntime, latestVersion))
	}

	if check {
		if targetRuntime != "go" {
			pyWriteStdout(fmt.Sprintf("更新するには次を実行してください: asl self-update --runtime %s\n", targetRuntime))
		} else {
			pyWriteStdout("更新するには次を実行してください: asl self-update\n")
		}
		return 0
	}

	asset, err := aslBinaryAssetName(targetRuntime, runtime.GOOS, runtime.GOARCH)
	if err != nil {
		pyWriteStderr(fmt.Sprintf("❌ %s\n", err.Error()))
		return 1
	}

	exePath, err := os.Executable()
	if err != nil {
		pyWriteStderr(fmt.Sprintf("❌ 実行ファイルの場所を取得できません: %s\n", err.Error()))
		return 1
	}
	if resolved, err := filepath.EvalSymlinks(exePath); err == nil {
		exePath = resolved
	}

	baseURL := aslReleaseBaseURL()
	sumsURL := fmt.Sprintf("%s/%s/SHA256SUMS", baseURL, latestTag)
	assetURL := fmt.Sprintf("%s/%s/%s", baseURL, latestTag, asset)

	pyWriteStdout(fmt.Sprintf("📦 %s を取得しています...\n", asset))
	sumsBytes, err := aslHTTPGetBytes(client, sumsURL, "")
	if err != nil {
		pyWriteStderr(fmt.Sprintf("❌ SHA256SUMS の取得に失敗しました（%s）\n", err.Error()))
		return 1
	}
	expectedSHA, ok := aslFindChecksum(string(sumsBytes), asset)
	if !ok {
		pyWriteStderr(fmt.Sprintf("❌ SHA256SUMS に %s のエントリが見つかりません。\n", asset))
		return 1
	}

	binBytes, err := aslHTTPGetBytes(client, assetURL, "")
	if err != nil {
		pyWriteStderr(fmt.Sprintf("❌ バイナリの取得に失敗しました（%s）\n", err.Error()))
		return 1
	}

	if err := aslReplaceExecutable(exePath, binBytes, expectedSHA, runtime.GOOS == "windows"); err != nil {
		pyWriteStderr(fmt.Sprintf("❌ %s\n", err.Error()))
		return 1
	}

	pyWriteStdout(fmt.Sprintf("🔒 SHA-256 検証に成功しました。\n"))
	pyWriteStdout(fmt.Sprintf("✅ 更新完了: asl %s（%s 版）-> %s\n", latestVersion, targetRuntime, exePath))
	if runtime.GOOS == "windows" {
		pyWriteStdout(fmt.Sprintf("💡 旧バイナリは %s.old に退避しています（次回更新時に整理されます）。\n", exePath))
	}
	return 0
}
