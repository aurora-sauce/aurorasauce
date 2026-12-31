// 📌 Python版をRustへ移植するための値基盤
// 💡 生成コード（gen_*.rs）はPythonの値・例外・演算の意味を
// 💡 この基盤とランタイム（ops.rs等）のヘルパー経由で再現する
// 💡 標準ライブラリのみで、外部クレートは使わない

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

// 📌 高速ハッシュ（FxHash方式）
// 💡 標準のSipHashは短い識別子キーには重い。キー集合が生成コードの
// 💡 識別子・組み込み名など信頼できる範囲の表（globals・組み込み・
// 💡 例外クラス・モジュール）だけに使い、ユーザー辞書のキーは従来どおり
// 💡 SipHashのままにする（ハッシュ衝突攻撃の面を広げない）
#[derive(Default)]
pub struct FastHasher {
    hash: usize,
}

const FAST_SEED: usize = 0x51_7c_c1_b7_27_22_0a_95;

impl FastHasher {
    // 💡 1語分を取り込む
    #[inline]
    fn add(&mut self, word: usize) {
        self.hash = (self.hash.rotate_left(5) ^ word).wrapping_mul(FAST_SEED);
    }
}

impl Hasher for FastHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.hash as u64
    }

    #[inline]
    fn write(&mut self, mut bytes: &[u8]) {
        while bytes.len() >= 8 {
            self.add(usize::from_le_bytes(bytes[..8].try_into().unwrap()));
            bytes = &bytes[8..];
        }
        if bytes.len() >= 4 {
            self.add(u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize);
            bytes = &bytes[4..];
        }
        for &b in bytes {
            self.add(b as usize);
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.add(n as usize);
    }

    #[inline]
    fn write_u16(&mut self, n: u16) {
        self.add(n as usize);
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.add(n as usize);
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.add(n as usize);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.add(n);
    }

    #[inline]
    fn write_i64(&mut self, n: i64) {
        self.add(n as usize);
    }
}

// 💡 高速ハッシュのビルダー
pub type FastBuildHasher = BuildHasherDefault<FastHasher>;

// 💡 文字列の高速ハッシュ（キャッシュの添字用）
#[inline]
pub fn fast_hash_str(s: &str) -> usize {
    let mut hasher = FastHasher::default();
    hasher.write(s.as_bytes());
    hasher.add(s.len());
    hasher.hash
}

// 📌 文字列のインターン
// 💡 文字列リテラル・メソッド名・短い計算結果は同じ内容が何度も
// 💡 作られる。直接写像キャッシュ（1024件、内容照合つき）に当たれば
// 💡 Rcの参照カウント増加だけで済み、割当てと複写を避ける。
// 💡 保持は最大1024件で、衝突したら古い方を捨てるだけ（意味は不変）
thread_local! {
    static INTERNED: RefCell<Box<[Option<Rc<str>>; 1024]>> =
        RefCell::new(Box::new(std::array::from_fn(|_| None)));
}

// 💡 文字列をインターンする
pub fn intern_str(s: &str) -> Rc<str> {
    let h = fast_hash_str(s);
    let index = (h ^ (h >> 16)) & 1023;
    INTERNED.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(held) = &cache[index] {
            if &**held == s {
                return held.clone();
            }
        }
        let value: Rc<str> = Rc::from(s);
        cache[index] = Some(value.clone());
        value
    })
}

// 📌 任意精度整数
// 💡 符号と32ビット単位の大きさ（小さい桁が先）で表す
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigInt {
    pub sign: i8,
    pub mag: Vec<u32>,
}

impl BigInt {
    // 💡 0を作る
    pub fn zero() -> BigInt {
        BigInt {
            sign: 0,
            mag: Vec::new(),
        }
    }

    // 💡 64ビット整数から作る
    pub fn from_i64(v: i64) -> BigInt {
        if v == 0 {
            return BigInt::zero();
        }
        let mut mag = Vec::new();
        let mut x = v.unsigned_abs();
        while x > 0 {
            mag.push((x & 0xffff_ffff) as u32);
            x >>= 32;
        }
        BigInt {
            sign: if v < 0 { -1 } else { 1 },
            mag,
        }
    }

    // 💡 符号なし64ビットから作る
    pub fn from_u64(v: u64) -> BigInt {
        if v == 0 {
            return BigInt::zero();
        }
        let mut mag = vec![(v & 0xffff_ffff) as u32];
        if v >> 32 > 0 {
            mag.push((v >> 32) as u32);
        }
        BigInt { sign: 1, mag }
    }

    // 💡 128ビット整数から作る
    pub fn from_i128(v: i128) -> BigInt {
        if v == 0 {
            return BigInt::zero();
        }
        let mut mag = Vec::new();
        let mut x = v.unsigned_abs();
        while x > 0 {
            mag.push((x & 0xffff_ffff) as u32);
            x >>= 32;
        }
        BigInt {
            sign: if v < 0 { -1 } else { 1 },
            mag,
        }
    }

