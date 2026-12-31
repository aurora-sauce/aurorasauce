// 📌 Unicode判定・正規化・大小変換・符号化
// 表はunicode_data.go（Pythonのunicodedataから生成）を使う。
package main

import (
	"encoding/base64"
	"fmt"
	"sort"
	"strings"
	"unicode/utf8"
)

func pyInRanges(rs []pyRange32, r rune) bool {
	i := sort.Search(len(rs), func(i int) bool { return rs[i].hi >= int32(r) })
	return i < len(rs) && rs[i].lo <= int32(r)
}
func pyCategory(r rune) string {
	i := sort.Search(len(pyCategoryRanges), func(i int) bool {
		return pyCategoryRanges[i].hi >= int32(r)
	})
	if i < len(pyCategoryRanges) && pyCategoryRanges[i].lo <= int32(r) {
		return pyCategoryRanges[i].cat
	}
	return "Cn"
}
func pyIsPrintable(r rune) bool { return pyInRanges(pyPrintableRanges, r) }
func pyIsSpaceRune(r rune) bool { return pyInRanges(pySpaceRanges, r) }
func pyIsLowerRune(r rune) bool { return pyInRanges(pyLowerRanges, r) }
func pyIsUpperRune(r rune) bool { return pyInRanges(pyUpperRanges, r) }

// 💡 cased文字（大小変換の対象）かどうか
func pyIsCasedRune(r rune) bool {
	return pyIsLowerRune(r) || pyIsUpperRune(r) ||
		pyInRanges(pyTitleRanges, r)
}

func pyCharUpper(r rune) string {
	if s, ok := pyUpperMap[r]; ok {
		return s
	}
	return string(r)
}
func pyCharLower(r rune) string {
	if s, ok := pyLowerMap[r]; ok {
		return s
	}
	return string(r)
}
func pyCharTitle(r rune) string {
	if s, ok := pyTitleMap[r]; ok {
		return s
	}
	return pyCharUpper(r)
}

func pyStrUpper(s string) string {
	var b strings.Builder
	for _, r := range s {
		b.WriteString(pyCharUpper(r))
	}
	return b.String()
}
func pyStrCasefold(s string) string {
	var b strings.Builder
	for _, r := range s {
		if mapped, ok := pyCasefoldMap[r]; ok {
			b.WriteString(mapped)
		} else {
			b.WriteRune(r)
		}
	}
	return b.String()
}

// 💡 lowerは語末のΣ（シグマ）だけ文脈依存
func pyStrLower(s string) string {
	runes := []rune(s)
	var b strings.Builder
	for i, r := range runes {
		if r == 'Σ' {
			// 💡 前にcasedがあり、後ろ（case-ignorableを飛ばして）に
			// casedが無ければ語末形ς
			before := false
			for j := i - 1; j >= 0; j-- {
				if pyIsCaseIgnorable(runes[j]) {
					continue
				}
				before = pyIsCasedRune(runes[j])
				break
			}
			after := false
			for j := i + 1; j < len(runes); j++ {
				if pyIsCaseIgnorable(runes[j]) {
					continue
				}
				after = pyIsCasedRune(runes[j])
				break
			}
			if before && !after {
				b.WriteRune('ς')
				continue
			}
			b.WriteRune('σ')
			continue
		}
		b.WriteString(pyCharLower(r))
	}
	return b.String()
}
func pyIsCaseIgnorable(r rune) bool {
	cat := pyCategory(r)
	return cat == "Mn" || cat == "Me" || cat == "Cf" ||
		cat == "Lm" || cat == "Sk" || r == '\'' || r == '’'
}

