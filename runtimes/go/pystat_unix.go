//go:build !windows

// 📌 statのデバイス・inode取得（Unix系）
package main

import (
	"os"
	"syscall"
)

func pyStatDevIno(info os.FileInfo) (int64, int64) {
	if sys, ok := info.Sys().(*syscall.Stat_t); ok {
		return int64(sys.Dev), int64(sys.Ino)
	}
	return 0, 0
}
