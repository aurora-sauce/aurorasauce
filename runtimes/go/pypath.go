// 📌 pathlib.Path / os 相当（POSIX中心、Windowsは区切りとドライブ対応）
package main

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"syscall"
)

type pyPath struct{ s string }

func pyIsWindows() bool { return runtime.GOOS == "windows" }
func pyPathSep() string {
	if pyIsWindows() {
		return "\\"
	}
	return "/"
}

// 💡 Path生成時の正規化（空は.、重複区切りと.要素の除去）
func pyNewPath(s string) *pyPath {
	if s == "" {
		return &pyPath{s: "."}
	}
	if pyIsWindows() {
		s = strings.ReplaceAll(s, "/", "\\")
	}
	drive, root, parts := pySplitPath(s)
	// 💡 .要素を除く（先頭の.だけの場合は残す）
	var kept []string
	for _, p := range parts {
		if p == "." || p == "" {
			continue
		}
		kept = append(kept, p)
	}
	return &pyPath{s: pyJoinPathParts(drive, root, kept)}
}

// 💡 パスをドライブ・ルート・要素へ分ける
func pySplitPath(s string) (drive, root string, parts []string) {
	sep := pyPathSep()
	if pyIsWindows() {
		s = strings.ReplaceAll(s, "/", "\\")
		if len(s) >= 2 && s[1] == ':' &&
			(s[0] >= 'A' && s[0] <= 'Z' || s[0] >= 'a' && s[0] <= 'z') {
			drive = s[:2]
			s = s[2:]
		} else if strings.HasPrefix(s, "\\\\") {
			// 💡 UNCパス
			rest := s[2:]
			segs := strings.Split(rest, "\\")
			if len(segs) >= 2 {
				drive = "\\\\" + segs[0] + "\\" + segs[1]
				s = strings.Join(segs[2:], "\\")
				root = "\\"
				if s == "" {
					return drive, root, nil
				}
				return drive, root, strings.Split(s, "\\")
			}
		}
	}
	if strings.HasPrefix(s, sep) {
		root = sep
		// 💡 POSIXの//は実装定義として保持される
		if !pyIsWindows() && strings.HasPrefix(s, "//") &&
			!strings.HasPrefix(s, "///") {
			root = "//"
		}
		s = strings.TrimLeft(s, sep)
	}
	if s == "" {
		return drive, root, nil
	}
	parts = strings.Split(s, sep)
	var kept []string
	for _, p := range parts {
		if p != "" {
			kept = append(kept, p)
		}
	}
	return drive, root, kept
}
func pyJoinPathParts(drive, root string, parts []string) string {
	sep := pyPathSep()
	if len(parts) == 0 {
		if drive != "" || root != "" {
			return drive + root
		}
		return "."
	}
	return drive + root + strings.Join(parts, sep)
}
func (p *pyPath) parts() []string {
	drive, root, parts := pySplitPath(p.s)
	var out []string
	if drive != "" || root != "" {
		out = append(out, drive+root)
	}
	out = append(out, parts...)
	return out
}
func (p *pyPath) name() string {
	_, _, parts := pySplitPath(p.s)
	if len(parts) == 0 {
		return ""
	}
	return parts[len(parts)-1]
}
func (p *pyPath) parent() *pyPath {
	drive, root, parts := pySplitPath(p.s)
	if len(parts) == 0 {
		return p
	}
	parts = parts[:len(parts)-1]
	return &pyPath{s: pyJoinPathParts(drive, root, parts)}
}
func (p *pyPath) suffix() string {
	name := p.name()
	idx := strings.LastIndex(name, ".")
	if idx <= 0 {
		return ""
	}
	return name[idx:]
}
func (p *pyPath) suffixes() []string {
	name := p.name()
	// 💡 先頭の.は名前の一部
	trimmed := strings.TrimLeft(name, ".")
	lead := len(name) - len(trimmed)
	var out []string
	rest := name[lead:]
	for {
		idx := strings.Index(rest, ".")
		if idx < 0 {
			break
		}
		rest = rest[idx:]
		next := strings.Index(rest[1:], ".")
		if next < 0 {
			out = append(out, rest)
			break
		}
		out = append(out, rest[:next+1])
		rest = rest[next+1:]
	}
	return out
}
func (p *pyPath) stem() string {
	name := p.name()
	suffix := p.suffix()
	return name[:len(name)-len(suffix)]
}
func (p *pyPath) anchor() string {
	drive, root, _ := pySplitPath(p.s)
	return drive + root
}
func (p *pyPath) drive() string {
	drive, _, _ := pySplitPath(p.s)
	return drive
}
func (p *pyPath) root() string {
	_, root, _ := pySplitPath(p.s)
	return root
}
func (p *pyPath) isAbsolute() bool {
	drive, root, _ := pySplitPath(p.s)
	if pyIsWindows() {
		return drive != "" && root != ""
	}
	return root != ""
}
func pyPathJoin(p *pyPath, other string) *pyPath {
	otherPath := pyNewPath(other)
	if otherPath.isAbsolute() {
		return otherPath
	}
	if pyIsWindows() && otherPath.drive() != "" &&
		otherPath.drive() != p.drive() {
		return otherPath
	}
	if p.s == "." {
		return otherPath
	}
	sep := pyPathSep()
	if strings.HasSuffix(p.s, sep) {
		return pyNewPath(p.s + other)
	}
	return pyNewPath(p.s + sep + other)
}
func (p *pyPath) withName(name string) *pyPath {
	if name == "" || strings.Contains(name, pyPathSep()) {
		panic(pyExc("ValueError", "Invalid name '"+name+"'"))
	}
	if p.name() == "" {
		panic(pyExc("ValueError",
			"Path '"+p.s+"' has an empty name"))
	}
	parent := p.parent()
	if parent.s == "." && !strings.Contains(p.s, pyPathSep()) {
		return &pyPath{s: name}
	}
	return pyPathJoin(parent, name)
}
func (p *pyPath) withSuffix(suffix string) *pyPath {
	if suffix != "" && !strings.HasPrefix(suffix, ".") {
		panic(pyExc("ValueError", "Invalid suffix '"+suffix+"'"))
	}
	if strings.Contains(suffix, pyPathSep()) {
		panic(pyExc("ValueError", "Invalid suffix '"+suffix+"'"))
	}
	if p.name() == "" {
		panic(pyExc("ValueError", "Path '"+p.s+"' has an empty name"))
	}
	return p.withName(p.stem() + suffix)
}
func (p *pyPath) withStem(stem string) *pyPath {
	return p.withName(stem + p.suffix())
}
func (p *pyPath) relativeTo(other *pyPath) *pyPath {
	parts := p.parts()
	otherParts := other.parts()
	if len(parts) < len(otherParts) {
		panic(pyExc("ValueError", "'"+p.s+
			"' is not in the subpath of '"+other.s+"'"))
	}
	for i, part := range otherParts {
		if parts[i] != part {
			panic(pyExc("ValueError", "'"+p.s+
				"' is not in the subpath of '"+other.s+"'"))
		}
	}
	rest := parts[len(otherParts):]
	if len(rest) == 0 {
		return &pyPath{s: "."}
	}
	return &pyPath{s: strings.Join(rest, pyPathSep())}
}
func (p *pyPath) resolve() *pyPath {
	abs, err := filepath.EvalSymlinks(p.s)
	if err != nil {
		// 💡 存在しない部分は字句的に解決する
		absPath, err2 := filepath.Abs(p.s)
		if err2 != nil {
			return p
		}
		abs = absPath
		// 💡 存在する祖先まではシンボリックリンクを解決する
		rest := ""
		cur := abs
		for {
			if resolved, err := filepath.EvalSymlinks(cur); err == nil {
				abs = resolved + rest
				break
			}
			parent := filepath.Dir(cur)
			if parent == cur {
				break
			}
			rest = string(filepath.Separator) + filepath.Base(cur) + rest
			cur = parent
		}
	}
	return &pyPath{s: filepath.Clean(abs)}
}