// 💡 title: casedでない文字の直後のcased文字をtitle化し、他はlower
func pyStrTitle(s string) string {
	runes := []rune(s)
	var b strings.Builder
	prevCased := false
	for i, r := range runes {
		if pyIsCasedRune(r) {
			if prevCased {
				// 💡 語中のΣの扱いはlowerと同じ文脈判定
				if r == 'Σ' {
					b.WriteString(pyStrLower(string(runes[i : i+1])))
					// 💡 語末判定のため全体の文脈で上書きする
					// （簡略化: 直後がcasedでなければς）
					if i+1 >= len(runes) || !pyIsCasedRune(runes[i+1]) {
						// 💡 既に書いたσをςへ差し替える
						text := b.String()
						b.Reset()
						b.WriteString(strings.TrimSuffix(text, "σ") + "ς")
					}
				} else {
					b.WriteString(pyCharLower(r))
				}
			} else {
				b.WriteString(pyCharTitle(r))
			}
			prevCased = true
		} else {
			b.WriteRune(r)
			prevCased = false
		}
	}
	return b.String()
}

// 📌 文字列述語（is*）
func pyStrPredicate(s, name string) bool {
	runes := []rune(s)
	if name == "isascii" {
		for _, r := range runes {
			if r > 127 {
				return false
			}
		}
		return true
	}
	if name == "isidentifier" {
		if len(runes) == 0 {
			return false
		}
		if !pyInRanges(pyIdentifierStartRanges, runes[0]) {
			return false
		}
		for _, r := range runes[1:] {
			if !pyInRanges(pyIdentifierContinueRanges, r) {
				return false
			}
		}
		return true
	}
	if name == "isprintable" {
		for _, r := range runes {
			if !pyIsPrintable(r) {
				return false
			}
		}
		return true
	}
	if len(runes) == 0 {
		return false
	}
	switch name {
	case "isalpha":
		for _, r := range runes {
			if !pyInRanges(pyAlphaRanges, r) {
				return false
			}
		}
		return true
	case "isdigit":
		for _, r := range runes {
			if !pyInRanges(pyDigitRanges, r) {
				return false
			}
		}
		return true
	case "isdecimal":
		for _, r := range runes {
			if !pyInRanges(pyDecimalRanges, r) {
				return false
			}
		}
		return true
	case "isnumeric":
		for _, r := range runes {
			if !pyInRanges(pyNumericRanges, r) {
				return false
			}
		}
		return true
	case "isalnum":
		for _, r := range runes {
			if !pyInRanges(pyAlnumRanges, r) {
				return false
			}
		}
		return true
	case "isspace":
		for _, r := range runes {
			if !pyIsSpaceRune(r) {
				return false
			}
		}
		return true
	case "islower", "isupper", "istitle":
		// 💡 cased文字が1つ以上あり、すべてが該当する場合だけ真
		cased := false
		for _, r := range runes {
			if pyIsCasedRune(r) {
				cased = true
				switch name {
				case "islower":
					if !pyIsLowerRune(r) {
						return false
					}
				case "isupper":
					if !pyIsUpperRune(r) {
						return false
					}
				case "istitle":
					// 💡 istitleは全体の形で判定する
					return pyStrTitle(s) == s && pyHasCased(s)
				}
			}
		}
		return cased
	}
	return false
}
func pyHasCased(s string) bool {
	for _, r := range s {
		if pyIsCasedRune(r) {
			return true
		}
	}
	return false
}

// 📌 Unicode正規化（UAX #15）
const (
	pyHangulSBase  = 0xAC00
	pyHangulLBase  = 0x1100
	pyHangulVBase  = 0x1161
	pyHangulTBase  = 0x11A7
	pyHangulLCount = 19
	pyHangulVCount = 21
	pyHangulTCount = 28
	pyHangulNCount = pyHangulVCount * pyHangulTCount
	pyHangulSCount = pyHangulLCount * pyHangulNCount
)

func pyDecomposeRune(r rune, compat bool, out *[]rune) {
	if r >= pyHangulSBase && r < pyHangulSBase+pyHangulSCount {
		sIndex := r - pyHangulSBase
		l := pyHangulLBase + sIndex/pyHangulNCount
		v := pyHangulVBase + (sIndex%pyHangulNCount)/pyHangulTCount
		t := pyHangulTBase + sIndex%pyHangulTCount
		*out = append(*out, l, v)
		if t != pyHangulTBase {
			*out = append(*out, t)
		}
		return
	}
	if compat {
		if d, ok := pyDecompCompat[r]; ok {
			for _, e := range d {
				pyDecomposeRune(e, compat, out)
			}
			return
		}
	}
	if d, ok := pyDecompCanonical[r]; ok {
		for _, e := range d {
			pyDecomposeRune(e, compat, out)
		}
		return
	}
	*out = append(*out, r)
}

