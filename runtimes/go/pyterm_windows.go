//go:build windows

// 📌 端末幅の取得（Windows）
package main

import (
	"os"
	"syscall"
	"unsafe"
)

func pyTermWidthOS() int {
	kernel32 := syscall.NewLazyDLL("kernel32.dll")
	getConsoleScreenBufferInfo := kernel32.NewProc(
		"GetConsoleScreenBufferInfo")
	type coord struct{ x, y int16 }
	type smallRect struct{ left, top, right, bottom int16 }
	type consoleScreenBufferInfo struct {
		size              coord
		cursorPosition    coord
		attributes        uint16
		window            smallRect
		maximumWindowSize coord
	}
	var info consoleScreenBufferInfo
	r, _, _ := getConsoleScreenBufferInfo.Call(os.Stdout.Fd(),
		uintptr(unsafe.Pointer(&info)))
	if r == 0 {
		return 0
	}
	return int(info.window.right-info.window.left) + 1
}
