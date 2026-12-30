// 📌 高精度の三角関数・逆三角関数・ガンマ関数等
package main

import (
	"math"
	"math/big"
)

var pyPi = pyBigConst(
	"3.141592653589793238462643383279502884197169399375105820974944" +
		"592307816406286208998628034825342117067982148086513282306647093844609550" +
		"58223172535940812848111745028410270193852110555964462294895493038196")

func pyBigPi() *big.Float {
	return new(big.Float).SetPrec(pyMathPrec).Set(pyPi)
}

// 💡 角度を[-π, π]へ寄せる
func pyBigReduceAngle(x float64) *big.Float {
	bx := pyBigFloat(x)
	twoPi := new(big.Float).SetPrec(pyMathPrec).Mul(pyPi,
		new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
	q := new(big.Float).SetPrec(pyMathPrec).Quo(bx, twoPi)
	qf, _ := q.Float64()
	k := math.Round(qf)
	if k != 0 {
		term := new(big.Float).SetPrec(pyMathPrec).Mul(twoPi,
			new(big.Float).SetPrec(pyMathPrec).SetFloat64(k))
		bx.Sub(bx, term)
	}
	return bx
}

func pyBigSinTaylor(x *big.Float) *big.Float {
	// 💡 xは[-π,π]。Taylor級数
	x2 := new(big.Float).SetPrec(pyMathPrec).Mul(x, x)
	term := new(big.Float).SetPrec(pyMathPrec).Set(x)
	sum := new(big.Float).SetPrec(pyMathPrec).Set(x)
	for n := int64(1); n < 100; n++ {
		// 💡 term *= -x²/((2n)(2n+1))
		term.Mul(term, x2)
		den := new(big.Float).SetPrec(pyMathPrec).SetInt64(
			(2 * n) * (2*n + 1))
		term.Quo(term, den)
		term.Neg(term)
		sum.Add(sum, term)
		if term.MantExp(nil) < -pyMathPrec-10 {
			break
		}
	}
	return sum
}
func pyBigCosTaylor(x *big.Float) *big.Float {
	x2 := new(big.Float).SetPrec(pyMathPrec).Mul(x, x)
	term := pyBigOne()
	sum := pyBigOne()
	for n := int64(1); n < 100; n++ {
		term.Mul(term, x2)
		den := new(big.Float).SetPrec(pyMathPrec).SetInt64(
			(2*n - 1) * (2 * n))
		term.Quo(term, den)
		term.Neg(term)
		sum.Add(sum, term)
		if term.MantExp(nil) < -pyMathPrec-10 {
			break
		}
	}
	return sum
}

func pySin(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 0) {
		panic(pyExc("ValueError", "math domain error"))
	}
	f, _ := pyBigSinTaylor(pyBigReduceAngle(x)).Float64()
	return f
}
func pyCos(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 0) {
		panic(pyExc("ValueError", "math domain error"))
	}
	f, _ := pyBigCosTaylor(pyBigReduceAngle(x)).Float64()
	return f
}
func pyTan(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 0) {
		panic(pyExc("ValueError", "math domain error"))
	}
	reduced := pyBigReduceAngle(x)
	q := new(big.Float).SetPrec(pyMathPrec).Quo(
		pyBigSinTaylor(reduced), pyBigCosTaylor(reduced))
	f, _ := q.Float64()
	return f
}