    // 💡 10進文字列から作る（不正ならNone）
    pub fn parse_decimal(s: &str) -> Option<BigInt> {
        let t = s.trim();
        if t.is_empty() {
            return None;
        }
        let (neg, digits) = if let Some(rest) = t.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = t.strip_prefix('+') {
            (false, rest)
        } else {
            (false, t)
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let mut result = BigInt::zero();
        for chunk in digits.as_bytes().chunks(9) {
            let text = std::str::from_utf8(chunk).ok()?;
            let scale = 10u32.pow(chunk.len() as u32);
            result = result.mul_small(scale).add_small(text.parse().ok()?);
        }
        if neg && result.sign != 0 {
            result.sign = -1;
        }
        Some(result)
    }

    // 💡 基数付き文字列から作る（2〜36、不正ならNone）
    pub fn from_str_radix(s: &str, radix: u32) -> Option<BigInt> {
        let t = s.trim();
        let (neg, digits) = if let Some(rest) = t.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = t.strip_prefix('+') {
            (false, rest)
        } else {
            (false, t)
        };
        if digits.is_empty() {
            return None;
        }
        let mut result = BigInt::zero();
        for ch in digits.chars() {
            let d = ch.to_digit(radix)?;
            result = result.mul_small(radix).add_small(d);
        }
        if neg && result.sign != 0 {
            result.sign = -1;
        }
        Some(result)
    }

    // 💡 正規化する（上位の0を取り除く）
    pub fn normalized(mut self) -> BigInt {
        while self.mag.last() == Some(&0) {
            self.mag.pop();
        }
        if self.mag.is_empty() {
            self.sign = 0;
        }
        self
    }

    // 💡 符号を返す（-1 / 0 / 1）
    pub fn signum(&self) -> i8 {
        self.sign
    }

    // 💡 0かどうか
    pub fn is_zero(&self) -> bool {
        self.sign == 0
    }

    // 💡 絶対値
    pub fn abs(&self) -> BigInt {
        BigInt {
            sign: if self.sign == 0 { 0 } else { 1 },
            mag: self.mag.clone(),
        }
    }

    // 💡 符号反転
    pub fn neg(&self) -> BigInt {
        BigInt {
            sign: -self.sign,
            mag: self.mag.clone(),
        }
    }

    // 💡 大きさだけの比較
    pub fn cmp_mag(&self, other: &BigInt) -> std::cmp::Ordering {
        use std::cmp::Ordering::*;
        if self.mag.len() != other.mag.len() {
            return self.mag.len().cmp(&other.mag.len());
        }
        for i in (0..self.mag.len()).rev() {
            if self.mag[i] != other.mag[i] {
                return self.mag[i].cmp(&other.mag[i]);
            }
        }
        Equal
    }

    // 💡 符号込みの比較
    pub fn cmp_big(&self, other: &BigInt) -> std::cmp::Ordering {
        use std::cmp::Ordering::*;
        if self.sign != other.sign {
            return self.sign.cmp(&other.sign);
        }
        if self.sign == 0 {
            return Equal;
        }
        let ord = self.cmp_mag(other);
        if self.sign < 0 {
            ord.reverse()
        } else {
            ord
        }
    }

    // 💡 大きさ同士の加算
    fn add_mag(&self, other: &BigInt) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.mag.len().max(other.mag.len()) + 1);
        let mut carry: u64 = 0;
        for i in 0..self.mag.len().max(other.mag.len()) {
            let a = *self.mag.get(i).unwrap_or(&0) as u64;
            let b = *other.mag.get(i).unwrap_or(&0) as u64;
            let sum = a + b + carry;
            out.push((sum & 0xffff_ffff) as u32);
            carry = sum >> 32;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        out
    }

