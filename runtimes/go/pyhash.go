// 📌 ハッシュ（hashlib / hmac相当、BLAKE2含む）
package main

import (
	"crypto/hmac"
	"crypto/md5"
	"crypto/sha1"
	"crypto/sha256"
	"crypto/sha3"
	"crypto/sha512"
	"encoding/binary"
	"fmt"
	"hash"
	"math/bits"
	"strings"
)

type pyHashObj struct {
	name string
	data []byte
}

func pyHashDigest(name string, data []byte, length int) []byte {
	switch strings.ToLower(strings.ReplaceAll(name, "-", "_")) {
	case "md5":
		sum := md5.Sum(data)
		return sum[:]
	case "sha1":
		sum := sha1.Sum(data)
		return sum[:]
	case "sha224":
		sum := sha256.Sum224(data)
		return sum[:]
	case "sha256":
		sum := sha256.Sum256(data)
		return sum[:]
	case "sha384":
		sum := sha512.Sum384(data)
		return sum[:]
	case "sha512":
		sum := sha512.Sum512(data)
		return sum[:]
	case "sha512_224":
		sum := sha512.Sum512_224(data)
		return sum[:]
	case "sha512_256":
		sum := sha512.Sum512_256(data)
		return sum[:]
	case "sha3_224":
		h := sha3.New224()
		h.Write(data)
		return h.Sum(nil)
	case "sha3_256":
		h := sha3.New256()
		h.Write(data)
		return h.Sum(nil)
	case "sha3_384":
		h := sha3.New384()
		h.Write(data)
		return h.Sum(nil)
	case "sha3_512":
		h := sha3.New512()
		h.Write(data)
		return h.Sum(nil)
	case "shake_128":
		h := sha3.NewSHAKE128()
		h.Write(data)
		out := make([]byte, length)
		h.Read(out)
		return out
	case "shake_256":
		h := sha3.NewSHAKE256()
		h.Write(data)
		out := make([]byte, length)
		h.Read(out)
		return out
	case "blake2b":
		size := 64
		if length > 0 {
			size = length
		}
		return pyBlake2(data, size, true)
	case "blake2s":
		size := 32
		if length > 0 {
			size = length
		}
		return pyBlake2(data, size, false)
	}
	panic(pyExc("ValueError", "unsupported hash type "+name))
}
func pyHashDigestSize(name string) int {
	switch name {
	case "md5":
		return 16
	case "sha1":
		return 20
	case "sha224", "sha3_224", "sha512_224":
		return 28
	case "sha256", "sha3_256", "sha512_256", "blake2s":
		return 32
	case "sha384", "sha3_384":
		return 48
	case "sha512", "sha3_512", "blake2b":
		return 64
	}
	return 0
}
func pyHashBlockSize(name string) int {
	switch name {
	case "md5", "sha1", "sha224", "sha256", "sha3_224", "sha3_256",
		"blake2s":
		return 64
	case "sha384", "sha512", "sha3_384", "sha3_512", "blake2b",
		"sha512_224", "sha512_256":
		return 128
	}
	return 64
}
func (h *pyHashObj) digest(length int) []byte {
	return pyHashDigest(h.name, h.data, length)
}

// 💡 HMAC
func pyHMACDigest(key []byte, msg []byte, name string) []byte {
	var hashFn func() hash.Hash
	switch name {
	case "md5":
		hashFn = md5.New
	case "sha1":
		hashFn = sha1.New
	case "sha224":
		hashFn = sha256.New224
	case "sha256":
		hashFn = sha256.New
	case "sha384":
		hashFn = sha512.New384
	case "sha512":
		hashFn = sha512.New
	default:
		// 💡 その他は手作業でHMACを構成する
		blockSize := pyHashBlockSize(name)
		if len(key) > blockSize {
			key = pyHashDigest(name, key, 0)
		}
		padded := make([]byte, blockSize)
		copy(padded, key)
		ipad := make([]byte, blockSize)
		opad := make([]byte, blockSize)
		for i := range padded {
			ipad[i] = padded[i] ^ 0x36
			opad[i] = padded[i] ^ 0x5c
		}
		inner := pyHashDigest(name, append(ipad, msg...), 0)
		return pyHashDigest(name, append(opad, inner...), 0)
	}
	mac := hmac.New(hashFn, key)
	mac.Write(msg)
	return mac.Sum(nil)
}

// 📌 BLAKE2（RFC 7693）
var pyBlake2IV = [8]uint64{
	0x6a09e667f3bcc908, 0xbb67ae8584caa73b,
	0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
	0x510e527fade682d1, 0x9b05688c2b3e6c1f,
	0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
}
var pyBlake2Sigma = [12][16]uint8{
	{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15},
	{14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3},
	{11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4},
	{7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8},
	{9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13},
	{2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9},
	{12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11},
	{13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10},
	{6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5},
	{10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0},
	{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15},
	{14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3},
}

