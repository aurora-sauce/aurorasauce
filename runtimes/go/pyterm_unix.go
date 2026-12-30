//go:build !windows

// 📌 端末幅の取得（Unix）
package main

import (
	"os"
	"syscall"
	"unsafe"
)

func pyTermWidthOS() int {
	type winsize struct {
		rows, cols, xpix, ypix uint16
	}
	var ws winsize
	_, _, errno := syscall.Syscall(syscall.SYS_IOCTL,
		os.Stdout.Fd(), uintptr(syscall.TIOCGWINSZ),
		uintptr(unsafe.Pointer(&ws)))
	if errno != 0 {
		return 0
	}
	return int(ws.cols)
}
