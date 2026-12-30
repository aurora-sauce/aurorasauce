// 📌 Decimal（十進数）の必要範囲
// 評価器の丸め処理（quantize・scaleb・as_tuple等）で使う。
package main

import (
	"fmt"
	"math"
	"math/big"
	"strconv"
	"strings"
)

// 💡 値は sign × coeff × 10^exp（coeffは非負整数）
type pyDecimal struct {
	neg   bool
	coeff *big.Int
	exp   int
	inf   bool
	nan   bool
}

var pyDecimalPrec = 28

func pyDecimalFromInt(n *big.Int) *pyDecimal {
	return &pyDecimal{neg: n.Sign() < 0, coeff: new(big.Int).Abs(n)}
}
func pyDecimalFromFloat(f float64) *pyDecimal {
	if math.IsNaN(f) {
		return &pyDecimal{nan: true, coeff: big.NewInt(0)}
	}
	if math.IsInf(f, 0) {
		return &pyDecimal{inf: true, neg: f < 0, coeff: big.NewInt(0)}
	}
	// 💡 floatの正確な二進値を十進展開する
	r := new(big.Rat).SetFloat64(f)
	return pyDecimalFromRat(r)
}
func pyDecimalFromRat(r *big.Rat) *pyDecimal {
	neg := r.Sign() < 0
	num := new(big.Int).Abs(r.Num())
	den := r.Denom()
	// 💡 分母は2の冪なので有限十進展開できる
	exp := 0
	for den.Cmp(big.NewInt(1)) > 0 {
		num.Mul(num, big.NewInt(5))
		den.Quo(den, big.NewInt(2))
		exp--
	}
	return &pyDecimal{neg: neg, coeff: num, exp: exp}
}
func pyDecimalFromString(s string) *pyDecimal {
	orig := s
	s = strings.TrimSpace(s)
	s = strings.ReplaceAll(s, "_", "")
	neg := false
	if strings.HasPrefix(s, "+") {
		s = s[1:]
	} else if strings.HasPrefix(s, "-") {
		neg = true
		s = s[1:]
	}
	lower := strings.ToLower(s)
	if lower == "inf" || lower == "infinity" {
		return &pyDecimal{inf: true, neg: neg, coeff: big.NewInt(0)}
	}
	if lower == "nan" || strings.HasPrefix(lower, "snan") {
		return &pyDecimal{nan: true, neg: neg, coeff: big.NewInt(0)}
	}
	expPart := 0
	if idx := strings.IndexAny(s, "eE"); idx >= 0 {
		e, err := strconv.Atoi(s[idx+1:])
		if err != nil {
			panic(pyExc("ValueError",
				"[<class 'decimal.ConversionSyntax'>]"))
		}
		expPart = e
		s = s[:idx]
	}
	intPart, fracPart, _ := strings.Cut(s, ".")
	if intPart == "" && fracPart == "" {
		panic(pyExc("ValueError", "[<class 'decimal.ConversionSyntax'>]"))
	}
	for _, c := range intPart + fracPart {
		if c < '0' || c > '9' {
			panic(pyExc("ValueError",
				"[<class 'decimal.ConversionSyntax'>]"))
		}
	}
	_ = orig
	digits := intPart + fracPart
	coeff, _ := new(big.Int).SetString(digits, 10)
	if coeff == nil {
		coeff = big.NewInt(0)
	}
	return &pyDecimal{neg: neg, coeff: coeff,
		exp: expPart - len(fracPart)}
}

func (d *pyDecimal) sign() int {
	if d.nan || d.coeff.Sign() == 0 {
		return 0
	}
	if d.neg {
		return -1
	}
	return 1
}
func (d *pyDecimal) digits() string {
	return d.coeff.String()
}
func (d *pyDecimal) adjusted() int {
	if d.coeff.Sign() == 0 {
		return 0
	}
	return d.exp + len(d.digits()) - 1
}

// 💡 PythonのDecimal.__str__（指数表記の閾値を含む）
func (d *pyDecimal) String() string {
	if d.nan {
		return "NaN"
	}
	if d.inf {
		if d.neg {
			return "-Infinity"
		}
		return "Infinity"
	}
	sign := ""
	if d.neg {
		sign = "-"
	}
	digits := d.digits()
	adj := d.adjusted()
	if d.exp <= 0 && adj >= -6 {
		// 💡 通常表記
		if d.exp == 0 {
			return sign + digits
		}
		point := len(digits) + d.exp
		if point > 0 {
			return sign + digits[:point] + "." + digits[point:]
		}
		return sign + "0." + strings.Repeat("0", -point) + digits
	}
	// 💡 指数表記
	mant := digits[:1]
	if len(digits) > 1 {
		mant += "." + digits[1:]
	}
	expSign := "+"
	if adj < 0 {
		expSign = "-"
	}
	return fmt.Sprintf("%s%sE%s%d", sign, mant, expSign, absInt(adj))
}

