# 📌 Unicodeデータ表（unicode_data.go）の生成
# Python版（unicodedata）と同じ判定・正規化・大小変換になるよう、
# 開発時にPythonのunicodedataから表を生成してGoソースへ埋め込む。
# 単体バイナリの実行時にはPythonは不要。
# 使い方: python3 gen_unicode.py > unicode_data.go
import sys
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


def emit_ranges(name, rs):
    print(f"var {name} = []pyRange32{{")
    line = "\t"
    for lo, hi in rs:
        item = f"{{{lo}, {hi}}}, "
        if len(line) + len(item) > 100:
            print(line)
            line = "\t"
        line += item
    if line.strip():
        print(line)
    print("}")


def main():
    print("// 📌 Unicodeデータ表（gen_unicode.pyで生成、編集しない）")
    print(f"// 💡 Python unicodedata {unicodedata.unidata_version} 準拠")
    print("package main")
    print()
    print("type pyRange32 struct{ lo, hi int32 }")
    print()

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
    print("var pyCategoryRanges = []struct {")
    print("\tlo, hi int32")
    print("\tcat    string")
    print("}{")
    line = "\t"
    for lo, hi, cat in cats:
        item = f'{{{lo}, {hi}, "{cat}"}}, '
        if len(line) + len(item) > 100:
            print(line)
            line = "\t"
        line += item
    if line.strip():
        print(line)
    print("}")
    print()

    # 📌 文字述語（str.is* の単一文字判定）
    for name, method in [
        ("pyAlphaRanges", str.isalpha),
        ("pyDigitRanges", str.isdigit),
        ("pyDecimalRanges", str.isdecimal),
        ("pyNumericRanges", str.isnumeric),
        ("pyAlnumRanges", str.isalnum),
        ("pySpaceRanges", str.isspace),
        ("pyLowerRanges", str.islower),
        ("pyUpperRanges", str.isupper),
        ("pyTitleRanges", str.istitle),
        ("pyPrintableRanges", str.isprintable),
        ("pyIdentifierStartRanges", lambda c: c.isidentifier()),
        ("pyIdentifierContinueRanges", lambda c: ("a" + c).isidentifier()),
    ]:
        emit_ranges(name, ranges(method))
        print()

    # 📌 結合クラス（0以外）
    print("var pyCombiningClass = map[rune]uint8{")
    line = "\t"
    for cp in range(MAX_CP):
        if 0xD800 <= cp <= 0xDFFF:
            continue
        cc = unicodedata.combining(chr(cp))
        if cc:
            item = f"{cp}: {cc}, "
            if len(line) + len(item) > 100:
                print(line)
                line = "\t"
            line += item
    if line.strip():
        print(line)
    print("}")
    print()

    # 📌 分解（正準・互換）。ハングル音節は算法で処理するので除く
    for name, compat in [("pyDecompCanonical", False), ("pyDecompCompat", True)]:
        print(f"var {name} = map[rune][]rune{{")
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
            print(f"\t{cp}: {{{vals}}},")
        print("}")
        print()

    # 📌 合成（正準分解2文字で、NFC合成に戻るもの）
    print("var pyComposition = map[[2]rune]rune{")
    line = "\t"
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
            item = f"{{{a}, {b}}}: {cp}, "
            if len(line) + len(item) > 100:
                print(line)
                line = "\t"
            line += item
    if line.strip():
        print(line)
    print("}")
    print()

    # 📌 大小変換（単一文字の完全対応付け、変化するものだけ）
    for name, method in [
        ("pyUpperMap", str.upper),
        ("pyLowerMap", str.lower),
        ("pyTitleMap", str.title),
        ("pyCasefoldMap", str.casefold),
    ]:
        print(f"var {name} = map[rune]string{{")
        for cp in range(MAX_CP):
            if 0xD800 <= cp <= 0xDFFF:
                continue
            ch = chr(cp)
            mapped = method(ch)
            if mapped != ch:
                esc = mapped.encode("unicode_escape").decode("ascii")
                print(f'\t{cp}: "{esc}",')
        print("}")
        print()


if __name__ == "__main__":
    main()