// 📌 OSErrorの生成（Pythonの表示形式）
func pyOSError(err error, path string) *pyObj {
	var errno int
	var msg string
	var linkErr *os.LinkError
	var pathErr *os.PathError
	var sysErr syscall.Errno
	switch {
	case errors.As(err, &sysErr):
		errno = int(sysErr)
		msg = pyErrnoMessage(errno)
	case errors.As(err, &pathErr):
		return pyOSError(pathErr.Err, pathErr.Path)
	case errors.As(err, &linkErr):
		return pyOSError(linkErr.Err, linkErr.Old)
	case os.IsNotExist(err):
		errno, msg = 2, "No such file or directory"
	case os.IsPermission(err):
		errno, msg = 13, "Permission denied"
	case os.IsExist(err):
		errno, msg = 17, "File exists"
	default:
		msg = err.Error()
	}
	className := "OSError"
	switch errno {
	case 2:
		className = "FileNotFoundError"
	case 13, 1:
		className = "PermissionError"
	case 17:
		className = "FileExistsError"
	case 20:
		className = "NotADirectoryError"
	case 21:
		className = "IsADirectoryError"
	case 32:
		className = "BrokenPipeError"
	}
	o := pyNewExc(pyExcClasses[className], []any{
		pyInt(int64(errno)), msg})
	o.fields["errno"] = pyInt(int64(errno))
	o.fields["strerror"] = msg
	if path != "" {
		o.fields["filename"] = path
		o.fields["__str__"] = fmt.Sprintf("[Errno %d] %s: %s",
			errno, msg, pyStrRepr(path))
	} else {
		o.fields["__str__"] = fmt.Sprintf("[Errno %d] %s", errno, msg)
	}
	return o
}
func pyErrnoMessage(errno int) string {
	messages := map[int]string{
		1: "Operation not permitted", 2: "No such file or directory",
		5: "Input/output error", 13: "Permission denied",
		17: "File exists", 20: "Not a directory",
		21: "Is a directory", 22: "Invalid argument",
		24: "Too many open files", 28: "No space left on device",
		30: "Read-only file system", 32: "Broken pipe",
		36: "File name too long", 39: "Directory not empty",
		40: "Too many levels of symbolic links",
	}
	if m, ok := messages[errno]; ok {
		return m
	}
	return syscall.Errno(errno).Error()
}
func pyInitOSError(o *pyObj, args []any, kwargs map[string]any) {
	// 💡 OSError(errno, strerror[, filename]) 形式
	if len(args) >= 2 {
		o.fields["errno"] = args[0]
		o.fields["strerror"] = args[1]
		if len(args) >= 3 && args[2] != nil {
			o.fields["filename"] = args[2]
			o.fields["__str__"] = fmt.Sprintf("[Errno %s] %s: %s",
				pyStr(args[0]), pyStr(args[1]), pyRepr(args[2]))
		} else {
			o.fields["__str__"] = fmt.Sprintf("[Errno %s] %s",
				pyStr(args[0]), pyStr(args[1]))
		}
	}
}
func pyInitUnicodeError(o *pyObj, args []any) {
	if len(args) >= 5 {
		o.fields["encoding"] = args[0]
		o.fields["object"] = args[1]
		o.fields["start"] = args[2]
		o.fields["end"] = args[3]
		o.fields["reason"] = args[4]
	}
}