func pyBlake2(data []byte, outLen int, isB bool) []byte {
	if isB {
		return pyBlake2b(data, outLen)
	}
	return pyBlake2s(data, outLen)
}
func pyBlake2b(data []byte, outLen int) []byte {
	h := pyBlake2IV
	h[0] ^= 0x01010000 ^ uint64(outLen)
	compress := func(block []byte, count uint64, last bool) {
		var m [16]uint64
		for i := 0; i < 16; i++ {
			m[i] = binary.LittleEndian.Uint64(block[i*8:])
		}
		var v [16]uint64
		copy(v[:8], h[:])
		copy(v[8:], pyBlake2IV[:])
		v[12] ^= count
		if last {
			v[14] = ^v[14]
		}
		g := func(a, b, c, d int, x, y uint64) {
			v[a] = v[a] + v[b] + x
			v[d] = bits.RotateLeft64(v[d]^v[a], -32)
			v[c] = v[c] + v[d]
			v[b] = bits.RotateLeft64(v[b]^v[c], -24)
			v[a] = v[a] + v[b] + y
			v[d] = bits.RotateLeft64(v[d]^v[a], -16)
			v[c] = v[c] + v[d]
			v[b] = bits.RotateLeft64(v[b]^v[c], -63)
		}
		for round := 0; round < 12; round++ {
			s := pyBlake2Sigma[round]
			g(0, 4, 8, 12, m[s[0]], m[s[1]])
			g(1, 5, 9, 13, m[s[2]], m[s[3]])
			g(2, 6, 10, 14, m[s[4]], m[s[5]])
			g(3, 7, 11, 15, m[s[6]], m[s[7]])
			g(0, 5, 10, 15, m[s[8]], m[s[9]])
			g(1, 6, 11, 12, m[s[10]], m[s[11]])
			g(2, 7, 8, 13, m[s[12]], m[s[13]])
			g(3, 4, 9, 14, m[s[14]], m[s[15]])
		}
		for i := 0; i < 8; i++ {
			h[i] ^= v[i] ^ v[i+8]
		}
	}
	offset := 0
	for len(data)-offset > 128 {
		compress(data[offset:offset+128], uint64(offset+128), false)
		offset += 128
	}
	remaining := data[offset:]
	block := make([]byte, 128)
	copy(block, remaining)
	compress(block, uint64(len(data)), true)
	out := make([]byte, 64)
	for i := 0; i < 8; i++ {
		binary.LittleEndian.PutUint64(out[i*8:], h[i])
	}
	return out[:outLen]
}
func pyBlake2s(data []byte, outLen int) []byte {
	var iv [8]uint32
	for i, v := range pyBlake2IV {
		iv[i] = uint32(v >> 32)
	}
	// 💡 BLAKE2sのIVはSHA-256の初期値
	iv = [8]uint32{0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
		0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19}
	h := iv
	h[0] ^= 0x01010000 ^ uint32(outLen)
	compress := func(block []byte, count uint64, last bool) {
		var m [16]uint32
		for i := 0; i < 16; i++ {
			m[i] = binary.LittleEndian.Uint32(block[i*4:])
		}
		var v [16]uint32
		copy(v[:8], h[:])
		copy(v[8:], iv[:])
		v[12] ^= uint32(count)
		v[13] ^= uint32(count >> 32)
		if last {
			v[14] = ^v[14]
		}
		g := func(a, b, c, d int, x, y uint32) {
			v[a] = v[a] + v[b] + x
			v[d] = bits.RotateLeft32(v[d]^v[a], -16)
			v[c] = v[c] + v[d]
			v[b] = bits.RotateLeft32(v[b]^v[c], -12)
			v[a] = v[a] + v[b] + y
			v[d] = bits.RotateLeft32(v[d]^v[a], -8)
			v[c] = v[c] + v[d]
			v[b] = bits.RotateLeft32(v[b]^v[c], -7)
		}
		for round := 0; round < 10; round++ {
			s := pyBlake2Sigma[round]
			g(0, 4, 8, 12, m[s[0]], m[s[1]])
			g(1, 5, 9, 13, m[s[2]], m[s[3]])
			g(2, 6, 10, 14, m[s[4]], m[s[5]])
			g(3, 7, 11, 15, m[s[6]], m[s[7]])
			g(0, 5, 10, 15, m[s[8]], m[s[9]])
			g(1, 6, 11, 12, m[s[10]], m[s[11]])
			g(2, 7, 8, 13, m[s[12]], m[s[13]])
			g(3, 4, 9, 14, m[s[14]], m[s[15]])
		}
		for i := 0; i < 8; i++ {
			h[i] ^= v[i] ^ v[i+8]
		}
	}
	offset := 0
	for len(data)-offset > 64 {
		compress(data[offset:offset+64], uint64(offset+64), false)
		offset += 64
	}
	remaining := data[offset:]
	block := make([]byte, 64)
	copy(block, remaining)
	compress(block, uint64(len(data)), true)
	out := make([]byte, 32)
	for i := 0; i < 8; i++ {
		binary.LittleEndian.PutUint32(out[i*4:], h[i])
	}
	return out[:outLen]
}

var _ = fmt.Sprintf
