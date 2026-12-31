// 📌 Decimal（十進数）の必要範囲
// 💡 値は neg × coeff × 10^exp（coeffは非負整数）
use crate::*;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicI64, Ordering as AtomicOrdering};

#[derive(Clone, Debug)]
pub struct DecimalData {
    pub neg: bool,
    pub coeff: BigInt,
    pub exp: i64,
    pub inf: bool,
    pub nan: bool,
}
#[derive(Debug)]
pub struct LocalContextData {
    pub prev_prec: Cell<i64>,
    pub is_global: bool,
}
pub static PY_DECIMAL_PREC: AtomicI64 = AtomicI64::new(28);
pub fn py_decimal_prec() -> i64 {
    PY_DECIMAL_PREC.load(AtomicOrdering::Relaxed)
}
pub fn py_set_decimal_prec(n: i64) {
    PY_DECIMAL_PREC.store(n, AtomicOrdering::Relaxed);
}

impl DecimalData {
    pub fn zero() -> Self {
        DecimalData {
            neg: false,
            coeff: BigInt::from_i64(0),
            exp: 0,
            inf: false,
            nan: false,
        }
    }
}
pub fn decimal_value(d: DecimalData) -> Value {
    Value::Decimal(Rc::new(d))
}
pub fn py_decimal_from_int(n: &BigInt) -> DecimalData {
    DecimalData {
        neg: py_big_sign(n) < 0,
        coeff: py_big_abs(n),
        exp: 0,
        inf: false,
        nan: false,
    }
}
pub fn py_decimal_from_float(f: f64) -> DecimalData {
    if f.is_nan() {
        return DecimalData {
            nan: true,
            ..DecimalData::zero()
        };
    }
    if f.is_infinite() {
        return DecimalData {
            inf: true,
            neg: f < 0.0,
            ..DecimalData::zero()
        };
    }
    // 💡 floatの正確な二進値を十進展開する
    if f == 0.0 {
        return DecimalData {
            neg: f.is_sign_negative(),
            ..DecimalData::zero()
        };
    }
    let bits = f.to_bits();
    let neg = bits >> 63 == 1;
    let raw_exp = ((bits >> 52) & 0x7ff) as i64;
    let (mantissa, e2) = if raw_exp == 0 {
        (bits & ((1u64 << 52) - 1), -1074i64)
    } else {
        (
            (bits & ((1u64 << 52) - 1)) | (1u64 << 52),
            raw_exp - 1023 - 52,
        )
    };
    let mut coeff = py_big_from_decimal_str(&mantissa.to_string());
    let mut exp = 0i64;
    if e2 >= 0 {
        for _ in 0..e2 {
            coeff = coeff.mul(&BigInt::from_i64(2));
        }
    } else {
        for _ in 0..-e2 {
            coeff = coeff.mul(&BigInt::from_i64(5));
            exp -= 1;
        }
    }
    DecimalData {
        neg,
        coeff,
        exp,
        inf: false,
        nan: false,
    }
}
pub fn py_decimal_from_string(s: &str) -> DecimalData {
    let t = s.trim().replace('_', "");
    let (neg, rest) = if let Some(r) = t.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = t.strip_prefix('+') {
        (false, r)
    } else {
        (false, t.as_str())
    };
    let lower = rest.to_lowercase();
    if lower == "inf" || lower == "infinity" {
        return DecimalData {
            inf: true,
            neg,
            ..DecimalData::zero()
        };
    }
    if lower == "nan" || lower.starts_with("snan") {
        return DecimalData {
            nan: true,
            neg,
            ..DecimalData::zero()
        };
    }
    let (mantissa, exp_part) = match rest.find(['e', 'E']) {
        Some(idx) => {
            let e: i64 = rest[idx + 1..]
                .parse()
                .unwrap_or_else(|_| py_raise("ValueError", "[<class 'decimal.ConversionSyntax'>]"));
            (&rest[..idx], e)
        }
        None => (rest, 0),
    };
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((a, b)) => (a, b),
        None => (mantissa, ""),
    };
    if int_part.is_empty() && frac_part.is_empty() {
        py_raise("ValueError", "[<class 'decimal.ConversionSyntax'>]");
    }
    if !int_part
        .chars()
        .chain(frac_part.chars())
        .all(|c| c.is_ascii_digit())
    {
        py_raise("ValueError", "[<class 'decimal.ConversionSyntax'>]");
    }
    let digits = format!("{}{}", int_part, frac_part);
    DecimalData {
        neg,
        coeff: py_big_from_decimal_str(&digits),
        exp: exp_part - frac_part.len() as i64,
        inf: false,
        nan: false,
    }
}
pub fn decimal_sign(d: &DecimalData) -> i8 {
    if d.nan || py_big_is_zero(&d.coeff) && !d.inf {
        0
    } else if d.neg {
        -1
    } else {
        1
    }
}
pub fn decimal_digits(d: &DecimalData) -> String {
    py_big_abs(&d.coeff).to_string()
}
pub fn decimal_adjusted(d: &DecimalData) -> i64 {
    if py_big_is_zero(&d.coeff) {
        0
    } else {
        d.exp + decimal_digits(d).len() as i64 - 1
    }
}
// 💡 PythonのDecimal.__str__（指数表記の閾値を含む）
pub fn decimal_to_string(d: &DecimalData) -> String {
    if d.nan {
        return "NaN".to_string();
    }
    if d.inf {
        return if d.neg {
            "-Infinity".into()
        } else {
            "Infinity".into()
        };
    }
    let sign = if d.neg { "-" } else { "" };
    let digits = decimal_digits(d);
    let adj = decimal_adjusted(d);
    if d.exp <= 0 && adj >= -6 {
        if d.exp == 0 {
            return format!("{}{}", sign, digits);
        }
        let point = digits.len() as i64 + d.exp;
        if point > 0 {
            return format!(
                "{}{}.{}",
                sign,
                &digits[..point as usize],
                &digits[point as usize..]
            );
        }
        return format!("{}0.{}{}", sign, "0".repeat((-point) as usize), digits);
    }
    let mant = if digits.len() > 1 {
        format!("{}.{}", &digits[..1], &digits[1..])
    } else {
        digits
    };
    format!(
        "{}{}E{}{}",
        sign,
        mant,
        if adj < 0 { "-" } else { "+" },
        adj.abs()
    )
}
pub fn decimal_repr(d: &DecimalData) -> String {
    format!("Decimal('{}')", decimal_to_string(d))
}
pub fn decimal_to_f64(d: &DecimalData) -> f64 {
    if d.nan {
        return f64::NAN;
    }
    if d.inf {
        return if d.neg {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    // 💡 文字列経由で最近接丸めに任せる
    decimal_to_string(d).parse::<f64>().unwrap_or(if d.neg {
        f64::NEG_INFINITY
    } else {
        f64::INFINITY
    })
}
pub fn decimal_negated_data(d: &DecimalData) -> DecimalData {
    DecimalData {
        neg: !d.neg,
        coeff: d.coeff.clone(),
        exp: d.exp,
        inf: d.inf,
        nan: d.nan,
    }
}
// 💡 符号反転したDecimal値（単項マイナス用）
pub fn decimal_negated(d: &DecimalData) -> Value {
    decimal_value(decimal_negated_data(d))
}
// 💡 float化（decimal_to_f64の別名、ops側の呼び名）
pub fn decimal_to_float(d: &DecimalData) -> f64 {
    decimal_to_f64(d)
}
pub fn decimal_normalized_key(d: &DecimalData) -> String {
    if d.nan {
        return "nan".into();
    }
    if d.inf {
        return if d.neg { "-inf".into() } else { "inf".into() };
    }
    let (num, den) = decimal_to_rat(d);
    if den.cmp_big(&BigInt::from_i64(1)) == Ordering::Equal {
        num.to_string()
    } else {
        format!("{}/{}", num, den)
    }
}
// 💡 有理数（分子, 分母>0、既約）
pub fn decimal_to_rat(d: &DecimalData) -> (BigInt, BigInt) {
    let mut num = d.coeff.clone();
    if d.neg {
        num = py_big_neg(&num);
    }
    let mut den = BigInt::from_i64(1);
    if d.exp >= 0 {
        num = num.mul(&py_big_pow10(d.exp as usize));
    } else {
        den = py_big_pow10((-d.exp) as usize);
    }
    let g = py_big_gcd(&num, &den);
    if !py_big_is_zero(&g) && g.cmp_big(&BigInt::from_i64(1)) != Ordering::Equal {
        num = num.divmod_trunc(&g).0;
        den = den.divmod_trunc(&g).0;
    }
    (num, den)
}
pub fn decimal_cmp(a: &DecimalData, b: &DecimalData) -> i32 {
    if a.nan || b.nan {
        py_raise("ValueError", "cannot compare NaN");
    }
    let rank = |d: &DecimalData| {
        if d.inf {
            if d.neg {
                -1
            } else {
                1
            }
        } else {
            0
        }
    };
    let (ra, rb) = (rank(a), rank(b));
    if ra != rb {
        return if ra < rb { -1 } else { 1 };
    }
    if ra != 0 {
        return 0;
    }
    let (an, ad) = decimal_to_rat(a);
    let (bn, bd) = decimal_to_rat(b);
    match an.mul(&bd).cmp_big(&bn.mul(&ad)) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
// 💡 Decimalと数値の比較（NaNは2、ops側の約束）
pub fn decimal_cmp_number(d: &DecimalData, v: &Value) -> i32 {
    if d.nan {
        return 2;
    }
    match v {
        Value::Decimal(o) => decimal_cmp(d, o),
        Value::Int(n) => decimal_cmp(d, &py_decimal_from_int(n)),
        Value::Bool(b) => decimal_cmp(
            d,
            &py_decimal_from_int(&BigInt::from_i64(if *b { 1 } else { 0 })),
        ),
        Value::Float(f) => {
            if f.is_nan() {
                2
            } else {
                decimal_cmp(d, &py_decimal_from_float(*f))
            }
        }
        _ => py_raise(
            "TypeError",
            &format!("cannot compare Decimal with {}", py_type_name(v)),
        ),
    }
}
fn decimal_from_signed(v: &BigInt, exp: i64) -> DecimalData {
    DecimalData {
        neg: py_big_sign(v) < 0,
        coeff: py_big_abs(v),
        exp,
        inf: false,
        nan: false,
    }
}
fn decimal_aligned(a: &DecimalData, b: &DecimalData) -> (BigInt, BigInt, i64) {
    let exp = a.exp.min(b.exp);
    let scale = |d: &DecimalData| {
        let mut v = d.coeff.clone();
        if d.exp > exp {
            v = v.mul(&py_big_pow10((d.exp - exp) as usize));
        }
        if d.neg {
            v = py_big_neg(&v);
        }
        v
    };
    (scale(a), scale(b), exp)
}
fn decimal_check_finite_op(a: &DecimalData, b: &DecimalData) -> Option<DecimalData> {
    if a.nan || b.nan {
        return Some(DecimalData {
            nan: true,
            ..DecimalData::zero()
        });
    }
    None
}
pub fn decimal_add(a: &DecimalData, b: &DecimalData) -> DecimalData {
    if let Some(d) = decimal_check_finite_op(a, b) {
        return d;
    }
    if a.inf || b.inf {
        if a.inf && b.inf && a.neg != b.neg {
            return DecimalData {
                nan: true,
                ..DecimalData::zero()
            };
        }
        return if a.inf { a.clone() } else { b.clone() };
    }
    let (x, y, exp) = decimal_aligned(a, b);
    decimal_from_signed(&x.add(&y), exp)
}
pub fn decimal_sub(a: &DecimalData, b: &DecimalData) -> DecimalData {
    decimal_add(a, &decimal_negated_data(b))
}
pub fn decimal_mul(a: &DecimalData, b: &DecimalData) -> DecimalData {
    if let Some(d) = decimal_check_finite_op(a, b) {
        return d;
    }
    if a.inf || b.inf {
        if py_big_is_zero(&a.coeff) && !a.inf || py_big_is_zero(&b.coeff) && !b.inf {
            return DecimalData {
                nan: true,
                ..DecimalData::zero()
            };
        }
        return DecimalData {
            inf: true,
            neg: a.neg != b.neg,
            ..DecimalData::zero()
        };
    }
    DecimalData {
        neg: a.neg != b.neg,
        coeff: a.coeff.mul(&b.coeff),
        exp: a.exp + b.exp,
        inf: false,
        nan: false,
    }
}
pub fn decimal_div(a: &DecimalData, b: &DecimalData) -> DecimalData {
    if let Some(d) = decimal_check_finite_op(a, b) {
        return d;
    }
    if !b.inf && py_big_is_zero(&b.coeff) {
        if !a.inf && py_big_is_zero(&a.coeff) {
            return DecimalData {
                nan: true,
                ..DecimalData::zero()
            };
        }
        py_raise("ValueError", "[<class 'decimal.DivisionByZero'>]");
    }
    if a.inf && b.inf {
        return DecimalData {
            nan: true,
            ..DecimalData::zero()
        };
    }
    if a.inf {
        return DecimalData {
            inf: true,
            neg: a.neg != b.neg,
            ..DecimalData::zero()
        };
    }
    if b.inf {
        return DecimalData {
            neg: a.neg != b.neg,
            ..DecimalData::zero()
        };
    }
    let (an, ad) = decimal_to_rat(a);
    let (bn, bd) = decimal_to_rat(b);
    let mut num = an.mul(&bd);
    let mut den = ad.mul(&bn);
    if py_big_sign(&den) < 0 {
        den = py_big_neg(&den);
        num = py_big_neg(&num);
    }
    let g = py_big_gcd(&num, &den);
    if g.cmp_big(&BigInt::from_i64(1)) == Ordering::Greater {
        num = num.divmod_trunc(&g).0;
        den = den.divmod_trunc(&g).0;
    }
    // 💡 分母が2と5だけなら有限展開
    let mut rest = den.clone();
    for p in [2i64, 5] {
        loop {
            let (q, r) = rest.divmod_trunc(&BigInt::from_i64(p));
            if !py_big_is_zero(&r) {
                break;
            }
            rest = q;
        }
    }
    if rest.cmp_big(&BigInt::from_i64(1)) == Ordering::Equal {
        let neg = py_big_sign(&num) < 0;
        let mut coeff = py_big_abs(&num);
        let mut d2 = den.clone();
        let mut exp = 0i64;
        while d2.cmp_big(&BigInt::from_i64(1)) == Ordering::Greater {
            let (q2, r2) = d2.divmod_trunc(&BigInt::from_i64(2));
            if py_big_is_zero(&r2) {
                d2 = q2;
                coeff = coeff.mul(&BigInt::from_i64(5));
            } else {
                d2 = d2.divmod_trunc(&BigInt::from_i64(5)).0;
                coeff = coeff.mul(&BigInt::from_i64(2));
            }
            exp -= 1;
        }
        while exp < 0 && !py_big_is_zero(&coeff) {
            let (q, r) = coeff.divmod_trunc(&BigInt::from_i64(10));
            if !py_big_is_zero(&r) {
                break;
            }
            coeff = q;
            exp += 1;
        }
        return DecimalData {
            neg,
            coeff,
            exp,
            inf: false,
            nan: false,
        };
    }
    // 💡 精度桁数へ最近接偶数丸め（長除算）
    let prec = py_decimal_prec().max(1) as usize;
    let neg = py_big_sign(&num) < 0;
    let num_abs = py_big_abs(&num);
    // 💡 指数を決める: num/den ≈ d.ddd × 10^adj
    let mut adj = num_abs.to_string().len() as i64 - den.to_string().len() as i64;
    // 💡 補正
    let cmp_at = |adj: i64| -> Ordering {
        if adj >= 0 {
            num_abs.cmp_big(&den.mul(&py_big_pow10(adj as usize)))
        } else {
            num_abs.mul(&py_big_pow10((-adj) as usize)).cmp_big(&den)
        }
    };
    while cmp_at(adj) == Ordering::Less {
        adj -= 1;
    }
    while cmp_at(adj + 1) != Ordering::Less {
        adj += 1;
    }
    let shift = prec as i64 - 1 - adj;
    let (scaled_num, scaled_den) = if shift >= 0 {
        (num_abs.mul(&py_big_pow10(shift as usize)), den.clone())
    } else {
        (num_abs.clone(), den.mul(&py_big_pow10((-shift) as usize)))
    };
    let (mut q, r) = scaled_num.divmod_trunc(&scaled_den);
    let twice = r.mul(&BigInt::from_i64(2));
    match twice.cmp_big(&scaled_den) {
        Ordering::Greater => q = q.add(&BigInt::from_i64(1)),
        Ordering::Equal => {
            if q.divmod_trunc(&BigInt::from_i64(2))
                .1
                .cmp_big(&BigInt::from_i64(0))
                != Ordering::Equal
            {
                q = q.add(&BigInt::from_i64(1));
            }
        }
        Ordering::Less => {}
    }
    DecimalData {
        neg,
        coeff: q,
        exp: adj - (prec as i64 - 1),
        inf: false,
        nan: false,
    }
}
pub fn decimal_quantize(d: &DecimalData, target: &DecimalData, rounding: &str) -> DecimalData {
    if d.nan || d.inf {
        py_raise("ValueError", "[<class 'decimal.InvalidOperation'>]");
    }
    if d.exp == target.exp {
        return d.clone();
    }
    if d.exp > target.exp {
        return DecimalData {
            neg: d.neg,
            coeff: d.coeff.mul(&py_big_pow10((d.exp - target.exp) as usize)),
            exp: target.exp,
            inf: false,
            nan: false,
        };
    }
    let div = py_big_pow10((target.exp - d.exp) as usize);
    let (mut q, rem) = d.coeff.divmod_trunc(&div);
    let half = div.divmod_trunc(&BigInt::from_i64(2)).0;
    let rem_nonzero = !py_big_is_zero(&rem);
    let round_up = match rounding {
        "ROUND_HALF_UP" | "" => rem_nonzero && rem.cmp_big(&half) != Ordering::Less,
        "ROUND_HALF_DOWN" => rem.cmp_big(&half) == Ordering::Greater,
        "ROUND_HALF_EVEN" => match rem.cmp_big(&half) {
            Ordering::Greater => true,
            Ordering::Equal => !py_big_is_zero(&q.divmod_trunc(&BigInt::from_i64(2)).1),
            Ordering::Less => false,
        },
        "ROUND_UP" => rem_nonzero,
        "ROUND_DOWN" => false,
        "ROUND_CEILING" => !d.neg && rem_nonzero,
        "ROUND_FLOOR" => d.neg && rem_nonzero,
        "ROUND_05UP" => {
            rem_nonzero && {
                let last = q.divmod_trunc(&BigInt::from_i64(10)).1;
                py_big_is_zero(&last) || last.cmp_big(&BigInt::from_i64(5)) == Ordering::Equal
            }
        }
        _ => py_raise(
            "ValueError",
            &format!("invalid rounding mode: {}", rounding),
        ),
    };
    if round_up {
        q = q.add(&BigInt::from_i64(1));
    }
    DecimalData {
        neg: d.neg,
        coeff: q,
        exp: target.exp,
        inf: false,
        nan: false,
    }
}
pub fn decimal_scaleb(d: &DecimalData, n: i64) -> DecimalData {
    DecimalData {
        exp: d.exp + n,
        ..d.clone()
    }
}
pub fn decimal_normalize(d: &DecimalData) -> DecimalData {
    if d.nan || d.inf {
        return d.clone();
    }
    let mut coeff = d.coeff.clone();
    let mut exp = d.exp;
    if py_big_is_zero(&coeff) {
        return DecimalData {
            neg: d.neg,
            coeff,
            exp: 0,
            inf: false,
            nan: false,
        };
    }
    loop {
        let (q, r) = coeff.divmod_trunc(&BigInt::from_i64(10));
        if !py_big_is_zero(&r) {
            break;
        }
        coeff = q;
        exp += 1;
    }
    DecimalData {
        neg: d.neg,
        coeff,
        exp,
        inf: false,
        nan: false,
    }
}
pub fn decimal_fixed(d: &DecimalData, prec: usize) -> String {
    let sign = if d.neg { "-" } else { "" };
    let mut digits = decimal_digits(d);
    if prec == 0 {
        return format!("{}{}", sign, digits);
    }
    while digits.len() <= prec {
        digits = format!("0{}", digits);
    }
    format!(
        "{}{}.{}",
        sign,
        &digits[..digits.len() - prec],
        &digits[digits.len() - prec..]
    )
}
// 💡 format(Decimal, spec) の必要範囲
pub fn decimal_format(d: &DecimalData, spec: &str) -> String {
    if spec.is_empty() {
        return decimal_to_string(d);
    }
    // 💡 末尾の型文字と精度だけを見る簡略解析（幅・埋めはops側想定）
    let (body, typ) = match spec.chars().last() {
        Some(c @ ('f' | 'F' | 'e' | 'E' | 'g' | 'G' | '%')) => (&spec[..spec.len() - 1], c),
        _ => (spec, '\0'),
    };
    let prec: Option<usize> = body.rsplit_once('.').and_then(|(_, p)| p.parse().ok());
    match typ {
        'f' | 'F' => {
            let p = prec.unwrap_or_else(|| (-d.exp).max(0) as usize);
            let q = decimal_quantize(
                d,
                &DecimalData {
                    coeff: BigInt::from_i64(1),
                    exp: -(p as i64),
                    ..DecimalData::zero()
                },
                "ROUND_HALF_EVEN",
            );
            decimal_fixed(&q, p)
        }
        '%' => {
            let p = prec.unwrap_or(6);
            let hundred = decimal_mul(d, &py_decimal_from_int(&BigInt::from_i64(100)));
            let q = decimal_quantize(
                &hundred,
                &DecimalData {
                    coeff: BigInt::from_i64(1),
                    exp: -(p as i64),
                    ..DecimalData::zero()
                },
                "ROUND_HALF_EVEN",
            );
            format!("{}%", decimal_fixed(&q, p))
        }
        'e' | 'E' => {
            let p = prec.unwrap_or(6);
            let s = format!("{:.*e}", p, decimal_to_f64(d));
            if typ == 'E' {
                s.to_uppercase()
            } else {
                s
            }
        }
        _ => decimal_to_string(d),
    }
}
// 📌 Decimal属性
pub fn decimal_attr(d: &Rc<DecimalData>, name: &str) -> Option<Value> {
    let d2 = d.clone();
    type DecimalMethod = Box<dyn Fn(&DecimalData, &[Value], &Kwargs) -> Value>;
    let method = |n: &'static str, f: DecimalMethod| -> Value {
        let dd = d2.clone();
        v_func(
            n,
            Rc::new(move |args: &[Value], kw: &Kwargs| f(&dd, args, kw)),
        )
    };
    Some(match name {
        "quantize" => method(
            "quantize",
            Box::new(|d, args, kw| {
                let target = match &args[0] {
                    Value::Decimal(t) => (**t).clone(),
                    _ => py_raise("TypeError", "quantize() argument must be Decimal"),
                };
                let rounding = kw_get(kw, "rounding")
                    .map(py_arg_str)
                    .unwrap_or_else(|| "ROUND_HALF_EVEN".to_string());
                decimal_value(decimal_quantize(d, &target, &rounding))
            }),
        ),
        "scaleb" => method(
            "scaleb",
            Box::new(|d, args, _kw| decimal_value(decimal_scaleb(d, py_to_i64_value(&args[0])))),
        ),
        "adjusted" => method(
            "adjusted",
            Box::new(|d, _args, _kw| v_int(decimal_adjusted(d))),
        ),
        "as_tuple" => method(
            "as_tuple",
            Box::new(|d, _args, _kw| {
                // 💡 PythonのDecimalTuple（namedtuple）互換で返す
                // 💡 digitsはNaNで空、Infinityで(0,)
                let digits: Vec<Value> = if d.nan {
                    vec![]
                } else if d.inf {
                    vec![v_int(0)]
                } else {
                    decimal_digits(d)
                        .chars()
                        .map(|c| v_int(c as i64 - '0' as i64))
                        .collect()
                };
                let exp_val = if d.nan {
                    v_str("n")
                } else if d.inf {
                    v_str("F")
                } else {
                    v_int(d.exp)
                };
                Value::NamedTuple(Rc::new(NamedTupleData {
                    type_name: "DecimalTuple".to_string(),
                    names: vec![
                        "sign".to_string(),
                        "digits".to_string(),
                        "exponent".to_string(),
                    ],
                    items: vec![v_int(if d.neg { 1 } else { 0 }), v_tuple(digits), exp_val],
                }))
            }),
        ),
        "as_integer_ratio" => method(
            "as_integer_ratio",
            Box::new(|d, _args, _kw| {
                if d.nan || d.inf {
                    py_raise(
                        "ValueError",
                        "cannot convert NaN or Infinity to integer ratio",
                    );
                }
                let (num, den) = decimal_to_rat(d);
                v_tuple(vec![Value::Int(Rc::new(num)), Value::Int(Rc::new(den))])
            }),
        ),
        "normalize" => method(
            "normalize",
            Box::new(|d, _args, _kw| decimal_value(decimal_normalize(d))),
        ),
        "is_finite" => method(
            "is_finite",
            Box::new(|d, _args, _kw| Value::Bool(!d.inf && !d.nan)),
        ),
        "is_infinite" => method("is_infinite", Box::new(|d, _args, _kw| Value::Bool(d.inf))),
        "is_nan" => method("is_nan", Box::new(|d, _args, _kw| Value::Bool(d.nan))),
        "is_zero" => method(
            "is_zero",
            Box::new(|d, _args, _kw| Value::Bool(!d.inf && py_big_is_zero(&d.coeff))),
        ),
        "copy_abs" => method(
            "copy_abs",
            Box::new(|d, _args, _kw| {
                decimal_value(DecimalData {
                    neg: false,
                    ..d.clone()
                })
            }),
        ),
        "copy_negate" => method(
            "copy_negate",
            Box::new(|d, _args, _kw| decimal_value(decimal_negated_data(d))),
        ),
        "to_integral_value" | "to_integral" => method(
            "to_integral_value",
            Box::new(|d, _args, kw| {
                let rounding = kw_get(kw, "rounding")
                    .map(py_arg_str)
                    .unwrap_or_else(|| "ROUND_HALF_EVEN".to_string());
                decimal_value(decimal_quantize(
                    d,
                    &DecimalData {
                        coeff: BigInt::from_i64(1),
                        ..DecimalData::zero()
                    },
                    &rounding,
                ))
            }),
        ),
        "sqrt" => method(
            "sqrt",
            Box::new(|d, _args, _kw| {
                decimal_value(py_decimal_from_string(&format!(
                    "{:.28e}",
                    decimal_to_f64(d).sqrt()
                )))
            }),
        ),
        "ln" => method(
            "ln",
            Box::new(|d, _args, _kw| {
                decimal_value(py_decimal_from_string(&format!(
                    "{:.28e}",
                    decimal_to_f64(d).ln()
                )))
            }),
        ),
        "log10" => method(
            "log10",
            Box::new(|d, _args, _kw| {
                decimal_value(py_decimal_from_string(&format!(
                    "{:.28e}",
                    decimal_to_f64(d).log10()
                )))
            }),
        ),
        "exp" => method(
            "exp",
            Box::new(|d, _args, _kw| {
                decimal_value(py_decimal_from_string(&format!(
                    "{:.28e}",
                    decimal_to_f64(d).exp()
                )))
            }),
        ),
        "fma" => method(
            "fma",
            Box::new(|d, args, _kw| {
                let other = match &args[0] {
                    Value::Decimal(o) => (**o).clone(),
                    _ => py_raise("TypeError", "fma() argument must be Decimal"),
                };
                let third = match &args[1] {
                    Value::Decimal(o) => (**o).clone(),
                    _ => py_raise("TypeError", "fma() argument must be Decimal"),
                };
                decimal_value(decimal_add(&decimal_mul(d, &other), &third))
            }),
        ),
        "remainder_near" => method(
            "remainder_near",
            Box::new(|d, args, _kw| {
                let other = match &args[0] {
                    Value::Decimal(o) => (**o).clone(),
                    _ => py_raise("TypeError", "argument must be Decimal"),
                };
                let q = decimal_div(d, &other);
                let qi = decimal_quantize(
                    &q,
                    &DecimalData {
                        coeff: BigInt::from_i64(1),
                        ..DecimalData::zero()
                    },
                    "ROUND_HALF_EVEN",
                );
                decimal_value(decimal_sub(d, &decimal_mul(&qi, &other)))
            }),
        ),
        _ => return None,
    })
}
// 📌 localcontext属性
pub fn local_context_attr(c: &Rc<LocalContextData>, name: &str) -> Option<Value> {
    match name {
        "prec" => Some(v_int(py_decimal_prec())),
        "__enter__" => {
            let c2 = c.clone();
            Some(v_func(
                "__enter__",
                Rc::new(move |_args: &[Value], _kw: &Kwargs| {
                    c2.prev_prec.set(py_decimal_prec());
                    Value::LocalContext(c2.clone())
                }),
            ))
        }
        "__exit__" => {
            let c2 = c.clone();
            Some(v_func(
                "__exit__",
                Rc::new(move |_args: &[Value], _kw: &Kwargs| {
                    if !c2.is_global {
                        py_set_decimal_prec(c2.prev_prec.get());
                    }
                    Value::Bool(false)
                }),
            ))
        }
        _ => None,
    }
}
pub fn py_set_local_context_prec(c: &LocalContextData, n: i64) {
    let _ = c;
    py_set_decimal_prec(n);
}
// 📌 difflib SequenceMatcher
pub fn py_seq_ratio(a: &str, b: &str) -> f64 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    // 💡 最長共通部分列（LCS）による近似（Go版pySeqRatio相当）
    let mut dp = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }
    2.0 * dp[a.len()][b.len()] as f64 / (a.len() + b.len()) as f64
}
pub fn seq_matcher_attr(m: &Rc<SeqMatcherData>, name: &str) -> Option<Value> {
    let m2 = m.clone();
    type SeqMatcherMethod = Box<dyn Fn(&SeqMatcherData, &[Value], &Kwargs) -> Value>;
    let method = |n: &'static str, f: SeqMatcherMethod| -> Value {
        let mm = m2.clone();
        v_func(
            n,
            Rc::new(move |args: &[Value], kw: &Kwargs| f(&mm, args, kw)),
        )
    };
    Some(match name {
        "ratio" => method(
            "ratio",
            Box::new(|m, _args, _kw| Value::Float(py_seq_ratio(&m.a.borrow(), &m.b.borrow()))),
        ),
        "quick_ratio" => method(
            "quick_ratio",
            Box::new(|m, _args, _kw| {
                let a = m.a.borrow().clone();
                let b = m.b.borrow().clone();
                let mut counts: HashMap<char, i64> = HashMap::new();
                for r in b.chars() {
                    *counts.entry(r).or_insert(0) += 1;
                }
                let mut matches = 0i64;
                for r in a.chars() {
                    if let Some(c) = counts.get_mut(&r) {
                        if *c > 0 {
                            *c -= 1;
                            matches += 1;
                        }
                    }
                }
                let total = a.chars().count() + b.chars().count();
                if total == 0 {
                    return Value::Float(1.0);
                }
                Value::Float(2.0 * matches as f64 / total as f64)
            }),
        ),
        "real_quick_ratio" => method(
            "real_quick_ratio",
            Box::new(|m, _args, _kw| {
                let la = m.a.borrow().chars().count();
                let lb = m.b.borrow().chars().count();
                if la + lb == 0 {
                    return Value::Float(1.0);
                }
                Value::Float(2.0 * la.min(lb) as f64 / (la + lb) as f64)
            }),
        ),
        "set_seqs" => method(
            "set_seqs",
            Box::new(|m, args, _kw| {
                if !args.is_empty() {
                    *m.a.borrow_mut() = py_str(&args[0]);
                }
                if args.len() > 1 {
                    *m.b.borrow_mut() = py_str(&args[1]);
                }
                Value::None
            }),
        ),
        "set_seq1" => method(
            "set_seq1",
            Box::new(|m, args, _kw| {
                if !args.is_empty() {
                    *m.a.borrow_mut() = py_str(&args[0]);
                }
                Value::None
            }),
        ),
        "set_seq2" => method(
            "set_seq2",
            Box::new(|m, args, _kw| {
                if !args.is_empty() {
                    *m.b.borrow_mut() = py_str(&args[0]);
                }
                Value::None
            }),
        ),
        "get_matching_blocks" => method(
            "get_matching_blocks",
            Box::new(|m, _args, _kw| {
                // 💡 簡略: 全体一致なら1ブロック
                let a = m.a.borrow().clone();
                let b = m.b.borrow().clone();
                if a == b {
                    v_list(vec![
                        v_tuple(vec![v_int(0), v_int(0), v_int(a.chars().count() as i64)]),
                        v_tuple(vec![
                            v_int(a.chars().count() as i64),
                            v_int(b.chars().count() as i64),
                            v_int(0),
                        ]),
                    ])
                } else {
                    v_list(vec![v_tuple(vec![
                        v_int(a.chars().count() as i64),
                        v_int(b.chars().count() as i64),
                        v_int(0),
                    ])])
                }
            }),
        ),
        "get_opcodes" => method(
            "get_opcodes",
            Box::new(|m, _args, _kw| {
                let a = m.a.borrow().clone();
                let b = m.b.borrow().clone();
                if a == b {
                    v_list(vec![v_tuple(vec![
                        v_str("equal"),
                        v_int(0),
                        v_int(a.chars().count() as i64),
                        v_int(0),
                        v_int(b.chars().count() as i64),
                    ])])
                } else {
                    v_list(vec![v_tuple(vec![
                        v_str("replace"),
                        v_int(0),
                        v_int(a.chars().count() as i64),
                        v_int(0),
                        v_int(b.chars().count() as i64),
                    ])])
                }
            }),
        ),
        _ => return None,
    })
}
// 📌 decimal / difflib モジュール登録
pub fn py_register_decimal_module(attrs: &mut HashMap<String, Value>) {
    for name in [
        "ROUND_HALF_UP",
        "ROUND_HALF_DOWN",
        "ROUND_HALF_EVEN",
        "ROUND_UP",
        "ROUND_DOWN",
        "ROUND_CEILING",
        "ROUND_FLOOR",
        "ROUND_05UP",
    ] {
        attrs.insert(name.into(), v_str_owned(name));
    }
    attrs.insert("DecimalTuple".into(), v_func("DecimalTuple", Rc::new(|args: &[Value], kw: &Kwargs| {
        // 💡 decimal.DecimalTuple(sign, digits, exponent)互換
        let get = |i: usize, name: &str| -> Value {
            match args.get(i).or_else(|| kw_get(kw, name)) {
                Some(v) => v.clone(),
                None => py_raise("TypeError", &format!("DecimalTuple.__new__() missing 1 required positional argument: '{}'", name)),
            }
        };
        Value::NamedTuple(Rc::new(NamedTupleData {
            type_name: "DecimalTuple".to_string(),
            names: vec!["sign".to_string(), "digits".to_string(), "exponent".to_string()],
            items: vec![get(0, "sign"), get(1, "digits"), get(2, "exponent")],
        }))
    })));
    attrs.insert(
        "Decimal".into(),
        v_func(
            "Decimal",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                if args.is_empty() {
                    return decimal_value(DecimalData::zero());
                }
                // 💡 as_tuple()の戻り値（DecimalTuple）をそのまま渡せるようにする
                let arg = match &args[0] {
                    Value::NamedTuple(nt) => v_tuple(nt.items.clone()),
                    v => v.clone(),
                };
                match &arg {
                    Value::Str(s) => decimal_value(py_decimal_from_string(s)),
                    Value::Int(n) => decimal_value(py_decimal_from_int(n)),
                    Value::Float(f) => decimal_value(py_decimal_from_float(*f)),
                    Value::Bool(b) => {
                        decimal_value(py_decimal_from_int(&BigInt::from_i64(if *b {
                            1
                        } else {
                            0
                        })))
                    }
                    Value::Decimal(d) => Value::Decimal(d.clone()),
                    Value::Tuple(items) => {
                        // 💡 (sign, digits, exponent)
                        let sign = py_to_i64_value(&items[0]);
                        let mut coeff = BigInt::from_i64(0);
                        for d in py_iter_items(&items[1]) {
                            coeff = coeff.mul(&BigInt::from_i64(10)).add(&py_to_big_value(&d));
                        }
                        let exp = match &items[2] {
                            Value::Str(s) if &**s == "n" => {
                                return decimal_value(DecimalData {
                                    nan: true,
                                    neg: sign != 0,
                                    ..DecimalData::zero()
                                })
                            }
                            Value::Str(s) if &**s == "F" => {
                                return decimal_value(DecimalData {
                                    inf: true,
                                    neg: sign != 0,
                                    ..DecimalData::zero()
                                })
                            }
                            v => py_to_i64_value(v),
                        };
                        decimal_value(DecimalData {
                            neg: sign != 0,
                            coeff,
                            exp,
                            inf: false,
                            nan: false,
                        })
                    }
                    v => py_raise(
                        "TypeError",
                        &format!(
                            "conversion from {} to Decimal is not supported",
                            py_type_name(v)
                        ),
                    ),
                }
            }),
        ),
    );
    attrs.insert(
        "localcontext".into(),
        v_func(
            "localcontext",
            Rc::new(|_args: &[Value], _kw: &Kwargs| {
                Value::LocalContext(Rc::new(LocalContextData {
                    prev_prec: Cell::new(py_decimal_prec()),
                    is_global: false,
                }))
            }),
        ),
    );
    attrs.insert(
        "getcontext".into(),
        v_func(
            "getcontext",
            Rc::new(|_args: &[Value], _kw: &Kwargs| {
                Value::LocalContext(Rc::new(LocalContextData {
                    prev_prec: Cell::new(py_decimal_prec()),
                    is_global: true,
                }))
            }),
        ),
    );
    attrs.insert(
        "setcontext".into(),
        v_func(
            "setcontext",
            Rc::new(|_args: &[Value], _kw: &Kwargs| Value::None),
        ),
    );
}
pub fn py_register_difflib_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "SequenceMatcher".into(),
        v_func(
            "SequenceMatcher",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let a = kw_get(kw, "a")
                    .map(py_str)
                    .or_else(|| args.get(1).map(py_str))
                    .unwrap_or_default();
                let b = kw_get(kw, "b")
                    .map(py_str)
                    .or_else(|| args.get(2).map(py_str))
                    .unwrap_or_default();
                Value::SeqMatcher(Rc::new(SeqMatcherData {
                    a: RefCell::new(a),
                    b: RefCell::new(b),
                }))
            }),
        ),
    );
    attrs.insert(
        "get_close_matches".into(),
        v_func(
            "get_close_matches",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let word = py_arg_str(&args[0]);
                let n = kw_get(kw, "n")
                    .map(|v| py_to_i64_value(v) as usize)
                    .or_else(|| args.get(2).map(|v| py_to_i64_value(v) as usize))
                    .unwrap_or(3);
                let cutoff = kw_get(kw, "cutoff")
                    .map(py_to_float_value)
                    .or_else(|| args.get(3).map(py_to_float_value))
                    .unwrap_or(0.6);
                let mut scored: Vec<(f64, String)> = py_iter_items(&args[1])
                    .into_iter()
                    .map(|e| {
                        let s = py_arg_str(&e);
                        (py_seq_ratio(&word, &s), s)
                    })
                    .filter(|(r, _)| *r >= cutoff)
                    .collect();
                scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
                v_list(
                    scored
                        .into_iter()
                        .take(n)
                        .map(|(_, s)| v_str_owned(&s))
                        .collect(),
                )
            }),
        ),
    );
    attrs.insert(
        "unified_diff".into(),
        v_func(
            "unified_diff",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let a: Vec<String> = py_iter_items(&args[0]).iter().map(py_str).collect();
                let b: Vec<String> = py_iter_items(&args[1]).iter().map(py_str).collect();
                let fromfile = kw_get(kw, "fromfile").map(py_arg_str).unwrap_or_default();
                let tofile = kw_get(kw, "tofile").map(py_arg_str).unwrap_or_default();
                let mut out: Vec<Value> = Vec::new();
                if a != b {
                    out.push(v_str_owned(&format!("--- {}\n", fromfile)));
                    out.push(v_str_owned(&format!("+++ {}\n", tofile)));
                    out.push(v_str_owned(&format!(
                        "@@ -1,{} +1,{} @@\n",
                        a.len(),
                        b.len()
                    )));
                    // 💡 LCSで差分行を出す簡略版
                    let mut dp = vec![vec![0usize; b.len() + 1]; a.len() + 1];
                    for i in (0..a.len()).rev() {
                        for j in (0..b.len()).rev() {
                            dp[i][j] = if a[i] == b[j] {
                                dp[i + 1][j + 1] + 1
                            } else {
                                dp[i + 1][j].max(dp[i][j + 1])
                            };
                        }
                    }
                    let (mut i, mut j) = (0, 0);
                    while i < a.len() && j < b.len() {
                        if a[i] == b[j] {
                            out.push(v_str_owned(&format!(" {}", a[i])));
                            i += 1;
                            j += 1;
                        } else if dp[i + 1][j] >= dp[i][j + 1] {
                            out.push(v_str_owned(&format!("-{}", a[i])));
                            i += 1;
                        } else {
                            out.push(v_str_owned(&format!("+{}", b[j])));
                            j += 1;
                        }
                    }
                    while i < a.len() {
                        out.push(v_str_owned(&format!("-{}", a[i])));
                        i += 1;
                    }
                    while j < b.len() {
                        out.push(v_str_owned(&format!("+{}", b[j])));
                        j += 1;
                    }
                }
                v_list(out)
            }),
        ),
    );
}