// 📌 stat結果
type pyStat struct {
	info os.FileInfo
	dev  int64
	ino  int64
}

func pyStatOf(path string, follow bool) *pyStat {
	var info os.FileInfo
	var err error
	if follow {
		info, err = os.Stat(path)
	} else {
		info, err = os.Lstat(path)
	}
	if err != nil {
		panic(pyOSError(err, path))
	}
	st := &pyStat{info: info}
	st.dev, st.ino = pyStatDevIno(info)
	return st
}

// 📌 ファイルオブジェクト
type pyFile struct {
	file     *os.File
	reader   *bufio.Reader
	writer   *bufio.Writer
	binary   bool
	encoding string
	errors   string
	newline  *string
	closed   bool
	isStdin  bool
	isStdout bool
	isStderr bool
	buffer   *pyFile // 💡 sys.stdout.buffer等
	name     string
	mode     string
	// 💡 StringIO/BytesIO用
	memData []byte
	memPos  int
	isMem   bool
}

func pyOpenFile(path, mode, encoding, errors string, newline *string) *pyFile {
	binary := strings.Contains(mode, "b")
	var flag int
	switch {
	case strings.HasPrefix(mode, "r"):
		flag = os.O_RDONLY
		if strings.Contains(mode, "+") {
			flag = os.O_RDWR
		}
	case strings.HasPrefix(mode, "w"):
		flag = os.O_WRONLY | os.O_CREATE | os.O_TRUNC
		if strings.Contains(mode, "+") {
			flag = os.O_RDWR | os.O_CREATE | os.O_TRUNC
		}
	case strings.HasPrefix(mode, "a"):
		flag = os.O_WRONLY | os.O_CREATE | os.O_APPEND
		if strings.Contains(mode, "+") {
			flag = os.O_RDWR | os.O_CREATE | os.O_APPEND
		}
	case strings.HasPrefix(mode, "x"):
		flag = os.O_WRONLY | os.O_CREATE | os.O_EXCL
		if strings.Contains(mode, "+") {
			flag = os.O_RDWR | os.O_CREATE | os.O_EXCL
		}
	default:
		panic(pyExc("ValueError", "invalid mode: '"+mode+"'"))
	}
	f, err := os.OpenFile(path, flag, 0o666)
	if err != nil {
		panic(pyOSError(err, path))
	}
	if encoding == "" {
		encoding = "utf-8"
	}
	if errors == "" {
		errors = "strict"
	}
	pf := &pyFile{file: f, binary: binary, encoding: encoding,
		errors: errors, newline: newline, name: path, mode: mode}
	pf.reader = bufio.NewReader(f)
	pf.writer = bufio.NewWriter(f)
	return pf
}