    // 💡 大きさ同士の減算（self >= other前提）
    fn sub_mag(&self, other: &BigInt) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.mag.len());
        let mut borrow: i64 = 0;
        for i in 0..self.mag.len() {
            let a = self.mag[i] as i64;
            let b = *other.mag.get(i).unwrap_or(&0) as i64;
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += 1 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(diff as u32);
        }
        out
    }

    // 💡 加算
    pub fn add(&self, other: &BigInt) -> BigInt {
        use std::cmp::Ordering::*;
        if self.sign == 0 {
            return other.clone();
        }
        if other.sign == 0 {
            return self.clone();
        }
        if self.sign == other.sign {
            return BigInt {
                sign: self.sign,
                mag: self.add_mag(other),
            }
            .normalized();
        }
        match self.cmp_mag(other) {
            Equal => BigInt::zero(),
            Greater => BigInt {
                sign: self.sign,
                mag: self.sub_mag(other),
            }
            .normalized(),
            Less => BigInt {
                sign: other.sign,
                mag: other.sub_mag(self),
            }
            .normalized(),
        }
    }

    // 💡 減算
    pub fn sub(&self, other: &BigInt) -> BigInt {
        self.add(&other.neg())
    }

    // 💡 小さい数との乗算
    pub fn mul_small(&self, m: u32) -> BigInt {
        if self.sign == 0 || m == 0 {
            return BigInt::zero();
        }
        let mut out = Vec::with_capacity(self.mag.len() + 1);
        let mut carry: u64 = 0;
        for &digit in &self.mag {
            let prod = digit as u64 * m as u64 + carry;
            out.push((prod & 0xffff_ffff) as u32);
            carry = prod >> 32;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        BigInt {
            sign: self.sign,
            mag: out,
        }
        .normalized()
    }

    // 💡 小さい数の加算（符号は保つ、0なら正）
    pub fn add_small(&self, a: u32) -> BigInt {
        if a == 0 {
            return self.clone();
        }
        if self.sign == 0 {
            return BigInt::from_u64(a as u64);
        }
        if self.sign > 0 {
            let other = BigInt::from_u64(a as u64);
            return BigInt {
                sign: 1,
                mag: self.add_mag(&other),
            }
            .normalized();
        }
        self.add(&BigInt::from_u64(a as u64))
    }

    // 💡 乗算
    pub fn mul(&self, other: &BigInt) -> BigInt {
        if self.sign == 0 || other.sign == 0 {
            return BigInt::zero();
        }
        let mut out = vec![0u32; self.mag.len() + other.mag.len()];
        for (i, &a) in self.mag.iter().enumerate() {
            let mut carry: u64 = 0;
            for (j, &b) in other.mag.iter().enumerate() {
                let idx = i + j;
                let prod = a as u64 * b as u64 + out[idx] as u64 + carry;
                out[idx] = (prod & 0xffff_ffff) as u32;
                carry = prod >> 32;
            }
            let mut idx = i + other.mag.len();
            while carry > 0 {
                let sum = out[idx] as u64 + carry;
                out[idx] = (sum & 0xffff_ffff) as u32;
                carry = sum >> 32;
                idx += 1;
            }
        }
        BigInt {
            sign: self.sign * other.sign,
            mag: out,
        }
        .normalized()
    }

    // 💡 小さい数での除算（商と余り、符号はselfに合わせる）
    pub fn divmod_small(&self, d: u32) -> (BigInt, u32) {
        let mut out = vec![0u32; self.mag.len()];
        let mut rem: u64 = 0;
        for i in (0..self.mag.len()).rev() {
            let cur = (rem << 32) | self.mag[i] as u64;
            out[i] = (cur / d as u64) as u32;
            rem = cur % d as u64;
        }
        (
            BigInt {
                sign: self.sign,
                mag: out,
            }
            .normalized(),
            rem as u32,
        )
    }

    // 💡 大きさ同士の除算（商と余り、どちらも非負）
    fn divmod_mag(&self, other: &BigInt) -> (BigInt, BigInt) {
        use std::cmp::Ordering::*;
        if self.cmp_mag(other) == Less {
            return (BigInt::zero(), self.abs());
        }
        if other.mag.len() == 1 {
            let (q, r) = self.abs().divmod_small(other.mag[0]);
            return (q, BigInt::from_u64(r as u64));
        }
        // 💡 二分探索ではなく桁ごとの試し割り（Knuth Dの簡易版）
        let shift = other.mag.last().unwrap().leading_zeros();
        let divisor = other.abs().shl_bits(shift as usize);
        let dividend = self.abs().shl_bits(shift as usize);
        let n = divisor.mag.len();
        let m = dividend.mag.len() - n;
        let mut rem = dividend.mag.clone();
        rem.push(0);
        let mut quotient = vec![0u32; m + 1];
        let d_top = divisor.mag[n - 1] as u64;
        let d_next = divisor.mag[n - 2] as u64;
        for j in (0..=m).rev() {
            let hi = ((rem[j + n] as u64) << 32) | rem[j + n - 1] as u64;
            let mut qhat = hi / d_top;
            let mut rhat = hi % d_top;
            loop {
                if qhat >= (1 << 32) || qhat * d_next > ((rhat << 32) | rem[j + n - 2] as u64) {
                    qhat -= 1;
                    rhat += d_top;
                    if rhat < (1 << 32) {
                        continue;
                    }
                }
                break;
            }
            // 💡 rem[j..=j+n] -= qhat * divisor
            let mut borrow: i64 = 0;
            let mut carry: u64 = 0;
            for i in 0..n {
                let prod = qhat * divisor.mag[i] as u64 + carry;
                carry = prod >> 32;
                let sub = rem[j + i] as i64 - (prod & 0xffff_ffff) as i64 - borrow;
                if sub < 0 {
                    rem[j + i] = (sub + (1 << 32)) as u32;
                    borrow = 1;
                } else {
                    rem[j + i] = sub as u32;
                    borrow = 0;
                }
            }
            let sub = rem[j + n] as i64 - carry as i64 - borrow;
            if sub < 0 {
                rem[j + n] = (sub + (1 << 32)) as u32;
                // 💡 試し割りが1大きかったので戻す
                qhat -= 1;
                let mut carry2: u64 = 0;
                for i in 0..n {
                    let sum = rem[j + i] as u64 + divisor.mag[i] as u64 + carry2;
                    rem[j + i] = (sum & 0xffff_ffff) as u32;
                    carry2 = sum >> 32;
                }
                rem[j + n] = rem[j + n].wrapping_add(carry2 as u32);
            } else {
                rem[j + n] = sub as u32;
            }
            quotient[j] = qhat as u32;
        }
        let q = BigInt {
            sign: 1,
            mag: quotient,
        }
        .normalized();
        let r = BigInt { sign: 1, mag: rem }
            .normalized()
            .shr_bits(shift as usize);
        (q, r)
    }

    // 💡 切り捨て除算（商と余り）
    pub fn divmod_trunc(&self, other: &BigInt) -> (BigInt, BigInt) {
        let (mut q, mut r) = self.divmod_mag(other);
        if q.sign != 0 {
            q.sign = self.sign * other.sign;
        }
        if r.sign != 0 {
            r.sign = self.sign;
        }
        (q, r)
    }

    // 💡 床除算（Pythonの//と%）
    pub fn floor_divmod(&self, other: &BigInt) -> (BigInt, BigInt) {
        let (q, r) = self.divmod_trunc(other);
        if r.sign != 0 && r.sign != other.sign {
            (q.sub(&BigInt::from_i64(1)), r.add(other))
        } else {
            (q, r)
        }
    }

    // 💡 冪乗（指数は非負のBigInt）
    pub fn pow_big(&self, exp: &BigInt) -> BigInt {
        let mut result = BigInt::from_i64(1);
        let mut base = self.clone();
        let mut e = exp.clone();
        while e.sign > 0 {
            if e.mag[0] & 1 == 1 {
                result = result.mul(&base);
            }
            e = e.shr_bits(1);
            if e.sign > 0 {
                base = base.mul(&base);
            }
        }
        result
    }

    // 💡 ビット長
    pub fn bit_length(&self) -> usize {
        if self.sign == 0 {
            return 0;
        }
        let top = self.mag.last().unwrap();
        (self.mag.len() - 1) * 32 + (32 - top.leading_zeros() as usize)
    }

    // 💡 左シフト（ビット数）
    pub fn shl_bits(&self, bits: usize) -> BigInt {
        if self.sign == 0 {
            return BigInt::zero();
        }
        let words = bits / 32;
        let rest = bits % 32;
        let mut out = vec![0u32; words];
        if rest == 0 {
            out.extend_from_slice(&self.mag);
        } else {
            let mut carry: u32 = 0;
            for &digit in &self.mag {
                out.push((digit << rest) | carry);
                carry = digit >> (32 - rest);
            }
            if carry > 0 {
                out.push(carry);
            }
        }
        BigInt {
            sign: self.sign,
            mag: out,
        }
        .normalized()
    }

    // 💡 左シフト（別名）
    pub fn shl(&self, bits: usize) -> BigInt {
        self.shl_bits(bits)
    }

    // 💡 右シフト（別名）
    pub fn shr(&self, bits: usize) -> BigInt {
        self.shr_bits(bits)
    }

    // 💡 右シフト（床方向、Pythonの>>）
    pub fn shr_bits(&self, bits: usize) -> BigInt {
        if self.sign == 0 {
            return BigInt::zero();
        }
        if self.sign < 0 {
            // 💡 -x >> n == -((-x - 1) >> n) - 1
            let shifted = self.abs().sub(&BigInt::from_i64(1)).shr_bits(bits);
            return shifted.add(&BigInt::from_i64(1)).neg();
        }
        let words = bits / 32;
        let rest = bits % 32;
        if words >= self.mag.len() {
            return BigInt::zero();
        }
        let mut out = Vec::new();
        for i in words..self.mag.len() {
            let low = self.mag[i] >> rest;
            let high = if rest > 0 && i + 1 < self.mag.len() {
                self.mag[i + 1] << (32 - rest)
            } else {
                0
            };
            out.push(low | high);
        }
        BigInt { sign: 1, mag: out }.normalized()
    }

    // 💡 2の補数表現の桁を取り出す（ビット演算用）
    fn twos_complement(&self, len: usize) -> Vec<u32> {
        if self.sign >= 0 {
            let mut out = self.mag.clone();
            out.resize(len, 0);
            return out;
        }
        // 💡 -x = ~(|x| - 1)
        let minus_one = self.abs().sub(&BigInt::from_i64(1));
        let mut out: Vec<u32> = minus_one.mag.iter().map(|d| !d).collect();
        out.resize(len, u32::MAX);
        out
    }

    // 💡 2の補数表現から戻す
    fn from_twos_complement(digits: Vec<u32>, negative: bool) -> BigInt {
        if !negative {
            return BigInt {
                sign: 1,
                mag: digits,
            }
            .normalized();
        }
        let inverted: Vec<u32> = digits.iter().map(|d| !d).collect();
        let value = BigInt {
            sign: 1,
            mag: inverted,
        }
        .normalized();
        value.add(&BigInt::from_i64(1)).neg()
    }

    // 💡 ビット演算（op: & | ^）
    pub fn bit_op(&self, other: &BigInt, op: u8) -> BigInt {
        let len = self.mag.len().max(other.mag.len()) + 1;
        let a = self.twos_complement(len);
        let b = other.twos_complement(len);
        let out: Vec<u32> = a
            .iter()
            .zip(b.iter())
            .map(|(x, y)| match op {
                b'&' => x & y,
                b'|' => x | y,
                _ => x ^ y,
            })
            .collect();
        let negative = match op {
            b'&' => self.sign < 0 && other.sign < 0,
            b'|' => self.sign < 0 || other.sign < 0,
            _ => (self.sign < 0) != (other.sign < 0),
        };
        BigInt::from_twos_complement(out, negative)
    }

    // 💡 ビットAND
    pub fn bit_and(&self, other: &BigInt) -> BigInt {
        self.bit_op(other, b'&')
    }

    // 💡 ビットOR
    pub fn bit_or(&self, other: &BigInt) -> BigInt {
        self.bit_op(other, b'|')
    }

    // 💡 ビットXOR
    pub fn bit_xor(&self, other: &BigInt) -> BigInt {
        self.bit_op(other, b'^')
    }

    // 💡 ビット反転（~x == -x - 1）
    pub fn bit_not(&self) -> BigInt {
        self.neg().sub(&BigInt::from_i64(1))
    }

    // 💡 最大公約数（非負）
    pub fn gcd(&self, other: &BigInt) -> BigInt {
        let mut a = self.abs();
        let mut b = other.abs();
        while b.sign != 0 {
            let (_, r) = a.divmod_mag(&b);
            a = b;
            b = r;
        }
        a
    }

    // 💡 基数付き文字列（2〜36、小文字）
    pub fn to_string_radix(&self, radix: u32) -> String {
        if self.sign == 0 {
            return "0".to_string();
        }
        let mut digits: Vec<char> = Vec::new();
        let mut current = self.abs();
        while current.sign != 0 {
            let (q, r) = current.divmod_small(radix);
            digits.push(char::from_digit(r, radix).unwrap());
            current = q;
        }
        let mut out = String::new();
        if self.sign < 0 {
            out.push('-');
        }
        out.extend(digits.iter().rev());
        out
    }

    // 💡 floatへ変換（丸めは最近接偶数）
    pub fn to_f64(&self) -> f64 {
        if self.sign == 0 {
            return 0.0;
        }
        let bits = self.bit_length();
        let (mantissa, exp) = if bits <= 53 {
            let mut value: u64 = 0;
            for i in (0..self.mag.len()).rev() {
                value = (value << 32) | self.mag[i] as u64;
            }
            (value as f64, 0i32)
        } else {
            let shift = bits - 53;
            let top = self.abs().shr_bits(shift);
            let mut value: u64 = 0;
            for i in (0..top.mag.len()).rev() {
                value = (value << 32) | top.mag[i] as u64;
            }
            // 💡 切り捨て分で丸める
            let rest = self.abs().sub(&top.shl_bits(shift));
            let half = BigInt::from_i64(1).shl_bits(shift - 1);
            let round_up = match rest.cmp_big(&half) {
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Equal => value & 1 == 1,
                std::cmp::Ordering::Less => false,
            };
            if round_up {
                value += 1;
            }
            (value as f64, shift as i32)
        };
        let result = mantissa * 2f64.powi(exp);
        if self.sign < 0 {
            -result
        } else {
            result
        }
    }

    // 💡 i64へ変換（範囲外はNone）
    pub fn to_i64(&self) -> Option<i64> {
        if self.bit_length() > 63 {
            if self.sign < 0 && self.abs() == BigInt::from_u64(1 << 63) {
                return Some(i64::MIN);
            }
            return None;
        }
        let mut value: u64 = 0;
        for i in (0..self.mag.len()).rev() {
            value = (value << 32) | self.mag[i] as u64;
        }
        if self.sign < 0 {
            Some((value as i64).wrapping_neg())
        } else {
            Some(value as i64)
        }
    }

    // 💡 usizeへ変換（範囲外・負はNone）
    pub fn to_usize(&self) -> Option<usize> {
        if self.sign < 0 || self.bit_length() > 64 {
            return None;
        }
        let mut value: u64 = 0;
        for i in (0..self.mag.len()).rev() {
            value = (value << 32) | self.mag[i] as u64;
        }
        usize::try_from(value).ok()
    }

    // 💡 バイト列へ変換（big/little、符号付き可）
    pub fn to_bytes(&self, length: usize, little: bool, signed: bool) -> Option<Vec<u8>> {
        let mut bytes = vec![0u8; length];
        if self.sign >= 0 {
            let mag_bytes = self.mag_bytes();
            if mag_bytes.len() > length {
                return None;
            }
            if signed && length > 0 && mag_bytes.len() == length && mag_bytes[0] & 0x80 != 0 {
                return None;
            }
            let offset = length - mag_bytes.len();
            bytes[offset..].copy_from_slice(&mag_bytes);
        } else {
            if !signed {
                return None;
            }
            // 💡 2の補数で埋める
            let value = BigInt::from_i64(1).shl_bits(length * 8).add(self);
            if value.sign < 0 {
                return None;
            }
            let mag_bytes = value.mag_bytes();
            if mag_bytes.len() > length {
                return None;
            }
            let offset = length - mag_bytes.len();
            bytes[offset..].copy_from_slice(&mag_bytes);
            if length > 0 && bytes[0] & 0x80 == 0 {
                return None;
            }
        }
        if little {
            bytes.reverse();
        }
        Some(bytes)
    }

    // 💡 大きさのバイト列（big endian）
    fn mag_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for i in (0..self.mag.len()).rev() {
            let digit = self.mag[i];
            let start = if i == self.mag.len() - 1 {
                (digit.leading_zeros() / 8) as usize
            } else {
                0
            };
            for j in (start..4).rev() {
                out.push((digit >> (j * 8)) as u8);
            }
        }
        out
    }

    // 💡 バイト列から作る
    pub fn from_bytes(bytes: &[u8], little: bool, signed: bool) -> BigInt {
        let ordered: Vec<u8> = if little {
            bytes.iter().rev().copied().collect()
        } else {
            bytes.to_vec()
        };
        let mut result = BigInt::zero();
        for &b in &ordered {
            result = result.mul_small(256).add_small(b as u32);
        }
        if signed && !ordered.is_empty() && ordered[0] & 0x80 != 0 {
            result = result.sub(&BigInt::from_i64(1).shl_bits(ordered.len() * 8));
        }
        result
    }
}

