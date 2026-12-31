// 📌 ハッシュ（hashlib / hmac相当、BLAKE2含む）
// 💡 stdに無いためMD5/SHA1/SHA2/SHA3/BLAKE2を自前実装する
use crate::*;
use std::rc::Rc;

// 💡 difflib.SequenceMatcherの保持データ（実体はdecimal.rsのseq_matcher_attr）
#[derive(Debug)]
pub struct SeqMatcherData {
    pub a: RefCell<String>,
    pub b: RefCell<String>,
}
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Debug)]
pub struct HashData {
    pub name: String,
    pub data: Vec<u8>,
}
#[derive(Debug)]
pub struct HmacData {
    pub key: Vec<u8>,
    pub msg: Vec<u8>,
    pub name: String,
}
pub fn py_normalize_hash_name(name: &str) -> String {
    name.to_lowercase().replace('-', "_")
}
pub fn py_hash_digest(name: &str, data: &[u8], length: usize) -> Vec<u8> {
    match py_normalize_hash_name(name).as_str() {
        "md5" => py_md5(data),
        "sha1" => py_sha1(data),
        "sha224" => py_sha256_family(data, true),
        "sha256" => py_sha256_family(data, false),
        "sha384" => py_sha512_family(data, 384),
        "sha512" => py_sha512_family(data, 512),
        "sha512_224" => py_sha512_family(data, 224),
        "sha512_256" => py_sha512_family(data, 256),
        "sha3_224" => py_sha3(data, 224),
        "sha3_256" => py_sha3(data, 256),
        "sha3_384" => py_sha3(data, 384),
        "sha3_512" => py_sha3(data, 512),
        "shake_128" => py_shake(data, 128, length),
        "shake_256" => py_shake(data, 256, length),
        "blake2b" => py_blake2(data, if length > 0 { length } else { 64 }, true),
        "blake2s" => py_blake2(data, if length > 0 { length } else { 32 }, false),
        _ => py_raise("ValueError", &format!("unsupported hash type {}", name)),
    }
}
pub fn py_hash_digest_size(name: &str) -> usize {
    match py_normalize_hash_name(name).as_str() {
        "md5" => 16,
        "sha1" => 20,
        "sha224" | "sha3_224" | "sha512_224" => 28,
        "sha256" | "sha3_256" | "sha512_256" | "blake2s" => 32,
        "sha384" | "sha3_384" => 48,
        "sha512" | "sha3_512" | "blake2b" => 64,
        _ => 0,
    }
}
pub fn py_hash_block_size(name: &str) -> usize {
    match py_normalize_hash_name(name).as_str() {
        "sha384" | "sha512" | "sha3_384" | "sha3_512" | "blake2b" | "sha512_224" | "sha512_256" => {
            128
        }
        "sha3_224" => 144,
        "sha3_256" => 136,
        "shake_128" => 168,
        "shake_256" => 136,
        _ => 64,
    }
}
pub fn py_hex_encode(data: &[u8]) -> String {
    data.iter().map(|b| format!("{:02x}", b)).collect()
}
pub fn py_hex_decode(s: &[u8]) -> Vec<u8> {
    let clean: Vec<u8> = s
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if !clean.len().is_multiple_of(2) {
        py_raise("ValueError", "Odd-length string");
    }
    let val = |c: u8| -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => py_raise("ValueError", "Non-hexadecimal digit found"),
        }
    };
    clean
        .chunks_exact(2)
        .map(|c| val(c[0]) << 4 | val(c[1]))
        .collect()
}
// 📌 MD5
pub fn py_md5(data: &[u8]) -> Vec<u8> {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks_exact(64) {
        let m: Vec<u32> = chunk
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for (i, &shift) in S.iter().enumerate() {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let k = ((i as f64 + 1.0).sin().abs() * 4294967296.0).floor() as u32;
            let tmp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(k)
                    .wrapping_add(m[g])
                    .rotate_left(shift),
            );
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = Vec::new();
    for v in [a0, b0, c0, d0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}
// 📌 SHA1
pub fn py_sha1(data: &[u8]) -> Vec<u8> {
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut h = [
        0x67452301u32,
        0xEFCDAB89,
        0x98BADCFE,
        0x10325476,
        0xC3D2E1F0,
    ];
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = Vec::new();
    for v in h {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out
}
// 📌 SHA-256系
const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];
pub fn py_sha256_family(data: &[u8], is224: bool) -> Vec<u8> {
    let mut h: [u32; 8] = if is224 {
        [
            0xc1059ed8, 0x367cd507, 0x3070dd17, 0xf70e5939, 0xffc00b31, 0x68581511, 0x64f98fa7,
            0xbefa4fa4,
        ]
    } else {
        [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ]
    };
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    let mut out = Vec::new();
    for v in h {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.truncate(if is224 { 28 } else { 32 });
    out
}
// 📌 SHA-512系
const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];
pub fn py_sha512_family(data: &[u8], bits: usize) -> Vec<u8> {
    let mut h: [u64; 8] = match bits {
        384 => [
            0xcbbb9d5dc1059ed8,
            0x629a292a367cd507,
            0x9159015a3070dd17,
            0x152fecd8f70e5939,
            0x67332667ffc00b31,
            0x8eb44a8768581511,
            0xdb0c2e0d64f98fa7,
            0x47b5481dbefa4fa4,
        ],
        224 => [
            0x8c3d37c819544da2,
            0x73e1996689dcd4d6,
            0x1dfab7ae32ff9c82,
            0x679dd514582f9fcf,
            0x0f6d2b697bd44da8,
            0x77e36f7304c48942,
            0x3f9d85a86a1d36c8,
            0x1112e6ad91d692a1,
        ],
        256 => [
            0x22312194fc2bf72c,
            0x9f555fa3c84c64c2,
            0x2393b86b6f53b151,
            0x963877195940eabd,
            0x96283ee2a88effe3,
            0xbe5e1e2553863992,
            0x2b0199fc2c85b8aa,
            0x0eb72ddc81c52ca2,
        ],
        _ => [
            0x6a09e667f3bcc908,
            0xbb67ae8584caa73b,
            0x3c6ef372fe94f82b,
            0xa54ff53a5f1d36f1,
            0x510e527fade682d1,
            0x9b05688c2b3e6c1f,
            0x1f83d9abfb41bd6b,
            0x5be0cd19137e2179,
        ],
    };
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u128).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 128 != 112 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(128) {
        let mut w = [0u64; 80];
        for i in 0..16 {
            w[i] = u64::from_be_bytes(chunk[i * 8..i * 8 + 8].try_into().unwrap());
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA512_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    let mut out = Vec::new();
    for v in h {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.truncate(bits / 8);
    out
}
// 📌 SHA3 / SHAKE（Keccak-f1600）
const KECCAK_RC: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];
const KECCAK_RHO: [u32; 25] = [
    0, 1, 62, 28, 27, 36, 44, 6, 55, 20, 3, 10, 43, 25, 39, 41, 45, 15, 21, 8, 18, 2, 61, 56, 14,
];
const KECCAK_PI: [usize; 25] = [
    0, 10, 20, 5, 15, 16, 1, 11, 21, 6, 7, 17, 2, 12, 22, 23, 8, 18, 3, 13, 14, 24, 9, 19, 4,
];
fn keccak_f(state: &mut [u64; 25]) {
    for rc in KECCAK_RC {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        let mut d = [0u64; 5];
        for x in 0..5 {
            d[x] = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
        }
        for x in 0..5 {
            for y in 0..5 {
                state[x + 5 * y] ^= d[x];
            }
        }
        let mut b = [0u64; 25];
        for i in 0..25 {
            b[KECCAK_PI[i]] = state[i].rotate_left(KECCAK_RHO[i]);
        }
        for x in 0..5 {
            for y in 0..5 {
                state[x + 5 * y] =
                    b[x + 5 * y] ^ (!b[(x + 1) % 5 + 5 * y] & b[(x + 2) % 5 + 5 * y]);
            }
        }
        state[0] ^= rc;
    }
}
fn keccak(data: &[u8], rate: usize, suffix: u8, out_len: usize) -> Vec<u8> {
    let mut state = [0u64; 25];
    let mut msg = data.to_vec();
    msg.push(suffix);
    while msg.len() % rate != rate - 1 {
        msg.push(0);
    }
    msg.push(0x80);
    for chunk in msg.chunks_exact(rate) {
        for (i, lane) in chunk.chunks_exact(8).enumerate() {
            state[i] ^= u64::from_le_bytes(lane.try_into().unwrap());
        }
        keccak_f(&mut state);
    }
    let mut out = Vec::new();
    while out.len() < out_len {
        for lane in state.iter().take(rate / 8) {
            out.extend_from_slice(&lane.to_le_bytes());
            if out.len() >= out_len {
                break;
            }
        }
        if out.len() < out_len {
            keccak_f(&mut state);
        }
    }
    out.truncate(out_len);
    out
}
pub fn py_sha3(data: &[u8], bits: usize) -> Vec<u8> {
    let rate = 200 - bits / 4;
    keccak(data, rate, 0x06, bits / 8)
}
pub fn py_shake(data: &[u8], bits: usize, out_len: usize) -> Vec<u8> {
    let rate = if bits == 128 { 168 } else { 136 };
    keccak(data, rate, 0x1f, out_len)
}
// 📌 BLAKE2（RFC 7693）
const BLAKE2_IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];
const BLAKE2_SIGMA: [[usize; 16]; 12] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
];
pub fn py_blake2(data: &[u8], out_len: usize, is_b: bool) -> Vec<u8> {
    if is_b {
        py_blake2b(data, out_len)
    } else {
        py_blake2s(data, out_len)
    }
}
pub fn py_blake2b(data: &[u8], out_len: usize) -> Vec<u8> {
    let mut h = BLAKE2_IV;
    h[0] ^= 0x01010000 ^ (out_len as u64);
    let compress = |h: &mut [u64; 8], block: &[u8], count: u128, last: bool| {
        let mut m = [0u64; 16];
        for i in 0..16 {
            m[i] = u64::from_le_bytes(block[i * 8..i * 8 + 8].try_into().unwrap());
        }
        let mut v = [0u64; 16];
        v[..8].copy_from_slice(h);
        v[8..].copy_from_slice(&BLAKE2_IV);
        v[12] ^= count as u64;
        v[13] ^= (count >> 64) as u64;
        if last {
            v[14] = !v[14];
        }
        fn g(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize, x: u64, y: u64) {
            v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
            v[d] = (v[d] ^ v[a]).rotate_right(32);
            v[c] = v[c].wrapping_add(v[d]);
            v[b] = (v[b] ^ v[c]).rotate_right(24);
            v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
            v[d] = (v[d] ^ v[a]).rotate_right(16);
            v[c] = v[c].wrapping_add(v[d]);
            v[b] = (v[b] ^ v[c]).rotate_right(63);
        }
        for s in &BLAKE2_SIGMA[..12] {
            g(&mut v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
            g(&mut v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
            g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
            g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
            g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
            g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
            g(&mut v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
            g(&mut v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
        }
        for i in 0..8 {
            h[i] ^= v[i] ^ v[i + 8];
        }
    };
    let mut offset = 0usize;
    if data.len() > 128 {
        while data.len() - offset > 128 {
            compress(
                &mut h,
                &data[offset..offset + 128],
                (offset + 128) as u128,
                false,
            );
            offset += 128;
        }
    }
    let mut block = [0u8; 128];
    let rest = &data[offset..];
    block[..rest.len()].copy_from_slice(rest);
    compress(&mut h, &block, data.len() as u128, true);
    let mut out = Vec::new();
    for v in h {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.truncate(out_len);
    out
}
pub fn py_blake2s(data: &[u8], out_len: usize) -> Vec<u8> {
    let iv: [u32; 8] = [
        0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB,
        0x5BE0CD19,
    ];
    let mut h = iv;
    h[0] ^= 0x01010000 ^ (out_len as u32);
    let compress = |h: &mut [u32; 8], block: &[u8], count: u64, last: bool| {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        let mut v = [0u32; 16];
        v[..8].copy_from_slice(h);
        v[8..].copy_from_slice(&iv);
        v[12] ^= count as u32;
        v[13] ^= (count >> 32) as u32;
        if last {
            v[14] = !v[14];
        }
        fn g(v: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, x: u32, y: u32) {
            v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
            v[d] = (v[d] ^ v[a]).rotate_right(16);
            v[c] = v[c].wrapping_add(v[d]);
            v[b] = (v[b] ^ v[c]).rotate_right(12);
            v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
            v[d] = (v[d] ^ v[a]).rotate_right(8);
            v[c] = v[c].wrapping_add(v[d]);
            v[b] = (v[b] ^ v[c]).rotate_right(7);
        }
        for s in &BLAKE2_SIGMA[..10] {
            g(&mut v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
            g(&mut v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
            g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
            g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
            g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
            g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
            g(&mut v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
            g(&mut v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
        }
        for i in 0..8 {
            h[i] ^= v[i] ^ v[i + 8];
        }
    };
    let mut offset = 0usize;
    if data.len() > 64 {
        while data.len() - offset > 64 {
            compress(
                &mut h,
                &data[offset..offset + 64],
                (offset + 64) as u64,
                false,
            );
            offset += 64;
        }
    }
    let mut block = [0u8; 64];
    let rest = &data[offset..];
    block[..rest.len()].copy_from_slice(rest);
    compress(&mut h, &block, data.len() as u64, true);
    let mut out = Vec::new();
    for v in h {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.truncate(out_len);
    out
}
// 📌 HMAC / PBKDF2
pub fn py_hmac_digest(key: &[u8], msg: &[u8], name: &str) -> Vec<u8> {
    let block_size = py_hash_block_size(name);
    let key_owned;
    let key = if key.len() > block_size {
        key_owned = py_hash_digest(name, key, 0);
        &key_owned
    } else {
        key
    };
    let mut ipad = vec![0x36u8; block_size];
    let mut opad = vec![0x5cu8; block_size];
    for i in 0..key.len() {
        ipad[i] ^= key[i];
        opad[i] ^= key[i];
    }
    ipad.extend_from_slice(msg);
    let inner = py_hash_digest(name, &ipad, 0);
    opad.extend_from_slice(&inner);
    py_hash_digest(name, &opad, 0)
}
pub fn py_pbkdf2(
    name: &str,
    password: &[u8],
    salt: &[u8],
    iterations: usize,
    dklen: usize,
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut block = 1u32;
    while out.len() < dklen {
        let mut msg = salt.to_vec();
        msg.extend_from_slice(&block.to_be_bytes());
        let mut u = py_hmac_digest(password, &msg, name);
        let mut t = u.clone();
        for _ in 1..iterations {
            u = py_hmac_digest(password, &u, name);
            for j in 0..t.len() {
                t[j] ^= u[j];
            }
        }
        out.extend_from_slice(&t);
        block += 1;
    }
    out.truncate(dklen);
    out
}
// 📌 CRC32 / Adler32
pub fn py_crc32(data: &[u8], init: u32) -> u32 {
    let mut crc = !init;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB88320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}
pub fn py_adler32(data: &[u8], init: u32) -> u32 {
    let mut a = init & 0xffff;
    let mut b = (init >> 16) & 0xffff;
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
// 📌 zlib（圧縮はLZ77＋固定ハフマンdeflate、展開はinflate実装）
// 💡 zlib本体（C実装）とバイト単位では一致しないが、deflateとして
// 正しく、標準のzlibで展開できる。圧縮できない区間は格納ブロックへ
// 倒すため、入力より大きく膨らむことはない（ヘッダ等の数バイト除く）。
pub fn py_zlib_error(msg: &str) -> ! {
    // 💡 zlib.errorはException派生（ValueErrorではない）。登録側と
    // 同じ共有クラスを使い、except zlib.errorで捕捉できるようにする
    let class = py_shared_exc_class("zlib.error", "error", "Exception");
    py_raise_value(py_new_exc(&class, &[v_string(msg.to_string())]))
}
const DEFLATE_LEN_BASE: [usize; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const DEFLATE_LEN_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DEFLATE_DIST_BASE: [usize; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DEFLATE_DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
// 💡 固定ハフマンのリテラル/長さ符号（RFC 1951 3.2.6）
fn deflate_fixed_lit_code(sym: usize) -> (u32, u32) {
    match sym {
        0..=143 => (0x30 + sym as u32, 8),
        144..=255 => (0x190 + (sym - 144) as u32, 9),
        256..=279 => ((sym - 256) as u32, 7),
        _ => (0xc0 + (sym - 280) as u32, 8),
    }
}
struct BitWriter {
    out: Vec<u8>,
    acc: u32,
    nbits: u32,
}
impl BitWriter {
    fn new() -> Self {
        BitWriter {
            out: Vec::new(),
            acc: 0,
            nbits: 0,
        }
    }
    // 💡 下位ビットから詰める（ブロックヘッダ・拡張ビット用）
    fn bits(&mut self, value: u32, n: u32) {
        if n == 0 {
            return;
        }
        self.acc |= value << self.nbits;
        self.nbits += n;
        while self.nbits >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.nbits -= 8;
        }
    }
    // 💡 ハフマン符号は上位ビットから書くため反転して詰める
    fn huff(&mut self, code: u32, n: u32) {
        self.bits(code.reverse_bits() >> (32 - n), n);
    }
    fn align(&mut self) {
        if self.nbits > 0 {
            self.out.push(self.acc as u8);
            self.acc = 0;
            self.nbits = 0;
        }
    }
}
// 💡 LZ77トークン（リテラル、または長さ/距離の一致）
#[derive(Clone, Copy)]
enum DeflateToken {
    Literal(u8),
    Match { len: usize, dist: usize },
}
fn deflate_token_bits(token: &DeflateToken) -> usize {
    match *token {
        DeflateToken::Literal(b) => deflate_fixed_lit_code(b as usize).1 as usize,
        DeflateToken::Match { len, dist } => {
            let li = (0..29)
                .rev()
                .find(|&i| DEFLATE_LEN_BASE[i] <= len)
                .unwrap_or(0);
            let di = (0..30)
                .rev()
                .find(|&i| DEFLATE_DIST_BASE[i] <= dist)
                .unwrap_or(0);
            deflate_fixed_lit_code(257 + li).1 as usize
                + DEFLATE_LEN_EXTRA[li] as usize
                + 5
                + DEFLATE_DIST_EXTRA[di] as usize
        }
    }
}
// 💡 3バイト列のハッシュ（ハッシュチェーン用）
fn deflate_hash3(data: &[u8], pos: usize) -> usize {
    let v = ((data[pos] as u32) << 16) | ((data[pos + 1] as u32) << 8) | data[pos + 2] as u32;
    ((v.wrapping_mul(0x9e3779b1)) >> 17) as usize & 0x7fff
}
// 💡 data[start..end]をトークン化する。head/prevは全体で共有し、
// 区間をまたいだ距離参照（最大32768）も使えるようにする
fn deflate_tokenize(
    data: &[u8],
    start: usize,
    end: usize,
    head: &mut [i32],
    prev: &mut [i32],
    max_chain: usize,
    lazy: bool,
) -> Vec<DeflateToken> {
    let mut tokens = Vec::new();
    // 💡 位置posから始まる最長一致を探す（戻り値は長さと距離）
    let find_match = |pos: usize, head: &[i32], prev: &[i32]| -> (usize, usize) {
        if pos + 3 > end {
            return (0, 0);
        }
        let max_len = (end - pos).min(258);
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        let mut cand = head[deflate_hash3(data, pos)];
        let mut chain = 0usize;
        while cand >= 0 && chain < max_chain {
            let cand_pos = cand as usize;
            if pos - cand_pos > 32768 {
                break;
            }
            // 💡 現在の最長を超えられる見込みがある候補だけ伸ばす
            if best_len == 0
                || (best_len < max_len && data[cand_pos + best_len] == data[pos + best_len])
            {
                let mut len = 0usize;
                while len < max_len && data[cand_pos + len] == data[pos + len] {
                    len += 1;
                }
                if len >= 3 && len > best_len {
                    best_len = len;
                    best_dist = pos - cand_pos;
                    if len >= max_len {
                        break;
                    }
                }
            }
            cand = prev[cand_pos];
            chain += 1;
        }
        (best_len, best_dist)
    };
    let insert = |pos: usize, head: &mut [i32], prev: &mut [i32]| {
        if pos + 3 <= data.len() {
            let h = deflate_hash3(data, pos);
            prev[pos] = head[h];
            head[h] = pos as i32;
        }
    };
    let mut pos = start;
    while pos < end {
        let (len, dist) = find_match(pos, head, prev);
        if len >= 3 {
            // 💡 遅延評価: 次の位置でより長い一致が取れるならリテラルを1つ出す
            if lazy && len < 258 && pos + 1 < end {
                insert(pos, head, prev);
                let (next_len, _) = find_match(pos + 1, head, prev);
                if next_len > len {
                    tokens.push(DeflateToken::Literal(data[pos]));
                    pos += 1;
                    continue;
                }
                // 💡 一致を採用する。途中位置も辞書へ入れて次へ進む
                tokens.push(DeflateToken::Match { len, dist });
                for p in pos + 1..pos + len {
                    insert(p, head, prev);
                }
                pos += len;
                continue;
            }
            tokens.push(DeflateToken::Match { len, dist });
            for p in pos..pos + len {
                insert(p, head, prev);
            }
            pos += len;
        } else {
            tokens.push(DeflateToken::Literal(data[pos]));
            insert(pos, head, prev);
            pos += 1;
        }
    }
    tokens
}
fn deflate_write_fixed_block(bw: &mut BitWriter, tokens: &[DeflateToken], last: bool) {
    bw.bits(if last { 1 } else { 0 }, 1);
    bw.bits(1, 2);
    for token in tokens {
        match *token {
            DeflateToken::Literal(b) => {
                let (code, n) = deflate_fixed_lit_code(b as usize);
                bw.huff(code, n);
            }
            DeflateToken::Match { len, dist } => {
                let li = (0..29)
                    .rev()
                    .find(|&i| DEFLATE_LEN_BASE[i] <= len)
                    .unwrap_or(0);
                let (code, n) = deflate_fixed_lit_code(257 + li);
                bw.huff(code, n);
                bw.bits((len - DEFLATE_LEN_BASE[li]) as u32, DEFLATE_LEN_EXTRA[li]);
                let di = (0..30)
                    .rev()
                    .find(|&i| DEFLATE_DIST_BASE[i] <= dist)
                    .unwrap_or(0);
                bw.huff(di as u32, 5);
                bw.bits(
                    (dist - DEFLATE_DIST_BASE[di]) as u32,
                    DEFLATE_DIST_EXTRA[di],
                );
            }
        }
    }
    let (code, n) = deflate_fixed_lit_code(256);
    bw.huff(code, n);
}
fn deflate_write_stored_block(bw: &mut BitWriter, chunk: &[u8], last: bool) {
    bw.bits(if last { 1 } else { 0 }, 1);
    bw.bits(0, 2);
    bw.align();
    let len = chunk.len() as u16;
    bw.out.extend_from_slice(&len.to_le_bytes());
    bw.out.extend_from_slice(&(!len).to_le_bytes());
    bw.out.extend_from_slice(chunk);
}
pub fn py_zlib_compress(data: &[u8]) -> Vec<u8> {
    py_zlib_compress_level(data, -1)
}
pub fn py_zlib_compress_level(data: &[u8], level: i64) -> Vec<u8> {
    if !(-1..=9).contains(&level) {
        py_zlib_error("Bad compression level");
    }
    let level = if level == -1 { 6 } else { level };
    // 💡 FLEVELは圧縮レベルの目安（展開側は参照しない）
    let header: [u8; 2] = match level {
        0 | 1 => [0x78, 0x01],
        2..=5 => [0x78, 0x5e],
        6 => [0x78, 0x9c],
        _ => [0x78, 0xda],
    };
    let mut out = header.to_vec();
    if level == 0 || data.is_empty() {
        let mut bw = BitWriter::new();
        if data.is_empty() && level > 0 {
            // 💡 空入力は固定ハフマンの空ブロック（zlibと同じ03 00）
            deflate_write_fixed_block(&mut bw, &[], true);
        } else if data.is_empty() {
            deflate_write_stored_block(&mut bw, &[], true);
        } else {
            let chunks: Vec<&[u8]> = data.chunks(65535).collect();
            for (i, chunk) in chunks.iter().enumerate() {
                deflate_write_stored_block(&mut bw, chunk, i + 1 == chunks.len());
            }
        }
        bw.align();
        out.extend_from_slice(&bw.out);
    } else {
        // 💡 レベルで探索量を変える（1: 浅く速く、9: 深く遅延評価あり）
        let (max_chain, lazy) = match level {
            1 => (4, false),
            2..=5 => (32, false),
            6 => (128, true),
            _ => (1024, true),
        };
        let mut head = vec![-1i32; 0x8000];
        let mut prev = vec![-1i32; data.len()];
        let mut bw = BitWriter::new();
        // 💡 区間ごとに固定ハフマンと格納の小さい方を選ぶ
        const SEGMENT: usize = 65535;
        let mut start = 0usize;
        while start < data.len() {
            let end = (start + SEGMENT).min(data.len());
            let last = end == data.len();
            let tokens = deflate_tokenize(data, start, end, &mut head, &mut prev, max_chain, lazy);
            let fixed_bits: usize = 3
                + tokens.iter().map(deflate_token_bits).sum::<usize>()
                + deflate_fixed_lit_code(256).1 as usize;
            // 💡 格納は整列パディング最大7ビット＋4バイトの長さ情報
            let stored_bits = 3 + 7 + 32 + (end - start) * 8;
            if fixed_bits < stored_bits {
                deflate_write_fixed_block(&mut bw, &tokens, last);
            } else {
                deflate_write_stored_block(&mut bw, &data[start..end], last);
            }
            start = end;
        }
        bw.align();
        out.extend_from_slice(&bw.out);
    }
    out.extend_from_slice(&py_adler32(data, 1).to_be_bytes());
    out
}
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit: u32,
}
impl<'a> BitReader<'a> {
    fn bits(&mut self, n: u32) -> u32 {
        let mut v = 0u32;
        for i in 0..n {
            if self.pos >= self.data.len() {
                py_zlib_error("Error -5 while decompressing data: incomplete or truncated stream");
            }
            let b = (self.data[self.pos] >> self.bit) & 1;
            v |= (b as u32) << i;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.pos += 1;
            }
        }
        v
    }
    fn align(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.pos += 1;
        }
    }
}
struct Huffman {
    // 💡 (コード長, コード) -> シンボル
    map: HashMap<(u32, u32), u16>,
    max_len: u32,
}
impl Huffman {
    fn new(lengths: &[u8]) -> Self {
        let max_len = *lengths.iter().max().unwrap_or(&0) as u32;
        let mut bl_count = vec![0u32; (max_len + 1) as usize];
        for &l in lengths {
            if l > 0 {
                bl_count[l as usize] += 1;
            }
        }
        let mut next_code = vec![0u32; (max_len + 1) as usize];
        let mut code = 0u32;
        for bits in 1..=max_len {
            code = (code + bl_count[(bits - 1) as usize]) << 1;
            next_code[bits as usize] = code;
        }
        let mut map = HashMap::new();
        for (sym, &l) in lengths.iter().enumerate() {
            if l > 0 {
                map.insert((l as u32, next_code[l as usize]), sym as u16);
                next_code[l as usize] += 1;
            }
        }
        Huffman { map, max_len }
    }
    fn decode(&self, br: &mut BitReader) -> u16 {
        let mut code = 0u32;
        for len in 1..=self.max_len {
            code = (code << 1) | br.bits(1);
            if let Some(&sym) = self.map.get(&(len, code)) {
                return sym;
            }
        }
        py_zlib_error("Error -3 while decompressing data: invalid code lengths set");
    }
}
pub fn py_inflate(data: &[u8]) -> Vec<u8> {
    py_inflate_consumed(data).0
}
// 💡 展開結果と、deflateストリームが消費したバイト数（末尾の
// パディングビットを含むバイトまで）を返す。zlib形式のadler32
// 位置特定と、後続バイト（無視される）の切り分けに使う
pub fn py_inflate_consumed(data: &[u8]) -> (Vec<u8>, usize) {
    const LEN_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    let mut br = BitReader {
        data,
        pos: 0,
        bit: 0,
    };
    let mut out: Vec<u8> = Vec::new();
    loop {
        let bfinal = br.bits(1);
        let btype = br.bits(2);
        match btype {
            0 => {
                br.align();
                if br.pos + 4 > data.len() {
                    py_zlib_error(
                        "Error -5 while decompressing data: incomplete or truncated stream",
                    );
                }
                let len = u16::from_le_bytes([data[br.pos], data[br.pos + 1]]) as usize;
                let nlen = u16::from_le_bytes([data[br.pos + 2], data[br.pos + 3]]) as usize;
                if len != (!nlen & 0xffff) {
                    py_zlib_error(
                        "Error -3 while decompressing data: invalid stored block lengths",
                    );
                }
                br.pos += 4;
                if br.pos + len > data.len() {
                    py_zlib_error(
                        "Error -5 while decompressing data: incomplete or truncated stream",
                    );
                }
                out.extend_from_slice(&data[br.pos..br.pos + len]);
                br.pos += len;
            }
            1 | 2 => {
                let (lit, dist) = if btype == 1 {
                    let mut lit_lengths = [0u8; 288];
                    for (i, l) in lit_lengths.iter_mut().enumerate() {
                        *l = match i {
                            0..=143 => 8,
                            144..=255 => 9,
                            256..=279 => 7,
                            _ => 8,
                        };
                    }
                    (Huffman::new(&lit_lengths), Huffman::new(&[5u8; 32]))
                } else {
                    let hlit = br.bits(5) as usize + 257;
                    let hdist = br.bits(5) as usize + 1;
                    let hclen = br.bits(4) as usize + 4;
                    const ORDER: [usize; 19] = [
                        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
                    ];
                    let mut code_lengths = [0u8; 19];
                    for i in 0..hclen {
                        code_lengths[ORDER[i]] = br.bits(3) as u8;
                    }
                    let code_huff = Huffman::new(&code_lengths);
                    let mut lengths: Vec<u8> = Vec::new();
                    while lengths.len() < hlit + hdist {
                        let sym = code_huff.decode(&mut br);
                        match sym {
                            0..=15 => lengths.push(sym as u8),
                            16 => {
                                let prev = *lengths.last().unwrap_or(&0);
                                let repeat = 3 + br.bits(2) as usize;
                                for _ in 0..repeat {
                                    lengths.push(prev);
                                }
                            }
                            17 => {
                                let repeat = 3 + br.bits(3) as usize;
                                lengths.resize(lengths.len() + repeat, 0);
                            }
                            _ => {
                                let repeat = 11 + br.bits(7) as usize;
                                lengths.resize(lengths.len() + repeat, 0);
                            }
                        }
                    }
                    if lengths.len() > hlit + hdist {
                        py_zlib_error(
                            "Error -3 while decompressing data: invalid bit length repeat",
                        );
                    }
                    (
                        Huffman::new(&lengths[..hlit]),
                        Huffman::new(&lengths[hlit..hlit + hdist]),
                    )
                };
                loop {
                    let sym = lit.decode(&mut br);
                    match sym {
                        0..=255 => out.push(sym as u8),
                        256 => break,
                        257..=285 => {
                            let idx = (sym - 257) as usize;
                            let length = LEN_BASE[idx] + br.bits(LEN_EXTRA[idx]) as usize;
                            let dist_sym = dist.decode(&mut br) as usize;
                            if dist_sym >= 30 {
                                py_zlib_error("Error -3 while decompressing data: invalid distance too far back");
                            }
                            let distance =
                                DIST_BASE[dist_sym] + br.bits(DIST_EXTRA[dist_sym]) as usize;
                            if distance > out.len() {
                                py_zlib_error("Error -3 while decompressing data: invalid distance too far back");
                            }
                            let start = out.len() - distance;
                            for i in 0..length {
                                let b = out[start + i];
                                out.push(b);
                            }
                        }
                        _ => py_zlib_error(
                            "Error -3 while decompressing data: invalid literal/length code",
                        ),
                    }
                }
            }
            _ => py_zlib_error("Error -3 while decompressing data: invalid block type"),
        }
        if bfinal == 1 {
            break;
        }
    }
    let consumed = if br.bit == 0 { br.pos } else { br.pos + 1 };
    (out, consumed)
}
pub fn py_zlib_decompress(data: &[u8]) -> Vec<u8> {
    py_zlib_decompress_wbits(data, 15)
}
pub fn py_zlib_decompress_wbits(data: &[u8], wbits: i64) -> Vec<u8> {
    // 💡 wbits: 8..15=zlib形式、-15..-8=生deflate、24..31=gzip形式、
    // 40..47=ヘッダから自動判定（CPythonの受け付け範囲に合わせる）
    let wbits = if (40..=47).contains(&wbits) {
        if data.len() >= 2 && data[0] == 0x1f && data[1] == 0x8b {
            31
        } else {
            15
        }
    } else {
        wbits
    };
    match wbits {
        -15..=-8 => py_inflate(data),
        8..=15 => {
            if data.len() < 2 {
                py_zlib_error("Error -5 while decompressing data: incomplete or truncated stream");
            }
            let cmf = data[0] as u32;
            let flg = data[1] as u32;
            if !(cmf << 8 | flg).is_multiple_of(31) || cmf & 0x0f != 8 {
                py_zlib_error("Error -3 while decompressing data: incorrect header check");
            }
            if flg & 0x20 != 0 {
                // 💡 プリセット辞書付きは未対応（zlibも辞書なしでは展開できない）
                py_zlib_error("Error -3 while decompressing data: incorrect header check");
            }
            let (out, consumed) = py_inflate_consumed(&data[2..]);
            let adler_pos = 2 + consumed;
            if adler_pos + 4 > data.len() {
                py_zlib_error("Error -5 while decompressing data: incomplete or truncated stream");
            }
            let expected = u32::from_be_bytes([
                data[adler_pos],
                data[adler_pos + 1],
                data[adler_pos + 2],
                data[adler_pos + 3],
            ]);
            if expected != py_adler32(&out, 1) {
                py_zlib_error("Error -3 while decompressing data: incorrect data check");
            }
            // 💡 ストリーム後の余分なバイトはzlib同様に無視する
            out
        }
        24..=31 => {
            // 💡 gzip: ヘッダ10バイト＋任意フィールド、末尾CRC32＋サイズ
            if data.len() < 18 || data[0] != 0x1f || data[1] != 0x8b || data[2] != 8 {
                py_zlib_error("Error -3 while decompressing data: incorrect header check");
            }
            let flg = data[3];
            let mut pos = 10usize;
            if flg & 0x04 != 0 {
                if pos + 2 > data.len() {
                    py_zlib_error(
                        "Error -5 while decompressing data: incomplete or truncated stream",
                    );
                }
                let xlen = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
                pos += 2 + xlen;
            }
            for flag in [0x08u8, 0x10] {
                if flg & flag != 0 {
                    while pos < data.len() && data[pos] != 0 {
                        pos += 1;
                    }
                    pos += 1;
                }
            }
            if flg & 0x02 != 0 {
                pos += 2;
            }
            if pos > data.len() {
                py_zlib_error("Error -5 while decompressing data: incomplete or truncated stream");
            }
            let (out, consumed) = py_inflate_consumed(&data[pos..]);
            let trailer = pos + consumed;
            if trailer + 8 > data.len() {
                py_zlib_error("Error -5 while decompressing data: incomplete or truncated stream");
            }
            let crc = u32::from_le_bytes([
                data[trailer],
                data[trailer + 1],
                data[trailer + 2],
                data[trailer + 3],
            ]);
            if crc != py_crc32(&out, 0) {
                py_zlib_error("Error -3 while decompressing data: incorrect data check");
            }
            out
        }
        _ => py_zlib_error("Invalid wbits value"),
    }
}
// 📌 base64系
const B64_STD: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const B64_URL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
pub fn py_b64_encode(data: &[u8], alphabet: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        out.push(alphabet[(b[0] >> 2) as usize]);
        out.push(alphabet[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize]);
        out.push(if chunk.len() > 1 {
            alphabet[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize]
        } else {
            b'='
        });
        out.push(if chunk.len() > 2 {
            alphabet[(b[2] & 63) as usize]
        } else {
            b'='
        });
    }
    out
}
pub fn py_b64_decode(data: &[u8], alphabet: &[u8], validate: bool) -> Vec<u8> {
    let clean: Vec<u8> = if validate {
        data.to_vec()
    } else {
        data.iter()
            .copied()
            .filter(|c| alphabet.contains(c) || *c == b'=')
            .collect()
    };
    if !clean.len().is_multiple_of(4) {
        py_raise("ValueError", "Invalid base64-encoded string: number of data characters cannot be 1 more than a multiple of 4");
    }
    let val = |c: u8| -> u32 {
        alphabet
            .iter()
            .position(|&x| x == c)
            .map(|p| p as u32)
            .unwrap_or_else(|| py_raise("ValueError", "Only base64 data is allowed"))
    };
    let mut out = Vec::new();
    for chunk in clean.chunks_exact(4) {
        let pad = chunk.iter().filter(|&&c| c == b'=').count();
        let v: Vec<u32> = chunk
            .iter()
            .map(|&c| if c == b'=' { 0 } else { val(c) })
            .collect();
        let n = (v[0] << 18) | (v[1] << 12) | (v[2] << 6) | v[3];
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
    }
    out
}
pub fn py_b32_encode(data: &[u8], alphabet: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for chunk in data.chunks(5) {
        let mut buf = [0u8; 5];
        buf[..chunk.len()].copy_from_slice(chunk);
        let n = u64::from_be_bytes([0, 0, 0, buf[0], buf[1], buf[2], buf[3], buf[4]]);
        let chars = match chunk.len() {
            1 => 2,
            2 => 4,
            3 => 5,
            4 => 7,
            _ => 8,
        };
        for i in 0..8 {
            if i < chars {
                out.push(alphabet[((n >> (35 - 5 * i)) & 31) as usize]);
            } else {
                out.push(b'=');
            }
        }
    }
    out
}
pub fn py_b32_decode(data: &[u8], alphabet: &[u8]) -> Vec<u8> {
    let clean: Vec<u8> = data
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if !clean.len().is_multiple_of(8) {
        py_raise("ValueError", "Incorrect padding");
    }
    let mut out = Vec::new();
    for chunk in clean.chunks_exact(8) {
        let pad = chunk.iter().filter(|&&c| c == b'=').count();
        let mut n: u64 = 0;
        for &c in chunk {
            let v = if c == b'=' {
                0
            } else {
                alphabet
                    .iter()
                    .position(|&x| x == c)
                    .map(|p| p as u64)
                    .unwrap_or_else(|| py_raise("ValueError", "Non-base32 digit found"))
            };
            n = (n << 5) | v;
        }
        let bytes = n.to_be_bytes();
        let take = match pad {
            0 => 5,
            1 => 4,
            3 => 3,
            4 => 2,
            6 => 1,
            _ => py_raise("ValueError", "Incorrect padding"),
        };
        out.extend_from_slice(&bytes[3..3 + take]);
    }
    out
}
pub const PY_B85_ALPHABET: &[u8] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!#$%&()*+-;<=>?@^_`{|}~";
pub fn py_base85_encode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for chunk in data.chunks(4) {
        let mut buf = [0u8; 4];
        buf[..chunk.len()].copy_from_slice(chunk);
        let mut n = u32::from_be_bytes(buf);
        let mut chars = [0u8; 5];
        for i in (0..5).rev() {
            chars[i] = PY_B85_ALPHABET[(n % 85) as usize];
            n /= 85;
        }
        out.extend_from_slice(&chars[..chunk.len() + 1]);
    }
    out
}
pub fn py_base85_decode(data: &[u8]) -> Vec<u8> {
    let clean: Vec<u8> = data
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let mut out = Vec::new();
    for chunk in clean.chunks(5) {
        if chunk.len() == 1 {
            py_raise("ValueError", "base85 overflow");
        }
        let mut padded = chunk.to_vec();
        while padded.len() < 5 {
            padded.push(b'~');
        }
        let mut n: u64 = 0;
        for &c in &padded {
            let v = PY_B85_ALPHABET
                .iter()
                .position(|&x| x == c)
                .unwrap_or_else(|| py_raise("ValueError", "bad base85 character"))
                as u64;
            n = n * 85 + v;
        }
        if n > u32::MAX as u64 {
            py_raise("ValueError", "base85 overflow");
        }
        out.extend_from_slice(&(n as u32).to_be_bytes()[..chunk.len() - 1]);
    }
    out
}
pub fn py_ascii85_encode(data: &[u8], fold_spaces: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for chunk in data.chunks(4) {
        if chunk.len() == 4 && chunk == [0, 0, 0, 0] {
            out.push(b'z');
            continue;
        }
        if fold_spaces && chunk == *b"    " {
            out.push(b'y');
            continue;
        }
        let mut buf = [0u8; 4];
        buf[..chunk.len()].copy_from_slice(chunk);
        let mut n = u32::from_be_bytes(buf);
        let mut chars = [0u8; 5];
        for i in (0..5).rev() {
            chars[i] = b'!' + (n % 85) as u8;
            n /= 85;
        }
        out.extend_from_slice(&chars[..chunk.len() + 1]);
    }
    out
}
pub fn py_ascii85_decode(data: &[u8]) -> Vec<u8> {
    let mut clean: Vec<u8> = data
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.starts_with(b"<~") {
        clean.drain(..2);
    }
    if clean.ends_with(b"~>") {
        clean.truncate(clean.len() - 2);
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < clean.len() {
        if clean[i] == b'z' {
            out.extend_from_slice(&[0, 0, 0, 0]);
            i += 1;
            continue;
        }
        if clean[i] == b'y' {
            out.extend_from_slice(b"    ");
            i += 1;
            continue;
        }
        let end = (i + 5).min(clean.len());
        let chunk = &clean[i..end];
        if chunk.len() == 1 {
            py_raise("ValueError", "Ascii85 overflow");
        }
        let mut padded = chunk.to_vec();
        while padded.len() < 5 {
            padded.push(b'u');
        }
        let mut n: u64 = 0;
        for &c in &padded {
            if !(b'!'..=b'u').contains(&c) {
                py_raise("ValueError", "bad Ascii85 character");
            }
            n = n * 85 + (c - b'!') as u64;
        }
        if n > u32::MAX as u64 {
            py_raise("ValueError", "Ascii85 overflow");
        }
        out.extend_from_slice(&(n as u32).to_be_bytes()[..chunk.len() - 1]);
        i = end;
    }
    out
}
// 📌 乱数（secrets用はOS乱数、random用はCPython互換Mersenne Twister）
// 💡 randomモジュールの並びはCPythonの_random（MT19937、
// init_by_array初期化、random()は53ビット精度）と一致させる。
// 種を固定すればPython版と同じ並びになる。なおasl組み込みの
// 乱数（seed/random_*）はevaluator側のSplitMix64で別系統。
pub fn py_os_random_bytes(n: usize) -> Vec<u8> {
    use std::io::Read;
    let mut buf = vec![0u8; n];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return buf;
        }
    }
    // 💡 フォールバック: 時刻とアドレスから混ぜる
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e3779b97f4a7c15);
    let mut x = seed ^ (buf.as_ptr() as u64);
    for b in buf.iter_mut() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *b = x as u8;
    }
    buf
}
// 💡 MT19937の状態（CPythonの_random.Random相当）
struct MtState {
    mt: [u32; 624],
    index: usize,
    seeded: bool,
}
impl MtState {
    fn new() -> Self {
        MtState {
            mt: [0; 624],
            index: 625,
            seeded: false,
        }
    }
    fn init_genrand(&mut self, seed: u32) {
        self.mt[0] = seed;
        for i in 1..624 {
            self.mt[i] = 1812433253u32
                .wrapping_mul(self.mt[i - 1] ^ (self.mt[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        self.index = 624;
    }
    fn init_by_array(&mut self, key: &[u32]) {
        self.init_genrand(19650218);
        let mut i = 1usize;
        let mut j = 0usize;
        let mut k = 624usize.max(key.len());
        while k > 0 {
            self.mt[i] = (self.mt[i]
                ^ ((self.mt[i - 1] ^ (self.mt[i - 1] >> 30)).wrapping_mul(1664525)))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= 624 {
                self.mt[0] = self.mt[623];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
            k -= 1;
        }
        let mut k = 623usize;
        while k > 0 {
            self.mt[i] = (self.mt[i]
                ^ ((self.mt[i - 1] ^ (self.mt[i - 1] >> 30)).wrapping_mul(1566083941)))
            .wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                self.mt[0] = self.mt[623];
                i = 1;
            }
            k -= 1;
        }
        self.mt[0] = 0x80000000;
        self.seeded = true;
    }
    fn genrand_u32(&mut self) -> u32 {
        if !self.seeded {
            // 💡 種未指定はOS乱数から種を作る（CPythonのseed()相当）
            let bytes = py_os_random_bytes(64);
            let key: Vec<u32> = bytes
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect();
            self.init_by_array(&key);
        }
        if self.index >= 624 {
            const MAG01: [u32; 2] = [0, 0x9908b0df];
            for kk in 0..227 {
                let y = (self.mt[kk] & 0x80000000) | (self.mt[kk + 1] & 0x7fffffff);
                self.mt[kk] = self.mt[kk + 397] ^ (y >> 1) ^ MAG01[(y & 1) as usize];
            }
            for kk in 227..623 {
                let y = (self.mt[kk] & 0x80000000) | (self.mt[kk + 1] & 0x7fffffff);
                self.mt[kk] = self.mt[kk - 227] ^ (y >> 1) ^ MAG01[(y & 1) as usize];
            }
            let y = (self.mt[623] & 0x80000000) | (self.mt[0] & 0x7fffffff);
            self.mt[623] = self.mt[396] ^ (y >> 1) ^ MAG01[(y & 1) as usize];
            self.index = 0;
        }
        let mut y = self.mt[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c5680;
        y ^= (y << 15) & 0xefc60000;
        y ^= y >> 18;
        y
    }
}
thread_local! {
    static RANDOM_STATE: RefCell<MtState> = RefCell::new(MtState::new());
}
// 💡 整数の種（絶対値の下位32ビット列でinit_by_array。CPython互換）
pub fn py_random_seed_big(seed: &BigInt) {
    let abs = seed.abs();
    let key: Vec<u32> = if abs.is_zero() {
        vec![0]
    } else {
        let nbytes = abs.bit_length().div_ceil(8);
        let bytes = abs.to_bytes(nbytes, true, false).unwrap_or_default();
        let mut key: Vec<u32> = bytes
            .chunks(4)
            .map(|c| {
                let mut buf = [0u8; 4];
                buf[..c.len()].copy_from_slice(c);
                u32::from_le_bytes(buf)
            })
            .collect();
        while key.len() > 1 && *key.last().unwrap() == 0 {
            key.pop();
        }
        key
    };
    RANDOM_STATE.with(|s| s.borrow_mut().init_by_array(&key));
}
pub fn py_random_seed(seed: u64) {
    py_random_seed_big(&BigInt::from_u64(seed));
}
// 💡 種なし（OS乱数）へ戻す
pub fn py_random_seed_os() {
    RANDOM_STATE.with(|s| {
        let mut state = s.borrow_mut();
        state.seeded = false;
        state.index = 625;
    });
}
pub fn py_random_u32() -> u32 {
    RANDOM_STATE.with(|s| s.borrow_mut().genrand_u32())
}
// 💡 getrandbits(64)相当（下位ワードが先）
pub fn py_random_u64() -> u64 {
    let lo = py_random_u32() as u64;
    let hi = py_random_u32() as u64;
    (hi << 32) | lo
}
// 💡 CPythonのrandom()（[0.0, 1.0)の53ビット精度）
pub fn py_random_f64() -> f64 {
    let a = (py_random_u32() >> 5) as f64;
    let b = (py_random_u32() >> 6) as f64;
    (a * 67108864.0 + b) / 9007199254740992.0
}
// 💡 CPythonのgetrandbits(k)（32ビットワードを下位から積む）
pub fn py_random_getrandbits(k: usize) -> BigInt {
    if k == 0 {
        return BigInt::zero();
    }
    if k <= 32 {
        return BigInt::from_u64((py_random_u32() >> (32 - k)) as u64);
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut remaining = k;
    while remaining > 0 {
        let mut word = py_random_u32();
        if remaining < 32 {
            word >>= 32 - remaining;
        }
        bytes.extend_from_slice(&word.to_le_bytes());
        remaining = remaining.saturating_sub(32);
    }
    BigInt::from_bytes(&bytes, true, false)
}
// 💡 CPythonの_randbelow(n)（n>0、棄却サンプリング）
pub fn py_random_randbelow(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let k = (usize::BITS - n.leading_zeros()) as usize;
    loop {
        let r = if k <= 32 {
            (py_random_u32() >> (32 - k)) as usize
        } else {
            py_random_getrandbits(k).to_usize().unwrap_or(usize::MAX)
        };
        if r < n {
            return r;
        }
    }
}
// 💡 CPythonのfloatハッシュ（seed(float)はこの値を種にする）
pub fn py_float_hash(v: f64) -> i64 {
    if v.is_nan() {
        return 0;
    }
    if v.is_infinite() {
        return if v > 0.0 { 314159 } else { -314159 };
    }
    const MODULUS: u64 = (1 << 61) - 1;
    // 💡 frexp: v = m * 2^e（0.5 <= |m| < 1）
    let bits = v.to_bits();
    let sign: i64 = if bits >> 63 != 0 { -1 } else { 1 };
    let exp_bits = ((bits >> 52) & 0x7ff) as i64;
    let (mut m, mut e) = if exp_bits == 0 {
        // 💡 非正規化数と0
        if v == 0.0 {
            return 0;
        }
        let scaled = v.abs() * (1u64 << 54) as f64;
        let sb = scaled.to_bits();
        let se = ((sb >> 52) & 0x7ff) as i64 - 1023 - 54;
        (
            f64::from_bits((sb & !(0x7ffu64 << 52)) | (1022u64 << 52)),
            se + 1,
        )
    } else {
        (
            f64::from_bits((bits & !(1u64 << 63)) & !(0x7ffu64 << 52) | (1022u64 << 52)),
            exp_bits - 1022,
        )
    };
    let mut x: u64 = 0;
    while m != 0.0 {
        x = (((x & 0x1_ffff_ffff) << 28) & MODULUS) | (x >> (61 - 28));
        m *= 268435456.0;
        e -= 28;
        let y = m as u64;
        m -= y as f64;
        x += y;
        if x >= MODULUS {
            x -= MODULUS;
        }
    }
    let e = e.rem_euclid(61) as u32;
    if e != 0 {
        x = (((x & ((1u64 << (61 - e)) - 1)) << e) & MODULUS) | (x >> (61 - e));
    }
    let result = x as i64 * sign;
    if result == -1 {
        -2
    } else {
        result
    }
}
// 📌 hash属性
pub fn hash_attr(h: &Rc<RefCell<HashData>>, name: &str) -> Option<Value> {
    let h2 = h.clone();
    Some(match name {
        "name" => v_str_owned(&h.borrow().name),
        "digest_size" => v_int(py_hash_digest_size(&h.borrow().name) as i64),
        "block_size" => v_int(py_hash_block_size(&h.borrow().name) as i64),
        "update" => v_func(
            "update",
            Rc::new(move |args: &[Value], _kw: &Kwargs| {
                h2.borrow_mut()
                    .data
                    .extend_from_slice(&py_arg_bytes(&args[0]));
                Value::None
            }),
        ),
        "digest" => v_func(
            "digest",
            Rc::new(move |args: &[Value], _kw: &Kwargs| {
                let length = args
                    .first()
                    .map(|v| py_to_i64_value(v) as usize)
                    .unwrap_or(0);
                let h = h2.borrow();
                v_bytes(py_hash_digest(&h.name, &h.data, length))
            }),
        ),
        "hexdigest" => v_func(
            "hexdigest",
            Rc::new(move |args: &[Value], _kw: &Kwargs| {
                let length = args
                    .first()
                    .map(|v| py_to_i64_value(v) as usize)
                    .unwrap_or(0);
                let h = h2.borrow();
                v_str_owned(&py_hex_encode(&py_hash_digest(&h.name, &h.data, length)))
            }),
        ),
        "copy" => v_func(
            "copy",
            Rc::new(move |_args: &[Value], _kw: &Kwargs| {
                let h = h2.borrow();
                Value::HashObj(Rc::new(RefCell::new(HashData {
                    name: h.name.clone(),
                    data: h.data.clone(),
                })))
            }),
        ),
        _ => return None,
    })
}
pub fn hmac_attr(h: &Rc<RefCell<HmacData>>, name: &str) -> Option<Value> {
    let h2 = h.clone();
    Some(match name {
        "name" => v_str_owned(&format!("hmac-{}", h.borrow().name)),
        "digest_size" => v_int(py_hash_digest_size(&h.borrow().name) as i64),
        "block_size" => v_int(py_hash_block_size(&h.borrow().name) as i64),
        "update" => v_func(
            "update",
            Rc::new(move |args: &[Value], _kw: &Kwargs| {
                h2.borrow_mut()
                    .msg
                    .extend_from_slice(&py_arg_bytes(&args[0]));
                Value::None
            }),
        ),
        "digest" => v_func(
            "digest",
            Rc::new(move |_args: &[Value], _kw: &Kwargs| {
                let h = h2.borrow();
                v_bytes(py_hmac_digest(&h.key, &h.msg, &h.name))
            }),
        ),
        "hexdigest" => v_func(
            "hexdigest",
            Rc::new(move |_args: &[Value], _kw: &Kwargs| {
                let h = h2.borrow();
                v_str_owned(&py_hex_encode(&py_hmac_digest(&h.key, &h.msg, &h.name)))
            }),
        ),
        "copy" => v_func(
            "copy",
            Rc::new(move |_args: &[Value], _kw: &Kwargs| {
                let h = h2.borrow();
                Value::HmacObj(Rc::new(RefCell::new(HmacData {
                    key: h.key.clone(),
                    msg: h.msg.clone(),
                    name: h.name.clone(),
                })))
            }),
        ),
        _ => return None,
    })
}
// 📌 モジュール登録
pub fn py_register_hashlib_module(attrs: &mut HashMap<String, Value>) {
    for name in [
        "md5",
        "sha1",
        "sha224",
        "sha256",
        "sha384",
        "sha512",
        "sha3_224",
        "sha3_256",
        "sha3_384",
        "sha3_512",
        "shake_128",
        "shake_256",
        "blake2b",
        "blake2s",
    ] {
        attrs.insert(
            name.into(),
            v_func(
                name,
                Rc::new(move |args: &[Value], kw: &Kwargs| {
                    let data = kw_get(kw, "data")
                        .map(py_arg_bytes)
                        .or_else(|| args.first().filter(|v| !v.is_none()).map(py_arg_bytes))
                        .unwrap_or_default();
                    Value::HashObj(Rc::new(RefCell::new(HashData {
                        name: name.to_string(),
                        data,
                    })))
                }),
            ),
        );
    }
    attrs.insert(
        "new".into(),
        v_func(
            "new",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let name = py_normalize_hash_name(&py_arg_str(&args[0]));
                let data = kw_get(kw, "data")
                    .map(py_arg_bytes)
                    .or_else(|| args.get(1).filter(|v| !v.is_none()).map(py_arg_bytes))
                    .unwrap_or_default();
                // 💡 対応確認
                let _ = py_hash_digest(&name, &[], 1);
                Value::HashObj(Rc::new(RefCell::new(HashData { name, data })))
            }),
        ),
    );
    attrs.insert(
        "pbkdf2_hmac".into(),
        v_func(
            "pbkdf2_hmac",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let name = py_arg_str(&args[0]);
                let password = py_arg_bytes(&args[1]);
                let salt = py_arg_bytes(&args[2]);
                let iterations = py_to_i64_value(&args[3]) as usize;
                let dklen = kw_get(kw, "dklen")
                    .filter(|v| !v.is_none())
                    .map(|v| py_to_i64_value(v) as usize)
                    .or_else(|| {
                        args.get(4)
                            .filter(|v| !v.is_none())
                            .map(|v| py_to_i64_value(v) as usize)
                    })
                    .unwrap_or_else(|| py_hash_digest_size(&name));
                v_bytes(py_pbkdf2(&name, &password, &salt, iterations, dklen))
            }),
        ),
    );
    attrs.insert(
        "algorithms_guaranteed".into(),
        v_list(
            [
                "sha1",
                "sha224",
                "sha256",
                "sha384",
                "sha512",
                "sha3_224",
                "sha3_256",
                "sha3_384",
                "sha3_512",
                "shake_128",
                "shake_256",
                "blake2b",
                "blake2s",
                "md5",
            ]
            .iter()
            .map(|s| v_str_owned(s))
            .collect(),
        ),
    );
}
pub fn py_register_hmac_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "new".into(),
        v_func(
            "new",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let key = py_arg_bytes(&args[0]);
                let msg = kw_get(kw, "msg")
                    .map(py_arg_bytes)
                    .or_else(|| args.get(1).filter(|v| !v.is_none()).map(py_arg_bytes))
                    .unwrap_or_default();
                let digestmod = kw_get(kw, "digestmod").or_else(|| args.get(2));
                let name = match digestmod {
                    None => "md5".to_string(),
                    Some(v) if v.is_none() => "md5".to_string(),
                    Some(Value::Str(s)) => py_normalize_hash_name(s),
                    Some(v) => {
                        // 💡 hashlib.sha256等のcallableは呼んで名前を取る
                        match py_call(v, &[v_bytes(vec![])], &Vec::new()) {
                            Value::HashObj(h) => h.borrow().name.clone(),
                            _ => "md5".to_string(),
                        }
                    }
                };
                Value::HmacObj(Rc::new(RefCell::new(HmacData { key, msg, name })))
            }),
        ),
    );
    attrs.insert(
        "digest".into(),
        v_func(
            "digest",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let name = match &args[2] {
                    Value::Str(s) => py_normalize_hash_name(s),
                    v => match py_call(v, &[v_bytes(vec![])], &Vec::new()) {
                        Value::HashObj(h) => h.borrow().name.clone(),
                        _ => py_raise("TypeError", "digestmod must be str or callable"),
                    },
                };
                v_bytes(py_hmac_digest(
                    &py_arg_bytes(&args[0]),
                    &py_arg_bytes(&args[1]),
                    &name,
                ))
            }),
        ),
    );
    attrs.insert(
        "compare_digest".into(),
        v_func(
            "compare_digest",
            Rc::new(|args: &[Value], _kw: &Kwargs| match (&args[0], &args[1]) {
                (Value::Str(a), Value::Str(b)) => {
                    if !a.is_ascii() || !b.is_ascii() {
                        py_raise(
                            "TypeError",
                            "comparing strings with non-ASCII characters is not supported",
                        );
                    }
                    Value::Bool(a == b)
                }
                (Value::Str(_), _) | (_, Value::Str(_)) => py_raise(
                    "TypeError",
                    "unsupported operand types(s) or combination of types",
                ),
                _ => Value::Bool(py_arg_bytes(&args[0]) == py_arg_bytes(&args[1])),
            }),
        ),
    );
}
pub fn py_register_base64_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "b64encode".into(),
        v_func(
            "b64encode",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let alt = kw_get(kw, "altchars")
                    .filter(|v| !v.is_none())
                    .map(py_arg_bytes);
                match alt {
                    Some(a) if a.len() == 2 => {
                        let mut alphabet = B64_STD.to_vec();
                        alphabet[62] = a[0];
                        alphabet[63] = a[1];
                        v_bytes(py_b64_encode(&py_arg_bytes(&args[0]), &alphabet))
                    }
                    _ => v_bytes(py_b64_encode(&py_arg_bytes(&args[0]), B64_STD)),
                }
            }),
        ),
    );
    attrs.insert(
        "b64decode".into(),
        v_func(
            "b64decode",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let validate = kw_get(kw, "validate").map(py_truthy).unwrap_or(false);
                v_bytes(py_b64_decode(&py_arg_bytes(&args[0]), B64_STD, validate))
            }),
        ),
    );
    attrs.insert(
        "urlsafe_b64encode".into(),
        v_func(
            "urlsafe_b64encode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_b64_encode(&py_arg_bytes(&args[0]), B64_URL))
            }),
        ),
    );
    attrs.insert(
        "urlsafe_b64decode".into(),
        v_func(
            "urlsafe_b64decode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_b64_decode(&py_arg_bytes(&args[0]), B64_URL, false))
            }),
        ),
    );
    attrs.insert("standard_b64encode".into(), attrs["b64encode"].clone());
    attrs.insert("standard_b64decode".into(), attrs["b64decode"].clone());
    attrs.insert(
        "b32encode".into(),
        v_func(
            "b32encode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_b32_encode(
                    &py_arg_bytes(&args[0]),
                    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567",
                ))
            }),
        ),
    );
    attrs.insert(
        "b32decode".into(),
        v_func(
            "b32decode",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let mut data = py_arg_bytes(&args[0]);
                if kw_get(kw, "casefold").map(py_truthy).unwrap_or(false) {
                    data.make_ascii_uppercase();
                }
                v_bytes(py_b32_decode(&data, b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"))
            }),
        ),
    );
    attrs.insert(
        "b32hexencode".into(),
        v_func(
            "b32hexencode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_b32_encode(
                    &py_arg_bytes(&args[0]),
                    b"0123456789ABCDEFGHIJKLMNOPQRSTUV",
                ))
            }),
        ),
    );
    attrs.insert(
        "b32hexdecode".into(),
        v_func(
            "b32hexdecode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_b32_decode(
                    &py_arg_bytes(&args[0]),
                    b"0123456789ABCDEFGHIJKLMNOPQRSTUV",
                ))
            }),
        ),
    );
    attrs.insert(
        "b85encode".into(),
        v_func(
            "b85encode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_base85_encode(&py_arg_bytes(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "b85decode".into(),
        v_func(
            "b85decode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_base85_decode(&py_arg_bytes(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "a85encode".into(),
        v_func(
            "a85encode",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let fold = kw_get(kw, "foldspaces").map(py_truthy).unwrap_or(false);
                v_bytes(py_ascii85_encode(&py_arg_bytes(&args[0]), fold))
            }),
        ),
    );
    attrs.insert(
        "a85decode".into(),
        v_func(
            "a85decode",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_ascii85_decode(&py_arg_bytes(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "encodebytes".into(),
        v_func(
            "encodebytes",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let encoded = py_b64_encode(&py_arg_bytes(&args[0]), B64_STD);
                let mut out = Vec::new();
                for chunk in encoded.chunks(76) {
                    out.extend_from_slice(chunk);
                    out.push(b'\n');
                }
                if encoded.is_empty() {
                    out.push(b'\n');
                }
                v_bytes(out)
            }),
        ),
    );
    attrs.insert(
        "decodebytes".into(),
        v_func(
            "decodebytes",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_b64_decode(&py_arg_bytes(&args[0]), B64_STD, false))
            }),
        ),
    );
}
pub fn py_register_binascii_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert("Error".into(), Value::Class(py_exc_class("ValueError")));
    attrs.insert(
        "hexlify".into(),
        v_func(
            "hexlify",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let data = py_arg_bytes(&args[0]);
                let sep = kw_get(kw, "sep")
                    .filter(|v| !v.is_none())
                    .map(py_arg_bytes)
                    .or_else(|| args.get(1).filter(|v| !v.is_none()).map(py_arg_bytes));
                match sep {
                    None => v_bytes(py_hex_encode(&data).into_bytes()),
                    Some(sep) => {
                        let per = kw_get(kw, "bytes_per_sep")
                            .map(py_to_i64_value)
                            .or_else(|| args.get(2).map(py_to_i64_value))
                            .unwrap_or(1);
                        let hex = py_hex_encode(&data);
                        let group = (per.unsigned_abs() as usize).max(1) * 2;
                        let mut parts: Vec<String> = Vec::new();
                        let mut i = 0;
                        while i < hex.len() {
                            let end = (i + group).min(hex.len());
                            parts.push(hex[i..end].to_string());
                            i = end;
                        }
                        if per < 0 {
                            parts.reverse();
                        }
                        v_bytes(parts.join(&String::from_utf8_lossy(&sep)).into_bytes())
                    }
                }
            }),
        ),
    );
    attrs.insert(
        "unhexlify".into(),
        v_func(
            "unhexlify",
            Rc::new(|args: &[Value], _kw: &Kwargs| v_bytes(py_hex_decode(&py_arg_bytes(&args[0])))),
        ),
    );
    attrs.insert(
        "crc32".into(),
        v_func(
            "crc32",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let init = args.get(1).map(|v| py_to_i64_value(v) as u32).unwrap_or(0);
                v_int(py_crc32(&py_arg_bytes(&args[0]), init) as i64)
            }),
        ),
    );
    attrs.insert(
        "a2b_base64".into(),
        v_func(
            "a2b_base64",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_bytes(py_b64_decode(&py_arg_bytes(&args[0]), B64_STD, false))
            }),
        ),
    );
    attrs.insert(
        "b2a_base64".into(),
        v_func(
            "b2a_base64",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let mut out = py_b64_encode(&py_arg_bytes(&args[0]), B64_STD);
                out.push(b'\n');
                v_bytes(out)
            }),
        ),
    );
    attrs.insert("a2b_hex".into(), attrs["unhexlify"].clone());
    attrs.insert("b2a_hex".into(), attrs["hexlify"].clone());
}
pub fn py_register_zlib_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "error".into(),
        Value::Class(py_shared_exc_class("zlib.error", "error", "Exception")),
    );
    attrs.insert("DEFLATED".into(), v_int(8));
    attrs.insert("Z_BEST_SPEED".into(), v_int(1));
    attrs.insert("Z_BEST_COMPRESSION".into(), v_int(9));
    attrs.insert("Z_DEFAULT_COMPRESSION".into(), v_int(-1));
    attrs.insert("Z_DEFAULT_STRATEGY".into(), v_int(0));
    attrs.insert("MAX_WBITS".into(), v_int(15));
    attrs.insert(
        "crc32".into(),
        v_func(
            "crc32",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let init = args.get(1).map(|v| py_to_i64_value(v) as u32).unwrap_or(0);
                v_int(py_crc32(&py_arg_bytes(&args[0]), init) as i64)
            }),
        ),
    );
    attrs.insert(
        "adler32".into(),
        v_func(
            "adler32",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let init = args.get(1).map(|v| py_to_i64_value(v) as u32).unwrap_or(1);
                v_int(py_adler32(&py_arg_bytes(&args[0]), init) as i64)
            }),
        ),
    );
    attrs.insert(
        "compress".into(),
        v_func(
            "compress",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let level = kw_get(kw, "level")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(1).map(py_to_i64_value))
                    .unwrap_or(-1);
                // 💡 wbits指定時は生deflate/gzip形式で包む
                let wbits = kw_get(kw, "wbits")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(2).map(py_to_i64_value));
                let data = py_arg_bytes(&args[0]);
                match wbits {
                    None | Some(8..=15) => v_bytes(py_zlib_compress_level(&data, level)),
                    Some(-15..=-8) => {
                        let full = py_zlib_compress_level(&data, level);
                        v_bytes(full[2..full.len() - 4].to_vec())
                    }
                    Some(24..=31) => {
                        let full = py_zlib_compress_level(&data, level);
                        let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
                        out.extend_from_slice(&full[2..full.len() - 4]);
                        out.extend_from_slice(&py_crc32(&data, 0).to_le_bytes());
                        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
                        v_bytes(out)
                    }
                    Some(_) => py_zlib_error("Invalid wbits value"),
                }
            }),
        ),
    );
    attrs.insert(
        "decompress".into(),
        v_func(
            "decompress",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let wbits = kw_get(kw, "wbits")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(1).map(py_to_i64_value))
                    .unwrap_or(15);
                v_bytes(py_zlib_decompress_wbits(&py_arg_bytes(&args[0]), wbits))
            }),
        ),
    );
}
pub fn py_register_secrets_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "randbits".into(),
        v_func(
            "randbits",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = py_to_i64_value(&args[0]);
                if n < 0 {
                    py_raise("ValueError", "number of bits must be non-negative");
                }
                if n == 0 {
                    return v_int(0);
                }
                let mut bytes = py_os_random_bytes(((n + 7) / 8) as usize);
                let excess = bytes.len() * 8 - n as usize;
                if excess > 0 {
                    bytes[0] &= 0xff >> excess;
                }
                // 💡 ビッグエンディアンバイト列からBigInt
                let mut result = BigInt::from_i64(0);
                for b in bytes {
                    result = result
                        .mul(&BigInt::from_i64(256))
                        .add(&BigInt::from_i64(b as i64));
                }
                Value::Int(Rc::new(result))
            }),
        ),
    );
    attrs.insert(
        "token_bytes".into(),
        v_func(
            "token_bytes",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = args
                    .first()
                    .filter(|v| !v.is_none())
                    .map(|v| py_to_i64_value(v) as usize)
                    .unwrap_or(32);
                v_bytes(py_os_random_bytes(n))
            }),
        ),
    );
    attrs.insert(
        "token_hex".into(),
        v_func(
            "token_hex",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = args
                    .first()
                    .filter(|v| !v.is_none())
                    .map(|v| py_to_i64_value(v) as usize)
                    .unwrap_or(32);
                v_str_owned(&py_hex_encode(&py_os_random_bytes(n)))
            }),
        ),
    );
    attrs.insert(
        "token_urlsafe".into(),
        v_func(
            "token_urlsafe",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = args
                    .first()
                    .filter(|v| !v.is_none())
                    .map(|v| py_to_i64_value(v) as usize)
                    .unwrap_or(32);
                let encoded = py_b64_encode(&py_os_random_bytes(n), B64_URL);
                v_str_owned(String::from_utf8_lossy(&encoded).trim_end_matches('='))
            }),
        ),
    );
    attrs.insert(
        "choice".into(),
        v_func(
            "choice",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let items = py_iter_items(&args[0]);
                if items.is_empty() {
                    py_raise("IndexError", "Cannot choose from an empty sequence");
                }
                let b = py_os_random_bytes(8);
                let idx = (u64::from_le_bytes(b.try_into().unwrap()) % items.len() as u64) as usize;
                items[idx].clone()
            }),
        ),
    );
    attrs.insert(
        "randbelow".into(),
        v_func(
            "randbelow",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = py_to_i64_value(&args[0]);
                if n <= 0 {
                    py_raise("ValueError", "Upper bound must be positive");
                }
                let b = py_os_random_bytes(8);
                v_int((u64::from_le_bytes(b.try_into().unwrap()) % n as u64) as i64)
            }),
        ),
    );
    attrs.insert(
        "compare_digest".into(),
        v_func(
            "compare_digest",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                Value::Bool(py_arg_bytes(&args[0]) == py_arg_bytes(&args[1]))
            }),
        ),
    );
}
pub fn py_register_random_module(attrs: &mut HashMap<String, Value>) {
    // 💡 注意: この登録関数はbuiltin.rsのモジュール表へまだ
    // 組み込まれていない（登録はbuiltin担当）。ここではCPython
    // randomと同じ並び・意味論になるよう中身だけ整える
    attrs.insert("seed".into(), v_func("seed", Rc::new(|args: &[Value], kw: &Kwargs| {
        let version = kw_get(kw, "version").map(py_to_i64_value)
            .or_else(|| args.get(1).map(py_to_i64_value)).unwrap_or(2);
        match args.first() {
            None => py_random_seed_os(),
            Some(v) if v.is_none() => py_random_seed_os(),
            Some(Value::Int(n)) => py_random_seed_big(n),
            Some(Value::Bool(b)) => py_random_seed(if *b { 1 } else { 0 }),
            Some(Value::Float(f)) => {
                // 💡 floatの種はハッシュ値を符号なし64ビットとして使う
                py_random_seed(py_float_hash(*f) as u64);
            }
            Some(Value::Str(text)) => {
                if version == 1 {
                    py_random_seed_big(&py_random_seed_version1(text));
                } else {
                    py_random_seed_bytes(text.as_bytes());
                }
            }
            Some(v @ (Value::Bytes(_) | Value::ByteArray(_))) => {
                let bytes = py_arg_bytes(v);
                if version == 1 {
                    let text: String = bytes.iter().map(|&b| b as char).collect();
                    py_random_seed_big(&py_random_seed_version1(&text));
                } else {
                    py_random_seed_bytes(&bytes);
                }
            }
            Some(v) => py_raise("TypeError", &format!(
                "The only supported seed types are: None, int, float, str, bytes, and bytearray. (got {})",
                py_type_name(v)
            )),
        }
        Value::None
    })));
    attrs.insert(
        "random".into(),
        v_func(
            "random",
            Rc::new(|_a: &[Value], _k: &Kwargs| Value::Float(py_random_f64())),
        ),
    );
    attrs.insert(
        "getrandbits".into(),
        v_func(
            "getrandbits",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let n = py_to_i64_value(&args[0]);
                if n < 0 {
                    py_raise("ValueError", "number of bits must be non-negative");
                }
                Value::Int(Rc::new(py_random_getrandbits(n as usize)))
            }),
        ),
    );
    attrs.insert(
        "randint".into(),
        v_func(
            "randint",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let a = py_to_i64_value(&args[0]);
                let b = py_to_i64_value(&args[1]);
                if a > b {
                    py_raise(
                        "ValueError",
                        &format!("empty range in randrange({}, {})", a, b + 1),
                    );
                }
                v_int(a + py_random_randbelow((b - a + 1) as usize) as i64)
            }),
        ),
    );
    attrs.insert(
        "randrange".into(),
        v_func(
            "randrange",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                // 💡 randrange(stop) / randrange(start, stop[, step])
                let stop_kw = kw_get(kw, "stop").filter(|v| !v.is_none());
                let (start, stop, step) = if args.len() == 1 && stop_kw.is_none() {
                    (0, py_to_i64_value(&args[0]), 1)
                } else {
                    let start = py_to_i64_value(&args[0]);
                    let stop = stop_kw
                        .map(py_to_i64_value)
                        .or_else(|| args.get(1).map(py_to_i64_value))
                        .unwrap_or_else(|| {
                            py_raise("TypeError", "Missing a non-None stop argument")
                        });
                    let step = kw_get(kw, "step")
                        .map(py_to_i64_value)
                        .or_else(|| args.get(2).map(py_to_i64_value))
                        .unwrap_or(1);
                    (start, stop, step)
                };
                if step == 0 {
                    py_raise("ValueError", "zero step for randrange()");
                }
                let width = stop - start;
                let n = if step == 1 {
                    if width <= 0 {
                        py_raise(
                            "ValueError",
                            &format!("empty range in randrange({}, {})", start, stop),
                        );
                    }
                    width
                } else {
                    let n = if step > 0 {
                        (width + step - 1) / step
                    } else {
                        (width + step + 1) / step
                    };
                    if n <= 0 {
                        py_raise(
                            "ValueError",
                            &format!("empty range in randrange({}, {}, {})", start, stop, step),
                        );
                    }
                    n
                };
                v_int(start + step * py_random_randbelow(n as usize) as i64)
            }),
        ),
    );
    attrs.insert(
        "choice".into(),
        v_func(
            "choice",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let items = py_iter_items(&args[0]);
                if items.is_empty() {
                    py_raise("IndexError", "Cannot choose from an empty sequence");
                }
                items[py_random_randbelow(items.len())].clone()
            }),
        ),
    );
    attrs.insert(
        "choices".into(),
        v_func(
            "choices",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let items = py_iter_items(&args[0]);
                if items.is_empty() {
                    py_raise("IndexError", "Cannot choose from an empty sequence");
                }
                let k = kw_get(kw, "k").map(py_to_i64_value).unwrap_or(1);
                if k < 0 {
                    return v_list(Vec::new());
                }
                let weights = kw_get(kw, "weights")
                    .filter(|v| !v.is_none())
                    .or_else(|| args.get(1).filter(|v| !v.is_none()));
                let cum_weights = kw_get(kw, "cum_weights").filter(|v| !v.is_none());
                if weights.is_some() && cum_weights.is_some() {
                    py_raise(
                        "TypeError",
                        "Cannot specify both weights and cumulative weights",
                    );
                }
                if weights.is_none() && cum_weights.is_none() {
                    // 💡 CPythonはfloor(random() * n)で選ぶ（randbelowではない）
                    let n = items.len() as f64;
                    return v_list(
                        (0..k)
                            .map(|_| items[(py_random_f64() * n) as usize].clone())
                            .collect(),
                    );
                }
                let mut cum: Vec<f64> = Vec::new();
                if let Some(w) = weights {
                    let mut total = 0.0;
                    for item in py_iter_items(w) {
                        total += py_to_float_value(&item);
                        cum.push(total);
                    }
                } else if let Some(cw) = cum_weights {
                    cum = py_iter_items(cw).iter().map(py_to_float_value).collect();
                }
                if cum.len() != items.len() {
                    py_raise(
                        "ValueError",
                        "The number of weights does not match the population",
                    );
                }
                let total = *cum.last().unwrap_or(&0.0);
                if total <= 0.0 {
                    py_raise("ValueError", "Total of weights must be greater than zero");
                }
                if !total.is_finite() {
                    py_raise("ValueError", "Total of weights must be finite");
                }
                v_list(
                    (0..k)
                        .map(|_| {
                            let x = py_random_f64() * total;
                            // 💡 bisect(cum, x, 0, n-1)相当
                            let mut lo = 0usize;
                            let mut hi = items.len() - 1;
                            while lo < hi {
                                let mid = (lo + hi) / 2;
                                if x < cum[mid] {
                                    hi = mid;
                                } else {
                                    lo = mid + 1;
                                }
                            }
                            items[lo].clone()
                        })
                        .collect(),
                )
            }),
        ),
    );
    attrs.insert(
        "shuffle".into(),
        v_func(
            "shuffle",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                if let Value::List(items) = &args[0] {
                    let mut items = items.borrow_mut();
                    for i in (1..items.len()).rev() {
                        let j = py_random_randbelow(i + 1);
                        items.swap(i, j);
                    }
                } else {
                    py_raise("TypeError", "shuffle() argument must be a list");
                }
                Value::None
            }),
        ),
    );
    attrs.insert(
        "sample".into(),
        v_func(
            "sample",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let mut items = py_iter_items(&args[0]);
                // 💡 counts指定は母集団を展開してから同じ手順で選ぶ
                if let Some(counts) = kw_get(kw, "counts").filter(|v| !v.is_none()) {
                    let counts = py_iter_items(counts);
                    if counts.len() != items.len() {
                        py_raise(
                            "ValueError",
                            "The number of counts does not match the population",
                        );
                    }
                    let mut expanded = Vec::new();
                    for (item, count) in items.iter().zip(counts.iter()) {
                        let count = py_to_i64_value(count);
                        if count < 0 {
                            py_raise("ValueError", "Counts must be non-negative");
                        }
                        for _ in 0..count {
                            expanded.push(item.clone());
                        }
                    }
                    items = expanded;
                }
                let k = kw_get(kw, "k")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(1).map(py_to_i64_value))
                    .unwrap_or_else(|| py_raise("TypeError", "sample() missing k"));
                let n = items.len();
                if k < 0 || k as usize > n {
                    py_raise("ValueError", "Sample larger than population or is negative");
                }
                let k = k as usize;
                // 💡 CPythonと同じ2方式（小さい母集団はプール、大きい方は集合）
                let mut setsize = 21usize;
                if k > 5 {
                    setsize += 4usize.pow(((k * 3) as f64).log(4.0).ceil() as u32);
                }
                let mut result: Vec<Value> = Vec::with_capacity(k);
                if n <= setsize {
                    let mut pool = items;
                    for i in 0..k {
                        let j = py_random_randbelow(n - i);
                        result.push(pool[j].clone());
                        pool[j] = pool[n - i - 1].clone();
                    }
                } else {
                    let mut selected = std::collections::HashSet::new();
                    for _ in 0..k {
                        let mut j = py_random_randbelow(n);
                        while selected.contains(&j) {
                            j = py_random_randbelow(n);
                        }
                        selected.insert(j);
                        result.push(items[j].clone());
                    }
                }
                v_list(result)
            }),
        ),
    );
    attrs.insert(
        "uniform".into(),
        v_func(
            "uniform",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let a = py_to_float_value(&args[0]);
                let b = py_to_float_value(&args[1]);
                Value::Float(a + (b - a) * py_random_f64())
            }),
        ),
    );
}
// 💡 seed(version=2)のstr/bytes: int.from_bytes(a + sha512(a))を種にする
pub fn py_random_seed_bytes(bytes: &[u8]) {
    let mut combined = bytes.to_vec();
    combined.extend_from_slice(&py_sha512_family(bytes, 512));
    // 💡 ビッグエンディアンの整数として下位ワード列へ直す
    let mut key: Vec<u32> = Vec::new();
    let mut end = combined.len();
    while end > 0 {
        let start = end.saturating_sub(4);
        let mut word = 0u32;
        for &b in &combined[start..end] {
            word = (word << 8) | b as u32;
        }
        key.push(word);
        end = start;
    }
    while key.len() > 1 && *key.last().unwrap() == 0 {
        key.pop();
    }
    if key.is_empty() {
        key.push(0);
    }
    RANDOM_STATE.with(|s| s.borrow_mut().init_by_array(&key));
}
// 💡 seed(version=1)のstr/bytes（旧方式の再現用）
pub fn py_random_seed_version1(text: &str) -> BigInt {
    let mut chars = text.chars();
    let mut x: u64 = match chars.next() {
        Some(c) => (c as u64) << 7,
        None => 0,
    };
    // 💡 先頭文字も含めて全文字を混ぜる
    for c in text.chars() {
        x = 1000003u64.wrapping_mul(x) ^ c as u64;
    }
    x ^= text.chars().count() as u64;
    if x == u64::MAX {
        BigInt::from_i64(-2)
    } else {
        BigInt::from_u64(x)
    }
}