func (f *pyFile) readBytes(n int) []byte {
	if f.isMem {
		if f.memPos >= len(f.memData) {
			return nil
		}
		end := len(f.memData)
		if n >= 0 && f.memPos+n < end {
			end = f.memPos + n
		}
		data := f.memData[f.memPos:end]
		f.memPos = end
		return data
	}
	if n < 0 {
		data, err := io.ReadAll(f.reader)
		if err != nil {
			panic(pyOSError(err, f.name))
		}
		return data
	}
	buf := make([]byte, n)
	read, err := io.ReadFull(f.reader, buf)
	if err != nil && err != io.ErrUnexpectedEOF && err != io.EOF {
		panic(pyOSError(err, f.name))
	}
	return buf[:read]
}
func (f *pyFile) readText(n int) string {
	if n < 0 {
		data := f.readBytes(-1)
		text := pyDecodeBytes(data, f.encoding, f.errors)
		return f.translateNewlines(text)
	}
	// 💡 文字数指定は読みながら数える（簡略化: 全読みして位置を戻す）
	// 💡 対話入力では使われないため、メモリ上でのみ正確に扱う
	data := f.readBytes(-1)
	text := pyDecodeBytes(data, f.encoding, f.errors)
	text = f.translateNewlines(text)
	runes := []rune(text)
	if n < len(runes) {
		// 💡 読み過ぎた分はメモリへ退避する
		rest := string(runes[n:])
		f.memData = []byte(rest)
		f.memPos = 0
		f.isMem = true
		return string(runes[:n])
	}
	return text
}
func (f *pyFile) translateNewlines(text string) string {
	if f.newline != nil {
		if *f.newline == "" {
			// 💡 変換なし
			return text
		}
		return text
	}
	// 💡 既定は改行を\nへそろえる
	text = strings.ReplaceAll(text, "\r\n", "\n")
	text = strings.ReplaceAll(text, "\r", "\n")
	return text
}
func (f *pyFile) readLine() (any, bool) {
	if f.isMem {
		if f.memPos >= len(f.memData) {
			return nil, false
		}
		start := f.memPos
		for f.memPos < len(f.memData) && f.memData[f.memPos] != '\n' {
			f.memPos++
		}
		if f.memPos < len(f.memData) {
			f.memPos++
		}
		data := f.memData[start:f.memPos]
		if f.binary {
			return data, true
		}
		return f.translateNewlines(pyDecodeBytes(data, f.encoding, f.errors)), true
	}
	line, err := f.reader.ReadBytes('\n')
	if len(line) == 0 {
		if err != nil && err != io.EOF {
			panic(pyOSError(err, f.name))
		}
		return nil, false
	}
	if f.binary {
		return line, true
	}
	return f.translateNewlines(pyDecodeBytes(line, f.encoding, f.errors)), true
}
func (f *pyFile) writeBytes(data []byte) int {
	if f.isMem {
		// 💡 位置へ上書き・拡張する
		end := f.memPos + len(data)
		if end > len(f.memData) {
			newData := make([]byte, end)
			copy(newData, f.memData)
			f.memData = newData
		}
		copy(f.memData[f.memPos:], data)
		f.memPos = end
		return len(data)
	}
	n, err := f.writer.Write(data)
	if err != nil {
		panic(pyOSError(err, f.name))
	}
	// 💡 標準出力・標準エラーは行単位で流す（対話表示のため）
	if f.isStdout || f.isStderr {
		f.writer.Flush()
	}
	return n
}
func (f *pyFile) writeText(text string) int {
	if f.newline == nil || *f.newline == "\n" {
		// 💡 既定は\nをそのまま書く（POSIX）
	} else if *f.newline != "" {
		text = strings.ReplaceAll(text, "\n", *f.newline)
	}
	data := pyEncodeStr(text, f.encoding, f.errors)
	f.writeBytes(data)
	return len([]rune(text))
}
func (f *pyFile) flush() {
	if f.writer != nil {
		if err := f.writer.Flush(); err != nil {
			panic(pyOSError(err, f.name))
		}
	}
}
func (f *pyFile) close() {
	if f.closed {
		return
	}
	f.flush()
	f.closed = true
	if f.file != nil && !f.isStdin && !f.isStdout && !f.isStderr {
		f.file.Close()
	}
}