impl std::fmt::Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sign == 0 {
            return f.write_str("0");
        }
        let mut chunks: Vec<u32> = Vec::new();
        let mut current = self.abs();
        while current.sign != 0 {
            let (q, r) = current.divmod_small(1_000_000_000);
            chunks.push(r);
            current = q;
        }
        if self.sign < 0 {
            f.write_str("-")?;
        }
        for (i, chunk) in chunks.iter().rev().enumerate() {
            if i == 0 {
                write!(f, "{chunk}")?;
            } else {
                write!(f, "{chunk:09}")?;
            }
        }
        Ok(())
    }
}

// 📌 値の型（Pythonの型に対応）
#[derive(Clone)]
pub enum Value {
    None,
    Bool(bool),
    Int(Rc<BigInt>),
    Float(f64),
    Str(Rc<str>),
    Bytes(Rc<[u8]>),
    ByteArray(Rc<RefCell<Vec<u8>>>),
    List(Rc<RefCell<Vec<Value>>>),
    Tuple(Rc<Vec<Value>>),
    Dict(Rc<RefCell<DictData>>),
    Set(Rc<RefCell<SetData>>),
    Range(Rc<RangeData>),
    Slice(Rc<SliceData>),
    Func(Rc<FuncData>),
    Class(Rc<ClassData>),
    Obj(Rc<RefCell<ObjData>>),
    Type(Rc<str>),
    Module(Rc<RefCell<ModuleData>>),
    Super(Rc<SuperData>),
    Iter(Rc<RefCell<dyn FnMut() -> Option<Value>>>),
    Decimal(Rc<crate::decimal::DecimalData>),
    DateTime(Rc<crate::datetime::DateTimeData>),
    Delta(Rc<crate::datetime::DeltaData>),
    Path(Rc<str>),
    File(Rc<RefCell<crate::pathfile::FileData>>),
    Pattern(Rc<crate::rex::PatternData>),
    Match(Rc<crate::rex::MatchData>),
    NamedTuple(Rc<NamedTupleData>),
    DictView(Rc<DictViewData>),
    HashObj(Rc<RefCell<crate::hashx::HashData>>),
    HmacObj(Rc<RefCell<crate::hashx::HmacData>>),
    CsvReader(Rc<RefCell<crate::jsonx::CsvReaderData>>),
    CsvWriter(Rc<RefCell<crate::jsonx::CsvWriterData>>),
    ArgParser(Rc<RefCell<crate::argparse::ArgParserData>>),
    Namespace(Rc<RefCell<crate::argparse::NamespaceData>>),
    Stat(Rc<crate::pathfile::StatData>),
    TimeTuple(Rc<Vec<Value>>),
    LocalContext(Rc<crate::decimal::LocalContextData>),
    SeqMatcher(Rc<crate::hashx::SeqMatcherData>),
    Ellipsis,
    NotImplemented,
    Unbound,
    NoDefault,
}