// 💡 atan（高精度）: 半角公式で小さくしてTaylor級数
func pyBigAtan(x *big.Float) *big.Float {
	if x.Sign() == 0 {
		return new(big.Float).SetPrec(pyMathPrec)
	}
	neg := x.Sign() < 0
	ax := new(big.Float).SetPrec(pyMathPrec).Abs(x)
	// 💡 1より大きければ π/2 - atan(1/x)
	inverted := false
	if ax.Cmp(pyBigOne()) > 0 {
		ax = new(big.Float).SetPrec(pyMathPrec).Quo(pyBigOne(), ax)
		inverted = true
	}
	// 💡 atan(x) = 2*atan(x/(1+sqrt(1+x²))) を繰り返す
	scale := 1
	for ax.MantExp(nil) > -8 {
		x2 := new(big.Float).SetPrec(pyMathPrec).Mul(ax, ax)
		x2.Add(x2, pyBigOne())
		root := new(big.Float).SetPrec(pyMathPrec).Sqrt(x2)
		root.Add(root, pyBigOne())
		ax = new(big.Float).SetPrec(pyMathPrec).Quo(ax, root)
		scale *= 2
	}
	// 💡 Taylor級数
	x2 := new(big.Float).SetPrec(pyMathPrec).Mul(ax, ax)
	term := new(big.Float).SetPrec(pyMathPrec).Set(ax)
	sum := new(big.Float).SetPrec(pyMathPrec).Set(ax)
	for n := int64(1); n < 200; n++ {
		term.Mul(term, x2)
		add := new(big.Float).SetPrec(pyMathPrec).Quo(term,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(2*n+1))
		if n%2 == 1 {
			sum.Sub(sum, add)
		} else {
			sum.Add(sum, add)
		}
		if add.MantExp(nil) < -pyMathPrec-10 {
			break
		}
	}
	sum.Mul(sum, new(big.Float).SetPrec(pyMathPrec).SetInt64(
		int64(scale)))
	if inverted {
		halfPi := new(big.Float).SetPrec(pyMathPrec).Quo(pyPi,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
		sum = halfPi.Sub(halfPi, sum)
	}
	if neg {
		sum.Neg(sum)
	}
	return sum
}

func pyAtan(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 0) {
		return math.Copysign(math.Pi/2, x)
	}
	f, _ := pyBigAtan(pyBigFloat(x)).Float64()
	return f
}
func pyAtan2(y, x float64) float64 {
	if math.IsNaN(y) || math.IsNaN(x) {
		return math.NaN()
	}
	if x > 0 {
		return pyAtan(y / x)
	}
	if x < 0 {
		if y >= 0 {
			// 💡 π + atan(y/x)
			result := pyBigPi()
			result.Add(result, pyBigAtan(pyBigFloat(y/x)))
			f, _ := result.Float64()
			return f
		}
		result := pyBigAtan(pyBigFloat(y / x))
		result.Sub(result, pyBigPi())
		f, _ := result.Float64()
		return f
	}
	// 💡 x == 0
	if y > 0 {
		return math.Pi / 2
	}
	if y < 0 {
		return -math.Pi / 2
	}
	// 💡 符号付きゼロの扱い
	if math.Signbit(x) {
		if math.Signbit(y) {
			return -math.Pi
		}
		return math.Pi
	}
	return math.Copysign(0, y)
}
func pyAsin(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if x < -1 || x > 1 {
		panic(pyExc("ValueError", "math domain error"))
	}
	if x == 1 {
		return math.Pi / 2
	}
	if x == -1 {
		return -math.Pi / 2
	}
	// 💡 atan(x/sqrt(1-x²))
	bx := pyBigFloat(x)
	x2 := new(big.Float).SetPrec(pyMathPrec).Mul(bx, bx)
	rest := new(big.Float).SetPrec(pyMathPrec).Sub(pyBigOne(), x2)
	root := new(big.Float).SetPrec(pyMathPrec).Sqrt(rest)
	q := new(big.Float).SetPrec(pyMathPrec).Quo(bx, root)
	f, _ := pyBigAtan(q).Float64()
	return f
}
func pyAcos(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if x < -1 || x > 1 {
		panic(pyExc("ValueError", "math domain error"))
	}
	// 💡 π/2 - asin(x)
	halfPi := new(big.Float).SetPrec(pyMathPrec).Quo(pyPi,
		new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
	bx := pyBigFloat(x)
	x2 := new(big.Float).SetPrec(pyMathPrec).Mul(bx, bx)
	rest := new(big.Float).SetPrec(pyMathPrec).Sub(pyBigOne(), x2)
	root := new(big.Float).SetPrec(pyMathPrec).Sqrt(rest)
	var asin *big.Float
	if root.Sign() == 0 {
		if x > 0 {
			asin = halfPi
		} else {
			asin = new(big.Float).SetPrec(pyMathPrec).Neg(halfPi)
		}
	} else {
		q := new(big.Float).SetPrec(pyMathPrec).Quo(bx, root)
		asin = pyBigAtan(q)
	}
	result := new(big.Float).SetPrec(pyMathPrec).Sub(halfPi, asin)
	f, _ := result.Float64()
	return f
}

// 💡 双曲線関数
func pySinh(x float64) float64 {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return x
	}
	e := pyBigExp(pyBigFloat(x))
	inv := new(big.Float).SetPrec(pyMathPrec).Quo(pyBigOne(), e)
	result := new(big.Float).SetPrec(pyMathPrec).Sub(e, inv)
	result.Quo(result, new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
	f, _ := result.Float64()
	if math.IsInf(f, 0) {
		panic(pyExc("OverflowError", "math range error"))
	}
	return f
}
func pyCosh(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 0) {
		return math.Inf(1)
	}
	e := pyBigExp(pyBigFloat(x))
	inv := new(big.Float).SetPrec(pyMathPrec).Quo(pyBigOne(), e)
	result := new(big.Float).SetPrec(pyMathPrec).Add(e, inv)
	result.Quo(result, new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
	f, _ := result.Float64()
	if math.IsInf(f, 1) {
		panic(pyExc("OverflowError", "math range error"))
	}
	return f
}
func pyTanh(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 0) {
		return math.Copysign(1, x)
	}
	// 💡 (e^{2x}-1)/(e^{2x}+1)
	e := pyBigExp(new(big.Float).SetPrec(pyMathPrec).Mul(
		pyBigFloat(x), new(big.Float).SetPrec(pyMathPrec).SetInt64(2)))
	num := new(big.Float).SetPrec(pyMathPrec).Sub(e, pyBigOne())
	den := new(big.Float).SetPrec(pyMathPrec).Add(e, pyBigOne())
	q := new(big.Float).SetPrec(pyMathPrec).Quo(num, den)
	f, _ := q.Float64()
	return f
}

