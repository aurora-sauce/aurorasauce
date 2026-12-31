// 📌 math相当（Go版pymath.go/pymath2.goの移植）
// 💡 Rust標準のf64演算を土台に、gamma/erf等stdに無いものを自前実装する
use crate::*;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

// 📌 BigInt補助（他データ系ファイルからも使う）
pub fn py_big_from_i64(n: i64) -> BigInt {
    BigInt::from_i64(n)
}
pub fn py_big_is_zero(a: &BigInt) -> bool {
    a.sign == 0 || a.mag.iter().all(|&x| x == 0)
}
pub fn py_big_sign(a: &BigInt) -> i8 {
    if py_big_is_zero(a) {
        0
    } else {
        a.sign
    }
}
pub fn py_big_abs(a: &BigInt) -> BigInt {
    let mut b = a.clone();
    if !py_big_is_zero(&b) {
        b.sign = 1;
    }
    b
}
pub fn py_big_neg(a: &BigInt) -> BigInt {
    let mut b = a.clone();
    b.sign = -b.sign;
    b
}
// 💡 floatの正確な整数値（切り捨て）をBigInt化する
pub fn py_big_from_f64_trunc(x: f64) -> BigInt {
    if !x.is_finite() || x == 0.0 {
        return BigInt::from_i64(0);
    }
    let bits = x.to_bits();
    let sign: i8 = if bits >> 63 == 1 { -1 } else { 1 };
    let exp = ((bits >> 52) & 0x7ff) as i32 - 1023;
    let mantissa = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    if exp < 0 {
        // 💡 絶対値1未満（非正規化数含む）は0
        return BigInt::from_i64(0);
    }
    if exp < 52 {
        let v = mantissa >> (52 - exp) as u32;
        let mut b = BigInt::from_i64(v as i64);
        if v > i64::MAX as u64 {
            b = BigInt {
                sign: 1,
                mag: vec![v as u32, (v >> 32) as u32],
            };
        }
        b.sign = if v == 0 { 0 } else { sign };
        return b;
    }
    let shift = (exp - 52) as usize;
    let mut mag = vec![0u32; shift / 32 + 3];
    let word = shift / 32;
    let off = (shift % 32) as u32;
    mag[word] |= (mantissa << off) as u32;
    mag[word + 1] |= ((mantissa << off) >> 32) as u32;
    if off > 0 && word + 2 < mag.len() {
        // 💡 64bitを越える分
        mag[word + 1] |= (mantissa >> (64 - off)) as u32;
    }
    while mag.len() > 1 && *mag.last().unwrap() == 0 {
        mag.pop();
    }
    BigInt { sign, mag }
}
// 💡 10進文字列からBigInt（符号・数字のみ）
pub fn py_big_from_decimal_str(s: &str) -> BigInt {
    let mut result = BigInt::from_i64(0);
    let ten = BigInt::from_i64(10);
    let mut neg = false;
    for c in s.chars() {
        match c {
            '-' => neg = true,
            '+' => {}
            '0'..='9' => {
                result = result
                    .mul(&ten)
                    .add(&BigInt::from_i64(c as i64 - '0' as i64));
            }
            _ => {}
        }
    }
    if neg && !py_big_is_zero(&result) {
        result.sign = -1;
    }
    result
}
pub fn py_big_pow10(n: usize) -> BigInt {
    let mut r = BigInt::from_i64(1);
    let ten = BigInt::from_i64(10);
    for _ in 0..n {
        r = r.mul(&ten);
    }
    r
}
// 📌 値変換補助
pub fn py_to_float_value(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Int(n) => {
            let f = n.to_f64();
            if f.is_infinite() {
                py_raise("OverflowError", "int too large to convert to float");
            }
            f
        }
        Value::Decimal(d) => decimal_to_f64(d),
        _ => py_raise(
            "TypeError",
            &format!("expected number, got {}", py_type_name(v)),
        ),
    }
}
pub fn py_to_big_value(v: &Value) -> BigInt {
    match v {
        Value::Int(n) => (**n).clone(),
        Value::Bool(b) => BigInt::from_i64(if *b { 1 } else { 0 }),
        _ => py_raise(
            "TypeError",
            &format!("expected int, got {}", py_type_name(v)),
        ),
    }
}
pub fn py_to_i64_value(v: &Value) -> i64 {
    match py_to_big_value(v).to_i64() {
        Some(n) => n,
        None => py_raise("OverflowError", "Python int too large to convert to C long"),
    }
}
pub fn py_arg_str(v: &Value) -> String {
    match v {
        Value::Path(p) => p.to_string(),
        _ => match v.as_str() {
            Some(s) => s.to_string(),
            None => py_raise(
                "TypeError",
                &format!("expected str, got {}", py_type_name(v)),
            ),
        },
    }
}
pub fn py_arg_bytes(v: &Value) -> Vec<u8> {
    match v {
        Value::Bytes(b) => b.to_vec(),
        Value::ByteArray(b) => b.borrow().clone(),
        Value::Str(s) => s.as_bytes().to_vec(),
        _ => py_raise(
            "TypeError",
            &format!("expected bytes, got {}", py_type_name(v)),
        ),
    }
}
pub fn py_check_args(name: &str, args: &[Value], min: usize, max: usize) {
    if args.len() < min || args.len() > max {
        py_raise(
            "TypeError",
            &format!(
                "{}() takes {} positional argument(s) but {} were given",
                name,
                if min == max {
                    min.to_string()
                } else {
                    format!("{} to {}", min, max)
                },
                args.len()
            ),
        );
    }
}
// 📌 対数・指数（Go版は高精度演算で正しく丸める。Rustはlibm相当を使う）
pub fn py_log(x: f64) -> f64 {
    x.ln()
}
pub fn py_log2(x: f64) -> f64 {
    x.log2()
}
pub fn py_log10(x: f64) -> f64 {
    x.log10()
}
pub fn py_log1p(x: f64) -> f64 {
    x.ln_1p()
}
pub fn py_exp(x: f64) -> f64 {
    x.exp()
}
pub fn py_expm1(x: f64) -> f64 {
    x.exp_m1()
}
pub fn py_pow_float(x: f64, y: f64) -> f64 {
    // 💡 CPython math.powの例外条件
    if x == 0.0 && y < 0.0 {
        py_raise("ValueError", "math domain error");
    }
    if x < 0.0 && y != y.trunc() {
        py_raise("ValueError", "math domain error");
    }
    let r = x.powf(y);
    if r.is_infinite() && x.is_finite() && y.is_finite() && !(x == 0.0) {
        py_raise("OverflowError", "math range error");
    }
    r
}
pub fn py_float_mod(x: f64, y: f64) -> f64 {
    // 💡 Pythonの%（符号は除数側）
    let r = x % y;
    if r != 0.0 && ((r < 0.0) != (y < 0.0)) {
        r + y
    } else {
        r
    }
}
pub fn py_float_floor_div(x: f64, y: f64) -> f64 {
    (x / y).floor()
}
// 📌 三角関数・双曲線関数
pub fn py_sin(x: f64) -> f64 {
    x.sin()
}
pub fn py_cos(x: f64) -> f64 {
    x.cos()
}
pub fn py_tan(x: f64) -> f64 {
    x.tan()
}
pub fn py_atan(x: f64) -> f64 {
    x.atan()
}
pub fn py_atan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}
pub fn py_asin(x: f64) -> f64 {
    x.asin()
}
pub fn py_acos(x: f64) -> f64 {
    x.acos()
}
pub fn py_sinh(x: f64) -> f64 {
    x.sinh()
}
pub fn py_cosh(x: f64) -> f64 {
    x.cosh()
}
pub fn py_tanh(x: f64) -> f64 {
    x.tanh()
}
// 📌 gamma / lgamma（Lanczos近似、g=7）
#[allow(clippy::excessive_precision)]
const LANCZOS: [f64; 9] = [
    0.99999999999980993,
    676.5203681218851,
    -1259.1392167224028,
    771.32342877765313,
    -176.61502916214059,
    12.507343278686905,
    -0.13857109526572012,
    9.9843695780195716e-6,
    1.5056327351493116e-7,
];
pub fn py_lgamma(x: f64) -> f64 {
    if x == x.trunc() && x <= 0.0 {
        py_raise("ValueError", "math domain error");
    }
    if x < 0.5 {
        // 💡 反射公式
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - py_lgamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = LANCZOS[0];
    for (i, &c) in LANCZOS.iter().enumerate().skip(1) {
        a += c / (x + i as f64);
    }
    let t = x + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}
pub fn py_gamma(x: f64) -> f64 {
    if x == x.trunc() && x <= 0.0 {
        py_raise("ValueError", "math domain error");
    }
    if x > 171.0 {
        py_raise("OverflowError", "math range error");
    }
    let sign = if x < 0.0 && (x.floor() as i64) % 2 == 0 {
        -1.0
    } else {
        1.0
    };
    sign * py_lgamma(x).exp()
}
// 📌 erf / erfc（Abramowitz-Stegun + 連分数で高精度化）
pub fn py_erf(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return x.signum();
    }
    let sign = x.signum();
    let ax = x.abs();
    if ax < 2.2 {
        // 💡 Maclaurin級数
        let mut sum = ax;
        let mut term = ax;
        let x2 = ax * ax;
        for n in 1..100 {
            term *= -x2 / n as f64;
            let add = term / (2 * n + 1) as f64;
            sum += add;
            if add.abs() < 1e-18 {
                break;
            }
        }
        sign * 2.0 / std::f64::consts::PI.sqrt() * sum
    } else {
        sign * (1.0 - py_erfc(ax))
    }
}
pub fn py_erfc(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x == f64::INFINITY {
        return 0.0;
    }
    if x == f64::NEG_INFINITY {
        return 2.0;
    }
    if x < 0.0 {
        return 2.0 - py_erfc(-x);
    }
    if x < 2.2 {
        return 1.0 - py_erf(x);
    }
    // 💡 連分数（Lentz法の簡略形）
    let mut b = x + 0.5;
    let mut c = 1e300;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..200 {
        let an = -(i as f64) * (i as f64 - 0.5);
        b += 2.0;
        d = 1.0 / (an * d + b);
        c = b + an / c;
        let del = c * d;
        h *= del;
        if (del - 1.0).abs() < 1e-16 {
            break;
        }
    }
    (-x * x).exp() * x * h / std::f64::consts::PI.sqrt()
}
pub fn py_hypot(coords: &[f64]) -> f64 {
    let mut scale = 0.0f64;
    for &c in coords {
        if c.abs() > scale {
            scale = c.abs();
        }
    }
    if scale == 0.0 || !scale.is_finite() {
        return scale;
    }
    let mut sum = 0.0;
    for &c in coords {
        let r = c / scale;
        sum += r * r;
    }
    scale * sum.sqrt()
}
// 💡 正確な和（Shewchuk部分和）
pub fn py_fsum(values: &[f64]) -> f64 {
    let mut partials: Vec<f64> = Vec::new();
    for &x in values {
        if !x.is_finite() {
            // 💡 inf/nanは通常加算（CPythonは例外だがGo版は加算に倒す）
            return values.iter().sum();
        }
        let mut x = x;
        let mut i = 0;
        for j in 0..partials.len() {
            let mut y = partials[j];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                partials[i] = lo;
                i += 1;
            }
            x = hi;
        }
        partials.truncate(i);
        if x != 0.0 {
            partials.push(x);
        }
    }
    partials.iter().rev().sum()
}
pub fn py_nextafter(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits(1) * y.signum();
    }
    let bits = x.to_bits();
    let next = if (y > x) == (x > 0.0) {
        bits + 1
    } else {
        bits - 1
    };
    f64::from_bits(next)
}
pub fn py_remainder(x: f64, y: f64) -> f64 {
    if y == 0.0 || x.is_infinite() {
        py_raise("ValueError", "math domain error");
    }
    let q = (x / y).round_ties_even();
    x - q * y
}
// 📌 整数系
pub fn py_big_gcd(a: &BigInt, b: &BigInt) -> BigInt {
    let mut a = py_big_abs(a);
    let mut b = py_big_abs(b);
    while !py_big_is_zero(&b) {
        let (_, r) = a.divmod_trunc(&b);
        a = b;
        b = r;
    }
    a
}
pub fn py_big_isqrt(n: &BigInt) -> BigInt {
    if py_big_sign(n) < 0 {
        py_raise("ValueError", "isqrt() argument must be nonnegative");
    }
    if py_big_is_zero(n) {
        return BigInt::from_i64(0);
    }
    // 💡 Newton法
    let bits = (n.mag.len() - 1) * 32 + (32 - n.mag.last().unwrap().leading_zeros() as usize);
    // 💡 2^ceil(bits/2)から始める
    let shift = bits.div_ceil(2);
    let mut mag = vec![0u32; shift / 32 + 1];
    mag[shift / 32] = 1u32 << (shift % 32);
    let mut x = BigInt { sign: 1, mag };
    loop {
        let (q, _) = n.divmod_trunc(&x);
        let (y, _) = x.add(&q).divmod_trunc(&BigInt::from_i64(2));
        if y.cmp_big(&x) != Ordering::Less {
            break;
        }
        x = y;
    }
    // 💡 補正
    while x.mul(&x).cmp_big(n) == Ordering::Greater {
        x = x.sub(&BigInt::from_i64(1));
    }
    loop {
        let next = x.add(&BigInt::from_i64(1));
        if next.mul(&next).cmp_big(n) == Ordering::Greater {
            break;
        }
        x = next;
    }
    x
}
// 📌 mathモジュール登録
fn unary(name: &'static str, f: fn(f64) -> f64) -> Value {
    v_func(
        name,
        Rc::new(move |args: &[Value], _kw: &Kwargs| {
            py_check_args(name, args, 1, 1);
            let x = py_to_float_value(&args[0]);
            let r = f(x);
            if r.is_nan() && !x.is_nan() {
                py_raise("ValueError", "math domain error");
            }
            Value::Float(r)
        }),
    )
}
pub fn py_register_math_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert("pi".into(), Value::Float(std::f64::consts::PI));
    attrs.insert("e".into(), Value::Float(std::f64::consts::E));
    attrs.insert("tau".into(), Value::Float(std::f64::consts::TAU));
    attrs.insert("inf".into(), Value::Float(f64::INFINITY));
    attrs.insert("nan".into(), Value::Float(f64::NAN));
    attrs.insert(
        "sqrt".into(),
        unary("sqrt", |x| {
            if x < 0.0 {
                py_raise("ValueError", "math domain error")
            } else {
                x.sqrt()
            }
        }),
    );
    attrs.insert("sin".into(), unary("sin", py_sin));
    attrs.insert("cos".into(), unary("cos", py_cos));
    attrs.insert("tan".into(), unary("tan", py_tan));
    attrs.insert("asin".into(), unary("asin", py_asin));
    attrs.insert("acos".into(), unary("acos", py_acos));
    attrs.insert("atan".into(), unary("atan", py_atan));
    attrs.insert("sinh".into(), unary("sinh", py_sinh));
    attrs.insert("cosh".into(), unary("cosh", py_cosh));
    attrs.insert("tanh".into(), unary("tanh", py_tanh));
    attrs.insert("exp".into(), unary("exp", py_exp));
    attrs.insert("expm1".into(), unary("expm1", py_expm1));
    attrs.insert("log1p".into(), unary("log1p", py_log1p));
    attrs.insert("log2".into(), unary("log2", py_log2));
    attrs.insert("log10".into(), unary("log10", py_log10));
    attrs.insert(
        "degrees".into(),
        unary("degrees", |x| x * 180.0 / std::f64::consts::PI),
    );
    attrs.insert(
        "radians".into(),
        unary("radians", |x| x * std::f64::consts::PI / 180.0),
    );
    attrs.insert("erf".into(), unary("erf", py_erf));
    attrs.insert("erfc".into(), unary("erfc", py_erfc));
    attrs.insert("gamma".into(), unary("gamma", py_gamma));
    attrs.insert("lgamma".into(), unary("lgamma", py_lgamma));
    attrs.insert(
        "log".into(),
        v_func(
            "log",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                py_check_args("log", args, 1, 2);
                let x = py_to_float_value(&args[0]);
                if x <= 0.0 {
                    py_raise("ValueError", "math domain error");
                }
                if args.len() > 1 {
                    let base = py_to_float_value(&args[1]);
                    if base == 2.0 {
                        return Value::Float(py_log2(x));
                    }
                    if base == 10.0 {
                        return Value::Float(py_log10(x));
                    }
                    if base <= 0.0 || base == 1.0 {
                        py_raise("ValueError", "math domain error");
                    }
                    return Value::Float(py_log(x) / py_log(base));
                }
                Value::Float(py_log(x))
            }),
        ),
    );
    attrs.insert(
        "atan2".into(),
        v_func(
            "atan2",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                Value::Float(py_atan2(
                    py_to_float_value(&args[0]),
                    py_to_float_value(&args[1]),
                ))
            }),
        ),
    );
    attrs.insert(
        "hypot".into(),
        v_func(
            "hypot",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let coords: Vec<f64> = args.iter().map(py_to_float_value).collect();
                Value::Float(py_hypot(&coords))
            }),
        ),
    );
    attrs.insert(
        "pow".into(),
        v_func(
            "pow",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                Value::Float(py_pow_float(
                    py_to_float_value(&args[0]),
                    py_to_float_value(&args[1]),
                ))
            }),
        ),
    );
    for (name, f) in [
        ("floor", f64::floor as fn(f64) -> f64),
        ("ceil", f64::ceil),
        ("trunc", f64::trunc),
    ] {
        attrs.insert(
            name.into(),
            v_func(
                name,
                Rc::new(move |args: &[Value], _kw: &Kwargs| {
                    if let Value::Int(n) = &args[0] {
                        return Value::Int(n.clone());
                    }
                    if let Value::Bool(b) = &args[0] {
                        return v_int(if *b { 1 } else { 0 });
                    }
                    let x = py_to_float_value(&args[0]);
                    if x.is_infinite() {
                        py_raise("OverflowError", "cannot convert float infinity to integer");
                    }
                    if x.is_nan() {
                        py_raise("ValueError", "cannot convert float NaN to integer");
                    }
                    Value::Int(Rc::new(py_big_from_f64_trunc(f(x))))
                }),
            ),
        );
    }
    attrs.insert(
        "fabs".into(),
        v_func(
            "fabs",
            Rc::new(|args: &[Value], _kw: &Kwargs| Value::Float(py_to_float_value(&args[0]).abs())),
        ),
    );
    attrs.insert(
        "isfinite".into(),
        v_func(
            "isfinite",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                if matches!(args[0], Value::Int(_) | Value::Bool(_)) {
                    return Value::Bool(true);
                }
                Value::Bool(py_to_float_value(&args[0]).is_finite())
            }),
        ),
    );
    attrs.insert(
        "isinf".into(),
        v_func(
            "isinf",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                if matches!(args[0], Value::Int(_) | Value::Bool(_)) {
                    return Value::Bool(false);
                }
                Value::Bool(py_to_float_value(&args[0]).is_infinite())
            }),
        ),
    );
    attrs.insert(
        "isnan".into(),
        v_func(
            "isnan",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                if matches!(args[0], Value::Int(_) | Value::Bool(_)) {
                    return Value::Bool(false);
                }
                Value::Bool(py_to_float_value(&args[0]).is_nan())
            }),
        ),
    );
    attrs.insert(
        "isclose".into(),
        v_func(
            "isclose",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let a = py_to_float_value(&args[0]);
                let b = py_to_float_value(&args[1]);
                let rel = kw_get(kw, "rel_tol")
                    .map(py_to_float_value)
                    .unwrap_or(1e-09);
                let abs = kw_get(kw, "abs_tol").map(py_to_float_value).unwrap_or(0.0);
                if rel < 0.0 || abs < 0.0 {
                    py_raise("ValueError", "tolerances must be non-negative");
                }
                if a == b {
                    return Value::Bool(true);
                }
                if a.is_infinite() || b.is_infinite() {
                    return Value::Bool(false);
                }
                Value::Bool((a - b).abs() <= (rel * a.abs().max(b.abs())).max(abs))
            }),
        ),
    );
    attrs.insert(
        "fsum".into(),
        v_func(
            "fsum",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let vals: Vec<f64> = py_iter_items(&args[0])
                    .iter()
                    .map(py_to_float_value)
                    .collect();
                Value::Float(py_fsum(&vals))
            }),
        ),
    );
    attrs.insert(
        "gcd".into(),
        v_func(
            "gcd",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let mut r = BigInt::from_i64(0);
                for a in args {
                    r = py_big_gcd(&r, &py_to_big_value(a));
                }
                Value::Int(Rc::new(r))
            }),
        ),
    );
    attrs.insert(
        "lcm".into(),
        v_func(
            "lcm",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let mut r = BigInt::from_i64(1);
                for a in args {
                    let n = py_big_abs(&py_to_big_value(a));
                    if py_big_is_zero(&n) {
                        return v_int(0);
                    }
                    let g = py_big_gcd(&r, &n);
                    r = r.mul(&n).divmod_trunc(&g).0;
                }
                Value::Int(Rc::new(r))
            }),
        ),
    );
    attrs.insert(
        "isqrt".into(),
        v_func(
            "isqrt",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                Value::Int(Rc::new(py_big_isqrt(&py_to_big_value(&args[0]))))
            }),
        ),
    );
    attrs.insert(
        "factorial".into(),
        v_func(
            "factorial",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = py_to_big_value(&args[0]);
                if py_big_sign(&n) < 0 {
                    py_raise("ValueError", "factorial() not defined for negative values");
                }
                let mut r = BigInt::from_i64(1);
                let mut i = 2i64;
                while BigInt::from_i64(i).cmp_big(&n) != Ordering::Greater {
                    r = r.mul(&BigInt::from_i64(i));
                    i += 1;
                }
                Value::Int(Rc::new(r))
            }),
        ),
    );
    attrs.insert(
        "comb".into(),
        v_func(
            "comb",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = py_to_big_value(&args[0]);
                let k = py_to_big_value(&args[1]);
                if py_big_sign(&n) < 0 || py_big_sign(&k) < 0 {
                    py_raise("ValueError", "comb() arguments must be nonnegative");
                }
                if k.cmp_big(&n) == Ordering::Greater {
                    return v_int(0);
                }
                let kk = if n.sub(&k).cmp_big(&k) == Ordering::Less {
                    n.sub(&k)
                } else {
                    k
                };
                let mut r = BigInt::from_i64(1);
                let mut i = 1i64;
                while BigInt::from_i64(i).cmp_big(&kk) != Ordering::Greater {
                    r = r
                        .mul(&n.sub(&BigInt::from_i64(i - 1)))
                        .divmod_trunc(&BigInt::from_i64(i))
                        .0;
                    i += 1;
                }
                Value::Int(Rc::new(r))
            }),
        ),
    );
    attrs.insert(
        "perm".into(),
        v_func(
            "perm",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = py_to_big_value(&args[0]);
                let k = if args.len() > 1 && !args[1].is_none() {
                    py_to_big_value(&args[1])
                } else {
                    n.clone()
                };
                if py_big_sign(&n) < 0 || py_big_sign(&k) < 0 {
                    py_raise("ValueError", "perm() arguments must be nonnegative");
                }
                if k.cmp_big(&n) == Ordering::Greater {
                    return v_int(0);
                }
                let mut r = BigInt::from_i64(1);
                let mut i = 0i64;
                while BigInt::from_i64(i).cmp_big(&k) == Ordering::Less {
                    r = r.mul(&n.sub(&BigInt::from_i64(i)));
                    i += 1;
                }
                Value::Int(Rc::new(r))
            }),
        ),
    );
    attrs.insert(
        "copysign".into(),
        v_func(
            "copysign",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                Value::Float(py_to_float_value(&args[0]).copysign(py_to_float_value(&args[1])))
            }),
        ),
    );
    attrs.insert(
        "nextafter".into(),
        v_func(
            "nextafter",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                Value::Float(py_nextafter(
                    py_to_float_value(&args[0]),
                    py_to_float_value(&args[1]),
                ))
            }),
        ),
    );
    attrs.insert(
        "fmod".into(),
        v_func(
            "fmod",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let (x, y) = (py_to_float_value(&args[0]), py_to_float_value(&args[1]));
                if y == 0.0 || x.is_infinite() {
                    py_raise("ValueError", "math domain error");
                }
                Value::Float(x % y)
            }),
        ),
    );
    attrs.insert(
        "remainder".into(),
        v_func(
            "remainder",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                Value::Float(py_remainder(
                    py_to_float_value(&args[0]),
                    py_to_float_value(&args[1]),
                ))
            }),
        ),
    );
    attrs.insert(
        "dist".into(),
        v_func(
            "dist",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let p = py_iter_items(&args[0]);
                let q = py_iter_items(&args[1]);
                if p.len() != q.len() {
                    py_raise(
                        "ValueError",
                        "both points must have the same number of dimensions",
                    );
                }
                let diffs: Vec<f64> = p
                    .iter()
                    .zip(q.iter())
                    .map(|(a, b)| py_to_float_value(a) - py_to_float_value(b))
                    .collect();
                Value::Float(py_hypot(&diffs))
            }),
        ),
    );
    attrs.insert(
        "prod".into(),
        v_func(
            "prod",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let mut result = kw_get(kw, "start").cloned().unwrap_or_else(|| v_int(1));
                for e in py_iter_items(&args[0]) {
                    result = py_bin_op("*", &result, &e);
                }
                result
            }),
        ),
    );
}
