//go:build windows

// 📌 statのデバイス・inode取得（Windows）
package main

import "os"

// 💡 Windowsにはinode相当が無いため0を返す（samefileは
// パス比較へ倒れる）
func pyStatDevIno(info os.FileInfo) (int64, int64) {
	return 0, 0
}