func pyNormalize(form, s string) string {
	compat := form == "NFKC" || form == "NFKD"
	compose := form == "NFC" || form == "NFKC"
	var runes []rune
	for _, r := range s {
		pyDecomposeRune(r, compat, &runes)
	}
	// 💡 結合クラス順に安定ソート（開始文字の直後ごとに）
	for i := 1; i < len(runes); i++ {
		cc := pyCombiningClass[runes[i]]
		if cc == 0 {
			continue
		}
		j := i
		for j > 0 {
			prevCC := pyCombiningClass[runes[j-1]]
			if prevCC == 0 || prevCC <= cc {
				break
			}
			runes[j], runes[j-1] = runes[j-1], runes[j]
			j--
		}
	}
	if !compose {
		return string(runes)
	}
	// 💡 合成（一次合成＋ハングル）
	var out []rune
	starterIdx := -1
	lastCC := uint8(0)
	for _, r := range runes {
		cc := pyCombiningClass[r]
		if starterIdx >= 0 && (lastCC < cc || lastCC == 0) {
			starter := out[starterIdx]
			// 💡 ハングル合成
			if starter >= pyHangulLBase &&
				starter < pyHangulLBase+pyHangulLCount &&
				r >= pyHangulVBase && r < pyHangulVBase+pyHangulVCount {
				lIndex := starter - pyHangulLBase
				vIndex := r - pyHangulVBase
				out[starterIdx] = pyHangulSBase +
					(lIndex*pyHangulVCount+vIndex)*pyHangulTCount
				continue
			}
			if starter >= pyHangulSBase &&
				starter < pyHangulSBase+pyHangulSCount &&
				(starter-pyHangulSBase)%pyHangulTCount == 0 &&
				r > pyHangulTBase && r < pyHangulTBase+pyHangulTCount {
				out[starterIdx] = starter + (r - pyHangulTBase)
				continue
			}
			if composed, ok := pyComposition[[2]rune{starter, r}]; ok {
				out[starterIdx] = composed
				continue
			}
		}
		if cc == 0 {
			starterIdx = len(out)
		}
		lastCC = cc
		out = append(out, r)
	}
	return string(out)
}

// 📌 符号化・復号（utf-8 / ascii / utf-7 / punycode 等）
func pyNormalizeEncoding(enc string) string {
	e := strings.ToLower(strings.ReplaceAll(enc, "_", "-"))
	switch e {
	case "utf8":
		return "utf-8"
	case "utf-8-sig":
		return "utf-8-sig"
	case "us-ascii":
		return "ascii"
	case "latin1", "iso-8859-1", "iso8859-1":
		return "latin-1"
	}
	return e
}