// 💡 例外をpanic_anyで運ぶためSend扱いにする
// 💡 実際には単一スレッド（専用スレッド内）でのみ使う
unsafe impl Send for Value {}
unsafe impl Send for Signal {}

// 💡 辞書（挿入順のキーと識別子表）
pub struct DictData {
    pub keys: Vec<Value>,
    pub vals: HashMap<String, Value>,
    pub version: u64,
}

// 💡 集合（挿入順の要素と識別子表）
pub struct SetData {
    pub items: Vec<Value>,
    pub set: HashSet<String>,
    pub frozen: bool,
}

// 💡 range
pub struct RangeData {
    pub start: BigInt,
    pub stop: BigInt,
    pub step: BigInt,
}

// 💡 slice
pub struct SliceData {
    pub start: Value,
    pub stop: Value,
    pub step: Value,
}

// 💡 キーワード引数
pub type Kwargs = Vec<(String, Value)>;

// 💡 キーワード引数を引く
#[inline]
pub fn kw_get<'a>(kwargs: &'a Kwargs, name: &str) -> Option<&'a Value> {
    kwargs.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v)
}

thread_local! {
    static EMPTY_KW: Kwargs = const { Vec::new() };
}

// 💡 キーワード引数なし呼び出しで空Vecを共有する
#[inline]
pub fn with_empty_kw<R>(f: impl FnOnce(&Kwargs) -> R) -> R {
    EMPTY_KW.with(f)
}

