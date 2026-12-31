# 🔢 数値の組み込み（後半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math
from decimal import Decimal

from ._evaluator_common import _MASK64, AslRuntimeError


class _NumericExpansionMixin:
    """🔢 数値の組み込み（後半）。Evaluator のミックスインとして使う。"""

    def _integer_percent5_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 5（Phase 90）。判定、計算、割合と
        # 分数。整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 / 79 と同じ。
        if name in ("ratio_to_percent", "percent_of_percent"):
            left = self._finite_number(values[0], line, name)
            if name == "ratio_to_percent":
                # 🔢 percent_to_ratio の逆（0.125 は 12.5）。
                result = left * 100
            else:
                right = self._finite_number(values[1], line, name)
                # 🔢 割合の割合（50% の 20% は 10%）。
                result = left * right / 100
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in ("add_fractions", "multiply_fractions"):
            numbers = [
                self._require_integer(value, line, name, f"{index} つ目")
                for index, value in enumerate(values, start=1)
            ]
            first_numerator, first_denominator = numbers[0], numbers[1]
            second_numerator, second_denominator = numbers[2], numbers[3]
            if first_denominator == 0 or second_denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            if name == "add_fractions":
                numerator = (
                    first_numerator * second_denominator
                    + second_numerator * first_denominator
                )
                denominator = first_denominator * second_denominator
            else:
                numerator = first_numerator * second_numerator
                denominator = first_denominator * second_denominator
            # 🔢 simplify_fraction と同じく約分し、分母は正にそろえる。
            divisor = math.gcd(numerator, denominator)
            numerator //= divisor
            denominator //= divisor
            if denominator < 0:
                numerator = -numerator
                denominator = -denominator
            return [numerator, denominator]
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_fibonacci_number":
            if value < 0:
                return False
            # 🔢 5n^2+4 か 5n^2-4 が平方数ならフィボナッチ数
            # （大きな整数でも溢れない）。
            for candidate in (5 * value * value + 4, 5 * value * value - 4):
                if candidate >= 0:
                    root = math.isqrt(candidate)
                    if root * root == candidate:
                        return True
            return False
        if name == "is_harshad_number":
            if value <= 0:
                return False
            return value % sum(int(digit) for digit in str(value)) == 0
        if name == "is_armstrong_number":
            if value < 0:
                return False
            digits = str(value)
            power = len(digits)
            return (
                sum(int(digit) ** power for digit in digits) == value
            )
        if name == "is_squarefree":
            if value == 0:
                return False
            if abs(value) > 10**12:
                raise AslRuntimeError(
                    f"line {line}: is_squarefree の値は絶対値が "
                    "1000000000000 以下で書いてください"
                )
            # 🔢 同じ素数を 2 回以上含まなければ平方因子を持たない
            # （メビウス関数が 0 でないことと同じ）。
            rest = abs(value)
            divisor = 2
            while divisor * divisor <= rest:
                if rest % divisor == 0:
                    rest //= divisor
                    if rest % divisor == 0:
                        return False
                divisor += 1 if divisor == 2 else 2
            return True
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "fibonacci_number": 10000,
            "catalan_number": 1000,
            "double_factorial": 1000,
            "primorial": 100,
            "partition_count": 500,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "fibonacci_number":
            # 🔢 0 番目を 0、1 番目を 1 とする。
            previous, current = 0, 1
            for _ in range(value):
                previous, current = current, previous + current
            return previous
        if name == "catalan_number":
            return math.comb(2 * value, value) // (value + 1)
        if name == "double_factorial":
            # 🔢 2 つ置きの積（0 と 1 はどちらも 1）。
            result = 1
            for factor in range(value, 1, -2):
                result *= factor
            return result
        if name == "primorial":
            # 🔢 その数以下の素数の積（2 未満なら空の積で 1）。
            result = 1
            for candidate in range(2, value + 1):
                if self._is_prime(candidate):
                    result *= candidate
            return result
        # 🔢 分割数は、大きさごとに分ける方法を数え上げる
        # （0 の分割は空の分け方の 1 通り）。
        counts = [0] * (value + 1)
        counts[0] = 1
        for part in range(1, value + 1):
            for total in range(part, value + 1):
                counts[total] += counts[total - part]
        return counts[value]

    def _integer_percent6_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 6（Phase 101）。判定、数列、割合と
        # 分数。整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 / 79 /
        # 90 と同じ。
        if name in (
            "is_heptagonal_number",
            "is_octagonal_number",
            "is_sphenic_number",
            "heptagonal_number",
            "octagonal_number",
            "tetrahedral_number",
            "lazy_caterer_number",
            "cake_number",
            "percent_to_basis_points",
            "basis_points_to_percent",
            "ratio_to_per_mille",
            "per_mille_to_ratio",
            "per_mille_to_fraction",
            "is_nonagonal_number",
            "is_decagonal_number",
            "is_semiprime_number",
            "nonagonal_number",
            "decagonal_number",
            "square_pyramidal_number",
            "jacobsthal_number",
            "pell_number",
            "ratio_to_basis_points",
            "basis_points_to_ratio",
            "basis_points_to_fraction",
            "fraction_to_per_mille",
            "fraction_to_basis_points",
            "is_hendecagonal_number",
            "is_dodecagonal_number",
            "is_practical_number",
            "hendecagonal_number",
            "dodecagonal_number",
            "pentagonal_pyramidal_number",
            "jacobsthal_lucas_number",
            "pell_lucas_number",
            "ratio_to_parts_per_million",
            "parts_per_million_to_ratio",
            "percent_to_parts_per_million",
            "parts_per_million_to_percent",
            "fraction_to_parts_per_million",
            "is_tridecagonal_number",
            "is_tetradecagonal_number",
            "is_smith_number",
            "tridecagonal_number",
            "tetradecagonal_number",
            "hexagonal_pyramidal_number",
            "tribonacci_number",
            "padovan_number",
            "ratio_to_parts_per_billion",
            "parts_per_billion_to_ratio",
            "percent_to_parts_per_billion",
            "parts_per_billion_to_percent",
            "fraction_to_parts_per_billion",
            "is_pentadecagonal_number",
            "is_hexadecagonal_number",
            "is_happy_number",
            "pentadecagonal_number",
            "hexadecagonal_number",
            "heptagonal_pyramidal_number",
            "perrin_number",
            "motzkin_number",
            "ratio_to_parts_per_trillion",
            "parts_per_trillion_to_ratio",
            "percent_to_parts_per_trillion",
            "parts_per_trillion_to_percent",
            "fraction_to_parts_per_trillion",
        ):
            return self._integer_percent7_builtin(name, values, line)
        if name in ("percent_to_per_mille", "per_mille_to_percent"):
            value = self._finite_number(values[0], line, name)
            # 🔢 パーミルは 1000 分率（12.5% は 125‰）。
            if name == "percent_to_per_mille":
                result = value * 10
            else:
                result = value / 10
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "subtract_fractions",
            "divide_fractions",
            "compare_fractions",
        ):
            numbers = [
                self._require_integer(value, line, name, f"{index} つ目")
                for index, value in enumerate(values, start=1)
            ]
            first_numerator, first_denominator = numbers[0], numbers[1]
            second_numerator, second_denominator = numbers[2], numbers[3]
            if first_denominator == 0 or second_denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            if name == "compare_fractions":
                # 🔢 分母の符号をそろえてから、たすき掛けで比べる
                # （小さいなら -1、等しいなら 0、大きいなら 1）。
                left = first_numerator * second_denominator
                right = second_numerator * first_denominator
                if first_denominator * second_denominator < 0:
                    left, right = right, left
                if left < right:
                    return -1
                return 1 if left > right else 0
            if name == "subtract_fractions":
                numerator = (
                    first_numerator * second_denominator
                    - second_numerator * first_denominator
                )
                denominator = first_denominator * second_denominator
            else:
                if second_numerator == 0:
                    raise AslRuntimeError(
                        f"line {line}: divide_fractions の割る分数の"
                        "分子に 0 は渡せません"
                    )
                numerator = first_numerator * second_denominator
                denominator = first_denominator * second_numerator
            # 🔢 simplify_fraction と同じく約分し、分母は正にそろえる。
            divisor = math.gcd(numerator, denominator)
            numerator //= divisor
            denominator //= divisor
            if denominator < 0:
                numerator = -numerator
                denominator = -denominator
            return [numerator, denominator]
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_pentagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 24n+1 が平方数で、その平方根を 6 で割った余りが
            # 5 なら五角数（大きな整数でも溢れない）。
            root = math.isqrt(24 * value + 1)
            return root * root == 24 * value + 1 and root % 6 == 5
        if name == "is_hexagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 8n+1 が平方数で、その平方根を 4 で割った余りが
            # 3 なら六角数。
            root = math.isqrt(8 * value + 1)
            return root * root == 8 * value + 1 and root % 4 == 3
        if name == "is_pronic_number":
            if value < 0:
                return False
            # 🔢 4n+1 が平方数なら、連続する 2 整数の積。
            root = math.isqrt(4 * value + 1)
            return root * root == 4 * value + 1
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "pentagonal_number": 1000000,
            "hexagonal_number": 1000000,
            "lucas_number": 10000,
            "bell_number": 200,
            "derangement_count": 1000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "pentagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする五角数。
            return value * (3 * value - 1) // 2
        if name == "hexagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする六角数。
            return value * (2 * value - 1)
        if name == "lucas_number":
            # 🔢 0 番目を 2、1 番目を 1 とし、フィボナッチ数と
            # 同じ足し方で進むリュカ数。
            previous, current = 2, 1
            for _ in range(value):
                previous, current = current, previous + current
            return previous
        if name == "bell_number":
            # 🔢 ベル数は、集合の分け方の総数（0 個は 1 通り）。
            # ベルの三角形を 1 行ずつ作って数える。
            row = [1]
            for _ in range(value):
                next_row = [row[-1]]
                for item in row:
                    next_row.append(next_row[-1] + item)
                row = next_row
            return row[0]
        # 🔢 完全順列の個数は、元の位置に 1 つも残らない
        # 並べ替えの数（0 個と 1 個はそれぞれ 1 通りと 0 通り）。
        previous, current = 1, 0
        if value == 0:
            return previous
        for count in range(2, value + 1):
            previous, current = current, (count - 1) * (
                current + previous
            )
        return current

    def _integer_percent7_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 7（Phase 112）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 / 79 /
        # 90 / 101 と同じ。
        if name in (
            "is_nonagonal_number",
            "is_decagonal_number",
            "is_semiprime_number",
            "nonagonal_number",
            "decagonal_number",
            "square_pyramidal_number",
            "jacobsthal_number",
            "pell_number",
            "ratio_to_basis_points",
            "basis_points_to_ratio",
            "basis_points_to_fraction",
            "fraction_to_per_mille",
            "fraction_to_basis_points",
            "is_hendecagonal_number",
            "is_dodecagonal_number",
            "is_practical_number",
            "hendecagonal_number",
            "dodecagonal_number",
            "pentagonal_pyramidal_number",
            "jacobsthal_lucas_number",
            "pell_lucas_number",
            "ratio_to_parts_per_million",
            "parts_per_million_to_ratio",
            "percent_to_parts_per_million",
            "parts_per_million_to_percent",
            "fraction_to_parts_per_million",
            "is_tridecagonal_number",
            "is_tetradecagonal_number",
            "is_smith_number",
            "tridecagonal_number",
            "tetradecagonal_number",
            "hexagonal_pyramidal_number",
            "tribonacci_number",
            "padovan_number",
            "ratio_to_parts_per_billion",
            "parts_per_billion_to_ratio",
            "percent_to_parts_per_billion",
            "parts_per_billion_to_percent",
            "fraction_to_parts_per_billion",
            "is_pentadecagonal_number",
            "is_hexadecagonal_number",
            "is_happy_number",
            "pentadecagonal_number",
            "hexadecagonal_number",
            "heptagonal_pyramidal_number",
            "perrin_number",
            "motzkin_number",
            "ratio_to_parts_per_trillion",
            "parts_per_trillion_to_ratio",
            "percent_to_parts_per_trillion",
            "parts_per_trillion_to_percent",
            "fraction_to_parts_per_trillion",
        ):
            return self._integer_percent8_builtin(name, values, line)
        if name in (
            "percent_to_basis_points",
            "basis_points_to_percent",
            "ratio_to_per_mille",
            "per_mille_to_ratio",
            "per_mille_to_fraction",
        ):
            value = self._finite_number(values[0], line, name)
            if name == "per_mille_to_fraction":
                # 🔢 表示と同じ十進の形から分数に直す
                # （125‰ は 1/8）。percent_to_fraction と同じ。
                decimal_value = Decimal(str(value)) / 1000
                numerator, denominator = (
                    decimal_value.as_integer_ratio()
                )
                divisor = math.gcd(numerator, denominator)
                return [numerator // divisor, denominator // divisor]
            # 🔢 ベーシスポイントは 1% の 100 分の 1
            # （1.25% は 125）。パーミルは 1000 分率で、
            # 比 0.125 は 125‰ になる。
            if name == "percent_to_basis_points":
                result = value * 100
            elif name == "basis_points_to_percent":
                result = value / 100
            elif name == "ratio_to_per_mille":
                result = value * 1000
            else:
                result = value / 1000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_heptagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 40n+9 が平方数で、その平方根を 10 で割った
            # 余りが 7 なら七角数（大きな整数でも溢れない）。
            root = math.isqrt(40 * value + 9)
            return root * root == 40 * value + 9 and root % 10 == 7
        if name == "is_octagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 12n+4 が平方数で、その平方根を 6 で割った
            # 余りが 4 なら八角数。
            root = math.isqrt(12 * value + 4)
            return root * root == 12 * value + 4 and root % 6 == 4
        if name == "is_sphenic_number":
            if value <= 0:
                return False
            if value > 10**12:
                raise AslRuntimeError(
                    f"line {line}: is_sphenic_number の値は "
                    "1000000000000 以下で書いてください"
                )
            # 🔢 異なる 3 つの素数の積なら楔数。同じ素数を
            # 2 回以上含む場合と、素因数が 3 個でない場合は
            # 違う（30 は 2×3×5 で楔数、60 は違う）。
            rest = value
            distinct = 0
            divisor = 2
            while divisor * divisor <= rest:
                if rest % divisor == 0:
                    distinct += 1
                    rest //= divisor
                    if rest % divisor == 0:
                        return False
                divisor += 1 if divisor == 2 else 2
            if rest > 1:
                distinct += 1
            return distinct == 3
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "heptagonal_number": 1000000,
            "octagonal_number": 1000000,
            "tetrahedral_number": 1000000,
            "lazy_caterer_number": 1000000,
            "cake_number": 1000000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "heptagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする七角数。
            return value * (5 * value - 3) // 2
        if name == "octagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする八角数。
            return value * (3 * value - 2)
        if name == "tetrahedral_number":
            # 🔢 三角数を積み重ねた四面体数（0 番目は 0）。
            return value * (value + 1) * (value + 2) // 6
        if name == "lazy_caterer_number":
            # 🔢 円を直線で切ったときの最大の分け数
            # （切らないときは 1 つ）。
            return value * (value + 1) // 2 + 1
        # 🔢 球を平面で切ったときの最大の分け数
        # （切らないときは 1 つ）。
        return (value**3 + 5 * value + 6) // 6

    def _integer_percent8_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 8（Phase 123）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 / 79 /
        # 90 / 101 / 112 と同じ。
        if name in (
            "is_hendecagonal_number",
            "is_dodecagonal_number",
            "is_practical_number",
            "hendecagonal_number",
            "dodecagonal_number",
            "pentagonal_pyramidal_number",
            "jacobsthal_lucas_number",
            "pell_lucas_number",
            "ratio_to_parts_per_million",
            "parts_per_million_to_ratio",
            "percent_to_parts_per_million",
            "parts_per_million_to_percent",
            "fraction_to_parts_per_million",
            "is_tridecagonal_number",
            "is_tetradecagonal_number",
            "is_smith_number",
            "tridecagonal_number",
            "tetradecagonal_number",
            "hexagonal_pyramidal_number",
            "tribonacci_number",
            "padovan_number",
            "ratio_to_parts_per_billion",
            "parts_per_billion_to_ratio",
            "percent_to_parts_per_billion",
            "parts_per_billion_to_percent",
            "fraction_to_parts_per_billion",
            "is_pentadecagonal_number",
            "is_hexadecagonal_number",
            "is_happy_number",
            "pentadecagonal_number",
            "hexadecagonal_number",
            "heptagonal_pyramidal_number",
            "perrin_number",
            "motzkin_number",
            "ratio_to_parts_per_trillion",
            "parts_per_trillion_to_ratio",
            "percent_to_parts_per_trillion",
            "parts_per_trillion_to_percent",
            "fraction_to_parts_per_trillion",
        ):
            return self._integer_percent9_builtin(name, values, line)
        if name in ("fraction_to_per_mille", "fraction_to_basis_points"):
            numerator = self._finite_number(values[0], line, name)
            denominator = self._finite_number(values[1], line, name)
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            # 🔢 分数をパーミル（1000 分率）やベーシスポイント
            # （1% の 100 分の 1）へ直す（1/8 は 125‰、1250）。
            scale = 1000 if name == "fraction_to_per_mille" else 10000
            result = numerator / denominator * scale
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "ratio_to_basis_points",
            "basis_points_to_ratio",
            "basis_points_to_fraction",
        ):
            value = self._finite_number(values[0], line, name)
            if name == "basis_points_to_fraction":
                # 🔢 表示と同じ十進の形から分数に直す
                # （125 は 1/80）。per_mille_to_fraction と同じ。
                decimal_value = Decimal(str(value)) / 10000
                numerator, denominator = (
                    decimal_value.as_integer_ratio()
                )
                divisor = math.gcd(numerator, denominator)
                return [numerator // divisor, denominator // divisor]
            # 🔢 比 0.0125 は 125 ベーシスポイントになる。
            if name == "ratio_to_basis_points":
                result = value * 10000
            else:
                result = value / 10000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_nonagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 56n+25 が平方数で、その平方根に 5 を足すと
            # 14 で割り切れるなら九角数（大きな整数でも溢れない）。
            root = math.isqrt(56 * value + 25)
            return (
                root * root == 56 * value + 25
                and (root + 5) % 14 == 0
            )
        if name == "is_decagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 16n+9 が平方数で、その平方根に 3 を足すと
            # 8 で割り切れるなら十角数。
            root = math.isqrt(16 * value + 9)
            return (
                root * root == 16 * value + 9
                and (root + 3) % 8 == 0
            )
        if name == "is_semiprime_number":
            if value <= 1:
                return False
            if value > 10**12:
                raise AslRuntimeError(
                    f"line {line}: is_semiprime_number の値は "
                    "1000000000000 以下で書いてください"
                )
            # 🔢 重複も数えた素因数がちょうど 2 個なら半素数
            # （4 は 2×2、6 は 2×3 で半素数、8 や 30 は違う）。
            rest = value
            factors = 0
            divisor = 2
            while divisor * divisor <= rest:
                while rest % divisor == 0:
                    factors += 1
                    rest //= divisor
                    if factors > 2:
                        return False
                divisor += 1 if divisor == 2 else 2
            if rest > 1:
                factors += 1
            return factors == 2
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "nonagonal_number": 1000000,
            "decagonal_number": 1000000,
            "square_pyramidal_number": 1000000,
            "jacobsthal_number": 10000,
            "pell_number": 10000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "nonagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする九角数。
            return value * (7 * value - 5) // 2
        if name == "decagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十角数。
            return value * (4 * value - 3)
        if name == "square_pyramidal_number":
            # 🔢 四角い底を積み重ねた四角錐数（0 番目は 0）。
            return value * (value + 1) * (2 * value + 1) // 6
        if name == "jacobsthal_number":
            # 🔢 0 番目を 0、1 番目を 1 とし、前の値と
            # 2 つ前の値の 2 倍を足して進むヤコブスタール数。
            previous, current = 0, 1
            for _ in range(value):
                previous, current = current, current + 2 * previous
            return previous
        # 🔢 0 番目を 0、1 番目を 1 とし、前の値の 2 倍と
        # 2 つ前の値を足して進むペル数。
        previous, current = 0, 1
        for _ in range(value):
            previous, current = current, 2 * current + previous
        return previous

    def _integer_percent9_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 9（Phase 134）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 / 79 /
        # 90 / 101 / 112 / 123 と同じ。
        if name in (
            "is_tridecagonal_number",
            "is_tetradecagonal_number",
            "is_smith_number",
            "tridecagonal_number",
            "tetradecagonal_number",
            "hexagonal_pyramidal_number",
            "tribonacci_number",
            "padovan_number",
            "ratio_to_parts_per_billion",
            "parts_per_billion_to_ratio",
            "percent_to_parts_per_billion",
            "parts_per_billion_to_percent",
            "fraction_to_parts_per_billion",
            "is_pentadecagonal_number",
            "is_hexadecagonal_number",
            "is_happy_number",
            "pentadecagonal_number",
            "hexadecagonal_number",
            "heptagonal_pyramidal_number",
            "perrin_number",
            "motzkin_number",
            "ratio_to_parts_per_trillion",
            "parts_per_trillion_to_ratio",
            "percent_to_parts_per_trillion",
            "parts_per_trillion_to_percent",
            "fraction_to_parts_per_trillion",
        ):
            return self._integer_percent10_builtin(name, values, line)
        if name == "fraction_to_parts_per_million":
            numerator = self._finite_number(values[0], line, name)
            denominator = self._finite_number(values[1], line, name)
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            # 🔢 分数を ppm（100 万分の 1 単位）へ直す
            # （1/8000 は 125 ppm）。
            result = numerator / denominator * 1000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "ratio_to_parts_per_million",
            "parts_per_million_to_ratio",
            "percent_to_parts_per_million",
            "parts_per_million_to_percent",
        ):
            value = self._finite_number(values[0], line, name)
            # 🔢 ppm は 100 万分の 1 単位で、比 0.000125 や
            # 0.0125% はどちらも 125 ppm になる。
            if name == "ratio_to_parts_per_million":
                result = value * 1000000
            elif name == "parts_per_million_to_ratio":
                result = value / 1000000
            elif name == "percent_to_parts_per_million":
                result = value * 10000
            else:
                result = value / 10000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_hendecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 72n+49 が平方数で、その平方根に 7 を足すと
            # 18 で割り切れるなら十一角数（大きな整数でも
            # 溢れない）。
            root = math.isqrt(72 * value + 49)
            return (
                root * root == 72 * value + 49
                and (root + 7) % 18 == 0
            )
        if name == "is_dodecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 5n+4 が平方数で、その平方根に 2 を足すと
            # 5 で割り切れるなら十二角数。
            root = math.isqrt(5 * value + 4)
            return (
                root * root == 5 * value + 4
                and (root + 2) % 5 == 0
            )
        if name == "is_practical_number":
            if value <= 0:
                return False
            if value > 10**12:
                raise AslRuntimeError(
                    f"line {line}: is_practical_number の値は "
                    "1000000000000 以下で書いてください"
                )
            # 🔢 実用数は、自分より小さい正の整数がどれも
            # 異なる約数の和で書ける数（1、2、4、6、8、12 など）。
            # 素因数を小さい順に見て、次の素数がそれまでの
            # 約数の合計に 1 を足した値以下なら実用数になる。
            rest = value
            divisor_sum = 1
            divisor = 2
            while divisor * divisor <= rest:
                if rest % divisor == 0:
                    if divisor > divisor_sum + 1:
                        return False
                    power_sum = 1
                    power = 1
                    while rest % divisor == 0:
                        rest //= divisor
                        power *= divisor
                        power_sum += power
                    divisor_sum *= power_sum
                divisor += 1 if divisor == 2 else 2
            if rest > 1 and rest > divisor_sum + 1:
                return False
            return True
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "hendecagonal_number": 1000000,
            "dodecagonal_number": 1000000,
            "pentagonal_pyramidal_number": 1000000,
            "jacobsthal_lucas_number": 10000,
            "pell_lucas_number": 10000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "hendecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十一角数。
            return value * (9 * value - 7) // 2
        if name == "dodecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十二角数。
            return value * (5 * value - 4)
        if name == "pentagonal_pyramidal_number":
            # 🔢 五角数を積み重ねた五角錐数（0 番目は 0）。
            return value * value * (value + 1) // 2
        if name == "jacobsthal_lucas_number":
            # 🔢 0 番目を 2、1 番目を 1 とし、前の値と
            # 2 つ前の値の 2 倍を足して進む
            # ヤコブスタール・リュカ数。
            previous, current = 2, 1
            for _ in range(value):
                previous, current = current, current + 2 * previous
            return previous
        # 🔢 0 番目も 1 番目も 2 とし、前の値の 2 倍と
        # 2 つ前の値を足して進むペル・リュカ数。
        previous, current = 2, 2
        for _ in range(value):
            previous, current = current, 2 * current + previous
        return previous

    def _integer_percent10_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 10（Phase 145）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 / 79 /
        # 90 / 101 / 112 / 123 / 134 と同じ。
        if name in (
            "is_pentadecagonal_number",
            "is_hexadecagonal_number",
            "is_happy_number",
            "pentadecagonal_number",
            "hexadecagonal_number",
            "heptagonal_pyramidal_number",
            "perrin_number",
            "motzkin_number",
            "ratio_to_parts_per_trillion",
            "parts_per_trillion_to_ratio",
            "percent_to_parts_per_trillion",
            "parts_per_trillion_to_percent",
            "fraction_to_parts_per_trillion",
        ):
            return self._integer_percent11_builtin(name, values, line)
        if name == "fraction_to_parts_per_billion":
            numerator = self._finite_number(values[0], line, name)
            denominator = self._finite_number(values[1], line, name)
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            # 🔢 分数を ppb（10 億分の 1 単位）へ直す
            # （1/8000000 は 125 ppb）。
            result = numerator / denominator * 1000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "ratio_to_parts_per_billion",
            "parts_per_billion_to_ratio",
            "percent_to_parts_per_billion",
            "parts_per_billion_to_percent",
        ):
            value = self._finite_number(values[0], line, name)
            # 🔢 ppb は 10 億分の 1 単位で、比 0.000000125 や
            # 0.0000125% はどちらも 125 ppb になる。
            if name == "ratio_to_parts_per_billion":
                result = value * 1000000000
            elif name == "parts_per_billion_to_ratio":
                result = value / 1000000000
            elif name == "percent_to_parts_per_billion":
                result = value * 10000000
            else:
                result = value / 10000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_tridecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 88n+81 が平方数で、その平方根に 9 を足すと
            # 22 で割り切れるなら十三角数（大きな整数でも
            # 溢れない）。
            root = math.isqrt(88 * value + 81)
            return (
                root * root == 88 * value + 81
                and (root + 9) % 22 == 0
            )
        if name == "is_tetradecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 24n+25 が平方数で、その平方根に 5 を足すと
            # 12 で割り切れるなら十四角数。
            root = math.isqrt(24 * value + 25)
            return (
                root * root == 24 * value + 25
                and (root + 5) % 12 == 0
            )
        if name == "is_smith_number":
            if value < 4:
                return False
            if value > 10**12:
                raise AslRuntimeError(
                    f"line {line}: is_smith_number の値は "
                    "1000000000000 以下で書いてください"
                )
            # 🔢 スミス数は合成数で、各桁の和が重複も数えた
            # 素因数の各桁の和と等しい数（22 は 2+2 と
            # 2 と 11 の桁の和 2+1+1 がどちらも 4）。
            # 素数では素因数が自分自身だけになるため除く。
            rest = value
            factor_digit_sum = 0
            factors = 0
            divisor = 2
            while divisor * divisor <= rest:
                while rest % divisor == 0:
                    rest //= divisor
                    factors += 1
                    factor_digit_sum += sum(
                        int(digit) for digit in str(divisor)
                    )
                divisor += 1 if divisor == 2 else 2
            if rest > 1:
                factors += 1
                factor_digit_sum += sum(
                    int(digit) for digit in str(rest)
                )
            if factors < 2:
                return False
            return factor_digit_sum == sum(
                int(digit) for digit in str(value)
            )
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "tridecagonal_number": 1000000,
            "tetradecagonal_number": 1000000,
            "hexagonal_pyramidal_number": 1000000,
            "tribonacci_number": 10000,
            "padovan_number": 10000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "tridecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十三角数。
            return value * (11 * value - 9) // 2
        if name == "tetradecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十四角数。
            return value * (6 * value - 5)
        if name == "hexagonal_pyramidal_number":
            # 🔢 六角数を積み重ねた六角錐数（0 番目は 0）。
            return value * (value + 1) * (4 * value - 1) // 6
        if name == "tribonacci_number":
            # 🔢 0 番目と 1 番目を 0、2 番目を 1 とし、前の
            # 3 つの値を足して進むトリボナッチ数。
            first, second, third = 0, 0, 1
            for _ in range(value):
                first, second, third = (
                    second,
                    third,
                    first + second + third,
                )
            return first
        # 🔢 0 番目から 2 番目までを 1 とし、2 つ前と
        # 3 つ前の値を足して進むパドヴァン数。
        first, second, third = 1, 1, 1
        for _ in range(value):
            first, second, third = second, third, first + second
        return first

    def _integer_percent11_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 11（Phase 156）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 / 79 /
        # 90 / 101 / 112 / 123 / 134 / 145 と同じ。
        if name == "fraction_to_parts_per_trillion":
            numerator = self._finite_number(values[0], line, name)
            denominator = self._finite_number(values[1], line, name)
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            # 🔢 分数を ppt（1 兆分の 1 単位）へ直す
            # （1/8000000000 は 125 ppt）。
            result = numerator / denominator * 1000000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "ratio_to_parts_per_trillion",
            "parts_per_trillion_to_ratio",
            "percent_to_parts_per_trillion",
            "parts_per_trillion_to_percent",
        ):
            value = self._finite_number(values[0], line, name)
            # 🔢 ppt は 1 兆分の 1 単位で、比 0.000000000125 や
            # 0.0000000125% はどちらも 125 ppt になる。
            if name == "ratio_to_parts_per_trillion":
                result = value * 1000000000000
            elif name == "parts_per_trillion_to_ratio":
                result = value / 1000000000000
            elif name == "percent_to_parts_per_trillion":
                result = value * 10000000000
            else:
                result = value / 10000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_pentadecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 104n+121 が平方数で、その平方根に 11 を足すと
            # 26 で割り切れるなら十五角数（大きな整数でも
            # 溢れない）。
            root = math.isqrt(104 * value + 121)
            return (
                root * root == 104 * value + 121
                and (root + 11) % 26 == 0
            )
        if name == "is_hexadecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 112n+144 が平方数で、その平方根に 12 を足すと
            # 28 で割り切れるなら十六角数。
            root = math.isqrt(112 * value + 144)
            return (
                root * root == 112 * value + 144
                and (root + 12) % 28 == 0
            )
        if name == "is_happy_number":
            if value <= 0:
                return False
            # 🔢 各桁の 2 乗の和を繰り返して 1 になれば
            # ハッピー数。1 にならない場合は 4 を含む
            # 循環に入るため、見た値を覚えて止める。
            seen: set[int] = set()
            current = value
            while current != 1 and current not in seen:
                seen.add(current)
                current = sum(
                    int(digit) * int(digit) for digit in str(current)
                )
            return current == 1
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "pentadecagonal_number": 1000000,
            "hexadecagonal_number": 1000000,
            "heptagonal_pyramidal_number": 1000000,
            "perrin_number": 10000,
            "motzkin_number": 10000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "pentadecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十五角数。
            return value * (13 * value - 11) // 2
        if name == "hexadecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十六角数。
            return value * (7 * value - 6)
        if name == "heptagonal_pyramidal_number":
            # 🔢 七角数を積み重ねた七角錐数（0 番目は 0）。
            return value * (value + 1) * (5 * value - 2) // 6
        if name == "perrin_number":
            # 🔢 0 番目を 3、1 番目を 0、2 番目を 2 とし、
            # 2 つ前と 3 つ前の値を足して進むペラン数。
            first, second, third = 3, 0, 2
            for _ in range(value):
                first, second, third = second, third, first + second
            return first
        # 🔢 0 番目も 1 番目も 1 とするモツキン数。
        # 漸化式 (n+3)M(n+1) = (2n+3)M(n) + 3nM(n-1) で進める。
        if value == 0:
            return 1
        previous, current = 1, 1
        for index in range(1, value):
            previous, current = current, (
                (2 * index + 3) * current + 3 * index * previous
            ) // (index + 3)
        return current

    def _integer_percent14_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 14（Phase 170）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりはこれまでの拡充と同じ。
        if name == "fraction_to_parts_per_sextillion":
            numerator = self._finite_number(values[0], line, name)
            denominator = self._finite_number(values[1], line, name)
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            # 🔢 分数を parts per sextillion（10 垓分の 1
            # 単位）へ直す（1/800000000000000000 は 1250）。
            result = numerator / denominator * 1000000000000000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "ratio_to_parts_per_sextillion",
            "parts_per_sextillion_to_ratio",
            "percent_to_parts_per_sextillion",
            "parts_per_sextillion_to_percent",
        ):
            value = self._finite_number(values[0], line, name)
            # 🔢 parts per sextillion は 10 垓分の 1 単位で、
            # 比 0.00000000000000000125 や
            # 0.000000000000000125% はどちらも 1250 になる。
            if name == "ratio_to_parts_per_sextillion":
                result = value * 1000000000000000000000
            elif name == "parts_per_sextillion_to_ratio":
                result = value / 1000000000000000000000
            elif name == "percent_to_parts_per_sextillion":
                result = value * 10000000000000000000
            else:
                result = value / 10000000000000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_henicosagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 152n+289 が平方数で、その平方根に 17 を足すと
            # 38 で割り切れるなら二十一角数（大きな整数でも
            # 溢れない）。
            root = math.isqrt(152 * value + 289)
            return (
                root * root == 152 * value + 289
                and (root + 17) % 38 == 0
            )
        if name == "is_docosagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 160n+324 が平方数で、その平方根に 18 を足すと
            # 40 で割り切れるなら二十二角数。
            root = math.isqrt(160 * value + 324)
            return (
                root * root == 160 * value + 324
                and (root + 18) % 40 == 0
            )
        if name == "is_kaprekar_number":
            if value <= 0:
                return False
            if value == 1:
                return True
            # 🔢 カプレカ数は、2 乗を途中で分けて足すと元の数に
            # 戻る整数（45 は 2025 を 20 と 25 に分けて
            # 20+25=45。右側が 0 の分け方は数えない）。
            square = value * value
            divisor = 10
            while divisor <= square:
                left, right = divmod(square, divisor)
                if right > 0 and left + right == value:
                    return True
                divisor *= 10
            return False
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "henicosagonal_number": 1000000,
            "docosagonal_number": 1000000,
            "decagonal_pyramidal_number": 1000000,
            "derangement_number": 10000,
            "euler_up_down_number": 1000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "henicosagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする二十一角数。
            return value * (19 * value - 17) // 2
        if name == "docosagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする二十二角数。
            return value * (10 * value - 9)
        if name == "decagonal_pyramidal_number":
            # 🔢 十角数を積み重ねた十角錐数（0 番目は 0）。
            return value * (value + 1) * (8 * value - 5) // 6
        if name == "derangement_number":
            # 🔢 完全順列の数。0 番目は 1、1 番目は 0 とし、
            # D(n) = (n - 1) * (D(n-1) + D(n-2)) で進む。
            if value == 0:
                return 1
            previous, current = 1, 0
            for index in range(2, value + 1):
                previous, current = (
                    current,
                    (index - 1) * (current + previous),
                )
            return current
        # 🔢 オイラー上下数。0 番目を 1 とし、偶数番目の項だけを
        # 二項係数で重み付けして足す漸化式で進む。
        sequence = [1]
        for index in range(1, value + 1):
            sequence.append(
                sum(
                    math.comb(index - 1, step)
                    * sequence[step]
                    * sequence[index - 1 - step]
                    for step in range(0, index, 2)
                )
            )
        return sequence[value]

    def _integer_percent13_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 13（Phase 166）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりはこれまでの拡充と同じ。
        if name == "fraction_to_parts_per_quintillion":
            numerator = self._finite_number(values[0], line, name)
            denominator = self._finite_number(values[1], line, name)
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            # 🔢 分数を parts per quintillion（100 京分の 1
            # 単位）へ直す（1/800000000000000 は 1250）。
            result = numerator / denominator * 1000000000000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "ratio_to_parts_per_quintillion",
            "parts_per_quintillion_to_ratio",
            "percent_to_parts_per_quintillion",
            "parts_per_quintillion_to_percent",
        ):
            value = self._finite_number(values[0], line, name)
            # 🔢 parts per quintillion は 100 京分の 1 単位で、
            # 比 0.00000000000000125 や
            # 0.000000000000125% はどちらも 1250 になる。
            if name == "ratio_to_parts_per_quintillion":
                result = value * 1000000000000000000
            elif name == "parts_per_quintillion_to_ratio":
                result = value / 1000000000000000000
            elif name == "percent_to_parts_per_quintillion":
                result = value * 10000000000000000
            else:
                result = value / 10000000000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_nonadecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 136n+225 が平方数で、その平方根に 15 を足すと
            # 34 で割り切れるなら十九角数（大きな整数でも
            # 溢れない）。
            root = math.isqrt(136 * value + 225)
            return (
                root * root == 136 * value + 225
                and (root + 15) % 34 == 0
            )
        if name == "is_icosagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 144n+256 が平方数で、その平方根に 16 を足すと
            # 36 で割り切れるなら二十角数。
            root = math.isqrt(144 * value + 256)
            return (
                root * root == 144 * value + 256
                and (root + 16) % 36 == 0
            )
        if name == "is_powerful_number":
            if value <= 0:
                return False
            if value > 10**12:
                raise AslRuntimeError(
                    f"line {line}: is_powerful_number の値は "
                    "1000000000000 以下で書いてください"
                )
            # 🔢 冪力数は、素因数分解に現れる素数がすべて
            # 2 乗以上で含まれる整数（1 も含む。4、8、9、36
            # は冪力数で、2、6、12 は違う）。
            rest = value
            divisor = 2
            while divisor * divisor <= rest:
                if rest % divisor == 0:
                    rest //= divisor
                    if rest % divisor != 0:
                        return False
                    while rest % divisor == 0:
                        rest //= divisor
                divisor += 1 if divisor == 2 else 2
            return rest == 1
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "nonadecagonal_number": 1000000,
            "icosagonal_number": 1000000,
            "nonagonal_pyramidal_number": 1000000,
            "hofstadter_q_number": 10000,
            "integer_partition_number": 10000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "nonadecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十九角数。
            return value * (17 * value - 15) // 2
        if name == "icosagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする二十角数。
            return value * (9 * value - 8)
        if name == "nonagonal_pyramidal_number":
            # 🔢 九角数を積み重ねた九角錐数（0 番目は 0）。
            return value * (value + 1) * (7 * value - 4) // 6
        if name == "hofstadter_q_number":
            # 🔢 0 番目を 0、1 番目と 2 番目を 1 とし、
            # Q(n) = Q(n - Q(n-1)) + Q(n - Q(n-2)) で進む
            # ホフスタッター Q 数列。
            if value == 0:
                return 0
            sequence = [0, 1, 1]
            for index in range(3, value + 1):
                sequence.append(
                    sequence[index - sequence[index - 1]]
                    + sequence[index - sequence[index - 2]]
                )
            return sequence[value]
        # 🔢 整数分割数。0 の分け方は 1 通りとし、五角数定理の
        # 漸化式で求める（大きな値でも溢れない）。
        partitions = [0] * (value + 1)
        partitions[0] = 1
        for total in range(1, value + 1):
            result = 0
            step = 1
            while True:
                first = step * (3 * step - 1) // 2
                second = step * (3 * step + 1) // 2
                if first > total and second > total:
                    break
                sign = 1 if step % 2 else -1
                if first <= total:
                    result += sign * partitions[total - first]
                if second <= total:
                    result += sign * partitions[total - second]
                step += 1
            partitions[total] = result
        return partitions[value]

    def _integer_percent12_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 12（Phase 162）。判定、数列、割合。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりはこれまでの拡充と同じ。
        if name == "fraction_to_parts_per_quadrillion":
            numerator = self._finite_number(values[0], line, name)
            denominator = self._finite_number(values[1], line, name)
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の分母に 0 は渡せません"
                )
            # 🔢 分数を ppq（1 京分の 1 単位）へ直す
            # （1/8000000000000 は 125 ppq）。
            result = numerator / denominator * 1000000000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in (
            "ratio_to_parts_per_quadrillion",
            "parts_per_quadrillion_to_ratio",
            "percent_to_parts_per_quadrillion",
            "parts_per_quadrillion_to_percent",
        ):
            value = self._finite_number(values[0], line, name)
            # 🔢 ppq は 1 京分の 1 単位で、
            # 比 0.000000000000125 や 0.0000000000125% は
            # どちらも 125 ppq になる。
            if name == "ratio_to_parts_per_quadrillion":
                result = value * 1000000000000000
            elif name == "parts_per_quadrillion_to_ratio":
                result = value / 1000000000000000
            elif name == "percent_to_parts_per_quadrillion":
                result = value * 10000000000000
            else:
                result = value / 10000000000000
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_heptadecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 120n+169 が平方数で、その平方根に 13 を足すと
            # 30 で割り切れるなら十七角数（大きな整数でも
            # 溢れない）。
            root = math.isqrt(120 * value + 169)
            return (
                root * root == 120 * value + 169
                and (root + 13) % 30 == 0
            )
        if name == "is_octadecagonal_number":
            if value < 0:
                return False
            if value == 0:
                return True
            # 🔢 128n+196 が平方数で、その平方根に 14 を足すと
            # 32 で割り切れるなら十八角数。
            root = math.isqrt(128 * value + 196)
            return (
                root * root == 128 * value + 196
                and (root + 14) % 32 == 0
            )
        if name == "is_composite_number":
            # 🔢 合成数は 1 より大きく、素数ではない整数。
            return value > 1 and not self._is_prime(value)
        # 🔢 数列の計算は、結果が大きくなりすぎない範囲に限る。
        limits = {
            "heptadecagonal_number": 1000000,
            "octadecagonal_number": 1000000,
            "octagonal_pyramidal_number": 1000000,
            "narayana_number": 10000,
            "recaman_number": 10000,
        }
        limit = limits[name]
        if not 0 <= value <= limit:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 0 から {limit} までで"
                "書いてください"
            )
        if name == "heptadecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十七角数。
            return value * (15 * value - 13) // 2
        if name == "octadecagonal_number":
            # 🔢 0 番目を 0、1 番目を 1 とする十八角数。
            return value * (8 * value - 7)
        if name == "octagonal_pyramidal_number":
            # 🔢 八角数を積み重ねた八角錐数（0 番目は 0）。
            return value * (value + 1) * (2 * value - 1) // 2
        if name == "narayana_number":
            # 🔢 0 番目から 2 番目までを 1 とし、前の値と
            # 3 つ前の値を足して進むナラヤナ数。
            first, second, third = 1, 1, 1
            for _ in range(value):
                first, second, third = (
                    second,
                    third,
                    first + third,
                )
            return first
        # 🔢 0 番目を 0 とし、引いても正で未出なら引き、
        # そうでなければ足して進むレカマン数。
        current = 0
        seen = {0}
        for step in range(1, value + 1):
            candidate = current - step
            if candidate <= 0 or candidate in seen:
                candidate = current + step
            current = candidate
            seen.add(current)
        return current

    @staticmethod
    def _divisor_sum(target: int) -> int:
        # 🔢 正の約数の合計（その数自身も含む）。
        total = 0
        divisor = 1
        while divisor * divisor <= target:
            if target % divisor == 0:
                total += divisor
                if divisor * divisor != target:
                    total += target // divisor
            divisor += 1
        return total

    def _require_base(self, value: object, line: int, name: str) -> int:
        # 🔢 進数は 2 から 36 まで（数字と英小文字で書ける範囲）。
        base = self._require_integer(value, line, name, "進数")
        if not 2 <= base <= 36:
            raise AslRuntimeError(
                f"line {line}: {name} の進数は 2 から 36 までで"
                "書いてください"
            )
        return base

    @staticmethod
    def _digits_in_base(value: int, base: int) -> list[int]:
        # 🔢 0 以上の整数を、大きい桁から並べたリストにする。
        if value == 0:
            return [0]
        digits: list[int] = []
        while value > 0:
            digits.append(value % base)
            value //= base
        return digits[::-1]

    @staticmethod
    def _from_base_text(text: str, base: int, line: int) -> int:
        # 🔢 符号（任意）＋数字・英字だけを受け付け、接頭辞や
        # 空白、下線入りは受け付けない。英字は大文字も可。
        body = text[1:] if text[:1] in ("+", "-") else text
        if not body or len(body) > 10000:
            raise AslRuntimeError(
                f"line {line}: from_base の文字列は 1 文字から "
                "10000 文字までの数字・英字で書いてください"
            )
        result = 0
        for character in body:
            if "0" <= character <= "9":
                digit = ord(character) - ord("0")
            elif "a" <= character <= "z":
                digit = ord(character) - ord("a") + 10
            elif "A" <= character <= "Z":
                digit = ord(character) - ord("A") + 10
            else:
                digit = base
            if digit >= base:
                raise AslRuntimeError(
                    f"line {line}: from_base の文字列に {base} 進数で"
                    "使えない文字があります"
                )
            result = result * base + digit
        return -result if text[:1] == "-" else result

    @staticmethod
    def _prime_count(limit: int) -> int:
        # 🔢 エラトステネスのふるいで limit 以下の素数を数える。
        if limit < 2:
            return 0
        sieve = bytearray(b"\x01") * (limit + 1)
        sieve[0:2] = b"\x00\x00"
        for candidate in range(2, math.isqrt(limit) + 1):
            if sieve[candidate]:
                step = candidate
                start = candidate * candidate
                sieve[start : limit + 1 : step] = b"\x00" * (
                    (limit - start) // step + 1
                )
        return sum(sieve)

    @staticmethod
    def _integer_cbrt(value: int) -> int:
        # 🔢 0 以上の整数の三乗根の切り捨て。大きな整数でも
        # 溢れないよう、整数のままニュートン法で求める。
        if value == 0:
            return 0
        root = 1 << ((value.bit_length() + 2) // 3)
        while True:
            next_root = (2 * root + value // (root * root)) // 3
            if next_root >= root:
                return root
            root = next_root

    @staticmethod
    def _is_prime(value: int) -> bool:
        # 🔢 素数判定。2 未満は素数でない。大きな整数でも
        # 終わるよう、決定的な Miller-Rabin 法を使う。
        if value < 2:
            return False
        small_primes = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)
        for prime in small_primes:
            if value % prime == 0:
                return value == prime
        odd_part = value - 1
        shifts = 0
        while odd_part % 2 == 0:
            odd_part //= 2
            shifts += 1
        # 🔢 2^64 未満で決定的になる底の組。もっと大きい
        # 整数では小さい素数を底に足して誤判定を避ける。
        for base in (2, 325, 9375, 28178, 450775, 9780504, 1795265022):
            if base % value == 0:
                continue
            result = pow(base, odd_part, value)
            if result in (1, value - 1):
                continue
            for _ in range(shifts - 1):
                result = result * result % value
                if result == value - 1:
                    break
            else:
                return False
        return True

    def _math_builtin(
        self, name: str, values: list[object], line: int
    ) -> float:
        # 📐 三角関数・指数・対数。角度はラジアンで、結果は小数。
        # 定義域の外・大きすぎる入力や結果は、行番号付きの
        # 日本語エラーにする（try / rescue で受け止められる）。
        numbers = [
            self._finite_number(value, line, name) for value in values
        ]
        if name in ("asin", "acos") and not -1 <= numbers[0] <= 1:
            raise AslRuntimeError(
                f"line {line}: {name} に渡せるのは -1 から 1 までです"
            )
        if name in ("log", "log10", "log2"):
            if numbers[0] <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} に渡せるのは正の数だけです"
                )
            if name == "log" and len(numbers) == 2 and (
                numbers[1] <= 0 or numbers[1] == 1
            ):
                raise AslRuntimeError(
                    f"line {line}: log の底は 1 でない正の数で"
                    "書いてください"
                )
        functions = {
            "sin": math.sin,
            "cos": math.cos,
            "tan": math.tan,
            "asin": math.asin,
            "acos": math.acos,
            "atan": math.atan,
            "atan2": math.atan2,
            "hypot": math.hypot,
            "degrees": math.degrees,
            "radians": math.radians,
            "exp": math.exp,
            "log": math.log,
            "log10": math.log10,
            "log2": math.log2,
        }
        try:
            result = functions[name](*numbers)
        except (OverflowError, ValueError):
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        if not math.isfinite(result):
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            )
        return result

    def _finite_number(
        self, value: object, line: int, name: str
    ) -> float:
        # 📐 小数へ直してから計算する。巨大な整数や無限大は
        # そのまま渡さず、日本語エラーにする。
        number = self._require_number(value, line, name)
        try:
            result = float(number)
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 数値が大きすぎます"
            ) from None
        if not math.isfinite(result):
            raise AslRuntimeError(f"line {line}: 数値が大きすぎます")
        return result

    @staticmethod
    def _power(
        base: int | float, exponent: int | float, line: int
    ) -> int | float:
        # 🔢 整数同士で指数が 0 以上なら整数のまま返す。それ以外は
        # 小数で計算し、負の数の小数乗のような複素数になる形と
        # 0 の負の累乗は日本語エラーにする。
        if (
            isinstance(base, int)
            and isinstance(exponent, int)
            and exponent >= 0
        ):
            # ⚠️ 巨大な累乗で止まらないよう、桁数の見積もりで弾く。
            if abs(base) > 1 and exponent * math.log10(abs(base)) > 10000:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return base**exponent
        if base == 0 and exponent < 0:
            raise AslRuntimeError(
                f"line {line}: 0 を負の数で累乗することはできません"
            )
        if base < 0 and not (
            isinstance(exponent, int) or exponent.is_integer()
        ):
            raise AslRuntimeError(
                f"line {line}: 負の数を小数で累乗することはできません"
            )
        try:
            result = float(base) ** float(exponent)
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        if not math.isfinite(result):
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            )
        return result

    def _random_below(self, count: int) -> int:
        # 🎲 0 以上 count 未満の整数。偏りが出ないよう、範囲に
        # 収まらない値は捨てて引き直す（棄却サンプリング）。
        if count == 1:
            # 🎲 候補が 1 つでも生成器は 1 手進める
            # （呼び出しの回数と並びの対応をそろえる）。
            self._next_random()
            return 0
        if count > (1 << 64):
            # 🎲 64 ビットに収まらない範囲は複数手をつないで作る
            # （棄却サンプリングの上限が 0 になって止まらないため）。
            bits = count.bit_length()
            while True:
                value = 0
                for _ in range((bits + 63) // 64):
                    value = (value << 64) | self._next_random()
                value >>= ((bits + 63) // 64) * 64 - bits
                if value < count:
                    return value
        limit = (1 << 64) - ((1 << 64) % count)
        while True:
            value = self._next_random()
            if value < limit:
                return value % count

    def _next_random(self) -> int:
        # 🎲 SplitMix64 の 1 手。状態を進めて 64 ビットの値を返す。
        self._random_state = (
            self._random_state + 0x9E3779B97F4A7C15
        ) & _MASK64
        value = self._random_state
        value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & _MASK64
        value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & _MASK64
        return value ^ (value >> 31)