// 💡 標準入出力（sys.stdin/stdout/stderr）
var (
	pyStdinFile  *pyFile
	pyStdoutFile *pyFile
	pyStderrFile *pyFile
)

func pyInitStdio() {
	if pyStdinFile != nil {
		return
	}
	pyStdinFile = &pyFile{file: os.Stdin, encoding: "utf-8",
		errors: "strict", isStdin: true, name: "<stdin>", mode: "r"}
	pyStdinFile.reader = bufio.NewReader(os.Stdin)
	pyStdinFile.buffer = &pyFile{file: os.Stdin, binary: true,
		isStdin: true, name: "<stdin>", mode: "rb"}
	pyStdinFile.buffer.reader = pyStdinFile.reader
	pyStdoutFile = &pyFile{file: os.Stdout, encoding: "utf-8",
		errors: "strict", isStdout: true, name: "<stdout>", mode: "w"}
	pyStdoutFile.writer = bufio.NewWriter(os.Stdout)
	pyStdoutFile.buffer = &pyFile{file: os.Stdout, binary: true,
		isStdout: true, name: "<stdout>", mode: "wb"}
	pyStdoutFile.buffer.writer = pyStdoutFile.writer
	pyStderrFile = &pyFile{file: os.Stderr, encoding: "utf-8",
		errors: "strict", isStderr: true, name: "<stderr>", mode: "w"}
	pyStderrFile.writer = bufio.NewWriter(os.Stderr)
	pyStderrFile.buffer = &pyFile{file: os.Stderr, binary: true,
		isStderr: true, name: "<stderr>", mode: "wb"}
	pyStderrFile.buffer.writer = pyStderrFile.writer
}
func pyFlushStdio() {
	pyInitStdio()
	pyStdoutFile.flush()
	pyStderrFile.flush()
}

// 💡 環境変数
func pyEnvironGet(name string) (string, bool) {
	return os.LookupEnv(name)
}
func pyEnvironDict() *pyDict {
	d := pyNewDict()
	for _, kv := range os.Environ() {
		k, v, _ := strings.Cut(kv, "=")
		pyDictSet(d, k, v)
	}
	return d
}

// 💡 os.path.normpath相当
func pyNormPath(path string) string {
	if path == "" {
		return "."
	}
	drive, root, parts := pySplitPath(path)
	// 💡 POSIXの//保持
	prefix := drive + root
	var out []string
	for _, part := range parts {
		switch part {
		case ".", "":
		case "..":
			if len(out) > 0 && out[len(out)-1] != ".." {
				out = out[:len(out)-1]
			} else if root == "" {
				out = append(out, part)
			}
		default:
			out = append(out, part)
		}
	}
	if len(out) == 0 {
		if prefix != "" {
			return prefix
		}
		return "."
	}
	return prefix + strings.Join(out, pyPathSep())
}
func pyAbsPath(path string) string {
	if pyNewPath(path).isAbsolute() {
		return pyNormPath(path)
	}
	cwd, err := os.Getwd()
	if err != nil {
		cwd = "."
	}
	return pyNormPath(cwd + pyPathSep() + path)
}
func pyRelPath(path, start string) string {
	absPath := pyAbsPath(path)
	absStart := pyAbsPath(start)
	_, _, pathParts := pySplitPath(absPath)
	_, _, startParts := pySplitPath(absStart)
	i := 0
	for i < len(pathParts) && i < len(startParts) &&
		pathParts[i] == startParts[i] {
		i++
	}
	var out []string
	for j := i; j < len(startParts); j++ {
		out = append(out, "..")
	}
	out = append(out, pathParts[i:]...)
	if len(out) == 0 {
		return "."
	}
	return strings.Join(out, pyPathSep())
}
func pyCommonPath(paths []string) string {
	if len(paths) == 0 {
		panic(pyExc("ValueError", "commonpath() arg is an empty sequence"))
	}
	var split [][]string
	var drive, root string
	for i, p := range paths {
		d, r, parts := pySplitPath(pyNormPath(p))
		if i == 0 {
			drive, root = d, r
		} else if d != drive || (r == "") != (root == "") {
			panic(pyExc("ValueError",
				"Can't mix absolute and relative paths"))
		}
		split = append(split, parts)
	}
	var common []string
	for i := 0; ; i++ {
		if i >= len(split[0]) {
			break
		}
		part := split[0][i]
		same := true
		for _, parts := range split[1:] {
			if i >= len(parts) || parts[i] != part {
				same = false
				break
			}
		}
		if !same {
			break
		}
		common = append(common, part)
	}
	return pyJoinPathParts(drive, root, common)
}