// 💡 関数
pub type PyFunc = Rc<dyn Fn(&[Value], &Kwargs) -> Value>;
pub type PyMethodFunc = Rc<dyn Fn(Value, &[Value], &Kwargs) -> Value>;
type GlobalsCache = Box<[Option<(Rc<str>, u64, Value)>; 512]>;
pub struct FuncData {
    pub name: Rc<str>,
    pub func: PyFunc,
}

// 💡 メソッド（instance / static / class）
pub struct MethodData {
    // 💡 "instance" / "static" / "class" の静的文字列のみ
    pub kind: &'static str,
    pub func: PyMethodFunc,
}

impl Clone for MethodData {
    fn clone(&self) -> Self {
        MethodData {
            kind: self.kind,
            func: self.func.clone(),
        }
    }
}

// 💡 クラス
pub struct ClassData {
    pub name: String,
    pub bases: Vec<Rc<ClassData>>,
    pub methods: RefCell<HashMap<String, MethodData>>,
    pub class_vars: Rc<RefCell<HashMap<String, Value>>>,
    pub dataclass_fields: RefCell<Vec<String>>,
    pub frozen: std::cell::Cell<bool>,
    pub builtin: Option<String>,
}

// 💡 インスタンス
pub struct ObjData {
    pub class: Rc<ClassData>,
    pub fields: HashMap<String, Value>,
}

