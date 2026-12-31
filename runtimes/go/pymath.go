// 📌 高精度の数学関数（Cのlibmと末尾まで合わせる）
// Goのmath.Log等は1ulpずれる場合があるため、256ビット精度で
// 計算してからfloat64へ丸める（正しく丸めた値になる）。
package main

import (
	"math"
	"math/big"
)

const pyMathPrec = 256

func pyBigFloat(x float64) *big.Float {
	return new(big.Float).SetPrec(pyMathPrec).SetFloat64(x)
}
func pyBigConst(s string) *big.Float {
	f, _, err := big.ParseFloat(s, 10, pyMathPrec, big.ToNearestEven)
	if err != nil {
		panic(err)
	}
	return f
}

var pyLn2 = pyBigConst(
	"0.693147180559945309417232121458176568075500134360255254120680" +
		"009493393621969694715605863326996418687542001481020570685733685520235" +
		"758130557032670751635075961930727570828371435190307038623980673")
var pyLn10 = pyBigConst(
	"2.302585092994045684017991454684364207601101488628772976033327" +
		"900967572609677352480235997205089598298341967784042286248633409525465082" +
		"806756666287369098781689482907208325554680843799894826")

func pyBigOne() *big.Float {
	return new(big.Float).SetPrec(pyMathPrec).SetInt64(1)
}