func pyEncodeStr(s, enc, errors string) []byte {
	switch pyNormalizeEncoding(enc) {
	case "utf-8":
		return []byte(s)
	case "utf-8-sig":
		return append([]byte{0xEF, 0xBB, 0xBF}, s...)
	case "ascii":
		var out []byte
		for i, r := range s {
			if r > 127 {
				switch errors {
				case "ignore":
					continue
				case "replace":
					out = append(out, '?')
					continue
				case "backslashreplace":
					out = append(out, pyBackslashEscape(r)...)
					continue
				case "xmlcharrefreplace":
					out = append(out, fmt.Sprintf("&#%d;", r)...)
					continue
				case "namereplace":
					out = append(out, fmt.Sprintf("\\N{U+%04X}", r)...)
					continue
				}
				e := pyExc("UnicodeEncodeError", "")
				e.fields["__str__"] = fmt.Sprintf(
					"'ascii' codec can't encode character '\\u%04x' in position %d: ordinal not in range(128)",
					r, len([]rune(s[:i])))
				e.fields["encoding"] = "ascii"
				e.fields["object"] = s
				e.fields["start"] = pyInt(int64(len([]rune(s[:i]))))
				e.fields["end"] = pyInt(int64(len([]rune(s[:i])) + 1))
				e.fields["reason"] = "ordinal not in range(128)"
				panic(e)
			}
			out = append(out, byte(r))
		}
		return out
	case "latin-1":
		var out []byte
		for _, r := range s {
			if r > 255 {
				if errors == "ignore" {
					continue
				}
				if errors == "replace" {
					out = append(out, '?')
					continue
				}
				panic(pyExc("UnicodeEncodeError",
					"'latin-1' codec can't encode character"))
			}
			out = append(out, byte(r))
		}
		return out
	case "utf-7":
		return pyEncodeUTF7(s)
	case "punycode":
		return []byte(pyPunycodeEncode(s))
	case "utf-16", "utf-16-le", "utf-16-be":
		var out []byte
		be := pyNormalizeEncoding(enc) == "utf-16-be"
		if pyNormalizeEncoding(enc) == "utf-16" {
			out = append(out, 0xFF, 0xFE)
		}
		for _, r := range s {
			if r > 0xFFFF {
				r -= 0x10000
				hi, lo := 0xD800+(r>>10), 0xDC00+(r&0x3FF)
				out = append(out, pyUTF16Unit(hi, be)...)
				out = append(out, pyUTF16Unit(lo, be)...)
			} else {
				out = append(out, pyUTF16Unit(r, be)...)
			}
		}
		return out
	case "utf-32", "utf-32-le", "utf-32-be":
		var out []byte
		be := pyNormalizeEncoding(enc) == "utf-32-be"
		if pyNormalizeEncoding(enc) == "utf-32" {
			out = append(out, 0xFF, 0xFE, 0, 0)
		}
		for _, r := range s {
			if be {
				out = append(out, byte(r>>24), byte(r>>16), byte(r>>8), byte(r))
			} else {
				out = append(out, byte(r), byte(r>>8), byte(r>>16), byte(r>>24))
			}
		}
		return out
	}
	panic(pyExc("LookupError", "unknown encoding: "+enc))
}
func pyUTF16Unit(u rune, be bool) []byte {
	if be {
		return []byte{byte(u >> 8), byte(u)}
	}
	return []byte{byte(u), byte(u >> 8)}
}
func pyBackslashEscape(r rune) string {
	if r <= 0xff {
		return fmt.Sprintf("\\x%02x", r)
	}
	if r <= 0xffff {
		return fmt.Sprintf("\\u%04x", r)
	}
	return fmt.Sprintf("\\U%08x", r)
}