// 💡 ガンマ関数（Lanczos近似・高精度）
var pyLanczosCoeffs = []string{
	"0.99999999999980993",
	"676.5203681218851",
	"-1259.1392167224028",
	"771.32342877765313",
	"-176.61502916214059",
	"12.507343278686905",
	"-0.13857109526572012",
	"9.9843695780195716e-6",
	"1.5056327351493116e-7",
}

func pyBigGamma(x float64) *big.Float {
	// 💡 反射公式（x < 0.5）
	if x < 0.5 {
		// 💡 Γ(x) = π / (sin(πx) * Γ(1-x))
		piX := new(big.Float).SetPrec(pyMathPrec).Mul(pyPi,
			pyBigFloat(x))
		// 💡 sin(πx)を高精度で
		reduced := piX
		sin := pyBigSinTaylor(reduced)
		den := new(big.Float).SetPrec(pyMathPrec).Mul(sin,
			pyBigGamma(1-x))
		return new(big.Float).SetPrec(pyMathPrec).Quo(pyPi, den)
	}
	bx := pyBigFloat(x - 1)
	sum := pyBigConst(pyLanczosCoeffs[0])
	for i := 1; i < len(pyLanczosCoeffs); i++ {
		den := new(big.Float).SetPrec(pyMathPrec).Add(bx,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(int64(i)))
		term := new(big.Float).SetPrec(pyMathPrec).Quo(
			pyBigConst(pyLanczosCoeffs[i]), den)
		sum.Add(sum, term)
	}
	// 💡 t = x + 6.5、sqrt(2π) * t^(x-0.5) * e^-t * sum
	t := new(big.Float).SetPrec(pyMathPrec).Add(bx,
		pyBigConst("7.5"))
	sqrtTwoPi := new(big.Float).SetPrec(pyMathPrec).Sqrt(
		new(big.Float).SetPrec(pyMathPrec).Mul(pyPi,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(2)))
	// 💡 t^(bx+0.5) = exp((bx+0.5)*log(t))
	tFloat, _ := t.Float64()
	logT := pyBigLog(tFloat)
	exponent := new(big.Float).SetPrec(pyMathPrec).Add(bx,
		pyBigConst("0.5"))
	power := pyBigExp(new(big.Float).SetPrec(pyMathPrec).Mul(
		exponent, logT))
	expNegT := pyBigExp(new(big.Float).SetPrec(pyMathPrec).Neg(t))
	result := sqrtTwoPi
	result.Mul(result, power)
	result.Mul(result, expNegT)
	result.Mul(result, sum)
	return result
}

func pyGamma(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if x == 0 || (x < 0 && x == math.Trunc(x)) {
		panic(pyExc("ValueError", "math domain error"))
	}
	if math.IsInf(x, 1) {
		return x
	}
	if math.IsInf(x, -1) {
		panic(pyExc("ValueError", "math domain error"))
	}
	f, _ := pyBigGamma(x).Float64()
	if math.IsInf(f, 0) {
		panic(pyExc("OverflowError", "math range error"))
	}
	return f
}
func pyLgamma(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if x == 0 || (x < 0 && x == math.Trunc(x)) {
		panic(pyExc("ValueError", "math domain error"))
	}
	if math.IsInf(x, 0) {
		return math.Inf(1)
	}
	g := pyBigGamma(x)
	abs := new(big.Float).SetPrec(pyMathPrec).Abs(g)
	absFloat, _ := abs.Float64()
	if math.IsInf(absFloat, 1) {
		// 💡 対数を直接近似する（Stirling）
		r, _ := math.Lgamma(x)
		return r
	}
	// 💡 log|Γ(x)|を高精度で: Γの値から対数を取る代わりに
	// big.Floatのまま対数計算する
	result := pyBigLogOfBig(abs)
	f, _ := result.Float64()
	return f
}

