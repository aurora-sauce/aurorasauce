// 📌 補助関数（圧縮・類似度・引数検証など）
package main

import (
	"bytes"
	"compress/zlib"
	"encoding/base32"
	"io"
	"math/big"
	"os"
	"os/signal"
	"strings"
	"sync/atomic"
	"syscall"
)

var base32Std = base32.StdEncoding
var base32Hex = base32.HexEncoding

func pyZlibCompress(data []byte) []byte {
	var buf bytes.Buffer
	w := zlib.NewWriter(&buf)
	w.Write(data)
	w.Close()
	return buf.Bytes()
}
func pyZlibDecompress(data []byte) []byte {
	r, err := zlib.NewReader(bytes.NewReader(data))
	if err != nil {
		panic(pyExc("ValueError",
			"Error -3 while decompressing data: "+err.Error()))
	}
	out, err := io.ReadAll(r)
	if err != nil {
		panic(pyExc("ValueError",
			"Error -3 while decompressing data: "+err.Error()))
	}
	return out
}

// 💡 Ctrl-Cの監視（PythonのKeyboardInterrupt相当）
var pyInterruptFlag atomic.Bool

func init() {
	sigCh := make(chan os.Signal, 1)
	signal.Notify(sigCh, syscall.SIGINT)
	go func() {
		for range sigCh {
			pyInterruptFlag.Store(true)
		}
	}()
}
func pyInterrupted() bool {
	if pyInterruptFlag.Swap(false) {
		return true
	}
	return false
}

// 📌 difflib.SequenceMatcher.ratio()相当
func pySeqRatio(a, b string) float64 {
	ra, rb := []rune(a), []rune(b)
	if len(ra)+len(rb) == 0 {
		return 1.0
	}
	matches := pySeqMatches(ra, rb)
	return 2.0 * float64(matches) / float64(len(ra)+len(rb))
}

// 💡 最長一致ブロックの再帰で一致文字数を数える
func pySeqMatches(a, b []rune) int {
	// 💡 b側の位置表
	bPositions := map[rune][]int{}
	for i, r := range b {
		bPositions[r] = append(bPositions[r], i)
	}
	var count func(alo, ahi, blo, bhi int) int
	count = func(alo, ahi, blo, bhi int) int {
		// 💡 最長一致を探す
		bestI, bestJ, bestSize := alo, blo, 0
		j2len := map[int]int{}
		for i := alo; i < ahi; i++ {
			newJ2len := map[int]int{}
			for _, j := range bPositions[a[i]] {
				if j < blo {
					continue
				}
				if j >= bhi {
					break
				}
				k := j2len[j-1] + 1
				newJ2len[j] = k
				if k > bestSize {
					bestI, bestJ, bestSize = i-k+1, j-k+1, k
				}
			}
			j2len = newJ2len
		}
		if bestSize == 0 {
			return 0
		}
		return bestSize +
			count(alo, bestI, blo, bestJ) +
			count(bestI+bestSize, ahi, bestJ+bestSize, bhi)
	}
	return count(0, len(a), 0, len(b))
}

func pyDecimalToInt(d *pyDecimal) *big.Int {
	if d.inf || d.nan {
		panic(pyExc("OverflowError",
			"cannot convert Infinity to integer"))
	}
	n := new(big.Int).Set(d.coeff)
	if d.exp >= 0 {
		n.Mul(n, pyPow10(d.exp))
	} else {
		n.Quo(n, pyPow10(-d.exp))
	}
	if d.neg {
		n.Neg(n)
	}
	return n
}

// 💡 文字列の前方一致位置（findの補助）
func pyStrIndex(s, sub string, start int) int {
	runes := []rune(s)
	subRunes := []rune(sub)
	for i := start; i+len(subRunes) <= len(runes); i++ {
		match := true
		for j := range subRunes {
			if runes[i+j] != subRunes[j] {
				match = false
				break
			}
		}
		if match {
			return i
		}
	}
	return -1
}

var _ = strings.Contains

// 💡 10の累乗
func pyPow10(n int) *big.Int {
	return new(big.Int).Exp(big.NewInt(10), big.NewInt(int64(n)), nil)
}

// 💡 next()相当
func pyNext(it *pyIter) any {
	e, ok := it.next()
	if !ok {
		if _, exists := pyExcClasses["StopIteration"]; !exists {
			pyDefineExc("StopIteration", "Exception")
		}
		panic(pyExc("StopIteration", ""))
	}
	return e
}

// 💡 csv.readerの次行
func pyCSVNext(r *pyCSVReader) any {
	row := r.readRow()
	if row == nil {
		if _, exists := pyExcClasses["StopIteration"]; !exists {
			pyDefineExc("StopIteration", "Exception")
		}
		panic(pyExc("StopIteration", ""))
	}
	items := make([]any, len(row))
	for i, f := range row {
		items[i] = f
	}
	return &pyList{items: items}
}