func pyDecodeBytes(data []byte, enc, errors string) string {
	switch pyNormalizeEncoding(enc) {
	case "utf-8", "utf-8-sig":
		if pyNormalizeEncoding(enc) == "utf-8-sig" &&
			len(data) >= 3 && data[0] == 0xEF && data[1] == 0xBB &&
			data[2] == 0xBF {
			data = data[3:]
		}
		return pyDecodeUTF8(data, errors)
	case "ascii":
		var b strings.Builder
		for i, c := range data {
			if c > 127 {
				switch errors {
				case "ignore":
					continue
				case "replace":
					b.WriteRune(0xFFFD)
					continue
				case "backslashreplace":
					fmt.Fprintf(&b, "\\x%02x", c)
					continue
				}
				e := pyExc("UnicodeDecodeError", "")
				e.fields["__str__"] = fmt.Sprintf(
					"'ascii' codec can't decode byte 0x%02x in position %d: ordinal not in range(128)",
					c, i)
				e.fields["encoding"] = "ascii"
				e.fields["object"] = data
				e.fields["start"] = pyInt(int64(i))
				e.fields["end"] = pyInt(int64(i + 1))
				e.fields["reason"] = "ordinal not in range(128)"
				panic(e)
			}
			b.WriteByte(c)
		}
		return b.String()
	case "latin-1":
		runes := make([]rune, len(data))
		for i, c := range data {
			runes[i] = rune(c)
		}
		return string(runes)
	case "utf-7":
		return pyDecodeUTF7(data, errors)
	case "punycode":
		return pyPunycodeDecode(string(data))
	case "utf-16", "utf-16-le", "utf-16-be":
		be := pyNormalizeEncoding(enc) == "utf-16-be"
		if pyNormalizeEncoding(enc) == "utf-16" && len(data) >= 2 {
			if data[0] == 0xFE && data[1] == 0xFF {
				be = true
				data = data[2:]
			} else if data[0] == 0xFF && data[1] == 0xFE {
				data = data[2:]
			}
		}
		var runes []rune
		for i := 0; i+1 < len(data); i += 2 {
			var u int
			if be {
				u = int(data[i])<<8 | int(data[i+1])
			} else {
				u = int(data[i]) | int(data[i+1])<<8
			}
			if u >= 0xD800 && u <= 0xDBFF && i+3 < len(data) {
				var u2 int
				if be {
					u2 = int(data[i+2])<<8 | int(data[i+3])
				} else {
					u2 = int(data[i+2]) | int(data[i+3])<<8
				}
				if u2 >= 0xDC00 && u2 <= 0xDFFF {
					runes = append(runes,
						rune(0x10000+((u-0xD800)<<10)+(u2-0xDC00)))
					i += 2
					continue
				}
			}
			runes = append(runes, rune(u))
		}
		return string(runes)
	case "utf-32", "utf-32-le", "utf-32-be":
		be := pyNormalizeEncoding(enc) == "utf-32-be"
		if pyNormalizeEncoding(enc) == "utf-32" && len(data) >= 4 {
			if data[0] == 0x00 && data[1] == 0x00 && data[2] == 0xFE &&
				data[3] == 0xFF {
				be = true
			}
			data = data[4:]
		}
		var runes []rune
		for i := 0; i+3 < len(data); i += 4 {
			var u rune
			if be {
				u = rune(data[i])<<24 | rune(data[i+1])<<16 |
					rune(data[i+2])<<8 | rune(data[i+3])
			} else {
				u = rune(data[i]) | rune(data[i+1])<<8 |
					rune(data[i+2])<<16 | rune(data[i+3])<<24
			}
			runes = append(runes, u)
		}
		return string(runes)
	}
	panic(pyExc("LookupError", "unknown encoding: "+enc))
}

// 💡 UTF-8復号（不正なバイト列の位置・理由をPythonに合わせる）
func pyDecodeUTF8(data []byte, errors string) string {
	var b strings.Builder
	i := 0
	for i < len(data) {
		r, size := utf8.DecodeRune(data[i:])
		if r == utf8.RuneError && size <= 1 {
			// 💡 不正な開始バイトか、途中で切れているかを判定する
			reason := "invalid start byte"
			end := i + 1
			c := data[i]
			if c >= 0xC2 && c <= 0xF4 {
				need := 2
				if c >= 0xE0 {
					need = 3
				}
				if c >= 0xF0 {
					need = 4
				}
				valid := 1
				for valid < need && i+valid < len(data) &&
					data[i+valid]&0xC0 == 0x80 {
					valid++
				}
				if valid < need {
					reason = "unexpected end of data"
					end = i + valid
					if i+valid < len(data) {
						reason = "invalid continuation byte"
						end = i + valid
					}
				} else {
					reason = "invalid continuation byte"
					end = i + 1
				}
			}
			switch errors {
			case "ignore":
				i = end
				continue
			case "replace":
				b.WriteRune(0xFFFD)
				i = end
				continue
			case "backslashreplace":
				for j := i; j < end; j++ {
					fmt.Fprintf(&b, "\\x%02x", data[j])
				}
				i = end
				continue
			case "surrogateescape":
				for j := i; j < end; j++ {
					b.WriteRune(rune(0xDC00 + int(data[j])))
				}
				i = end
				continue
			}
			e := pyExc("UnicodeDecodeError", "")
			e.fields["__str__"] = fmt.Sprintf(
				"'utf-8' codec can't decode byte 0x%02x in position %d: %s",
				data[i], i, reason)
			e.fields["encoding"] = "utf-8"
			e.fields["object"] = data
			e.fields["start"] = pyInt(int64(i))
			e.fields["end"] = pyInt(int64(end))
			e.fields["reason"] = reason
			panic(e)
		}
		b.WriteRune(r)
		i += size
	}
	return b.String()
}