// 💡 log(m)（mは1の近く）: 2*atanh((m-1)/(m+1))
func pyBigLogNearOne(m *big.Float) *big.Float {
	one := pyBigOne()
	num := new(big.Float).SetPrec(pyMathPrec).Sub(m, one)
	den := new(big.Float).SetPrec(pyMathPrec).Add(m, one)
	z := new(big.Float).SetPrec(pyMathPrec).Quo(num, den)
	z2 := new(big.Float).SetPrec(pyMathPrec).Mul(z, z)
	term := new(big.Float).SetPrec(pyMathPrec).Set(z)
	sum := new(big.Float).SetPrec(pyMathPrec).Set(z)
	for n := int64(3); n < 1000; n += 2 {
		term.Mul(term, z2)
		add := new(big.Float).SetPrec(pyMathPrec).Quo(term,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(n))
		sum.Add(sum, add)
		if add.Sign() == 0 {
			break
		}
		// 💡 十分小さくなったら終わる
		exp := add.MantExp(nil)
		if exp < -pyMathPrec-10 {
			break
		}
	}
	return sum.Mul(sum, new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
}

// 💡 自然対数（高精度）
func pyBigLog(x float64) *big.Float {
	// 💡 x = m * 2^k、mは[√(1/2), √2)へ
	mant, exp := math.Frexp(x)
	// 💡 mantは[0.5,1)。√2倍して中心へ寄せる場合がある
	m := pyBigFloat(mant * 2)
	k := exp - 1
	if mant < 0.7071067811865476 {
		// 💡 m = mant*2 は[1,1.414)でよい
	} else {
		// 💡 m = mant は[0.707,1)
		m = pyBigFloat(mant)
		k = exp
	}
	result := pyBigLogNearOne(m)
	if k != 0 {
		term := new(big.Float).SetPrec(pyMathPrec).Mul(pyLn2,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(int64(k)))
		result.Add(result, term)
	}
	return result
}

func pyLog(x float64) float64 {
	if x == 0 {
		panic(pyExc("ValueError", "math domain error"))
	}
	if x < 0 || math.IsNaN(x) {
		if math.IsNaN(x) {
			return x
		}
		panic(pyExc("ValueError", "math domain error"))
	}
	if math.IsInf(x, 1) {
		return x
	}
	f, _ := pyBigLog(x).Float64()
	return f
}
func pyLog2(x float64) float64 {
	if x <= 0 || math.IsNaN(x) || math.IsInf(x, 1) {
		return pyLog(x) / math.Ln2
	}
	// 💡 2の累乗は正確に返す
	mant, exp := math.Frexp(x)
	if mant == 0.5 {
		return float64(exp - 1)
	}
	q := new(big.Float).SetPrec(pyMathPrec).Quo(pyBigLog(x), pyLn2)
	f, _ := q.Float64()
	return f
}
func pyLog10(x float64) float64 {
	if x <= 0 || math.IsNaN(x) || math.IsInf(x, 1) {
		return pyLog(x) / math.Ln10
	}
	q := new(big.Float).SetPrec(pyMathPrec).Quo(pyBigLog(x), pyLn10)
	f, _ := q.Float64()
	return f
}
func pyLog1p(x float64) float64 {
	if x <= -1 || math.IsNaN(x) || math.IsInf(x, 1) {
		if x == -1 {
			panic(pyExc("ValueError", "math domain error"))
		}
		if x < -1 {
			panic(pyExc("ValueError", "math domain error"))
		}
		return x
	}
	if math.Abs(x) < 0.5 {
		// 💡 log1p(x) = 2*atanh(x/(2+x))
		bx := pyBigFloat(x)
		den := new(big.Float).SetPrec(pyMathPrec).Add(bx,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
		z := new(big.Float).SetPrec(pyMathPrec).Quo(bx, den)
		// 💡 atanh(z)級数
		z2 := new(big.Float).SetPrec(pyMathPrec).Mul(z, z)
		term := new(big.Float).SetPrec(pyMathPrec).Set(z)
		sum := new(big.Float).SetPrec(pyMathPrec).Set(z)
		for n := int64(3); n < 1000; n += 2 {
			term.Mul(term, z2)
			add := new(big.Float).SetPrec(pyMathPrec).Quo(term,
				new(big.Float).SetPrec(pyMathPrec).SetInt64(n))
			sum.Add(sum, add)
			if add.MantExp(nil) < -pyMathPrec-10 {
				break
			}
		}
		sum.Mul(sum, new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
		f, _ := sum.Float64()
		return f
	}
	return pyLog(1 + x)
}

// 💡 exp（高精度）: x = k*ln2 + r、Taylor級数
func pyBigExp(x *big.Float) *big.Float {
	// 💡 k = round(x/ln2)
	q := new(big.Float).SetPrec(pyMathPrec).Quo(x, pyLn2)
	qf, _ := q.Float64()
	k := int64(math.Round(qf))
	r := new(big.Float).SetPrec(pyMathPrec).Set(x)
	if k != 0 {
		term := new(big.Float).SetPrec(pyMathPrec).Mul(pyLn2,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(k))
		r.Sub(r, term)
	}
	sum := pyBigOne()
	term := pyBigOne()
	for n := int64(1); n < 200; n++ {
		term.Mul(term, r)
		term.Quo(term, new(big.Float).SetPrec(pyMathPrec).SetInt64(n))
		sum.Add(sum, term)
		if term.MantExp(nil) < -pyMathPrec-10 {
			break
		}
	}
	if k != 0 {
		// 💡 2^k倍
		scale := new(big.Float).SetPrec(pyMathPrec).SetInt64(1)
		scale.SetMantExp(scale, int(k))
		sum.Mul(sum, scale)
	}
	return sum
}

func pyExp(x float64) float64 {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		if math.IsInf(x, -1) {
			return 0
		}
		return x
	}
	f, _ := pyBigExp(pyBigFloat(x)).Float64()
	if math.IsInf(f, 1) {
		panic(pyExc("OverflowError", "math range error"))
	}
	return f
}
func pyExpm1(x float64) float64 {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		if math.IsInf(x, -1) {
			return -1
		}
		return x
	}
	result := pyBigExp(pyBigFloat(x))
	result.Sub(result, pyBigOne())
	f, _ := result.Float64()
	if math.IsInf(f, 1) {
		panic(pyExc("OverflowError", "math range error"))
	}
	return f
}

// 💡 pow（高精度）
func pyPowFloat(x, y float64) float64 {
	// 💡 特殊ケースはGoのmath.Powに合わせる
	if y == 0 {
		return 1
	}
	if x == 1 {
		return 1
	}
	if math.IsNaN(x) || math.IsNaN(y) {
		return math.NaN()
	}
	if x == 0 {
		if y < 0 {
			panic(pyExc("ValueError", "math domain error"))
		}
		// 💡 符号付きゼロ
		if math.Signbit(x) && y == math.Trunc(y) &&
			int64(y)%2 != 0 {
			return math.Copysign(0, -1)
		}
		return 0
	}
	if x < 0 {
		if y != math.Trunc(y) {
			panic(pyExc("ValueError", "math domain error"))
		}
		// 💡 整数指数
		result := pyPowFloat(-x, y)
		if int64(y)%2 != 0 {
			return -result
		}
		return result
	}
	if math.IsInf(x, 1) {
		if y > 0 {
			return x
		}
		return 0
	}
	if math.IsInf(y, 0) {
		if x > 1 {
			if y > 0 {
				return math.Inf(1)
			}
			return 0
		}
		if y > 0 {
			return 0
		}
		return math.Inf(1)
	}
	// 💡 exp(y*log(x))を高精度で
	product := new(big.Float).SetPrec(pyMathPrec).Mul(
		pyBigFloat(y), pyBigLog(x))
	f, _ := pyBigExp(product).Float64()
	if math.IsInf(f, 1) {
		panic(pyExc("OverflowError", "math range error"))
	}
	return f
}

// 💡 CPythonのfloat床除算・剰余
func pyFloatMod(x, y float64) float64 {
	mod := math.Mod(x, y)
	if mod != 0 {
		if (y < 0) != (mod < 0) {
			mod += y
		}
	} else {
		mod = math.Copysign(0, y)
	}
	return mod
}
func pyFloatFloorDiv(x, y float64) float64 {
	mod := math.Mod(x, y)
	div := (x - mod) / y
	if mod != 0 && (y < 0) != (mod < 0) {
		div -= 1
	}
	floor := math.Floor(div)
	if div-floor > 0.5 {
		floor += 1
	}
	return math.Copysign(floor, x/y)
}