// 💡 モジュール
pub struct ModuleData {
    pub name: String,
    pub attrs: HashMap<String, Value>,
}

// 💡 super()
pub struct SuperData {
    pub class: Rc<ClassData>,
    pub self_value: Value,
}

// 💡 名前付きタプル（stat結果など）
pub struct NamedTupleData {
    pub type_name: String,
    pub names: Vec<String>,
    pub items: Vec<Value>,
}

// 💡 辞書ビュー（keys / values / items）
pub struct DictViewData {
    pub dict: Rc<RefCell<DictData>>,
    // 💡 "keys" / "values" / "items" の静的文字列のみ
    pub kind: &'static str,
}

// 📌 値のコンストラクタ
#[inline]
pub fn v_none() -> Value {
    Value::None
}
#[inline]
pub fn v_bool(b: bool) -> Value {
    Value::Bool(b)
}

// 📌 小さい整数のキャッシュ
// 💡 リテラル・添字・長さなど小さい整数は頻出する。CPythonと同様に
// 💡 -16〜1024を共有し、BigIntの割当て（Rc＋桁Vec）を避ける。
// 💡 BigIntは不変として扱うため共有しても意味は変わらない
thread_local! {
    static SMALL_INTS: RefCell<Box<[Option<Value>; 1041]>> =
        RefCell::new(Box::new(std::array::from_fn(|_| None)));
}