// 💡 UTF-7（RFC 2152、Pythonのutf-7コーデック相当）
func pyUTF7Direct(r rune) bool {
	// 💡 直接書ける文字（集合D＋空白類の一部）
	if r >= 'A' && r <= 'Z' || r >= 'a' && r <= 'z' ||
		r >= '0' && r <= '9' {
		return true
	}
	switch r {
	case '\'', '(', ')', ',', '-', '.', '/', ':', '?', ' ', '\t',
		'\r', '\n':
		return true
	}
	return false
}
func pyEncodeUTF7(s string) []byte {
	var out []byte
	runes := []rune(s)
	i := 0
	for i < len(runes) {
		r := runes[i]
		if r == '+' {
			out = append(out, '+', '-')
			i++
			continue
		}
		if pyUTF7Direct(r) {
			out = append(out, byte(r))
			i++
			continue
		}
		// 💡 間接文字の並びをUTF-16BE＋Base64で書く
		var units []byte
		for i < len(runes) && !pyUTF7Direct(runes[i]) {
			u := runes[i]
			if u > 0xFFFF {
				u -= 0x10000
				hi, lo := 0xD800+(u>>10), 0xDC00+(u&0x3FF)
				units = append(units, byte(hi>>8), byte(hi),
					byte(lo>>8), byte(lo))
			} else {
				units = append(units, byte(u>>8), byte(u))
			}
			i++
		}
		encoded := base64.StdEncoding.EncodeToString(units)
		encoded = strings.TrimRight(encoded, "=")
		out = append(out, '+')
		out = append(out, encoded...)
		// 💡 終端の-を付ける（直後が空白等の直接文字なら付けない）
		if i >= len(runes) {
			out = append(out, '-')
		} else {
			next := runes[i]
			if next == '-' || next >= 'A' && next <= 'Z' ||
				next >= 'a' && next <= 'z' ||
				next >= '0' && next <= '9' || next == '/' {
				out = append(out, '-')
			}
		}
	}
	return out
}
func pyDecodeUTF7(data []byte, errors string) string {
	var b strings.Builder
	i := 0
	for i < len(data) {
		c := data[i]
		if c != '+' {
			b.WriteByte(c)
			i++
			continue
		}
		if i+1 < len(data) && data[i+1] == '-' {
			b.WriteByte('+')
			i += 2
			continue
		}
		j := i + 1
		for j < len(data) && (data[j] >= 'A' && data[j] <= 'Z' ||
			data[j] >= 'a' && data[j] <= 'z' ||
			data[j] >= '0' && data[j] <= '9' ||
			data[j] == '+' || data[j] == '/') {
			j++
		}
		encoded := string(data[i+1 : j])
		if encoded == "" {
			panic(pyExc("UnicodeDecodeError",
				"'utf-7' codec can't decode bytes: unterminated shift sequence"))
		}
		padded := encoded
		for len(padded)%4 != 0 {
			padded += "="
		}
		units, err := base64.StdEncoding.DecodeString(padded)
		if err != nil {
			panic(pyExc("UnicodeDecodeError",
				"'utf-7' codec can't decode bytes: invalid base64"))
		}
		for k := 0; k+1 < len(units); k += 2 {
			u := int(units[k])<<8 | int(units[k+1])
			if u >= 0xD800 && u <= 0xDBFF && k+3 < len(units) {
				u2 := int(units[k+2])<<8 | int(units[k+3])
				if u2 >= 0xDC00 && u2 <= 0xDFFF {
					b.WriteRune(rune(0x10000 +
						((u - 0xD800) << 10) + (u2 - 0xDC00)))
					k += 2
					continue
				}
			}
			b.WriteRune(rune(u))
		}
		i = j
		if i < len(data) && data[i] == '-' {
			i++
		}
	}
	return b.String()
}