func (d *pyDecimal) toRat() *big.Rat {
	r := new(big.Rat).SetInt(d.coeff)
	if d.neg {
		r.Neg(r)
	}
	if d.exp >= 0 {
		mul := new(big.Int).Exp(big.NewInt(10), pyInt(int64(d.exp)), nil)
		r.Mul(r, new(big.Rat).SetInt(mul))
	} else {
		div := new(big.Int).Exp(big.NewInt(10), pyInt(int64(-d.exp)), nil)
		r.Quo(r, new(big.Rat).SetInt(div))
	}
	return r
}
func (d *pyDecimal) toFloat() float64 {
	if d.nan {
		return math.NaN()
	}
	if d.inf {
		if d.neg {
			return math.Inf(-1)
		}
		return math.Inf(1)
	}
	f, _ := d.toRat().Float64()
	return f
}
func (d *pyDecimal) negated() *pyDecimal {
	return &pyDecimal{neg: !d.neg, coeff: new(big.Int).Set(d.coeff),
		exp: d.exp, inf: d.inf, nan: d.nan}
}
func (d *pyDecimal) normalizedKey() string {
	if d.nan {
		return "nan"
	}
	if d.inf {
		if d.neg {
			return "-inf"
		}
		return "inf"
	}
	r := d.toRat()
	return r.RatString()
}
func (d *pyDecimal) cmp(o *pyDecimal) int {
	if d.nan || o.nan {
		panic(pyExc("ValueError", "cannot compare NaN"))
	}
	if d.inf || o.inf {
		ds, os := 0, 0
		if d.inf {
			if d.neg {
				ds = -1
			} else {
				ds = 1
			}
		}
		if o.inf {
			if o.neg {
				os = -1
			} else {
				os = 1
			}
		}
		if ds != os {
			if ds < os {
				return -1
			}
			return 1
		}
		if ds != 0 {
			return 0
		}
	}
	return d.toRat().Cmp(o.toRat())
}
func (d *pyDecimal) cmpNumber(v any) int {
	switch x := v.(type) {
	case *pyDecimal:
		return d.cmp(x)
	case *big.Int:
		return d.cmp(pyDecimalFromInt(x))
	case bool:
		if x {
			return d.cmp(pyDecimalFromInt(big.NewInt(1)))
		}
		return d.cmp(pyDecimalFromInt(big.NewInt(0)))
	case float64:
		if math.IsNaN(x) {
			return 2
		}
		return d.cmp(pyDecimalFromFloat(x))
	}
	panic(pyExc("TypeError", "cannot compare Decimal with "+pyTypeName(v)))
}

// 💡 指数をそろえて加減する
func (d *pyDecimal) aligned(o *pyDecimal) (a, b *big.Int, exp int) {
	exp = d.exp
	if o.exp < exp {
		exp = o.exp
	}
	scale := func(x *pyDecimal) *big.Int {
		v := new(big.Int).Set(x.coeff)
		if x.exp > exp {
			mul := new(big.Int).Exp(big.NewInt(10),
				pyInt(int64(x.exp-exp)), nil)
			v.Mul(v, mul)
		}
		if x.neg {
			v.Neg(v)
		}
		return v
	}
	return scale(d), scale(o), exp
}
func pyDecimalFromSigned(v *big.Int, exp int) *pyDecimal {
	return &pyDecimal{neg: v.Sign() < 0,
		coeff: new(big.Int).Abs(v), exp: exp}
}
func (d *pyDecimal) add(o *pyDecimal) *pyDecimal {
	a, b, exp := d.aligned(o)
	return pyDecimalFromSigned(new(big.Int).Add(a, b), exp)
}
func (d *pyDecimal) sub(o *pyDecimal) *pyDecimal {
	a, b, exp := d.aligned(o)
	return pyDecimalFromSigned(new(big.Int).Sub(a, b), exp)
}
func (d *pyDecimal) mul(o *pyDecimal) *pyDecimal {
	return &pyDecimal{neg: d.neg != o.neg,
		coeff: new(big.Int).Mul(d.coeff, o.coeff), exp: d.exp + o.exp}
}
func (d *pyDecimal) div(o *pyDecimal) *pyDecimal {
	if o.coeff.Sign() == 0 {
		panic(pyExc("ValueError", "[<class 'decimal.DivisionByZero'>]"))
	}
	r := new(big.Rat).Quo(d.toRat(), o.toRat())
	// 💡 有限十進展開できる場合は正確に、できない場合は
	// 文脈の精度（既定28桁）で最近接偶数丸めする
	den := new(big.Int).Set(r.Denom())
	for _, p := range []int64{2, 5} {
		for new(big.Int).Mod(den, big.NewInt(p)).Sign() == 0 {
			den.Quo(den, big.NewInt(p))
		}
	}
	if den.Cmp(big.NewInt(1)) == 0 {
		// 💡 分母が2と5だけなら有限展開
		num := new(big.Int).Set(r.Num())
		neg := num.Sign() < 0
		num.Abs(num)
		d2 := new(big.Int).Set(r.Denom())
		exp := 0
		for d2.Cmp(big.NewInt(1)) > 0 {
			if new(big.Int).Mod(d2, big.NewInt(2)).Sign() == 0 {
				d2.Quo(d2, big.NewInt(2))
				num.Mul(num, big.NewInt(5))
			} else {
				d2.Quo(d2, big.NewInt(5))
				num.Mul(num, big.NewInt(2))
			}
			exp--
		}
		// 💡 末尾のゼロは落とす（Pythonの除算結果に合わせる）
		for exp < 0 && num.Sign() != 0 &&
			new(big.Int).Mod(num, big.NewInt(10)).Sign() == 0 {
			num.Quo(num, big.NewInt(10))
			exp++
		}
		return &pyDecimal{neg: neg, coeff: num, exp: exp}
	}
	// 💡 精度桁数へ丸める
	prec := pyDecimalPrec
	f, _ := r.Float64()
	approx := pyDecimalFromString(strconv.FormatFloat(f, 'e', prec-1, 64))
	return approx
}