pub fn v_int(v: i64) -> Value {
    if (-16..=1024).contains(&v) {
        return SMALL_INTS.with(|cache| {
            let mut cache = cache.borrow_mut();
            let slot = &mut cache[(v + 16) as usize];
            if slot.is_none() {
                *slot = Some(Value::Int(Rc::new(BigInt::from_i64(v))));
            }
            slot.clone().unwrap()
        });
    }
    Value::Int(Rc::new(BigInt::from_i64(v)))
}
pub fn v_int_big(v: BigInt) -> Value {
    Value::Int(Rc::new(v))
}
pub fn v_int_str(s: &str) -> Value {
    match BigInt::parse_decimal(s) {
        Some(n) => v_int_big(n),
        None => crate::py_raise(
            "ValueError",
            &format!(
                "invalid literal for int() with base 10: {}",
                crate::py_str_repr(s)
            ),
        ),
    }
}
#[inline]
pub fn v_float(f: f64) -> Value {
    Value::Float(f)
}
pub fn v_str(s: &'static str) -> Value {
    Value::Str(intern_str(s))
}
pub fn v_string(s: String) -> Value {
    // 💡 短い文字列（1文字・識別子など）はインターンで共有し、
    // 💡 長い文字列はStringの割当てをそのままRcへ移して複写を避ける
    if s.len() <= 16 {
        Value::Str(intern_str(&s))
    } else {
        Value::Str(Rc::from(s.into_boxed_str()))
    }
}
#[inline]
pub fn v_str_slice(s: &str) -> Value {
    if s.is_empty() {
        v_str("")
    } else if s.len() <= 16 {
        Value::Str(intern_str(s))
    } else {
        Value::Str(Rc::from(s))
    }
}
pub fn v_bytes(data: Vec<u8>) -> Value {
    // 💡 Vecの割当てをそのままRcへ移して複写を避ける
    Value::Bytes(Rc::from(data.into_boxed_slice()))
}
pub fn v_list(items: Vec<Value>) -> Value {
    Value::List(Rc::new(RefCell::new(items)))
}
pub fn v_tuple(items: Vec<Value>) -> Value {
    Value::Tuple(Rc::new(items))
}
pub fn v_dict() -> Value {
    Value::Dict(Rc::new(RefCell::new(DictData {
        keys: Vec::new(),
        vals: HashMap::new(),
        version: 0,
    })))
}
pub fn v_set(frozen: bool) -> Value {
    Value::Set(Rc::new(RefCell::new(SetData {
        items: Vec::new(),
        set: HashSet::new(),
        frozen,
    })))
}
#[inline]
pub fn v_unbound() -> Value {
    Value::Unbound
}
#[inline]
pub fn v_no_default() -> Value {
    Value::NoDefault
}

impl Value {
    // 💡 文字列として読む
    #[inline]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    // 💡 Noneかどうか
    #[inline]
    pub fn is_none(&self) -> bool {
        matches!(self, Value::None)
    }

    // 💡 未束縛かどうか
    #[inline]
    pub fn is_unbound(&self) -> bool {
        matches!(self, Value::Unbound)
    }
}

// 📌 ローカル変数のセル
// 💡 クロージャから共有できるよう、生成コードのローカルは
// 💡 すべてセル経由で読み書きする
pub type Cell = Rc<RefCell<Value>>;

// 💡 セルを作る
pub fn cell(value: Value) -> Cell {
    Rc::new(RefCell::new(value))
}

// 💡 セルを読む（未束縛はエラー）
#[inline]
pub fn cell_load(cell: &Cell, name: &str) -> Value {
    let borrowed = cell.borrow();
    if borrowed.is_unbound() {
        drop(borrowed);
        crate::py_raise(
            "UnboundLocalError",
            &format!(
                "cannot access local variable '{}' where it is not associated with a value",
                name
            ),
        );
    }
    borrowed.clone()
}

// 💡 セルへ書く
#[inline]
pub fn cell_store(cell: &Cell, value: Value) {
    *cell.borrow_mut() = value;
}

// 📌 制御シグナル（return / break / continue）
// 💡 例外とは別にpanic_anyで運ぶ
pub enum Signal {
    Return(Value),
    Break,
    Continue,
}

// 💡 returnを投げる
pub fn signal_return(value: Value) -> ! {
    std::panic::panic_any(Signal::Return(value))
}
// 💡 breakを投げる
pub fn signal_break() -> ! {
    std::panic::panic_any(Signal::Break)
}
// 💡 continueを投げる
pub fn signal_continue() -> ! {
    std::panic::panic_any(Signal::Continue)
}

// 📌 モジュールグローバル表
// 💡 生成コードのモジュール変数はここへ置く。参照は生成コードの
// 💡 随所（式の評価ごと）に現れるため、直接写像キャッシュ（512件、
// 💡 キー内容照合つき）を前に置く。g_setのたびに世代を進めて
// 💡 キャッシュを無効化するので、書き換え後の参照も正しい
struct GlobalsState {
    table: HashMap<String, Value, FastBuildHasher>,
    generation: u64,
    cache: GlobalsCache,
}

thread_local! {
    static GLOBALS: RefCell<GlobalsState> = RefCell::new(GlobalsState {
        table: HashMap::default(),
        generation: 0,
        cache: Box::new(std::array::from_fn(|_| None)),
    });
}

// 💡 グローバルを読む（無ければUnbound）
pub fn g_get(key: &str) -> Value {
    let h = fast_hash_str(key);
    let index = (h ^ (h >> 16)) & 511;
    GLOBALS.with(|g| {
        let mut g = g.borrow_mut();
        if let Some((held, generation, value)) = &g.cache[index] {
            if *generation == g.generation && &**held == key {
                return value.clone();
            }
        }
        let value = g.table.get(key).cloned().unwrap_or(Value::Unbound);
        let generation = g.generation;
        g.cache[index] = Some((intern_str(key), generation, value.clone()));
        value
    })
}

// 💡 グローバルへ書く
pub fn g_set(key: &str, value: Value) {
    GLOBALS.with(|g| {
        let mut g = g.borrow_mut();
        g.table.insert(key.to_string(), value);
        g.generation += 1;
    });
}
