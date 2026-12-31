# 🔢 数値の組み込み（前半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math
from decimal import ROUND_HALF_UP, Decimal, localcontext

from ._evaluator_common import _NUMBER_TEXT, AslRuntimeError, _is_number


class _NumericMixin:
    """🔢 数値の組み込み（前半）。Evaluator のミックスインとして使う。"""

    @staticmethod
    def _to_number(value: object, line: int) -> int | float:
        # 🔢 数値はそのまま、文字列は数値リテラルと同じ見た目だけを
        # 変換する。ask の入力を計算に使うための入口。
        if _is_number(value):
            return value
        if not isinstance(value, str):
            raise AslRuntimeError(
                f"line {line}: number に渡せるのは文字列か数値だけです"
            )
        text = value.strip()
        if not _NUMBER_TEXT.fullmatch(text):
            raise AslRuntimeError(
                f"line {line}: '{value}' を数値に変換できません"
            )
        try:
            result: int | float = (
                float(text) if "." in text else int(text)
            )
        except ValueError:
            # 🔢 Python の変換上限を超える桁数など。
            raise AslRuntimeError(
                f"line {line}: 数値が大きすぎます"
            ) from None
        if isinstance(result, float) and not math.isfinite(result):
            raise AslRuntimeError(f"line {line}: 数値が大きすぎます")
        return result

    def _numeric_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 数値まわりの組み込み。引数は数値だけを受け付け
        # （真偽値・文字列はエラー）、丸めの結果は整数で返す。
        if name in (
            "is_henicosagonal_number",
            "is_docosagonal_number",
            "is_kaprekar_number",
            "henicosagonal_number",
            "docosagonal_number",
            "decagonal_pyramidal_number",
            "derangement_number",
            "euler_up_down_number",
            "ratio_to_parts_per_sextillion",
            "parts_per_sextillion_to_ratio",
            "percent_to_parts_per_sextillion",
            "parts_per_sextillion_to_percent",
            "fraction_to_parts_per_sextillion",
        ):
            return self._integer_percent14_builtin(name, values, line)
        if name in (
            "is_nonadecagonal_number",
            "is_icosagonal_number",
            "is_powerful_number",
            "nonadecagonal_number",
            "icosagonal_number",
            "nonagonal_pyramidal_number",
            "hofstadter_q_number",
            "integer_partition_number",
            "ratio_to_parts_per_quintillion",
            "parts_per_quintillion_to_ratio",
            "percent_to_parts_per_quintillion",
            "parts_per_quintillion_to_percent",
            "fraction_to_parts_per_quintillion",
        ):
            return self._integer_percent13_builtin(name, values, line)
        if name in (
            "is_heptadecagonal_number",
            "is_octadecagonal_number",
            "is_composite_number",
            "heptadecagonal_number",
            "octadecagonal_number",
            "octagonal_pyramidal_number",
            "narayana_number",
            "recaman_number",
            "ratio_to_parts_per_quadrillion",
            "parts_per_quadrillion_to_ratio",
            "percent_to_parts_per_quadrillion",
            "parts_per_quadrillion_to_percent",
            "fraction_to_parts_per_quadrillion",
        ):
            return self._integer_percent12_builtin(name, values, line)
        if name in (
            "divide_trunc",
            "sign",
            "clamp",
            "between",
            "lerp",
            "inverse_lerp",
            "map_range",
            "gcd",
            "lcm",
            "is_even",
            "is_odd",
            "round_to",
        ):
            return self._number_expansion_builtin(name, values, line)
        if name in (
            "is_perfect_square",
            "is_perfect_cube",
            "integer_sqrt",
            "next_prime",
            "prev_prime",
            "prime_count",
            "to_base",
            "from_base",
            "digits_of",
            "from_digits",
            "simplify_fraction",
            "percent_to_fraction",
            "compound_percent",
            "is_triangular_number",
            "triangular_number",
            "combinations",
            "permutations",
            "totient",
            "divisor_count",
            "divisor_sum",
            "is_perfect_number",
            "digital_root",
            "reverse_digits",
            "is_palindrome_number",
            "fraction_to_percent",
            "percent_difference",
            "is_abundant_number",
            "is_deficient_number",
            "aliquot_sum",
            "mobius_function",
            "liouville_function",
            "integer_log2",
            "bit_count",
            "bit_length",
            "trailing_zeros",
            "one_bit_ratio",
            "percent_point_change",
            "percent_to_ratio",
            "remaining_percent",
            "is_fibonacci_number",
            "is_harshad_number",
            "is_armstrong_number",
            "is_squarefree",
            "fibonacci_number",
            "catalan_number",
            "double_factorial",
            "primorial",
            "partition_count",
            "ratio_to_percent",
            "percent_of_percent",
            "add_fractions",
            "multiply_fractions",
            "is_pentagonal_number",
            "is_hexagonal_number",
            "is_pronic_number",
            "pentagonal_number",
            "hexagonal_number",
            "lucas_number",
            "bell_number",
            "derangement_count",
            "subtract_fractions",
            "divide_fractions",
            "compare_fractions",
            "percent_to_per_mille",
            "per_mille_to_percent",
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
            return self._integer_percent_builtin(name, values, line)
        if name in (
            "factorial",
            "is_prime",
            "divisors",
            "prime_factors",
            "digit_sum",
            "digit_count",
            "is_multiple_of",
            "is_coprime",
            "percent_of",
            "percent_change",
            "increase_by_percent",
            "decrease_by_percent",
            "is_perfect_square",
            "is_perfect_cube",
            "integer_sqrt",
            "next_prime",
            "prev_prime",
            "prime_count",
            "to_base",
            "from_base",
            "digits_of",
            "from_digits",
            "simplify_fraction",
            "percent_to_fraction",
            "compound_percent",
            "is_triangular_number",
            "triangular_number",
            "combinations",
            "permutations",
            "totient",
            "divisor_count",
            "divisor_sum",
            "is_perfect_number",
            "digital_root",
            "reverse_digits",
            "is_palindrome_number",
            "fraction_to_percent",
            "percent_difference",
        ):
            return self._number_expansion3_builtin(name, values, line)
        if name in ("min", "max"):
            left = self._require_number(values[0], line, name)
            right = self._require_number(values[1], line, name)
            # 🔢 どちらかをそのまま返すので、整数・小数の別は保たれる。
            if name == "min":
                return left if left <= right else right
            return left if left >= right else right
        if name == "power":
            base = self._require_number(values[0], line, name)
            exponent = self._require_number(values[1], line, name)
            return self._power(base, exponent, line)
        if name in ("pi", "e", "tau"):
            # 📐 定数は変数ではなく引数なしの組み込みで返す。
            # 同名のレシピ・変数を定義しても衝突しない。
            return {"pi": math.pi, "e": math.e, "tau": math.tau}[name]
        if name in (
            "sin",
            "cos",
            "tan",
            "asin",
            "acos",
            "atan",
            "atan2",
            "hypot",
            "degrees",
            "radians",
            "exp",
            "log",
            "log10",
            "log2",
        ):
            return self._math_builtin(name, values, line)

        value = self._require_number(values[0], line, name)
        if name == "abs":
            return abs(value)
        if name == "sqrt":
            if value < 0:
                raise AslRuntimeError(
                    f"line {line}: sqrt に負の数は渡せません"
                )
            try:
                return math.sqrt(value)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 数値が大きすぎます"
                ) from None
        # 🔢 floor は小さい側、ceil は大きい側、trunc は 0 の側へ
        # 寄せる。round は四捨五入（0.5 は 0 から遠い側へ）。
        if isinstance(value, int):
            return value
        if not math.isfinite(value):
            raise AslRuntimeError(f"line {line}: 数値が大きすぎます")
        if name == "floor":
            return math.floor(value)
        if name == "ceil":
            return math.ceil(value)
        if name == "trunc":
            return math.trunc(value)
        return (
            math.floor(value + 0.5)
            if value >= 0
            else math.ceil(value - 0.5)
        )

    def _number_expansion_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 数値の拡充 2（Phase 35）。範囲の下限が上限より
        # 大きい形は、黙って入れ替えず日本語エラーにする。
        # 補間と範囲変換は範囲の外も同じ直線で伸ばす。
        if name == "divide_trunc":
            left = self._require_number(values[0], line, name)
            right = self._require_number(values[1], line, name)
            if right == 0:
                raise AslRuntimeError(
                    f"line {line}: 0 で割ることはできません"
                )
            if isinstance(left, int) and isinstance(right, int):
                quotient = abs(left) // abs(right)
                return -quotient if (left < 0) != (right < 0) else quotient
            try:
                quotient = float(left) / float(right)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 数値が大きすぎます"
                ) from None
            if not math.isfinite(quotient):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return math.trunc(quotient)
        if name == "sign":
            value = self._require_number(values[0], line, name)
            if value > 0:
                return 1
            if value < 0:
                return -1
            return 0
        if name in ("clamp", "between"):
            value = self._require_number(values[0], line, name)
            lower = self._require_number(values[1], line, name)
            upper = self._require_number(values[2], line, name)
            if lower > upper:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は上限以下で"
                    "書いてください"
                )
            if name == "between":
                return lower <= value <= upper
            if value < lower:
                return lower
            if value > upper:
                return upper
            return value
        if name in ("lerp", "inverse_lerp"):
            start = self._finite_number(values[0], line, name)
            end = self._finite_number(values[1], line, name)
            third = self._finite_number(values[2], line, name)
            if name == "inverse_lerp" and start == end:
                raise AslRuntimeError(
                    f"line {line}: inverse_lerp の開始と終了は"
                    "違う数値で書いてください"
                )
            result = (
                start + (end - start) * third
                if name == "lerp"
                else (third - start) / (end - start)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name == "map_range":
            value, in_lower, in_upper, out_lower, out_upper = (
                self._finite_number(item, line, name) for item in values
            )
            if in_lower == in_upper:
                raise AslRuntimeError(
                    f"line {line}: map_range の変換前の下限と上限は"
                    "違う数値で書いてください"
                )
            result = out_lower + (value - in_lower) * (
                out_upper - out_lower
            ) / (in_upper - in_lower)
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in ("gcd", "lcm"):
            left = self._require_integer(values[0], line, name, "1 つ目")
            right = self._require_integer(values[1], line, name, "2 つ目")
            divisor = math.gcd(left, right)
            if name == "gcd":
                return divisor
            if left == 0 or right == 0:
                return 0
            return abs(left // divisor * right)
        if name in ("is_even", "is_odd"):
            value = self._require_integer(values[0], line, name, "値")
            return value % 2 == 0 if name == "is_even" else value % 2 != 0
        # 🔢 round_to は小数点以下の桁数を指定する丸め。
        # 負の桁数は十の位・百の位などへの丸めになる。
        value = self._require_number(values[0], line, name)
        digits = self._require_integer(values[1], line, name, "桁数")
        if not -100 <= digits <= 100:
            raise AslRuntimeError(
                f"line {line}: round_to の桁数は -100 から 100 までで"
                "書いてください"
            )
        if isinstance(value, float) and not math.isfinite(value):
            raise AslRuntimeError(f"line {line}: 数値が大きすぎます")
        if isinstance(value, int) and digits >= 0:
            return value
        # 🔢 小数は表示と同じ十進の形から丸める（1.005 を
        # 2 桁にすると 1.01 になり、format とそろう）。
        decimal_value = (
            Decimal(value) if isinstance(value, int) else Decimal(str(value))
        )
        precision = max(
            50,
            len(decimal_value.as_tuple().digits) + abs(digits) + 10,
            decimal_value.adjusted() + abs(digits) + 10
            if decimal_value
            else 50,
        )
        with localcontext() as context:
            context.prec = precision
            rounded = decimal_value.quantize(
                Decimal(1).scaleb(-digits), rounding=ROUND_HALF_UP
            )
        if digits < 0:
            return int(rounded)
        result = float(rounded)
        if not math.isfinite(result):
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            )
        return result

    def _number_expansion3_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 数値の拡充 3（Phase 46）。整数まわりは整数値の
        # 小数も受け付け、割合まわりは有限の数値だけを扱う。
        if name in (
            "percent_of",
            "percent_change",
            "increase_by_percent",
            "decrease_by_percent",
        ):
            left = self._finite_number(values[0], line, name)
            right = self._finite_number(values[1], line, name)
            if name in ("percent_of", "percent_change") and left == 0:
                label = "全体" if name == "percent_of" else "もとの値"
                raise AslRuntimeError(
                    f"line {line}: {name} の{label}に 0 は"
                    "渡せません"
                )
            if name == "percent_of":
                result = right / left * 100
            elif name == "percent_change":
                result = (right - left) / abs(left) * 100
            elif name == "increase_by_percent":
                result = left * (1 + right / 100)
            else:
                result = left * (1 - right / 100)
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in ("is_multiple_of", "is_coprime"):
            left = self._require_integer(values[0], line, name, "1 つ目")
            right = self._require_integer(values[1], line, name, "2 つ目")
            if name == "is_coprime":
                return math.gcd(left, right) == 1
            if right == 0:
                raise AslRuntimeError(
                    f"line {line}: is_multiple_of の 2 つ目に 0 は"
                    "渡せません"
                )
            return left % right == 0
        value = self._require_integer(values[0], line, name, "値")
        if name == "factorial":
            if not 0 <= value <= 1000:
                raise AslRuntimeError(
                    f"line {line}: factorial の値は 0 から 1000 までで"
                    "書いてください"
                )
            return math.factorial(value)
        if name == "is_prime":
            return self._is_prime(value)
        if name in ("digit_sum", "digit_count"):
            digits = str(abs(value))
            if name == "digit_count":
                return len(digits)
            return sum(int(digit) for digit in digits)
        # 🔢 約数と素因数は、試し割りが終わる範囲に限る。
        if name == "divisors":
            if value == 0 or abs(value) > 10**12:
                raise AslRuntimeError(
                    f"line {line}: divisors の値は 0 でない"
                    "1000000000000 以下の整数で書いてください"
                )
            target = abs(value)
            small: list[int] = []
            large: list[int] = []
            divisor = 1
            while divisor * divisor <= target:
                if target % divisor == 0:
                    small.append(divisor)
                    if divisor * divisor != target:
                        large.append(target // divisor)
                divisor += 1
            return small + large[::-1]
        # 🔢 prime_factors は重複も含めた素因数のリスト。
        # 1 は空のリスト、0 と負の数はエラーにする。
        if not 1 <= value <= 10**12:
            raise AslRuntimeError(
                f"line {line}: prime_factors の値は 1 から"
                "1000000000000 までで書いてください"
            )
        factors: list[int] = []
        rest = value
        divisor = 2
        while divisor * divisor <= rest:
            while rest % divisor == 0:
                factors.append(divisor)
                rest //= divisor
            divisor += 1 if divisor == 2 else 2
        if rest > 1:
            factors.append(rest)
        return factors

    def _integer_percent_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 2（Phase 57）。整数まわりは整数値の
        # 小数も受け付け、割合まわりは有限の数値だけを扱う。
        if name in (
            "is_abundant_number",
            "is_deficient_number",
            "aliquot_sum",
            "mobius_function",
            "liouville_function",
            "integer_log2",
            "bit_count",
            "bit_length",
            "trailing_zeros",
            "one_bit_ratio",
            "percent_point_change",
            "percent_to_ratio",
            "remaining_percent",
            "is_fibonacci_number",
            "is_harshad_number",
            "is_armstrong_number",
            "is_squarefree",
            "fibonacci_number",
            "catalan_number",
            "double_factorial",
            "primorial",
            "partition_count",
            "ratio_to_percent",
            "percent_of_percent",
            "add_fractions",
            "multiply_fractions",
            "is_pentagonal_number",
            "is_hexagonal_number",
            "is_pronic_number",
            "pentagonal_number",
            "hexagonal_number",
            "lucas_number",
            "bell_number",
            "derangement_count",
            "subtract_fractions",
            "divide_fractions",
            "compare_fractions",
            "percent_to_per_mille",
            "per_mille_to_percent",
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
            return self._integer_percent4_builtin(name, values, line)
        if name in (
            "is_triangular_number",
            "triangular_number",
            "combinations",
            "permutations",
            "totient",
            "divisor_count",
            "divisor_sum",
            "is_perfect_number",
            "digital_root",
            "reverse_digits",
            "is_palindrome_number",
            "fraction_to_percent",
            "percent_difference",
        ):
            return self._integer_percent3_builtin(name, values, line)
        if name == "compound_percent":
            value = self._finite_number(values[0], line, name)
            percent = self._finite_number(values[1], line, name)
            times = self._require_integer(values[2], line, name, "回数")
            if not 0 <= times <= 100000:
                raise AslRuntimeError(
                    f"line {line}: compound_percent の回数は 0 から "
                    "100000 までで書いてください"
                )
            try:
                result = value * (1 + percent / 100) ** times
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name == "percent_to_fraction":
            percent = self._finite_number(values[0], line, name)
            # 🔢 表示と同じ十進の形から分数に直す（12.5% は 1/8）。
            decimal_value = Decimal(str(percent)) / 100
            numerator, denominator = decimal_value.as_integer_ratio()
            divisor = math.gcd(numerator, denominator)
            return [numerator // divisor, denominator // divisor]
        if name == "from_base":
            text = self._require_string(values[0], line, name)
            base = self._require_base(values[1], line, name)
            return self._from_base_text(text, base, line)
        if name == "from_digits":
            digits = self._require_list(values[0], line, name)
            base = (
                self._require_base(values[1], line, name)
                if len(values) > 1
                else 10
            )
            if not digits:
                raise AslRuntimeError(
                    f"line {line}: from_digits のリストは空に"
                    "できません"
                )
            if len(digits) > 10000:
                raise AslRuntimeError(
                    f"line {line}: from_digits の桁は 10000 個までで"
                    "書いてください"
                )
            result = 0
            for digit in digits:
                value = self._require_integer(digit, line, name, "桁")
                if not 0 <= value < base:
                    raise AslRuntimeError(
                        f"line {line}: from_digits の桁は 0 から "
                        f"{base - 1} までで書いてください"
                    )
                result = result * base + value
            return result
        if name in ("to_base", "digits_of", "simplify_fraction"):
            left = self._require_integer(values[0], line, name, "1 つ目")
            if name == "simplify_fraction":
                right = self._require_integer(
                    values[1], line, name, "2 つ目"
                )
                if right == 0:
                    raise AslRuntimeError(
                        f"line {line}: simplify_fraction の分母に 0 は"
                        "渡せません"
                    )
                divisor = math.gcd(left, right)
                numerator = left // divisor
                denominator = right // divisor
                if denominator < 0:
                    numerator = -numerator
                    denominator = -denominator
                return [numerator, denominator]
            base = (
                self._require_base(values[1], line, name)
                if len(values) > 1
                else 10
            )
            digits = self._digits_in_base(abs(left), base)
            if name == "digits_of":
                return digits
            symbols = "0123456789abcdefghijklmnopqrstuvwxyz"
            text = "".join(symbols[digit] for digit in digits)
            return f"-{text}" if left < 0 else text
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_perfect_square":
            if value < 0:
                return False
            root = math.isqrt(value)
            return root * root == value
        if name == "is_perfect_cube":
            root = self._integer_cbrt(abs(value))
            return root**3 == abs(value)
        if name == "integer_sqrt":
            if value < 0:
                raise AslRuntimeError(
                    f"line {line}: integer_sqrt の値は 0 以上で"
                    "書いてください"
                )
            return math.isqrt(value)
        if name == "prime_count":
            if not 0 <= value <= 10000000:
                raise AslRuntimeError(
                    f"line {line}: prime_count の値は 0 から "
                    "10000000 までで書いてください"
                )
            return self._prime_count(value)
        # 🔢 次・前の素数は、試し割りが終わる範囲に限る。
        if value > 10**12:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 1000000000000 以下で"
                "書いてください"
            )
        if name == "next_prime":
            candidate = max(value + 1, 2)
            while not self._is_prime(candidate):
                candidate += 1
            return candidate
        candidate = value - 1
        while candidate >= 2 and not self._is_prime(candidate):
            candidate -= 1
        return candidate if candidate >= 2 else None

    def _integer_percent3_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 3（Phase 68）。判定・変換・計算。
        # 整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 と同じ。
        if name in ("fraction_to_percent", "percent_difference"):
            left = self._finite_number(values[0], line, name)
            right = self._finite_number(values[1], line, name)
            if name == "fraction_to_percent":
                if right == 0:
                    raise AslRuntimeError(
                        f"line {line}: fraction_to_percent の分母に "
                        "0 は渡せません"
                    )
                result = left / right * 100
            else:
                # 🔢 割合の差は、2 つの値の絶対値の平均で割る
                # （どちらを基準にしても同じ値になる）。
                average = (abs(left) + abs(right)) / 2
                if average == 0:
                    return 0.0
                result = abs(left - right) / average * 100
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        if name in ("combinations", "permutations"):
            total = self._require_integer(values[0], line, name, "全体")
            chosen = self._require_integer(
                values[1], line, name, "選ぶ個数"
            )
            if not 0 <= chosen <= total <= 1000:
                raise AslRuntimeError(
                    f"line {line}: {name} は全体を 0 から 1000 まで、"
                    "選ぶ個数を 0 から全体までで書いてください"
                )
            if name == "combinations":
                return math.comb(total, chosen)
            return math.perm(total, chosen)
        value = self._require_integer(values[0], line, name, "値")
        if name == "is_triangular_number":
            if value < 0:
                return False
            # 🔢 8n+1 が平方数かどうかで判定する（大きな整数
            # でも溢れない）。
            root = math.isqrt(8 * value + 1)
            return root * root == 8 * value + 1
        if name == "triangular_number":
            if not 0 <= value <= 1000000:
                raise AslRuntimeError(
                    f"line {line}: triangular_number の値は 0 から "
                    "1000000 までで書いてください"
                )
            return value * (value + 1) // 2
        if name == "digital_root":
            digits = str(abs(value))
            while len(digits) > 1:
                digits = str(sum(int(digit) for digit in digits))
            return int(digits)
        if name == "reverse_digits":
            reversed_text = str(abs(value))[::-1]
            result = int(reversed_text)
            return -result if value < 0 else result
        if name == "is_palindrome_number":
            if value < 0:
                return False
            text = str(value)
            return text == text[::-1]
        # 🔢 約数・完全数・互いに素な数の個数は、試し割りが
        # 終わる範囲に限る（divisors / prime_factors と同じ）。
        if name == "is_perfect_number":
            if value <= 0:
                return False
            if value > 10**12:
                raise AslRuntimeError(
                    f"line {line}: is_perfect_number の値は "
                    "1000000000000 以下で書いてください"
                )
            return self._divisor_sum(value) == 2 * value
        if name in ("divisor_count", "divisor_sum"):
            if value == 0 or abs(value) > 10**12:
                raise AslRuntimeError(
                    f"line {line}: {name} の値は 0 でない "
                    "1000000000000 以下の整数で書いてください"
                )
            target = abs(value)
            if name == "divisor_sum":
                return self._divisor_sum(target)
            count = 0
            divisor = 1
            while divisor * divisor <= target:
                if target % divisor == 0:
                    count += 1 if divisor * divisor == target else 2
                divisor += 1
            return count
        # 🔢 totient は 1 からその数までで互いに素な数の個数。
        if not 1 <= value <= 10**12:
            raise AslRuntimeError(
                f"line {line}: totient の値は 1 から "
                "1000000000000 までで書いてください"
            )
        result = value
        rest = value
        divisor = 2
        while divisor * divisor <= rest:
            if rest % divisor == 0:
                while rest % divisor == 0:
                    rest //= divisor
                result -= result // divisor
            divisor += 1 if divisor == 2 else 2
        if rest > 1:
            result -= result // rest
        return result

    def _integer_percent4_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔢 整数と割合の拡充 4（Phase 79）。数論、2 進数の桁、
        # 割合。整数まわりは整数値の小数も受け付け、割合まわりは
        # 有限の数値だけを扱う決まりは Phase 46 / 57 / 68 と同じ。
        if name in (
            "is_fibonacci_number",
            "is_harshad_number",
            "is_armstrong_number",
            "is_squarefree",
            "fibonacci_number",
            "catalan_number",
            "double_factorial",
            "primorial",
            "partition_count",
            "ratio_to_percent",
            "percent_of_percent",
            "add_fractions",
            "multiply_fractions",
        ):
            return self._integer_percent5_builtin(name, values, line)
        if name in (
            "is_pentagonal_number",
            "is_hexagonal_number",
            "is_pronic_number",
            "pentagonal_number",
            "hexagonal_number",
            "lucas_number",
            "bell_number",
            "derangement_count",
            "subtract_fractions",
            "divide_fractions",
            "compare_fractions",
            "percent_to_per_mille",
            "per_mille_to_percent",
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
            return self._integer_percent6_builtin(name, values, line)
        if name == "percent_to_ratio":
            percent = self._finite_number(values[0], line, name)
            return percent / 100
        if name in ("percent_point_change", "remaining_percent"):
            left = self._finite_number(values[0], line, name)
            right = self._finite_number(values[1], line, name)
            if name == "percent_point_change":
                # 🔢 割合そのものの差（ポイント）で、変化率とは違う。
                result = right - left
            else:
                if right == 0:
                    raise AslRuntimeError(
                        f"line {line}: remaining_percent の全体に "
                        "0 は渡せません"
                    )
                result = (right - left) / right * 100
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
            return result
        value = self._require_integer(values[0], line, name, "値")
        if name == "integer_log2":
            if value < 1:
                raise AslRuntimeError(
                    f"line {line}: integer_log2 の値は 1 以上で"
                    "書いてください"
                )
            # 🔢 2 の何乗まで収まるか（切り捨て）。大きな整数でも
            # 溢れないよう、2 進数の桁数から求める。
            return value.bit_length() - 1
        if name in ("bit_count", "bit_length", "one_bit_ratio"):
            # 🔢 符号は見ず、絶対値の 2 進数で数える。
            target = abs(value)
            if name == "bit_count":
                return target.bit_count()
            if name == "bit_length":
                return target.bit_length()
            if target == 0:
                return 0.0
            return target.bit_count() / target.bit_length()
        if name == "trailing_zeros":
            if value == 0:
                raise AslRuntimeError(
                    f"line {line}: trailing_zeros に 0 は渡せません"
                )
            target = abs(value)
            return (target & -target).bit_length() - 1
        # 🔢 約数の合計と素因数の個数は、試し割りが終わる範囲に
        # 限る（divisor_sum / totient と同じ）。
        if name in (
            "is_abundant_number",
            "is_deficient_number",
            "aliquot_sum",
        ):
            if name == "aliquot_sum":
                if value == 0 or abs(value) > 10**12:
                    raise AslRuntimeError(
                        f"line {line}: aliquot_sum の値は 0 でない "
                        "1000000000000 以下の整数で書いてください"
                    )
                # 🔢 自分自身を除く正の約数の合計（完全数なら
                # その数自身と等しくなる）。
                target = abs(value)
                return self._divisor_sum(target) - target
            if value <= 0:
                return False
            if value > 10**12:
                raise AslRuntimeError(
                    f"line {line}: {name} の値は "
                    "1000000000000 以下で書いてください"
                )
            proper = self._divisor_sum(value) - value
            if name == "is_abundant_number":
                return proper > value
            return proper < value
        # 🔢 メビウス関数とリウヴィル関数は 1 以上だけ。
        if not 1 <= value <= 10**12:
            raise AslRuntimeError(
                f"line {line}: {name} の値は 1 から "
                "1000000000000 までで書いてください"
            )
        rest = value
        divisor = 2
        distinct = 0
        total = 0
        while divisor * divisor <= rest:
            if rest % divisor == 0:
                distinct += 1
                while rest % divisor == 0:
                    rest //= divisor
                    total += 1
                    if name == "mobius_function" and total > distinct:
                        # 🔢 同じ素数を 2 回以上含めば 0。
                        return 0
            divisor += 1 if divisor == 2 else 2
        if rest > 1:
            distinct += 1
            total += 1
        if name == "mobius_function":
            return -1 if distinct % 2 else 1
        return -1 if total % 2 else 1