// 💡 quantize: 指数をtargetに合わせ、ROUND_HALF_UP等で丸める
func (d *pyDecimal) quantize(target *pyDecimal, rounding string) *pyDecimal {
	if d.nan || d.inf {
		panic(pyExc("ValueError", "[<class 'decimal.InvalidOperation'>]"))
	}
	if d.exp == target.exp {
		return &pyDecimal{neg: d.neg, coeff: new(big.Int).Set(d.coeff),
			exp: d.exp}
	}
	if d.exp > target.exp {
		mul := new(big.Int).Exp(big.NewInt(10),
			pyInt(int64(d.exp-target.exp)), nil)
		return &pyDecimal{neg: d.neg,
			coeff: new(big.Int).Mul(d.coeff, mul), exp: target.exp}
	}
	div := new(big.Int).Exp(big.NewInt(10),
		pyInt(int64(target.exp-d.exp)), nil)
	q, rem := new(big.Int).QuoRem(d.coeff, div, new(big.Int))
	// 💡 丸め判定
	half := new(big.Int).Quo(div, big.NewInt(2))
	roundUp := false
	switch rounding {
	case "ROUND_HALF_UP", "":
		roundUp = rem.Cmp(half) >= 0 && rem.Sign() > 0
	case "ROUND_HALF_DOWN":
		roundUp = rem.Cmp(half) > 0
	case "ROUND_HALF_EVEN":
		if rem.Cmp(half) > 0 {
			roundUp = true
		} else if rem.Cmp(half) == 0 && q.Bit(0) == 1 {
			roundUp = true
		}
	case "ROUND_UP":
		roundUp = rem.Sign() > 0
	case "ROUND_DOWN":
		roundUp = false
	case "ROUND_CEILING":
		roundUp = !d.neg && rem.Sign() > 0
	case "ROUND_FLOOR":
		roundUp = d.neg && rem.Sign() > 0
	}
	if roundUp {
		q.Add(q, big.NewInt(1))
	}
	return &pyDecimal{neg: d.neg, coeff: q, exp: target.exp}
}
func (d *pyDecimal) scaleb(n int) *pyDecimal {
	return &pyDecimal{neg: d.neg, coeff: new(big.Int).Set(d.coeff),
		exp: d.exp + n, inf: d.inf, nan: d.nan}
}

// 💡 format(Decimal, spec)
func (d *pyDecimal) format(spec string) string {
	if spec == "" {
		return d.String()
	}
	_, _, sign, _, zero, width, grouping, prec, typ :=
		pyParseFormatSpec(spec)
	_ = zero
	_ = width
	_ = grouping
	_ = sign
	switch typ {
	case "f", "F":
		p := prec
		if p < 0 {
			// 💡 精度省略時は指数に合わせる
			p = -d.exp
			if p < 0 {
				p = 0
			}
		}
		q := d.quantize(&pyDecimal{coeff: big.NewInt(1), exp: -p},
			"ROUND_HALF_EVEN")
		return pyDecimalFixed(q, p)
	case "e", "E":
		p := prec
		if p < 0 {
			p = 6
		}
		return pyFormatExp(d.toFloat(), p, typ == "E")
	case "g", "G", "":
		if prec < 0 && typ == "" {
			return d.String()
		}
		return pyFormatValue(d.toFloat(), spec)
	case "%":
		p := prec
		if p < 0 {
			p = 6
		}
		hundred := d.mul(pyDecimalFromInt(big.NewInt(100)))
		q := hundred.quantize(&pyDecimal{coeff: big.NewInt(1), exp: -p},
			"ROUND_HALF_EVEN")
		return pyDecimalFixed(q, p) + "%"
	}
	return pyFormatValue(d.toFloat(), spec)
}
func pyDecimalFixed(d *pyDecimal, prec int) string {
	sign := ""
	if d.neg {
		sign = "-"
	}
	digits := d.digits()
	if prec == 0 {
		return sign + digits
	}
	for len(digits) <= prec {
		digits = "0" + digits
	}
	return sign + digits[:len(digits)-prec] + "." +
		digits[len(digits)-prec:]
}
