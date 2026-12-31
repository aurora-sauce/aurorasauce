# 🔐 ハッシュと符号化の組み込み
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import base64
import binascii
import hashlib
import hmac
import html
import zlib
from urllib.parse import quote_plus

from ._evaluator_common import (
    _BASE32_CROCKFORD_ALPHABET,
    _BASE36_ALPHABET,
    _BASE45_ALPHABET,
    _BASE58_ALPHABET,
    _BASE58_LIMIT,
    _BASE62_ALPHABET,
    _BASE91_ALPHABET,
    _ENCODING_LIMIT,
    _URL_SAFE,
    _XX_ALPHABET,
    _Z85_ALPHABET,
    AslRuntimeError,
)


class _EncodingMixin:
    """🔐 ハッシュと符号化の組み込み。Evaluator のミックスインとして使う。"""

    # 📌 ハッシュと符号化（Phase 28）
    def _encoding_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔐 文字列を UTF-8 のバイト列として扱う。ハッシュは
        # 元に戻せない要約で、符号化（Base64・16 進数・URL）は
        # 誰でも戻せる形への書き換え。どちらも暗号化ではない。
        text = self._require_string(values[0], line, name)
        if len(text) > _ENCODING_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は "
                f"{_ENCODING_LIMIT} 文字までです"
            )
        if name in ("hash_shake128", "hash_shake256"):
            # 🔐 出力の長さをバイト数で指定できるハッシュ。
            # 省略時は 32 バイト（64 桁）。短い出力は長い出力の
            # 先頭と一致する。長すぎる指定は書き方の誤りとする。
            length = 32
            if len(values) == 2:
                length = self._require_integer(
                    values[1], line, name, "バイト数"
                )
            if not 1 <= length <= 512:
                raise AslRuntimeError(
                    f"line {line}: {name} のバイト数は "
                    "1 から 512 までで書いてください"
                )
            algorithm = (
                hashlib.shake_128
                if name == "hash_shake128"
                else hashlib.shake_256
            )
            return algorithm(text.encode("utf-8")).hexdigest(length)
        if name in (
            "hash_md5",
            "hash_sha1",
            "hash_sha224",
            "hash_sha256",
            "hash_sha384",
            "hash_sha512",
            "hash_sha3_256",
            "hash_sha3_512",
            "hash_sha3_224",
            "hash_sha3_384",
            "hash_blake2s",
            "hash_blake2b",
            "hash_sha512_224",
            "hash_sha512_256",
        ):
            # 🔐 小文字の 16 進数で返す。同じ文字列からは常に
            # 同じ値になり、少しでも違うと大きく変わる。方式は
            # 名前に含め、桁数だけでは決めない（SHA-256 と
            # SHA3-256 はどちらも 64 桁）。
            algorithm = {
                # 🔐 MD5・SHA-1 は古い方式で、改ざん防止には
                # 使えない。古い値との照合用にだけ用意する。
                "hash_md5": lambda data: hashlib.md5(
                    data, usedforsecurity=False
                ),
                "hash_sha1": lambda data: hashlib.sha1(
                    data, usedforsecurity=False
                ),
                "hash_sha224": hashlib.sha224,
                "hash_sha256": hashlib.sha256,
                "hash_sha384": hashlib.sha384,
                "hash_sha512": hashlib.sha512,
                "hash_sha3_256": hashlib.sha3_256,
                "hash_sha3_512": hashlib.sha3_512,
                "hash_sha3_224": hashlib.sha3_224,
                "hash_sha3_384": hashlib.sha3_384,
                "hash_blake2s": hashlib.blake2s,
                "hash_blake2b": hashlib.blake2b,
                # 🔐 SHA-512 を切り詰めた方式で、SHA-224 /
                # SHA-256 とは別の値になる。
                "hash_sha512_224": lambda data: hashlib.new(
                    "sha512_224", data
                ),
                "hash_sha512_256": lambda data: hashlib.new(
                    "sha512_256", data
                ),
            }[name]
            return algorithm(text.encode("utf-8")).hexdigest()
        if name in (
            "hmac_md5",
            "hmac_sha1",
            "hmac_sha224",
            "hmac_sha256",
            "hmac_sha384",
            "hmac_sha512",
            "hmac_sha3_256",
            "hmac_sha3_512",
            "hmac_sha3_224",
            "hmac_sha3_384",
            "hmac_sha512_224",
            "hmac_sha512_256",
            "hmac_blake2s",
            "hmac_blake2b",
            "hmac_matches",
        ):
            # 🔐 鍵と組み合わせたハッシュ。鍵を知らない相手は
            # 同じ値を再現できないため、改ざんの確認に使える
            # （鍵そのものは結果から分からない）。鍵も文字列で、
            # 空の鍵は書き方の誤りとして知らせる。照合では方式の
            # 省略時は SHA-256 とし、大文字・小文字は区別しない。
            key = self._require_string(values[1], line, name)
            if not key:
                raise AslRuntimeError(
                    f"line {line}: {name} の鍵は"
                    "空でない文字列で書いてください"
                )
            if len(key) > _ENCODING_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の鍵は "
                    f"{_ENCODING_LIMIT} 文字までです"
                )
            algorithms = {
                # 🔐 MD5・SHA-1 の HMAC は古い値との照合用で、
                # 新しい改ざん防止には使わない。
                "md5": (
                    lambda data=b"": hashlib.md5(
                        data, usedforsecurity=False
                    ),
                    32,
                ),
                "sha1": (
                    lambda data=b"": hashlib.sha1(
                        data, usedforsecurity=False
                    ),
                    40,
                ),
                "sha224": (hashlib.sha224, 56),
                "sha256": (hashlib.sha256, 64),
                "sha384": (hashlib.sha384, 96),
                "sha512": (hashlib.sha512, 128),
                "sha3_256": (hashlib.sha3_256, 64),
                "sha3_512": (hashlib.sha3_512, 128),
                "sha3_224": (hashlib.sha3_224, 56),
                "sha3_384": (hashlib.sha3_384, 96),
                # 🔐 SHA-512 を切り詰めた方式で、SHA-224 /
                # SHA-256 の HMAC とは別の値になる。
                "sha512_224": (
                    lambda data=b"": hashlib.new(
                        "sha512_224", data
                    ),
                    56,
                ),
                "sha512_256": (
                    lambda data=b"": hashlib.new(
                        "sha512_256", data
                    ),
                    64,
                ),
                "blake2s": (hashlib.blake2s, 64),
                "blake2b": (hashlib.blake2b, 128),
            }
            if name == "hmac_matches":
                algorithm_name = "sha256"
                if len(values) == 4:
                    algorithm_name = self._require_string(
                        values[3], line, name
                    )
                chosen = algorithms.get(algorithm_name)
                if chosen is None:
                    raise AslRuntimeError(
                        f"line {line}: {name} の方式は "
                        '"md5" / "sha1" / "sha224" / '
                        '"sha256" / "sha384" / '
                        '"sha512" / "sha3_224" / "sha3_256" / '
                        '"sha3_384" / "sha3_512" / '
                        '"sha512_224" / "sha512_256" / '
                        '"blake2s" / "blake2b" '
                        "のどれかで書いてください"
                    )
                digest, digits = chosen
                expected = (
                    self._require_string(values[2], line, name)
                    .strip()
                    .lower()
                )
                if len(expected) != digits or any(
                    char not in "0123456789abcdef"
                    for char in expected
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の値は "
                        f"{algorithm_name} の {digits} 桁の"
                        "16 進数で書いてください"
                    )
            else:
                digest, digits = algorithms[name.removeprefix("hmac_")]
                expected = None
            actual = hmac.new(
                key.encode("utf-8"),
                text.encode("utf-8"),
                digest,
            ).hexdigest()
            if expected is None:
                return actual
            return hmac.compare_digest(actual, expected)
        if name in (
            "checksum_crc32",
            "checksum_adler32",
            "checksum_fnv1a_32",
            "checksum_fnv1a_64",
            "checksum_djb2",
            "checksum_fnv1_32",
            "checksum_fnv1_64",
            "checksum_sdbm",
            "checksum_jenkins_32",
            "checksum_bkdr",
            "checksum_crc32c",
            "checksum_elf",
            "checksum_ap",
            "checksum_js",
        ):
            # 🔐 壊れていないかの確認用で、ハッシュより短い。
            # 0 以上の整数で返す。改ざんの防止には使えない。
            # FNV-1a は 32 ビット版と 64 ビット版、djb2 は
            # 32 ビットに収めた値を返す。空の文字列では
            # それぞれの初期値を返す。
            return self._checksum_value(
                text.encode("utf-8"),
                {
                    "checksum_crc32": "crc32",
                    "checksum_adler32": "adler32",
                    "checksum_fnv1a_32": "fnv1a32",
                    "checksum_fnv1a_64": "fnv1a64",
                    "checksum_djb2": "djb2",
                    "checksum_fnv1_32": "fnv132",
                    "checksum_fnv1_64": "fnv164",
                    "checksum_sdbm": "sdbm",
                    "checksum_jenkins_32": "jenkins32",
                    "checksum_bkdr": "bkdr",
                    "checksum_crc32c": "crc32c",
                    "checksum_elf": "elf",
                    "checksum_ap": "ap",
                    "checksum_js": "js",
                }[name],
            )
        if name == "checksum_matches":
            # 🔐 チェックサムの数と比べる。種類の省略時は CRC32。
            # 形の違う種類や範囲外の数は、一致しないのではなく
            # 書き方の誤りとして知らせる。
            expected = self._require_integer(
                values[1], line, name, "比べる数"
            )
            kind = "crc32"
            if len(values) == 3:
                kind = self._require_string(values[2], line, name)
            limits = {
                "crc32": 4294967295,
                "adler32": 4294967295,
                "fnv1a32": 4294967295,
                "fnv1a64": 18446744073709551615,
                "djb2": 4294967295,
                "fnv132": 4294967295,
                "fnv164": 18446744073709551615,
                "sdbm": 4294967295,
                "jenkins32": 4294967295,
                "bkdr": 4294967295,
                "crc32c": 4294967295,
                "elf": 4294967295,
                "ap": 4294967295,
                "js": 4294967295,
            }
            if kind not in limits:
                raise AslRuntimeError(
                    f"line {line}: {name} の種類は "
                    '"crc32" / "adler32" / "fnv1a32" / '
                    '"fnv1a64" / "djb2" / "fnv132" / '
                    '"fnv164" / "sdbm" / "jenkins32" / '
                    '"bkdr" / "crc32c" / "elf" / "ap" / "js" '
                    "のどれかで書いてください"
                )
            if not 0 <= expected <= limits[kind]:
                raise AslRuntimeError(
                    f"line {line}: {name} の比べる数は "
                    f"0 から {limits[kind]} までで書いてください"
                )
            actual = self._checksum_value(
                text.encode("utf-8"), kind
            )
            return actual == expected
        if name == "hash_matches":
            # 🔐 方式を書かない場合は従来どおりハッシュ値の長さ
            # （64 / 96 / 128 桁）から SHA-256 / SHA-384 /
            # SHA-512 を決める。SHA-224 や SHA3 のように長さだけ
            # では決まらない方式は、3 つ目の引数で名前を書く。
            # 大文字・小文字は区別しない。比べ方はかかる時間が
            # 位置で変わらない方法にする。
            expected = self._require_string(values[1], line, name)
            stripped = expected.strip().lower()
            named = {
                "md5": (
                    lambda data: hashlib.md5(
                        data, usedforsecurity=False
                    ),
                    32,
                ),
                "sha1": (
                    lambda data: hashlib.sha1(
                        data, usedforsecurity=False
                    ),
                    40,
                ),
                "sha224": (hashlib.sha224, 56),
                "sha256": (hashlib.sha256, 64),
                "sha384": (hashlib.sha384, 96),
                "sha512": (hashlib.sha512, 128),
                "sha3_256": (hashlib.sha3_256, 64),
                "sha3_512": (hashlib.sha3_512, 128),
                "sha3_224": (hashlib.sha3_224, 56),
                "sha3_384": (hashlib.sha3_384, 96),
                "blake2s": (hashlib.blake2s, 64),
                "blake2b": (hashlib.blake2b, 128),
                "sha512_224": (
                    lambda data: hashlib.new("sha512_224", data),
                    56,
                ),
                "sha512_256": (
                    lambda data: hashlib.new("sha512_256", data),
                    64,
                ),
            }
            if len(values) == 3:
                algorithm_name = self._require_string(
                    values[2], line, name
                )
                chosen = named.get(algorithm_name)
                if chosen is None:
                    raise AslRuntimeError(
                        f"line {line}: {name} の方式は "
                        '"md5" / "sha1" / "sha224" / '
                        '"sha256" / "sha384" / "sha512" / '
                        '"sha3_224" / "sha3_256" / "sha3_384" / '
                        '"sha3_512" / "blake2s" / "blake2b" / '
                        '"sha512_224" / "sha512_256" '
                        "のどれかで書いてください"
                    )
                algorithm, digits = chosen
                if len(stripped) != digits or any(
                    char not in "0123456789abcdef"
                    for char in stripped
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} のハッシュ値は "
                        f"{algorithm_name} の {digits} 桁の"
                        "16 進数で書いてください"
                    )
            else:
                algorithms = {
                    64: hashlib.sha256,
                    96: hashlib.sha384,
                    128: hashlib.sha512,
                }
                algorithm = algorithms.get(len(stripped))
                if algorithm is None or any(
                    char not in "0123456789abcdef"
                    for char in stripped
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} のハッシュ値は "
                        "64・96・128 桁の 16 進数で書いてください"
                    )
            actual = algorithm(text.encode("utf-8")).hexdigest()
            return hmac.compare_digest(actual, stripped)
        if name in (
            "is_valid_base64",
            "is_valid_hex",
            "is_valid_url_encoded",
            "is_valid_base64_url",
            "is_valid_base32",
            "is_valid_base85",
            "is_valid_base32_hex",
            "is_valid_ascii85",
            "is_valid_quoted_printable",
            "is_valid_base58",
            "is_valid_z85",
            "is_valid_base45",
            "is_valid_base62",
            "is_valid_base32_crockford",
            "is_valid_base36",
            "is_valid_base91",
            "is_valid_uu",
            "is_valid_xx",
            "is_valid_utf7",
            "is_valid_morse",
        ):
            # 🔐 形として読めるかだけを true / false で返す。
            # 中身が文字列（UTF-8）として読めるかまでは見ない。
            try:
                if name == "is_valid_base64":
                    self._base64_bytes(text, name, line)
                elif name == "is_valid_hex":
                    self._hex_bytes(text, name, line)
                elif name == "is_valid_base64_url":
                    self._base64_url_bytes(text, name, line)
                elif name == "is_valid_base32":
                    self._base32_bytes(text, name, line)
                elif name == "is_valid_base85":
                    self._base85_bytes(text, name, line)
                elif name == "is_valid_base32_hex":
                    self._base32_hex_bytes(text, name, line)
                elif name == "is_valid_ascii85":
                    self._ascii85_bytes(text, name, line)
                elif name == "is_valid_quoted_printable":
                    self._quoted_printable_bytes(text, name, line)
                elif name == "is_valid_base58":
                    self._base58_bytes(text, name, line)
                elif name == "is_valid_z85":
                    self._z85_bytes(text, name, line)
                elif name == "is_valid_base45":
                    self._base45_bytes(text, name, line)
                elif name == "is_valid_base62":
                    self._base62_bytes(text, name, line)
                elif name == "is_valid_base32_crockford":
                    self._base32_crockford_bytes(text, name, line)
                elif name == "is_valid_base36":
                    self._base36_bytes(text, name, line)
                elif name == "is_valid_base91":
                    self._base91_bytes(text, name, line)
                elif name == "is_valid_uu":
                    self._uu_bytes(text, name, line)
                elif name == "is_valid_xx":
                    self._xx_bytes(text, name, line)
                elif name == "is_valid_utf7":
                    self._utf7_text(text, name, line)
                elif name == "is_valid_morse":
                    self._morse_text(text, name, line)
                else:
                    self._url_bytes(text, name, line)
            except AslRuntimeError:
                return False
            return True
        if name == "is_valid_hash":
            # 🔐 ハッシュ値の形だけを見る。方式を書かない場合は
            # 対応する方式のどれかの桁数（56 / 64 / 96 / 128）の
            # 16 進数なら true。方式の書き違いは false ではなく
            # 書き方の誤りとして知らせる。前後の空白は取り除き、
            # 大文字・小文字は区別しない。
            digits_by_algorithm = {
                "md5": 32,
                "sha1": 40,
                "sha224": 56,
                "sha256": 64,
                "sha384": 96,
                "sha512": 128,
                "sha3_224": 56,
                "sha3_256": 64,
                "sha3_384": 96,
                "sha3_512": 128,
                "blake2s": 64,
                "blake2b": 128,
                "sha512_224": 56,
                "sha512_256": 64,
            }
            if len(values) == 2:
                algorithm_name = self._require_string(
                    values[1], line, name
                )
                digits = digits_by_algorithm.get(algorithm_name)
                if digits is None:
                    raise AslRuntimeError(
                        f"line {line}: {name} の方式は "
                        '"md5" / "sha1" / "sha224" / '
                        '"sha256" / "sha384" / "sha512" / '
                        '"sha3_224" / "sha3_256" / "sha3_384" / '
                        '"sha3_512" / "blake2s" / "blake2b" / '
                        '"sha512_224" / "sha512_256" '
                        "のどれかで書いてください"
                    )
                allowed = {digits}
            else:
                allowed = set(digits_by_algorithm.values())
            stripped = text.strip()
            return len(stripped) in allowed and all(
                char in "0123456789abcdefABCDEF"
                for char in stripped
            )
        if name in (
            "ascii85_to_hex",
            "hex_to_ascii85",
            "quoted_printable_to_hex",
            "hex_to_quoted_printable",
        ):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "ascii85_to_hex":
                result = self._ascii85_bytes(text, name, line).hex()
            elif name == "hex_to_ascii85":
                result = base64.a85encode(
                    self._hex_bytes(text, name, line)
                ).decode("ascii")
            elif name == "quoted_printable_to_hex":
                result = self._quoted_printable_bytes(
                    text, name, line
                ).hex()
            else:
                result = self._quoted_printable_encode(
                    self._hex_bytes(text, name, line)
                )
            return self._check_encoding_result(result, name, line)
        if name in (
            "base58_to_hex",
            "hex_to_base58",
            "z85_to_hex",
            "hex_to_z85",
        ):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "base58_to_hex":
                result = self._base58_bytes(text, name, line).hex()
            elif name == "hex_to_base58":
                result = self._base58_encode(
                    self._hex_bytes(text, name, line), name, line
                )
            elif name == "z85_to_hex":
                result = self._z85_bytes(text, name, line).hex()
            else:
                result = self._z85_encode(
                    self._hex_bytes(text, name, line), name, line
                )
            return self._check_encoding_result(result, name, line)
        if name in (
            "base45_to_hex",
            "hex_to_base45",
            "base62_to_hex",
            "hex_to_base62",
        ):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "base45_to_hex":
                result = self._base45_bytes(text, name, line).hex()
            elif name == "hex_to_base45":
                result = self._base45_encode(
                    self._hex_bytes(text, name, line)
                )
            elif name == "base62_to_hex":
                result = self._base62_bytes(text, name, line).hex()
            else:
                result = self._base62_encode(
                    self._hex_bytes(text, name, line), name, line
                )
            return self._check_encoding_result(result, name, line)
        if name in ("base91_to_hex", "hex_to_base91"):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "base91_to_hex":
                result = self._base91_bytes(text, name, line).hex()
            else:
                result = self._base91_encode(
                    self._hex_bytes(text, name, line)
                )
            return self._check_encoding_result(result, name, line)
        if name == "encode_base91":
            # 🔐 13 / 14 ビットを 2 文字にする符号化で、
            # Base64 より短くなる。
            result = self._base91_encode(text.encode("utf-8"))
            return self._check_encoding_result(result, name, line)
        if name == "decode_base91":
            return self._decode_bytes(
                self._base91_bytes(text, name, line), name, line
            )
        if name == "encode_uu":
            # 🔐 45 バイトごとに 1 行にし、行頭に長さの文字を
            # 付ける。0 は空白ではなく ` で書く。
            result = self._uu_encode(text.encode("utf-8"))
            return self._check_encoding_result(result, name, line)
        if name == "decode_uu":
            return self._decode_bytes(
                self._uu_bytes(text, name, line), name, line
            )
        if name in ("xx_to_hex", "hex_to_xx"):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "xx_to_hex":
                result = self._xx_bytes(text, name, line).hex()
            else:
                result = self._xx_encode(
                    self._hex_bytes(text, name, line)
                )
            return self._check_encoding_result(result, name, line)
        if name == "encode_xx":
            # 🔐 uuencode と同じく 45 バイトごとに 1 行にし、
            # 使う文字だけを記号・数字・英字に替えた形。
            result = self._xx_encode(text.encode("utf-8"))
            return self._check_encoding_result(result, name, line)
        if name == "decode_xx":
            return self._decode_bytes(
                self._xx_bytes(text, name, line), name, line
            )
        if name == "encode_utf7":
            # 🔐 ASCII の文字はそのまま残し、それ以外を + で
            # 始まる形で書く。+ そのものは +- になる。
            result = text.encode("utf-7").decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "decode_utf7":
            return self._utf7_text(text, name, line)
        if name in ("uu_to_hex", "hex_to_uu"):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "uu_to_hex":
                result = self._uu_bytes(text, name, line).hex()
            else:
                result = self._uu_encode(
                    self._hex_bytes(text, name, line)
                )
            return self._check_encoding_result(result, name, line)
        if name in ("encode_caesar", "decode_caesar"):
            # 🔐 英字だけをずらす古典暗号で、数字や記号・日本語は
            # そのまま残す。ずらす数は 26 で割った余りで効き、
            # 負の数も受け付ける。秘密を守る用途には使えない。
            shift = self._require_integer(
                values[1], line, name, "ずらす数"
            ) % 26
            if name == "decode_caesar":
                shift = -shift
            result = "".join(
                chr(
                    base + (ord(char) - base + shift) % 26
                )
                if char.isascii() and char.isalpha()
                else char
                for char in text
                for base in (65 if char.isupper() else 97,)
            )
            return self._check_encoding_result(result, name, line)
        if name in ("encode_atbash", "decode_atbash"):
            # 🔐 英字を a と z、b と y のように逆向きに対応させる
            # 古典暗号で、符号化と復号は同じ操作になる。
            result = "".join(
                chr(
                    base + 25 - (ord(char) - base)
                )
                if char.isascii() and char.isalpha()
                else char
                for char in text
                for base in (65 if char.isupper() else 97,)
            )
            return self._check_encoding_result(result, name, line)
        if name == "encode_morse":
            # 🔐 英字・数字・一部の記号をモールス信号にし、文字の
            # 間は空白 1 つ、単語の間は " / " で区切る。大文字・
            # 小文字は区別せず、連続した空白は単語の区切り 1 つに
            # まとめる。対応しない文字はエラーにする。
            result = self._morse_encode(text, name, line)
            return self._check_encoding_result(result, name, line)
        if name == "decode_morse":
            return self._morse_text(text, name, line)
        if name == "checksum_luhn":
            # 🔐 数字の並びの Luhn チェックで、正しければ true。
            # 空白とハイフンは取り除いてから見る。数字でない文字や
            # 数字が 2 つ未満のものは書き方の誤りとして知らせる。
            digits = text.replace(" ", "").replace("-", "")
            if len(digits) < 2 or not digits.isascii() or not digits.isdigit():
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "数字を 2 つ以上並べた形で書いてください"
                )
            total = 0
            for index, char in enumerate(reversed(digits)):
                value = int(char)
                if index % 2 == 1:
                    value *= 2
                    if value > 9:
                        value -= 9
                total += value
            return total % 10 == 0
        if name == "encode_base45":
            # 🔐 2 バイトを 3 文字、余った 1 バイトを 2 文字に
            # する。空白も使う文字の 1 つなので、復号では前後の
            # 空白を取り除かない。
            result = self._base45_encode(text.encode("utf-8"))
            return self._check_encoding_result(result, name, line)
        if name == "decode_base45":
            return self._decode_bytes(
                self._base45_bytes(text, name, line), name, line
            )
        if name == "encode_base62":
            # 🔐 数字・大文字・小文字だけを使う。先頭の 0 バイトは
            # 0 の並びとして残す。
            result = self._base62_encode(
                text.encode("utf-8"), name, line
            )
            return self._check_encoding_result(result, name, line)
        if name == "decode_base62":
            return self._decode_bytes(
                self._base62_bytes(text, name, line), name, line
            )
        if name in (
            "base32_crockford_to_hex",
            "hex_to_base32_crockford",
            "base36_to_hex",
            "hex_to_base36",
        ):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "base32_crockford_to_hex":
                result = self._base32_crockford_bytes(
                    text, name, line
                ).hex()
            elif name == "hex_to_base32_crockford":
                result = self._base32_crockford_encode(
                    self._hex_bytes(text, name, line)
                )
            elif name == "base36_to_hex":
                result = self._base36_bytes(text, name, line).hex()
            else:
                result = self._base36_encode(
                    self._hex_bytes(text, name, line), name, line
                )
            return self._check_encoding_result(result, name, line)
        if name == "encode_base32_crockford":
            # 🔐 見間違えやすい文字を除いた 32 文字で、5 ビット
            # ずつ書き、埋めの = は付けない。
            result = self._base32_crockford_encode(
                text.encode("utf-8")
            )
            return self._check_encoding_result(result, name, line)
        if name == "decode_base32_crockford":
            return self._decode_bytes(
                self._base32_crockford_bytes(text, name, line),
                name,
                line,
            )
        if name == "encode_base36":
            # 🔐 数字と小文字だけを使う。先頭の 0 バイトは
            # 0 の並びとして残す。
            result = self._base36_encode(
                text.encode("utf-8"), name, line
            )
            return self._check_encoding_result(result, name, line)
        if name == "decode_base36":
            return self._decode_bytes(
                self._base36_bytes(text, name, line), name, line
            )
        if name == "encode_base58":
            # 🔐 見間違えやすい 0・O・I・l を除いた 58 文字で
            # 書く。先頭の 0 バイトは 1 の並びとして残す。
            result = self._base58_encode(
                text.encode("utf-8"), name, line
            )
            return self._check_encoding_result(result, name, line)
        if name == "decode_base58":
            return self._decode_bytes(
                self._base58_bytes(text, name, line), name, line
            )
        if name == "encode_z85":
            # 🔐 4 バイトを 5 文字にする符号化で、引用符と
            # バックスラッシュを含まない 85 文字を使う。
            result = self._z85_encode(
                text.encode("utf-8"), name, line
            )
            return self._check_encoding_result(result, name, line)
        if name == "decode_z85":
            return self._decode_bytes(
                self._z85_bytes(text, name, line), name, line
            )
        if name == "encode_punycode":
            # 🔐 ASCII の文字はそのまま残し、それ以外を ASCII の
            # 文字と数字で表す。ドメイン名の検証はしない。
            try:
                result = text.encode("punycode").decode("ascii")
            except UnicodeError:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "Punycode に変換できません"
                ) from None
            return self._check_encoding_result(result, name, line)
        if name == "decode_punycode":
            return self._punycode_text(text, name, line)
        if name == "is_valid_punycode":
            # 🔐 encode_punycode の出力と一致する形だけを真とする。
            try:
                self._punycode_text(text, name, line)
            except AslRuntimeError:
                return False
            return True
        if name == "encode_ascii85":
            # 🔐 4 バイトを 5 文字にする符号化で、Base85 とは
            # 使う文字の範囲が違う（! から u まで）。
            result = base64.a85encode(
                text.encode("utf-8")
            ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "decode_ascii85":
            return self._decode_bytes(
                self._ascii85_bytes(text, name, line), name, line
            )
        if name in (
            "base32_hex_to_hex",
            "hex_to_base32_hex",
            "base85_to_hex",
            "hex_to_base85",
        ):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "base32_hex_to_hex":
                result = self._base32_hex_bytes(
                    text, name, line
                ).hex()
            elif name == "hex_to_base32_hex":
                result = base64.b32hexencode(
                    self._hex_bytes(text, name, line)
                ).decode("ascii")
            elif name == "base85_to_hex":
                result = self._base85_bytes(text, name, line).hex()
            else:
                result = base64.b85encode(
                    self._hex_bytes(text, name, line)
                ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "encode_quoted_printable":
            # 🔐 メールで使う形。読める ASCII はそのまま残し、
            # それ以外（空白・タブ・改行・= も含む）は =XX に
            # する。行の折り返しは入れない。
            result = self._quoted_printable_encode(
                text.encode("utf-8")
            )
            return self._check_encoding_result(result, name, line)
        if name == "decode_quoted_printable":
            return self._decode_bytes(
                self._quoted_printable_bytes(text, name, line),
                name,
                line,
            )
        if name == "encode_base85":
            # 🔐 4 バイトを 5 文字にする符号化で、Base64 より
            # 短くなる。使う文字は空白を含まない。
            result = base64.b85encode(
                text.encode("utf-8")
            ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "decode_base85":
            return self._decode_bytes(
                self._base85_bytes(text, name, line), name, line
            )
        if name == "encode_base32_hex":
            # 🔐 Base32 の文字を 0 から 9 と A から V にした形。
            # 並び順が元のバイト列の順とそろう。
            result = base64.b32hexencode(
                text.encode("utf-8")
            ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "decode_base32_hex":
            return self._decode_bytes(
                self._base32_hex_bytes(text, name, line), name, line
            )
        if name in ("base32_to_hex", "hex_to_base32"):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "base32_to_hex":
                result = self._base32_bytes(text, name, line).hex()
            else:
                result = base64.b32encode(
                    self._hex_bytes(text, name, line)
                ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "encode_base32":
            # 🔐 大文字と数字 2 から 7 で書き、長さを 8 の倍数に
            # そろえる = の埋めを付ける。
            result = base64.b32encode(
                text.encode("utf-8")
            ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "decode_base32":
            return self._decode_bytes(
                self._base32_bytes(text, name, line), name, line
            )
        if name in (
            "base64_to_base64_url",
            "base64_url_to_base64",
            "hex_to_base64_url",
            "base64_url_to_hex",
        ):
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            if name == "base64_to_base64_url":
                data = self._base64_bytes(text, name, line)
                result = (
                    base64.urlsafe_b64encode(data)
                    .decode("ascii")
                    .rstrip("=")
                )
            elif name == "base64_url_to_base64":
                data = self._base64_url_bytes(text, name, line)
                result = base64.b64encode(data).decode("ascii")
            elif name == "hex_to_base64_url":
                data = self._hex_bytes(text, name, line)
                result = (
                    base64.urlsafe_b64encode(data)
                    .decode("ascii")
                    .rstrip("=")
                )
            else:
                result = self._base64_url_bytes(
                    text, name, line
                ).hex()
            return self._check_encoding_result(result, name, line)
        if name == "encode_url_plus":
            # 🔐 フォーム送信の形。空白は + にし、それ以外は
            # encode_url と同じく %XX にする（+ そのものは %2B）。
            result = quote_plus(text, safe="")
            return self._check_encoding_result(result, name, line)
        if name == "decode_url_plus":
            # 🔐 + を空白に戻してから %XX を読む。%2B は + の
            # まま残るため、encode_url_plus と往復できる。
            return self._decode_bytes(
                self._url_bytes(
                    text.replace("+", " "), name, line
                ),
                name,
                line,
            )
        if name == "encode_base64_url":
            # 🔐 + と / の代わりに - と _ を使い、= の埋めは
            # 付けない。URL の中にそのまま置ける形。
            result = (
                base64.urlsafe_b64encode(text.encode("utf-8"))
                .decode("ascii")
                .rstrip("=")
            )
            return self._check_encoding_result(result, name, line)
        if name == "decode_base64_url":
            return self._decode_bytes(
                self._base64_url_bytes(text, name, line), name, line
            )
        if name == "base64_to_hex":
            # 🔐 文字列に戻さず、バイト列のまま形だけ変える。
            result = self._base64_bytes(text, name, line).hex()
            return self._check_encoding_result(result, name, line)
        if name == "hex_to_base64":
            result = base64.b64encode(
                self._hex_bytes(text, name, line)
            ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "encode_html":
            # 🔐 < > & と引用符を、HTML の中で文字として
            # 表示される形に変える。
            result = html.escape(text, quote=True)
            return self._check_encoding_result(result, name, line)
        if name == "decode_html":
            return html.unescape(text)
        if name == "encode_base64":
            # 🔐 標準の文字（A-Z a-z 0-9 + /）と = の埋めで書き、
            # 改行は入れない。
            result = base64.b64encode(
                text.encode("utf-8")
            ).decode("ascii")
            return self._check_encoding_result(result, name, line)
        if name == "decode_base64":
            return self._decode_bytes(
                self._base64_bytes(text, name, line), name, line
            )
        if name == "encode_hex":
            # 🔐 UTF-8 のバイトごとに 2 桁の小文字 16 進数にする。
            result = text.encode("utf-8").hex()
            return self._check_encoding_result(result, name, line)
        if name == "decode_hex":
            return self._decode_bytes(
                self._hex_bytes(text, name, line), name, line
            )
        if name == "encode_url":
            # 🔐 予約されていない文字だけそのまま残し、それ以外は
            # UTF-8 のバイトごとに %XX にする。空白は + ではなく
            # %20 にする。
            pieces = []
            for char in text:
                if char in _URL_SAFE:
                    pieces.append(char)
                else:
                    pieces.extend(
                        f"%{byte:02X}"
                        for byte in char.encode("utf-8")
                    )
            return self._check_encoding_result(
                "".join(pieces), name, line
            )
        # 🔐 decode_url は %XX をバイトに戻す。+ は空白ではなく
        # + そのものとして扱う（encode_url が空白を %20 にする
        # ため、往復で意味が変わらない）。
        return self._decode_bytes(
            self._url_bytes(text, name, line), name, line
        )

    @staticmethod
    def _check_encoding_result(
        result: str, name: str, line: int
    ) -> str:
        # 🔐 符号化で長くなった結果も上限までに抑える。
        if len(result) > _ENCODING_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の結果は "
                f"{_ENCODING_LIMIT} 文字までです"
            )
        return result

    @staticmethod
    def _decode_bytes(data: bytes, name: str, line: int) -> str:
        # 🔐 戻したバイト列は UTF-8 の文字列でなければ受け付けない
        # （黙って別の文字に置き換えない）。
        try:
            return data.decode("utf-8")
        except UnicodeDecodeError:
            raise AslRuntimeError(
                f"line {line}: {name} の中身は"
                "文字列（UTF-8）として読めません"
            ) from None

    @staticmethod
    def _checksum_value(data: bytes, kind: str) -> int:
        # 🔐 チェックサムの計算を 1 か所に集める。FNV-1a は
        # 1 バイトごとに排他的論理和と素数との掛け算を繰り返し、
        # djb2 は 33 倍して足す。どちらも決まったビット数に
        # 収めるため、空の文字列では初期値を返す。
        if kind == "crc32":
            return zlib.crc32(data)
        if kind == "adler32":
            return zlib.adler32(data)
        if kind == "djb2":
            value = 5381
            for byte in data:
                value = ((value * 33) + byte) & 0xFFFFFFFF
            return value
        if kind == "sdbm":
            value = 0
            for byte in data:
                value = (byte + value * 65599) & 0xFFFFFFFF
            return value
        if kind == "jenkins32":
            # 🔐 Jenkins の one-at-a-time。足してずらして
            # 排他的論理和を取り、最後に混ぜ直す。
            value = 0
            for byte in data:
                value = (value + byte) & 0xFFFFFFFF
                value = (value + (value << 10)) & 0xFFFFFFFF
                value ^= value >> 6
            value = (value + (value << 3)) & 0xFFFFFFFF
            value ^= value >> 11
            value = (value + (value << 15)) & 0xFFFFFFFF
            return value
        if kind == "bkdr":
            # 🔐 BKDR は 131 倍して足す。空の文字列は 0。
            value = 0
            for byte in data:
                value = (value * 131 + byte) & 0xFFFFFFFF
            return value
        if kind == "crc32c":
            # 🔐 CRC32C（Castagnoli 多項式）で、通常の CRC32 とは
            # 別の値になる。
            value = 0xFFFFFFFF
            for byte in data:
                value ^= byte
                for _ in range(8):
                    if value & 1:
                        value = (value >> 1) ^ 0x82F63B78
                    else:
                        value >>= 1
            return value ^ 0xFFFFFFFF
        if kind == "elf":
            # 🔐 ELF ハッシュ。左へずらして足し、上位のビットを
            # 下位へ折り返す。空の文字列は 0。
            value = 0
            for byte in data:
                value = ((value << 4) + byte) & 0xFFFFFFFF
                high = value & 0xF0000000
                if high:
                    value ^= high >> 24
                value &= ~high & 0xFFFFFFFF
            return value
        if kind == "ap":
            # 🔐 AP ハッシュ。位置の偶数・奇数で混ぜ方を替える。
            value = 0xAAAAAAAA
            for index, byte in enumerate(data):
                if index % 2 == 0:
                    value ^= (
                        (value << 7) ^ byte ^ (value >> 3)
                    ) & 0xFFFFFFFF
                else:
                    value ^= ~(
                        (value << 11) + byte ^ (value >> 5)
                    ) & 0xFFFFFFFF
                value &= 0xFFFFFFFF
            return value
        if kind == "js":
            # 🔐 JS ハッシュ。1315423911 から始めて混ぜる。
            value = 1315423911
            for byte in data:
                value ^= (
                    (value << 5) + byte + (value >> 2)
                ) & 0xFFFFFFFF
                value &= 0xFFFFFFFF
            return value
        if kind in ("fnv1a32", "fnv132"):
            value, prime, mask = 2166136261, 16777619, 0xFFFFFFFF
        else:
            value = 14695981039346656037
            prime = 1099511628211
            mask = 0xFFFFFFFFFFFFFFFF
        for byte in data:
            if kind.startswith("fnv1a"):
                value = ((value ^ byte) * prime) & mask
            else:
                # 🔐 FNV-1 は掛け算が先で、排他的論理和が後。
                value = ((value * prime) & mask) ^ byte
        return value

    @staticmethod
    def _base91_encode(data: bytes) -> str:
        # 🔐 ビット列から 13 ビットを取り出し、値が小さい
        # ときだけ 14 ビットに広げて 2 文字で書く。
        pieces = []
        buffer = 0
        bits = 0
        for byte in data:
            buffer |= byte << bits
            bits += 8
            if bits > 13:
                value = buffer & 8191
                if value > 88:
                    buffer >>= 13
                    bits -= 13
                else:
                    value = buffer & 16383
                    buffer >>= 14
                    bits -= 14
                pieces.append(_BASE91_ALPHABET[value % 91])
                pieces.append(_BASE91_ALPHABET[value // 91])
        if bits:
            pieces.append(_BASE91_ALPHABET[buffer % 91])
            if bits > 7 or buffer > 90:
                pieces.append(_BASE91_ALPHABET[buffer // 91])
        return "".join(pieces)

    @classmethod
    def _base91_bytes(
        cls, text: str, name: str, line: int
    ) -> bytes:
        # 🔐 前後の空白だけ取り除く。使えない文字と、符号化
        # し直した形と一致しないものは受け付けない。
        stripped = text.strip()
        if any(char not in _BASE91_ALPHABET for char in stripped):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base91 の形ではありません"
            )
        data = bytearray()
        buffer = 0
        bits = 0
        pending = -1
        for char in stripped:
            value = _BASE91_ALPHABET.index(char)
            if pending < 0:
                pending = value
                continue
            value = pending + value * 91
            buffer |= value << bits
            bits += 13 if (value & 8191) > 88 else 14
            while bits >= 8:
                data.append(buffer & 0xFF)
                buffer >>= 8
                bits -= 8
            pending = -1
        if pending >= 0:
            data.append((buffer | (pending << bits)) & 0xFF)
        result = bytes(data)
        if cls._base91_encode(result) != stripped:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base91 の形ではありません"
            )
        return result

    # 🔐 モールス信号の対応表。英字・数字・一部の記号だけを
    # 扱い、復号では符号化し直した形と一致するものだけ受ける。
    _MORSE_CODES = {
        "a": ".-", "b": "-...", "c": "-.-.", "d": "-..",
        "e": ".", "f": "..-.", "g": "--.", "h": "....",
        "i": "..", "j": ".---", "k": "-.-", "l": ".-..",
        "m": "--", "n": "-.", "o": "---", "p": ".--.",
        "q": "--.-", "r": ".-.", "s": "...", "t": "-",
        "u": "..-", "v": "...-", "w": ".--", "x": "-..-",
        "y": "-.--", "z": "--..",
        "0": "-----", "1": ".----", "2": "..---",
        "3": "...--", "4": "....-", "5": ".....",
        "6": "-....", "7": "--...", "8": "---..",
        "9": "----.",
        ".": ".-.-.-", ",": "--..--", "?": "..--..",
        "'": ".----.", "!": "-.-.--", "/": "-..-.",
        "(": "-.--.", ")": "-.--.-", "&": ".-...",
        ":": "---...", ";": "-.-.-.", "=": "-...-",
        "+": ".-.-.", "-": "-....-", "_": "..--.-",
        '"': ".-..-.", "@": ".--.-.",
    }

    @classmethod
    def _morse_encode(cls, text: str, name: str, line: int) -> str:
        words = text.lower().split()
        pieces = []
        for word in words:
            codes = []
            for char in word:
                code = cls._MORSE_CODES.get(char)
                if code is None:
                    raise AslRuntimeError(
                        f"line {line}: {name} の文字列には"
                        "モールス信号にできない文字が"
                        "含まれています"
                    )
                codes.append(code)
            pieces.append(" ".join(codes))
        return " / ".join(pieces)

    @classmethod
    def _morse_text(cls, text: str, name: str, line: int) -> str:
        # 🔐 空の文字列は空のまま。単語の区切りは " / "、文字の
        # 区切りは空白 1 つで、符号化し直した形と一致しない
        # ものは受け付けない。復号結果は小文字になる。
        if not text:
            return ""
        reverse = {
            code: char for char, code in cls._MORSE_CODES.items()
        }
        words = []
        for word in text.split(" / "):
            chars = []
            for code in word.split(" "):
                char = reverse.get(code)
                if char is None:
                    raise AslRuntimeError(
                        f"line {line}: {name} の文字列は"
                        "モールス信号の形ではありません"
                    )
                chars.append(char)
            words.append("".join(chars))
        result = " ".join(words)
        if cls._morse_encode(result, name, line) != text:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "モールス信号の形ではありません"
            )
        return result

    @staticmethod
    def _uu_encode(data: bytes) -> str:
        # 🔐 3 バイトを 4 文字にし、45 バイトごとに改行する。
        # 行頭はその行のバイト数で、0 の文字は ` で書く。
        lines = []
        for start in range(0, len(data), 45):
            chunk = data[start : start + 45]
            pieces = [chr(len(chunk) + 32)]
            for index in range(0, len(chunk), 3):
                group = chunk[index : index + 3]
                padded = group + b"\x00" * (3 - len(group))
                values = (
                    padded[0] >> 2,
                    ((padded[0] & 3) << 4) | (padded[1] >> 4),
                    ((padded[1] & 15) << 2) | (padded[2] >> 6),
                    padded[2] & 63,
                )
                pieces.extend(
                    "`" if value == 0 else chr(value + 32)
                    for value in values
                )
            lines.append("".join(pieces))
        return "\n".join(lines)

    @classmethod
    def _uu_bytes(cls, text: str, name: str, line: int) -> bytes:
        # 🔐 行頭の長さと中身が合わない形、45 バイトを超える
        # 行、符号化し直した形と一致しないものは受け付けない。
        # 0 の文字は空白でも ` でも読める。末尾の改行は 1 つ
        # だけ許す。空の文字列は空のバイト列。
        body = text[:-1] if text.endswith("\n") else text
        if not body:
            if text:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "uuencode の形ではありません"
                )
            return b""
        data = bytearray()
        for row in body.split("\n"):
            if not row or not 33 <= ord(row[0]) <= 77:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "uuencode の形ではありません"
                )
            length = ord(row[0]) - 32
            encoded = row[1:]
            if len(encoded) != ((length + 2) // 3) * 4 or any(
                not 32 <= ord(char) <= 96 for char in encoded
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "uuencode の形ではありません"
                )
            values = [
                0 if char in " `" else ord(char) - 32
                for char in encoded
            ]
            decoded = bytearray()
            for index in range(0, len(values), 4):
                first, second, third, fourth = values[
                    index : index + 4
                ]
                decoded.extend(
                    (
                        (first << 2) | (second >> 4),
                        ((second & 15) << 4) | (third >> 2),
                        ((third & 3) << 6) | fourth,
                    )
                )
            data.extend(decoded[:length])
        result = bytes(data)
        if cls._uu_encode(result) != body.replace(" ", "`"):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "uuencode の形ではありません"
            )
        return result

    @staticmethod
    def _xx_encode(data: bytes) -> str:
        # 🔐 3 バイトを 4 文字にし、45 バイトごとに改行する。
        # 行頭はその行のバイト数を同じ文字表で書いたもの。
        lines = []
        for start in range(0, len(data), 45):
            chunk = data[start : start + 45]
            pieces = [_XX_ALPHABET[len(chunk)]]
            for index in range(0, len(chunk), 3):
                group = chunk[index : index + 3]
                padded = group + b"\x00" * (3 - len(group))
                values = (
                    padded[0] >> 2,
                    ((padded[0] & 3) << 4) | (padded[1] >> 4),
                    ((padded[1] & 15) << 2) | (padded[2] >> 6),
                    padded[2] & 63,
                )
                pieces.extend(_XX_ALPHABET[value] for value in values)
            lines.append("".join(pieces))
        return "\n".join(lines)

    @classmethod
    def _xx_bytes(cls, text: str, name: str, line: int) -> bytes:
        # 🔐 行頭の長さと中身が合わない形、45 バイトを超える
        # 行、符号化し直した形と一致しないものは受け付けない。
        # 末尾の改行は 1 つだけ許す。空の文字列は空のバイト列。
        body = text[:-1] if text.endswith("\n") else text
        if not body:
            if text:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "xxencode の形ではありません"
                )
            return b""
        data = bytearray()
        for row in body.split("\n"):
            if not row or row[0] not in _XX_ALPHABET:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "xxencode の形ではありません"
                )
            length = _XX_ALPHABET.index(row[0])
            encoded = row[1:]
            if (
                not 1 <= length <= 45
                or len(encoded) != ((length + 2) // 3) * 4
                or any(char not in _XX_ALPHABET for char in encoded)
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "xxencode の形ではありません"
                )
            values = [_XX_ALPHABET.index(char) for char in encoded]
            decoded = bytearray()
            for index in range(0, len(values), 4):
                first, second, third, fourth = values[
                    index : index + 4
                ]
                decoded.extend(
                    (
                        (first << 2) | (second >> 4),
                        ((second & 15) << 4) | (third >> 2),
                        ((third & 3) << 6) | fourth,
                    )
                )
            data.extend(decoded[:length])
        result = bytes(data)
        if cls._xx_encode(result) != body:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "xxencode の形ではありません"
            )
        return result

    @staticmethod
    def _utf7_text(text: str, name: str, line: int) -> str:
        # 🔐 ASCII 以外の文字を含む形や、符号化し直した形と
        # 一致しないものは受け付けない。
        if any(ord(char) > 127 for char in text):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "UTF-7 の形ではありません"
            )
        try:
            result = text.encode("ascii").decode("utf-7")
        except UnicodeError:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "UTF-7 の形ではありません"
            ) from None
        if result.encode("utf-7").decode("ascii") != text:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "UTF-7 の形ではありません"
            )
        return result

    @staticmethod
    def _base32_crockford_encode(data: bytes) -> str:
        # 🔐 バイト列を 5 ビットずつ切り、32 文字で書く。
        # 末尾に余ったビットは 0 で埋め、= の埋めは付けない。
        pieces = []
        buffer = 0
        bits = 0
        for byte in data:
            buffer = (buffer << 8) | byte
            bits += 8
            while bits >= 5:
                bits -= 5
                pieces.append(
                    _BASE32_CROCKFORD_ALPHABET[
                        (buffer >> bits) & 31
                    ]
                )
            buffer &= (1 << bits) - 1
        if bits:
            pieces.append(
                _BASE32_CROCKFORD_ALPHABET[
                    (buffer << (5 - bits)) & 31
                ]
            )
        return "".join(pieces)

    @staticmethod
    def _base32_crockford_bytes(
        text: str, name: str, line: int
    ) -> bytes:
        # 🔐 前後の空白だけ取り除く。小文字も読め、見間違え
        # やすい I・L は 1、O は 0 として読み、区切りの - は
        # 無視する。バイト列にできない長さ（8 文字の組で
        # 1・3・6 文字余る形）と、末尾の余りビットが 0 で
        # ない形は受け付けない。
        stripped = text.strip().upper().replace("-", "")
        stripped = (
            stripped.replace("I", "1")
            .replace("L", "1")
            .replace("O", "0")
        )
        if len(stripped) % 8 in (1, 3, 6) or any(
            char not in _BASE32_CROCKFORD_ALPHABET
            for char in stripped
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Crockford Base32 の形ではありません"
            )
        data = bytearray()
        buffer = 0
        bits = 0
        for char in stripped:
            buffer = (buffer << 5) | (
                _BASE32_CROCKFORD_ALPHABET.index(char)
            )
            bits += 5
            if bits >= 8:
                bits -= 8
                data.append((buffer >> bits) & 0xFF)
            buffer &= (1 << bits) - 1
        if buffer:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Crockford Base32 の形ではありません"
            )
        return bytes(data)

    @staticmethod
    def _base36_encode(data: bytes, name: str, line: int) -> str:
        # 🔐 全体を 1 つの数として 36 進数に直す。先頭の
        # 0 バイトは数にすると消えるため、0 の並びで残す。
        if len(data) > _BASE58_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の対象は "
                f"{_BASE58_LIMIT} バイトまでです"
            )
        leading = len(data) - len(data.lstrip(b"\x00"))
        number = int.from_bytes(data, "big") if data else 0
        digits = []
        while number:
            number, remainder = divmod(number, 36)
            digits.append(_BASE36_ALPHABET[remainder])
        return "0" * leading + "".join(reversed(digits))

    @staticmethod
    def _base36_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除く。大文字・小文字は区別
        # しない。使えない文字と、戻したバイト列が上限を
        # 超える形は受け付けない。先頭の 0 は 0 バイトとして
        # 数える。
        stripped = text.strip().lower()
        if any(char not in _BASE36_ALPHABET for char in stripped):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base36 の形ではありません"
            )
        leading = len(stripped) - len(stripped.lstrip("0"))
        number = 0
        for char in stripped:
            number = number * 36 + _BASE36_ALPHABET.index(char)
            if number.bit_length() > _BASE58_LIMIT * 8:
                raise AslRuntimeError(
                    f"line {line}: {name} の対象は "
                    f"{_BASE58_LIMIT} バイトまでです"
                )
        body = (
            number.to_bytes(
                (number.bit_length() + 7) // 8, "big"
            )
            if number
            else b""
        )
        data = b"\x00" * leading + body
        if len(data) > _BASE58_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の対象は "
                f"{_BASE58_LIMIT} バイトまでです"
            )
        return data

    @staticmethod
    def _base45_encode(data: bytes) -> str:
        # 🔐 2 バイトの組は 3 文字、余った 1 バイトは 2 文字。
        # 下の桁から先に書く決まり（RFC 9285）。
        pieces = []
        for start in range(0, len(data) - 1, 2):
            number = data[start] * 256 + data[start + 1]
            pieces.append(_BASE45_ALPHABET[number % 45])
            pieces.append(_BASE45_ALPHABET[(number // 45) % 45])
            pieces.append(_BASE45_ALPHABET[number // 2025])
        if len(data) % 2:
            number = data[-1]
            pieces.append(_BASE45_ALPHABET[number % 45])
            pieces.append(_BASE45_ALPHABET[number // 45])
        return "".join(pieces)

    @staticmethod
    def _base45_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 空白も使う文字の 1 つなので取り除かない。3 文字の
        # 組は 2 バイト、末尾の 2 文字は 1 バイトに収まる値だけ
        # を受け付け、1 文字だけ余る形は受け付けない。
        if len(text) % 3 == 1 or any(
            char not in _BASE45_ALPHABET for char in text
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base45 の形ではありません"
            )
        data = bytearray()
        position = 0
        while position < len(text):
            group = text[position : position + 3]
            number = sum(
                _BASE45_ALPHABET.index(char) * 45**index
                for index, char in enumerate(group)
            )
            limit = 65535 if len(group) == 3 else 255
            if number > limit:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "Base45 の形ではありません"
                )
            data.extend(
                number.to_bytes(2 if len(group) == 3 else 1, "big")
            )
            position += 3
        return bytes(data)

    @staticmethod
    def _base62_encode(data: bytes, name: str, line: int) -> str:
        # 🔐 全体を 1 つの数として 62 進数に直す。先頭の
        # 0 バイトは数にすると消えるため、0 の並びで残す。
        if len(data) > _BASE58_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の対象は "
                f"{_BASE58_LIMIT} バイトまでです"
            )
        leading = len(data) - len(data.lstrip(b"\x00"))
        number = int.from_bytes(data, "big") if data else 0
        digits = []
        while number:
            number, remainder = divmod(number, 62)
            digits.append(_BASE62_ALPHABET[remainder])
        return "0" * leading + "".join(reversed(digits))

    @staticmethod
    def _base62_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除く。使えない文字と、戻した
        # バイト列が上限を超える形は受け付けない。先頭の 0 は
        # 0 バイトとして数える。
        stripped = text.strip()
        if any(char not in _BASE62_ALPHABET for char in stripped):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base62 の形ではありません"
            )
        leading = len(stripped) - len(stripped.lstrip("0"))
        number = 0
        for char in stripped:
            number = number * 62 + _BASE62_ALPHABET.index(char)
            if number.bit_length() > _BASE58_LIMIT * 8:
                raise AslRuntimeError(
                    f"line {line}: {name} の対象は "
                    f"{_BASE58_LIMIT} バイトまでです"
                )
        body = (
            number.to_bytes(
                (number.bit_length() + 7) // 8, "big"
            )
            if number
            else b""
        )
        data = b"\x00" * leading + body
        if len(data) > _BASE58_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の対象は "
                f"{_BASE58_LIMIT} バイトまでです"
            )
        return data

    @staticmethod
    def _base58_encode(data: bytes, name: str, line: int) -> str:
        # 🔐 全体を 1 つの数として 58 進数に直す。先頭の
        # 0 バイトは数にすると消えるため、1 の並びで残す。
        if len(data) > _BASE58_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の対象は "
                f"{_BASE58_LIMIT} バイトまでです"
            )
        leading = len(data) - len(data.lstrip(b"\x00"))
        number = int.from_bytes(data, "big") if data else 0
        digits = []
        while number:
            number, remainder = divmod(number, 58)
            digits.append(_BASE58_ALPHABET[remainder])
        return "1" * leading + "".join(reversed(digits))

    @staticmethod
    def _base58_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除く。使えない文字と、戻した
        # バイト列が上限を超える形は受け付けない。先頭の 1 は
        # 0 バイトとして数えるため、同じバイト列の書き方は
        # 1 つだけになる。
        stripped = text.strip()
        if any(char not in _BASE58_ALPHABET for char in stripped):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base58 の形ではありません"
            )
        leading = len(stripped) - len(stripped.lstrip("1"))
        number = 0
        for char in stripped:
            number = number * 58 + _BASE58_ALPHABET.index(char)
            if number.bit_length() > _BASE58_LIMIT * 8:
                raise AslRuntimeError(
                    f"line {line}: {name} の対象は "
                    f"{_BASE58_LIMIT} バイトまでです"
                )
        body = (
            number.to_bytes(
                (number.bit_length() + 7) // 8, "big"
            )
            if number
            else b""
        )
        data = b"\x00" * leading + body
        if len(data) > _BASE58_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の対象は "
                f"{_BASE58_LIMIT} バイトまでです"
            )
        return data

    @staticmethod
    def _z85_encode(data: bytes, name: str, line: int) -> str:
        # 🔐 4 バイトの組ごとに 85 進数の 5 文字へ直す。
        # 組にできない長さは、埋めを勝手に足さず知らせる。
        if len(data) % 4:
            raise AslRuntimeError(
                f"line {line}: {name} の対象は"
                "4 バイトの倍数で書いてください"
            )
        pieces = []
        for start in range(0, len(data), 4):
            number = int.from_bytes(
                data[start : start + 4], "big"
            )
            digits = [""] * 5
            for position in range(4, -1, -1):
                number, remainder = divmod(number, 85)
                digits[position] = _Z85_ALPHABET[remainder]
            pieces.append("".join(digits))
        return "".join(pieces)

    @staticmethod
    def _z85_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除く。長さは 5 の倍数で、
        # 5 文字の値が 4 バイトに収まる形だけを受け付ける。
        stripped = text.strip()
        if len(stripped) % 5 or any(
            char not in _Z85_ALPHABET for char in stripped
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Z85 の形ではありません"
            )
        data = bytearray()
        for start in range(0, len(stripped), 5):
            number = 0
            for char in stripped[start : start + 5]:
                number = number * 85 + _Z85_ALPHABET.index(char)
            if number > 0xFFFFFFFF:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は"
                    "Z85 の形ではありません"
                )
            data.extend(number.to_bytes(4, "big"))
        return bytes(data)

    @staticmethod
    def _base64_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除き、途中にある空白・使えない
        # 文字・足りない = の埋めは形の誤りとして止める。
        stripped = text.strip()
        try:
            return base64.b64decode(
                stripped.encode("ascii"), validate=True
            )
        except (binascii.Error, UnicodeEncodeError):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base64 の形ではありません"
            ) from None

    @staticmethod
    def _base64_url_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 - と _ を使う形。= の埋めは有っても無くてもよいが、
        # 標準の + と / は受け付けない。
        stripped = text.strip()
        if any(
            char
            not in "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
            "abcdefghijklmnopqrstuvwxyz0123456789-_="
            for char in stripped
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "URL 用 Base64 の形ではありません"
            )
        padded = stripped.rstrip("=")
        if "=" in padded or len(padded) % 4 == 1:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "URL 用 Base64 の形ではありません"
            )
        padded += "=" * (-len(padded) % 4)
        try:
            return base64.urlsafe_b64decode(padded.encode("ascii"))
        except (binascii.Error, UnicodeEncodeError):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "URL 用 Base64 の形ではありません"
            ) from None

    @staticmethod
    def _base32_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 大文字・小文字のどちらでもよい。= の埋めは有っても
        # 無くてもよいが、付ける場合は長さに合った個数だけに
        # 限る。末尾の余りビットが 0 でない形も受け付けない。
        stripped = text.strip().upper()
        core = stripped.rstrip("=")
        padding = len(stripped) - len(core)
        expected = (-len(core)) % 8
        if (
            "=" in core
            or len(core) % 8 in (1, 3, 6)
            or (padding and padding != expected)
            or any(
                char not in "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
                for char in core
            )
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base32 の形ではありません"
            )
        try:
            data = base64.b32decode(
                (core + "=" * expected).encode("ascii")
            )
        except (binascii.Error, UnicodeEncodeError):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base32 の形ではありません"
            ) from None
        if base64.b32encode(data).decode("ascii").rstrip("=") != core:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base32 の形ではありません"
            )
        return data

    @staticmethod
    def _base85_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除く。5 文字で 4 バイトに戻し、
        # 末尾の短い組は 2 文字から 4 文字まで。長さが 5 の
        # 倍数より 1 多い形、使えない文字、値が大きすぎる組、
        # 同じバイト列に複数の書き方がある形は受け付けない。
        stripped = text.strip()
        if len(stripped) % 5 == 1:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base85 の形ではありません"
            )
        try:
            data = base64.b85decode(stripped.encode("ascii"))
        except (ValueError, UnicodeEncodeError):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base85 の形ではありません"
            ) from None
        if base64.b85encode(data).decode("ascii") != stripped:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base85 の形ではありません"
            )
        return data

    @staticmethod
    def _ascii85_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除く。文字は ! から u までで、
        # 0 の組を表す z の略記や途中の空白、値が大きすぎる組、
        # 同じバイト列に複数の書き方がある形は受け付けない
        # （encode_ascii85 の出力と一致する形だけ）。
        stripped = text.strip()
        if len(stripped) % 5 == 1 or any(
            not "!" <= char <= "u" for char in stripped
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Ascii85 の形ではありません"
            )
        try:
            data = base64.a85decode(stripped.encode("ascii"))
        except (ValueError, UnicodeEncodeError):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Ascii85 の形ではありません"
            ) from None
        if base64.a85encode(data).decode("ascii") != stripped:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Ascii85 の形ではありません"
            )
        return data

    @staticmethod
    def _quoted_printable_encode(data: bytes) -> str:
        # 🔐 読める ASCII はそのまま残し、空白・タブ・改行・=
        # とそれ以外は =XX にする。行の折り返しは入れない。
        return "".join(
            chr(byte)
            if 33 <= byte <= 126 and byte != 61
            else f"={byte:02X}"
            for byte in data
        )

    @staticmethod
    def _punycode_text(text: str, name: str, line: int) -> str:
        # 🔐 ASCII だけを受け付け、符号化し直して元の形と一致
        # するものだけを返す（同じ文字列に複数の書き方がある形や
        # 区切りの無い形は受け付けない）。前後の空白も文字として
        # 扱うため取り除かない。
        if any(ord(char) > 127 for char in text):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Punycode の形ではありません"
            )
        try:
            decoded = text.encode("ascii").decode("punycode")
            canonical = decoded.encode("punycode").decode("ascii")
        except (UnicodeError, OverflowError):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Punycode の形ではありません"
            ) from None
        if canonical != text:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Punycode の形ではありません"
            )
        return decoded

    @staticmethod
    def _quoted_printable_bytes(
        text: str, name: str, line: int
    ) -> bytes:
        # 🔐 = の後ろには 16 進数 2 桁が必要（小文字も可）。
        # 行末の = による折り返しや、途中の改行は受け付けない。
        # = 以外の文字は ASCII の読める文字（空白・タブ含む）
        # だけに限る。
        data = bytearray()
        position = 0
        while position < len(text):
            char = text[position]
            if char != "=":
                if not (" " <= char <= "~" or char == "\t"):
                    raise AslRuntimeError(
                        f"line {line}: {name} の文字列は"
                        "Quoted-Printable の形ではありません"
                    )
                data.append(ord(char))
                position += 1
                continue
            digits = text[position + 1 : position + 3]
            if len(digits) != 2 or any(
                digit not in "0123456789abcdefABCDEF"
                for digit in digits
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の = の後ろには"
                    "16 進数を 2 桁書いてください"
                )
            data.append(int(digits, 16))
            position += 3
        return bytes(data)

    @staticmethod
    def _base32_hex_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 文字は 0 から 9 と A から V。大文字・小文字の
        # どちらでもよい。= の埋めは有っても無くてもよいが、
        # 付ける場合は長さに合った個数だけに限る。末尾の
        # 余りビットが 0 でない形も受け付けない。
        stripped = text.strip().upper()
        core = stripped.rstrip("=")
        padding = len(stripped) - len(core)
        expected = (-len(core)) % 8
        if (
            "=" in core
            or len(core) % 8 in (1, 3, 6)
            or (padding and padding != expected)
            or any(
                char not in "0123456789ABCDEFGHIJKLMNOPQRSTUV"
                for char in core
            )
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base32hex の形ではありません"
            )
        try:
            data = base64.b32hexdecode(
                (core + "=" * expected).encode("ascii")
            )
        except (binascii.Error, UnicodeEncodeError):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base32hex の形ではありません"
            ) from None
        if (
            base64.b32hexencode(data).decode("ascii").rstrip("=")
            != core
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "Base32hex の形ではありません"
            )
        return data

    @staticmethod
    def _hex_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 前後の空白だけ取り除く。桁数は偶数で、数字は
        # 大文字・小文字のどちらでもよい。0x の前置きは付けない。
        stripped = text.strip()
        if len(stripped) % 2 or any(
            char not in "0123456789abcdefABCDEF" for char in stripped
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "16 進数の形ではありません"
            )
        try:
            return bytes.fromhex(stripped)
        except ValueError:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は"
                "16 進数の形ではありません"
            ) from None

    @staticmethod
    def _url_bytes(text: str, name: str, line: int) -> bytes:
        # 🔐 % の後ろには 16 進数 2 桁が必要。それ以外の文字は
        # そのまま UTF-8 のバイトにする。
        data = bytearray()
        position = 0
        while position < len(text):
            char = text[position]
            if char != "%":
                data.extend(char.encode("utf-8"))
                position += 1
                continue
            digits = text[position + 1 : position + 3]
            if len(digits) != 2 or any(
                digit not in "0123456789abcdefABCDEF"
                for digit in digits
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の % の後ろには"
                    "16 進数を 2 桁書いてください"
                )
            data.append(int(digits, 16))
            position += 3
        return bytes(data)
