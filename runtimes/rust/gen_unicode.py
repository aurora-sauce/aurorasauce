# 📌 Unicodeデータ表（src/unicode_data.rs）の生成
# Python版（unicodedata）と同じ判定・正規化・大小変換になるよう、
# 開発時にPythonのunicodedataから表を生成してRustソースへ埋め込む。
# 単体バイナリの実行時にはPythonは不要。
# 使い方: python3 runtimes/rust/gen_unicode.py > runtimes/rust/src/unicode_data.rs
import unicodedata

MAX_CP = 0x110000


def ranges(pred):
    out = []
    start = None
    for cp in range(MAX_CP):
        if 0xD800 <= cp <= 0xDFFF:
            ok = False
        else:
            ok = pred(chr(cp))
        if ok and start is None:
            start = cp
        if not ok and start is not None:
            out.append((start, cp - 1))
            start = None
    if start is not None:
        out.append((start, MAX_CP - 1))
    return out


# 💡 表は二分探索できるようキー昇順の静的スライスにする。
# 行詰めの個数は既存の unicode_data.rs の書式に合わせる
def emit_packed(name, type_str, items, per_line):
    print(f"pub static {name}: &[{type_str}] = &[")
    for i in range(0, len(items), per_line):
        print("    " + "".join(items[i : i + per_line]))
    print("];")


def emit_ranges(name, rs):
    emit_packed(name, "(u32, u32)", [f"({lo},{hi})," for lo, hi in rs], 8)


# 💡 ASCII印字可能文字はそのまま、それ以外は \u{...} 形式にする
def escape_str(s):
    out = []
    for ch in s:
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif 0x20 <= ord(ch) <= 0x7E:
            out.append(ch)
        else:
            out.append(f"\\u{{{ord(ch):x}}}")
    return "".join(out)


def main():
    print("// 📌 Unicodeデータ表（gen_unicode.pyで生成、編集しない）")
    print(f"// 💡 Python unicodedata {unicodedata.unidata_version} 準拠")

    # 📌 カテゴリ（範囲ごとにカテゴリ文字列）
    cats = []
    start = 0
    prev = unicodedata.category(chr(0))
    for cp in range(1, MAX_CP):
        cat = "Cs" if 0xD800 <= cp <= 0xDFFF else unicodedata.category(chr(cp))
        if cat != prev:
            cats.append((start, cp - 1, prev))
            start, prev = cp, cat
    cats.append((start, MAX_CP - 1, prev))
    emit_packed(
        "PY_CATEGORY_RANGES",
        "(u32, u32, &str)",
        [f'({lo},{hi},"{cat}"),' for lo, hi, cat in cats],
        6,
    )

    # 📌 文字述語（str.is* の単一文字判定）
    for name, method in [
        ("PY_ALPHA_RANGES", str.isalpha),
        ("PY_DIGIT_RANGES", str.isdigit),
        ("PY_DECIMAL_RANGES", str.isdecimal),
        ("PY_NUMERIC_RANGES", str.isnumeric),
        ("PY_ALNUM_RANGES", str.isalnum),
        ("PY_SPACE_RANGES", str.isspace),
        ("PY_LOWER_RANGES", str.islower),
        ("PY_UPPER_RANGES", str.isupper),
        ("PY_TITLE_RANGES", str.istitle),
        ("PY_PRINTABLE_RANGES", str.isprintable),
        ("PY_IDENTIFIER_START_RANGES", lambda c: c.isidentifier()),
        ("PY_IDENTIFIER_CONTINUE_RANGES", lambda c: ("a" + c).isidentifier()),
    ]:
        emit_ranges(name, ranges(method))

    # 📌 結合クラス（0以外）
    combining = []
    for cp in range(MAX_CP):
        if 0xD800 <= cp <= 0xDFFF:
            continue
        cc = unicodedata.combining(chr(cp))
        if cc:
            combining.append(f"({cp},{cc}),")
    emit_packed("PY_COMBINING_CLASS", "(u32, u8)", combining, 10)

    # 📌 分解（正準・互換）。ハングル音節は算法で処理するので除く
    for name, compat in [("PY_DECOMP_CANONICAL", False), ("PY_DECOMP_COMPAT", True)]:
        print(f"pub static {name}: &[(u32, &[u32])] = &[")
        for cp in range(MAX_CP):
            if 0xD800 <= cp <= 0xDFFF or 0xAC00 <= cp <= 0xD7A3:
                continue
            decomp = unicodedata.decomposition(chr(cp))
            if not decomp:
                continue
            parts = decomp.split()
            if parts[0].startswith("<"):
                if not compat:
                    continue
                parts = parts[1:]
            elif compat:
                continue
            vals = ", ".join(str(int(p, 16)) for p in parts)
            print(f"    ({cp}, &[{vals}]),")
        print("];")

    # 📌 合成（正準分解2文字で、NFC合成に戻るもの）。
    # 二分探索のため (先行文字, 結合文字) の昇順に並べる
    composition = []
    for cp in range(MAX_CP):
        if 0xD800 <= cp <= 0xDFFF or 0xAC00 <= cp <= 0xD7A3:
            continue
        decomp = unicodedata.decomposition(chr(cp))
        if not decomp:
            continue
        parts = decomp.split()
        if parts[0].startswith("<") or len(parts) != 2:
            continue
        a, b = (int(p, 16) for p in parts)
        if unicodedata.normalize("NFC", chr(a) + chr(b)) == chr(cp):
            composition.append((a, b, cp))
    composition.sort()
    emit_packed(
        "PY_COMPOSITION",
        "((u32, u32), u32)",
        [f"(({a},{b}),{cp})," for a, b, cp in composition],
        6,
    )

    # 📌 大小変換（単一文字の完全対応付け、変化するものだけ）
    for name, method in [
        ("PY_UPPER_MAP", str.upper),
        ("PY_LOWER_MAP", str.lower),
        ("PY_TITLE_MAP", str.title),
        ("PY_CASEFOLD_MAP", str.casefold),
    ]:
        print(f"pub static {name}: &[(u32, &str)] = &[")
        for cp in range(MAX_CP):
            if 0xD800 <= cp <= 0xDFFF:
                continue
            ch = chr(cp)
            mapped = method(ch)
            if mapped != ch:
                print(f'    ({cp}, "{escape_str(mapped)}"),')
        print("];")


if __name__ == "__main__":
    main()