// 💡 Punycode（RFC 3492）
const (
	pyPunyBase  = 36
	pyPunyTMin  = 1
	pyPunyTMax  = 26
	pyPunySkew  = 38
	pyPunyDamp  = 700
	pyPunyInitB = 72
	pyPunyInitN = 128
	pyPunyDelim = '-'
)

func pyPunyAdapt(delta, numPoints int, first bool) int {
	if first {
		delta /= pyPunyDamp
	} else {
		delta /= 2
	}
	delta += delta / numPoints
	k := 0
	for delta > ((pyPunyBase-pyPunyTMin)*pyPunyTMax)/2 {
		delta /= pyPunyBase - pyPunyTMin
		k += pyPunyBase
	}
	return k + (pyPunyBase-pyPunyTMin+1)*delta/(delta+pyPunySkew)
}
func pyPunyDigit(d int) byte {
	if d < 26 {
		return byte('a' + d)
	}
	return byte('0' + d - 26)
}
func pyPunyValue(c byte) int {
	switch {
	case c >= 'a' && c <= 'z':
		return int(c - 'a')
	case c >= 'A' && c <= 'Z':
		return int(c - 'A')
	case c >= '0' && c <= '9':
		return int(c-'0') + 26
	}
	return -1
}
func pyPunycodeEncode(s string) string {
	runes := []rune(s)
	var out []byte
	for _, r := range runes {
		if r < 128 {
			out = append(out, byte(r))
		}
	}
	basic := len(out)
	if basic > 0 && basic < len(runes) {
		out = append(out, pyPunyDelim)
	}
	n, delta, bias := pyPunyInitN, 0, pyPunyInitB
	handled := basic
	for handled < len(runes) {
		m := int(^uint(0) >> 1)
		for _, r := range runes {
			if int(r) >= n && int(r) < m {
				m = int(r)
			}
		}
		delta += (m - n) * (handled + 1)
		n = m
		for _, r := range runes {
			if int(r) < n {
				delta++
			} else if int(r) == n {
				q := delta
				for k := pyPunyBase; ; k += pyPunyBase {
					var t int
					switch {
					case k <= bias:
						t = pyPunyTMin
					case k >= bias+pyPunyTMax:
						t = pyPunyTMax
					default:
						t = k - bias
					}
					if q < t {
						break
					}
					out = append(out, pyPunyDigit(t+(q-t)%(pyPunyBase-t)))
					q = (q - t) / (pyPunyBase - t)
				}
				out = append(out, pyPunyDigit(q))
				bias = pyPunyAdapt(delta, handled+1, handled == basic)
				delta = 0
				handled++
			}
		}
		delta++
		n++
	}
	return string(out)
}
func pyPunycodeDecode(s string) string {
	var out []rune
	pos := 0
	if idx := strings.LastIndex(s, "-"); idx >= 0 {
		for _, c := range s[:idx] {
			if c > 127 {
				panic(pyExc("UnicodeDecodeError",
					"'punycode' codec can't decode: non-ASCII in basic part"))
			}
			out = append(out, c)
		}
		pos = idx + 1
	}
	n, i, bias := pyPunyInitN, 0, pyPunyInitB
	for pos < len(s) {
		oldi, w := i, 1
		for k := pyPunyBase; ; k += pyPunyBase {
			if pos >= len(s) {
				panic(pyExc("UnicodeDecodeError",
					"'punycode' codec can't decode: incomplete sequence"))
			}
			digit := pyPunyValue(s[pos])
			pos++
			if digit < 0 {
				panic(pyExc("UnicodeDecodeError",
					"'punycode' codec can't decode: invalid character"))
			}
			i += digit * w
			var t int
			switch {
			case k <= bias:
				t = pyPunyTMin
			case k >= bias+pyPunyTMax:
				t = pyPunyTMax
			default:
				t = k - bias
			}
			if digit < t {
				break
			}
			w *= pyPunyBase - t
		}
		bias = pyPunyAdapt(i-oldi, len(out)+1, oldi == 0)
		n += i / (len(out) + 1)
		i %= len(out) + 1
		out = append(out, 0)
		copy(out[i+1:], out[i:])
		out[i] = rune(n)
		i++
	}
	return string(out)
}