// 💡 big.Floatの自然対数
func pyBigLogOfBig(x *big.Float) *big.Float {
	mant := new(big.Float).SetPrec(pyMathPrec)
	exp := x.MantExp(mant)
	// 💡 mantは[0.5,1)
	m := new(big.Float).SetPrec(pyMathPrec).Mul(mant,
		new(big.Float).SetPrec(pyMathPrec).SetInt64(2))
	result := pyBigLogNearOne(m)
	term := new(big.Float).SetPrec(pyMathPrec).Mul(pyLn2,
		new(big.Float).SetPrec(pyMathPrec).SetInt64(int64(exp-1)))
	result.Add(result, term)
	return result
}

// 💡 誤差関数（級数・高精度）
func pyErf(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 0) {
		return math.Copysign(1, x)
	}
	if math.Abs(x) > 6 {
		return math.Copysign(1, x)
	}
	// 💡 erf(x) = 2/√π * Σ (-1)^n x^(2n+1)/(n!(2n+1))
	bx := pyBigFloat(x)
	x2 := new(big.Float).SetPrec(pyMathPrec).Mul(bx, bx)
	term := new(big.Float).SetPrec(pyMathPrec).Set(bx)
	sum := new(big.Float).SetPrec(pyMathPrec).Set(bx)
	for n := int64(1); n < 200; n++ {
		term.Mul(term, x2)
		term.Quo(term, new(big.Float).SetPrec(pyMathPrec).SetInt64(n))
		add := new(big.Float).SetPrec(pyMathPrec).Quo(term,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(2*n+1))
		if n%2 == 1 {
			sum.Sub(sum, add)
		} else {
			sum.Add(sum, add)
		}
		if add.MantExp(nil) < -pyMathPrec-10 {
			break
		}
	}
	coeff := new(big.Float).SetPrec(pyMathPrec).Quo(
		new(big.Float).SetPrec(pyMathPrec).SetInt64(2),
		new(big.Float).SetPrec(pyMathPrec).Sqrt(pyPi))
	sum.Mul(sum, coeff)
	f, _ := sum.Float64()
	return f
}
func pyErfc(x float64) float64 {
	if math.IsNaN(x) {
		return x
	}
	if math.IsInf(x, 1) {
		return 0
	}
	if math.IsInf(x, -1) {
		return 2
	}
	if x < 0 {
		return 2 - pyErfc(-x)
	}
	if x > 6 {
		return 0
	}
	// 💡 1 - erf(x) を高精度で
	bx := pyBigFloat(x)
	x2 := new(big.Float).SetPrec(pyMathPrec).Mul(bx, bx)
	term := new(big.Float).SetPrec(pyMathPrec).Set(bx)
	sum := new(big.Float).SetPrec(pyMathPrec).Set(bx)
	for n := int64(1); n < 200; n++ {
		term.Mul(term, x2)
		term.Quo(term, new(big.Float).SetPrec(pyMathPrec).SetInt64(n))
		add := new(big.Float).SetPrec(pyMathPrec).Quo(term,
			new(big.Float).SetPrec(pyMathPrec).SetInt64(2*n+1))
		if n%2 == 1 {
			sum.Sub(sum, add)
		} else {
			sum.Add(sum, add)
		}
		if add.MantExp(nil) < -pyMathPrec-10 {
			break
		}
	}
	coeff := new(big.Float).SetPrec(pyMathPrec).Quo(
		new(big.Float).SetPrec(pyMathPrec).SetInt64(2),
		new(big.Float).SetPrec(pyMathPrec).Sqrt(pyPi))
	sum.Mul(sum, coeff)
	result := new(big.Float).SetPrec(pyMathPrec).Sub(pyBigOne(), sum)
	f, _ := result.Float64()
	return f
}

// 💡 CPythonのmath.hypot（vector_norm方式）
func pyHypot(coords []float64) float64 {
	max := 0.0
	hasInf := false
	hasNaN := false
	for _, c := range coords {
		ac := math.Abs(c)
		if math.IsInf(ac, 1) {
			hasInf = true
		} else if math.IsNaN(ac) {
			hasNaN = true
		} else if ac > max {
			max = ac
		}
	}
	if hasInf {
		return math.Inf(1)
	}
	if hasNaN {
		return math.NaN()
	}
	if max == 0 {
		return 0
	}
	// 💡 二乗和の平方根を高精度で求めて正しく丸める
	sum := new(big.Float).SetPrec(pyMathPrec)
	for _, c := range coords {
		bc := pyBigFloat(c)
		sq := new(big.Float).SetPrec(pyMathPrec).Mul(bc, bc)
		sum.Add(sum, sq)
	}
	root := new(big.Float).SetPrec(pyMathPrec).Sqrt(sum)
	f, _ := root.Float64()
	return f
}

// 💡 正確な和（math.fsum相当）
func pyFSum(values []float64) float64 {
	sum := new(big.Rat)
	for _, v := range values {
		sum.Add(sum, new(big.Rat).SetFloat64(v))
	}
	f, _ := sum.Float64()
	return f
}
