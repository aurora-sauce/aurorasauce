# 🎲 乱数の分布の組み込み
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math

from ._evaluator_common import AslRuntimeError, _is_number


class _RandomDistributionMixin:
    """🎲 乱数の分布の組み込み。Evaluator のミックスインとして使う。"""

    def _random_distribution_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🎲 分布まわりの組み込み。どれも同じ生成器の並びを
        # 使うので、seed で種を固定すれば再現できる。
        if name == "random_chance":
            probability = self._probability(values[0], line, name)
            # 🎲 確率 0 / 1 でも生成器は 1 手進める。
            return self._random_unit() < probability
        if name == "random_normal":
            mean = self._finite_bound(values[0], line, name, "平均")
            deviation = self._finite_bound(
                values[1], line, name, "標準偏差"
            )
            if deviation < 0:
                raise AslRuntimeError(
                    f"line {line}: random_normal の標準偏差は"
                    "0 以上で書いてください"
                )
            # 🎲 Box-Muller 法。標準偏差 0 でも 2 手進める。
            first = 1.0 - self._random_unit()
            second = self._random_unit()
            standard = math.sqrt(-2.0 * math.log(first)) * math.cos(
                2.0 * math.pi * second
            )
            result = mean + deviation * standard
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: random_normal の結果が"
                    "大きすぎます"
                )
            return result
        if name == "random_triangular":
            low = self._finite_bound(values[0], line, name, "下限")
            high = self._finite_bound(values[1], line, name, "上限")
            mode = (
                self._finite_bound(values[2], line, name, "最頻値")
                if len(values) == 3
                else (low + high) / 2.0
            )
            if low > high or mode < low or mode > high:
                raise AslRuntimeError(
                    f"line {line}: random_triangular は下限 <= "
                    "最頻値 <= 上限で書いてください"
                )
            width = high - low
            if not math.isfinite(width):
                raise AslRuntimeError(
                    f"line {line}: random_triangular の範囲が"
                    "大きすぎます"
                )
            unit = self._random_unit()
            if width == 0:
                return low
            split = (mode - low) / width
            if unit < split:
                return low + math.sqrt(
                    unit * width * (mode - low)
                )
            return high - math.sqrt(
                (1.0 - unit) * width * (high - mode)
            )
        if name == "random_exponential":
            mean = self._finite_bound(values[0], line, name, "平均")
            if mean <= 0:
                raise AslRuntimeError(
                    f"line {line}: random_exponential の平均は"
                    "正の数値で書いてください"
                )
            result = -mean * math.log(1.0 - self._random_unit())
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: random_exponential の結果が"
                    "大きすぎます"
                )
            return result
        if name == "random_poisson":
            average = self._finite_bound(
                values[0], line, name, "平均"
            )
            if average < 0 or average > 100:
                raise AslRuntimeError(
                    f"line {line}: random_poisson の平均は 0 から "
                    "100 までで書いてください"
                )
            # 🎲 平均 0 でも生成器は 1 手進める。
            if average == 0:
                self._random_unit()
                return 0
            limit = math.exp(-average)
            count = 0
            product = 1.0
            while True:
                product *= self._random_unit()
                if product <= limit:
                    return count
                count += 1
        if name == "random_binomial":
            trials = self._require_integer(
                values[0], line, name, "回数"
            )
            probability = self._probability(values[1], line, name)
            if trials < 0 or trials > 1000000:
                raise AslRuntimeError(
                    f"line {line}: random_binomial の回数は 0 から "
                    "1000000 までで書いてください"
                )
            # 🎲 回数 0 でも生成器は 1 手進める。
            if trials == 0:
                self._random_unit()
                return 0
            return sum(
                1
                for _ in range(trials)
                if self._random_unit() < probability
            )
        if name == "random_geometric":
            probability = self._probability(values[0], line, name)
            if probability == 0:
                raise AslRuntimeError(
                    f"line {line}: random_geometric の確率は"
                    "0 より大きく書いてください"
                )
            unit = self._random_unit()
            if probability == 1:
                return 1
            # 🎲 初めて成功するまでの回数（成功した回を含む）。
            return int(
                math.floor(
                    math.log(1.0 - unit)
                    / math.log(1.0 - probability)
                )
            ) + 1
        if name == "roll_dice":
            count = self._require_integer(
                values[0], line, name, "個数"
            )
            sides = self._require_integer(
                values[1], line, name, "面数"
            )
            if count < 0 or count > 10000:
                raise AslRuntimeError(
                    f"line {line}: roll_dice の個数は 0 から "
                    "10000 までで書いてください"
                )
            if sides < 1:
                raise AslRuntimeError(
                    f"line {line}: roll_dice の面数は 1 以上で"
                    "書いてください"
                )
            return [
                1 + self._random_below(sides)
                for _ in range(count)
            ]
        if name == "random_lottery":
            count = self._require_integer(
                values[0], line, name, "個数"
            )
            maximum = self._require_integer(
                values[1], line, name, "最大値"
            )
            if maximum < 1 or count < 0 or count > maximum:
                raise AslRuntimeError(
                    f"line {line}: random_lottery は最大値を 1 以上、"
                    "個数を 0 から最大値までで書いてください"
                )
            if maximum > 1000000:
                raise AslRuntimeError(
                    f"line {line}: random_lottery の最大値は "
                    "1000000 までで書いてください"
                )
            # 🎲 1 から最大値までを重複なしで引き、小さい順。
            positions = list(range(1, maximum + 1))
            for index in range(count):
                chosen = index + self._random_below(
                    maximum - index
                )
                positions[index], positions[chosen] = (
                    positions[chosen],
                    positions[index],
                )
            return sorted(positions[:count])
        if name == "random_lognormal":
            mean = self._finite_bound(values[0], line, name, "平均")
            deviation = self._finite_bound(
                values[1], line, name, "標準偏差"
            )
            if deviation < 0:
                raise AslRuntimeError(
                    f"line {line}: random_lognormal の標準偏差は"
                    "0 以上で書いてください"
                )
            # 🎲 対数を取ると平均・標準偏差の正規分布になる
            # 分布。標準偏差 0 でも生成器は進める。
            result = math.exp(
                mean + deviation * self._random_standard_normal()
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: random_lognormal の結果が"
                    "大きすぎます"
                )
            return result
        if name == "random_beta":
            alpha = self._finite_bound(values[0], line, name, "α")
            beta = self._finite_bound(values[1], line, name, "β")
            if alpha <= 0 or beta <= 0:
                raise AslRuntimeError(
                    f"line {line}: random_beta の α と β は"
                    "正の数値で書いてください"
                )
            # 🎲 0 から 1 までの分布。ガンマ分布の比で作る。
            first = self._random_gamma_shape(alpha)
            second = self._random_gamma_shape(beta)
            total = first + second
            if total <= 0 or not math.isfinite(total):
                raise AslRuntimeError(
                    f"line {line}: random_beta の結果が"
                    "大きすぎます"
                )
            return first / total
        if name == "random_gamma":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: random_gamma の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 尺度 0 でも生成器は進めてから 0 を返す。
            result = self._random_gamma_shape(shape) * scale
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: random_gamma の結果が"
                    "大きすぎます"
                )
            return result
        if name == "random_weibull":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: random_weibull の形は正、尺度は "
                    "0 以上で書いてください"
                )
            result = scale * (
                -math.log(1.0 - self._random_unit())
            ) ** (1.0 / shape)
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: random_weibull の結果が"
                    "大きすぎます"
                )
            return result
        if name == "random_cauchy":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: random_cauchy の尺度は "
                    "0 以上で書いてください"
                )
            result = location + scale * math.tan(
                math.pi * (self._random_unit() - 0.5)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: random_cauchy の結果が"
                    "大きすぎます"
                )
            return result
        if name == "random_laplace":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: random_laplace の尺度は "
                    "0 以上で書いてください"
                )
            unit = self._random_unit() - 0.5
            offset = (
                scale * math.log1p(2.0 * unit)
                if unit < 0
                else -scale * math.log1p(-2.0 * unit)
            )
            result = location + offset
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: random_laplace の結果が"
                    "大きすぎます"
                )
            return result
        if name == "random_negative_binomial":
            successes = self._require_integer(
                values[0], line, name, "成功回数"
            )
            probability = self._probability(values[1], line, name)
            if successes < 0 or successes > 1000000:
                raise AslRuntimeError(
                    f"line {line}: random_negative_binomial の"
                    "成功回数は 0 から 1000000 までで"
                    "書いてください"
                )
            if probability == 0:
                raise AslRuntimeError(
                    f"line {line}: random_negative_binomial の"
                    "確率は 0 より大きく書いてください"
                )
            # 🎲 成功回数 0 や確率 1 でも生成器は 1 手進める。
            # 戻り値は、指定回数成功するまでの失敗の回数。
            if successes == 0 or probability == 1:
                self._random_unit()
                return 0
            denominator = math.log(1.0 - probability)
            return sum(
                int(
                    math.floor(
                        math.log(1.0 - self._random_unit())
                        / denominator
                    )
                )
                for _ in range(successes)
            )
        if name == "random_hypergeometric":
            population = self._require_integer(
                values[0], line, name, "全体の個数"
            )
            successes = self._require_integer(
                values[1], line, name, "当たりの個数"
            )
            draws = self._require_integer(
                values[2], line, name, "引く個数"
            )
            if (
                population < 0
                or successes < 0
                or successes > population
                or draws < 0
                or draws > population
                or draws > 1000000
            ):
                raise AslRuntimeError(
                    f"line {line}: random_hypergeometric は全体の"
                    "個数を 0 以上、当たりと引く個数を 0 から"
                    "全体の個数まで（引く個数は 1000000 まで）で"
                    "書いてください"
                )
            # 🎲 戻さずに引いたときの当たりの個数。引くたびに
            # 残りの当たりの割合で判定する。
            remaining = population
            remaining_successes = successes
            found = 0
            for _ in range(draws):
                if (
                    self._random_unit() * remaining
                    < remaining_successes
                ):
                    found += 1
                    remaining_successes -= 1
                remaining -= 1
            return found
        if name in (
            "random_student_t",
            "random_chi_squared",
        ):
            degrees = self._finite_bound(
                values[0], line, name, "自由度"
            )
            if degrees <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の自由度は"
                    "正の数値で書いてください"
                )
            # 🎲 カイ二乗分布は形が自由度 / 2 のガンマ分布の
            # 2 倍。t 分布は標準正規分布をその平方根で割る。
            chi_squared = 2.0 * self._random_gamma_shape(
                degrees / 2.0
            )
            if name == "random_chi_squared":
                result = chi_squared
            else:
                denominator = math.sqrt(chi_squared / degrees)
                if denominator <= 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                result = (
                    self._random_standard_normal() / denominator
                )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_f_distribution":
            first_degrees = self._finite_bound(
                values[0], line, name, "1 つ目の自由度"
            )
            second_degrees = self._finite_bound(
                values[1], line, name, "2 つ目の自由度"
            )
            if first_degrees <= 0 or second_degrees <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の自由度はどちらも"
                    "正の数値で書いてください"
                )
            # 🎲 自由度で割ったカイ二乗分布同士の比。
            first_chi = 2.0 * self._random_gamma_shape(
                first_degrees / 2.0
            )
            second_chi = 2.0 * self._random_gamma_shape(
                second_degrees / 2.0
            )
            if second_chi <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            result = (first_chi / first_degrees) / (
                second_chi / second_degrees
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_pareto":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 尺度 0 でも生成器は進めてから 0 を返す。
            # 結果は尺度以上で、まれに大きな値が出る。
            result = scale / (1.0 - self._random_unit()) ** (
                1.0 / shape
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_rayleigh":
            scale = self._finite_bound(
                values[0], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            result = scale * math.sqrt(
                -2.0 * math.log(1.0 - self._random_unit())
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name in ("random_gumbel", "random_logistic"):
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 0 の乱数は対数を取れないため引き直す
            # （尺度 0 でも生成器は進める）。
            unit = self._random_unit()
            while unit == 0:
                unit = self._random_unit()
            if name == "random_gumbel":
                result = location - scale * math.log(
                    -math.log(unit)
                )
            else:
                result = location + scale * math.log(
                    unit / (1.0 - unit)
                )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_beta_prime":
            alpha = self._finite_bound(values[0], line, name, "α")
            beta = self._finite_bound(values[1], line, name, "β")
            if alpha <= 0 or beta <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の α と β は"
                    "正の数値で書いてください"
                )
            # 🎲 ベータ分布の比の形で、0 以上で上限はない。
            # ガンマ分布同士の比で作る。
            first = self._random_gamma_shape(alpha)
            second = self._random_gamma_shape(beta)
            if second <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            result = first / second
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_burr":
            shape = self._finite_bound(values[0], line, name, "形")
            exponent = self._finite_bound(
                values[1], line, name, "指数"
            )
            if shape <= 0 or exponent <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形と指数は"
                    "正の数値で書いてください"
                )
            # 🎲 0 以上で、まれに大きな値が出る分布。
            result = (
                (1.0 - self._random_unit()) ** (-1.0 / exponent)
                - 1.0
            ) ** (1.0 / shape)
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_frechet":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 0 の乱数は対数を取れないため引き直す
            # （尺度 0 でも生成器は進める）。
            unit = self._random_unit()
            while unit == 0:
                unit = self._random_unit()
            result = scale / (-math.log(unit)) ** (1.0 / shape)
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_gompertz":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形と尺度は"
                    "正の数値で書いてください"
                )
            # 🎲 0 以上で、時間がたつほど起こりやすくなる
            # 待ち時間の分布。
            result = math.log1p(
                -shape / scale * math.log(1.0 - self._random_unit())
            ) / shape
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_power":
            shape = self._finite_bound(values[0], line, name, "形")
            if shape <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は"
                    "正の数値で書いてください"
                )
            # 🎲 0 以上 1 未満で、形が大きいほど 1 に寄る。
            return self._random_unit() ** (1.0 / shape)
        if name == "random_von_mises":
            mean_angle = self._finite_bound(
                values[0], line, name, "平均の角度"
            )
            concentration = self._finite_bound(
                values[1], line, name, "集中度"
            )
            if concentration < 0 or concentration > 1000000:
                raise AslRuntimeError(
                    f"line {line}: {name} の集中度は 0 から "
                    "1000000 までで書いてください"
                )
            # 🎲 円の上の角度の分布。結果は -π より大きく
            # π 以下にそろえ、集中度 0 は一様な角度になる。
            if concentration == 0:
                angle = mean_angle + (
                    2.0 * self._random_unit() - 1.0
                ) * math.pi
            else:
                # 🎲 Best-Fisher 法で平均からのずれを作る。
                adjusted = 1.0 + math.sqrt(
                    1.0 + 4.0 * concentration**2
                )
                ratio = (
                    adjusted - math.sqrt(2.0 * adjusted)
                ) / (2.0 * concentration)
                radius = (1.0 + ratio**2) / (2.0 * ratio)
                while True:
                    cosine = math.cos(
                        math.pi * self._random_unit()
                    )
                    fraction = (1.0 + radius * cosine) / (
                        radius + cosine
                    )
                    check = concentration * (radius - fraction)
                    unit = self._random_unit()
                    if check * (2.0 - check) > unit or (
                        unit > 0
                        and math.log(check / unit) + 1.0 - check >= 0
                    ):
                        break
                sign = (
                    -1.0 if self._random_unit() < 0.5 else 1.0
                )
                angle = mean_angle + sign * math.acos(
                    max(-1.0, min(1.0, fraction))
                )
            result = math.atan2(math.sin(angle), math.cos(angle))
            if result == -math.pi:
                result = math.pi
            return result
        if name == "random_inverse_gaussian":
            mean = self._finite_bound(values[0], line, name, "平均")
            shape = self._finite_bound(values[1], line, name, "形")
            if mean <= 0 or shape <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の平均と形は"
                    "正の数値で書いてください"
                )
            # 🎲 0 より大きい待ち時間の分布（Wald 分布）。
            standard = self._random_standard_normal()
            squared = standard**2
            candidate = (
                mean
                + mean**2 * squared / (2.0 * shape)
                - mean
                / (2.0 * shape)
                * math.sqrt(
                    4.0 * mean * shape * squared
                    + mean**2 * squared**2
                )
            )
            if candidate <= 0 or not math.isfinite(candidate):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            if self._random_unit() <= mean / (mean + candidate):
                return candidate
            result = mean**2 / candidate
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_bernoulli":
            probability = self._probability(values[0], line, name)
            # 🎲 成功なら 1、失敗なら 0。確率 0 / 1 でも
            # 生成器は 1 手進める。
            return 1 if self._random_unit() < probability else 0
        if name == "random_rademacher":
            # 🎲 -1 と 1 を同じ確率で返す。
            return -1 if self._random_unit() < 0.5 else 1
        if name in (
            "random_half_normal",
            "random_half_cauchy",
            "random_maxwell",
        ):
            scale = self._finite_bound(
                values[0], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 どれも 0 以上で、尺度 0 でも生成器は進める。
            if name == "random_half_normal":
                # 🎲 正規分布の絶対値。
                result = scale * abs(
                    self._random_standard_normal()
                )
            elif name == "random_half_cauchy":
                # 🎲 まれに尺度よりずっと大きな値が出る。
                result = scale * math.tan(
                    math.pi / 2.0 * self._random_unit()
                )
            else:
                # 🎲 3 方向の正規分布の大きさ（速さの分布）。
                result = scale * math.sqrt(
                    math.fsum(
                        self._random_standard_normal() ** 2
                        for _ in range(3)
                    )
                )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_nakagami":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 2 乗するとガンマ分布になる 0 以上の分布。
            # 尺度 0 でも生成器は進める。
            result = scale * math.sqrt(
                self._random_gamma_shape(shape) / shape
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_rice":
            offset = self._finite_bound(
                values[0], line, name, "ずれ"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if offset < 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} のずれと尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 中心がずれた 2 方向の正規分布の大きさ。
            # ずれ 0 ならレイリー分布と同じ形になる。
            first = offset + scale * self._random_standard_normal()
            second = scale * self._random_standard_normal()
            result = math.hypot(first, second)
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_levy":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 位置以上で、まれに大きな値が出る分布。
            # 尺度 0 でも生成器は進める。
            standard = self._random_standard_normal()
            while standard == 0:
                standard = self._random_standard_normal()
            result = location + scale / standard**2
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_log_series":
            probability = self._finite_bound(
                values[0], line, name, "確率"
            )
            if probability < 0 or probability >= 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の確率は 0 以上 "
                    "1 未満で書いてください"
                )
            # 🎲 1 以上の整数で、確率が大きいほど大きな値が
            # 出やすい。確率 0 でも生成器は 1 手進める。
            unit = self._random_unit()
            if probability == 0:
                return 1
            # 🎲 確率の累積を順に足して、乱数が落ちた位置の
            # 値を返す（項は前の項から作る）。
            factor = -1.0 / math.log1p(-probability)
            term = factor * probability
            total = term
            value = 1
            while unit >= total:
                value += 1
                if value > 10000000:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                term *= probability * (value - 1) / value
                total += term
            return value
        if name == "random_zipf":
            exponent = self._finite_bound(
                values[0], line, name, "指数"
            )
            if exponent <= 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の指数は 1 より大きい"
                    "数値で書いてください"
                )
            # 🎲 1 以上の整数で、小さい値ほど出やすい
            # （順位と頻度の関係の分布）。べき分布の候補を
            # 棄却法で選び直して作る。
            while True:
                candidate = (1.0 - self._random_unit()) ** (
                    -1.0 / (exponent - 1.0)
                )
                if not math.isfinite(candidate) or (
                    candidate > 1000000000000000
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                value = int(candidate)
                accept = (1.0 - 2.0 ** (1.0 - exponent)) / (
                    value
                    * (
                        1.0
                        - (value / (value + 1.0))
                        ** (exponent - 1.0)
                    )
                )
                if self._random_unit() < accept:
                    return value
        if name == "random_kumaraswamy":
            alpha = self._finite_bound(values[0], line, name, "α")
            beta = self._finite_bound(values[1], line, name, "β")
            if alpha <= 0 or beta <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の α と β は"
                    "正の数値で書いてください"
                )
            # 🎲 0 以上 1 未満で、ベータ分布に似た形。
            # 逆関数が閉じた形で書けるので 1 手で作れる。
            return (
                1.0
                - (1.0 - self._random_unit()) ** (1.0 / beta)
            ) ** (1.0 / alpha)
        if name == "random_arcsine":
            low = self._finite_bound(values[0], line, name, "下限")
            high = self._finite_bound(values[1], line, name, "上限")
            if low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は上限以下で"
                    "書いてください"
                )
            width = high - low
            if not math.isfinite(width):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が大きすぎます"
                )
            # 🎲 両端に寄りやすい分布。下限と上限が同じでも
            # 生成器は 1 手進める。
            unit = self._random_unit()
            if width == 0:
                return low
            return low + width * math.sin(
                math.pi / 2.0 * unit
            ) ** 2
        if name == "random_wigner_semicircle":
            radius = self._finite_bound(
                values[0], line, name, "半径"
            )
            if radius < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の半径は "
                    "0 以上で書いてください"
                )
            # 🎲 -半径 から半径 までで、中央に寄る半円の形。
            # 半径 0 でも生成器は進める。
            while True:
                position = 2.0 * self._random_unit() - 1.0
                height = self._random_unit()
                if height**2 <= 1.0 - position**2:
                    return radius * position
        if name == "random_yule_simon":
            shape = self._finite_bound(values[0], line, name, "形")
            if shape <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は"
                    "正の数値で書いてください"
                )
            # 🎲 1 以上の整数で、小さい値ほど出やすい。
            # 確率の累積を順に足して、乱数が落ちた位置の
            # 値を返す（項は前の項から作る）。
            unit = self._random_unit()
            term = shape / (shape + 1.0)
            total = term
            value = 1
            while unit >= total:
                value += 1
                if value > 10000000:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                term *= (value - 1) / (value + shape)
                total += term
            return value
        if name == "random_borel":
            mean = self._finite_bound(values[0], line, name, "平均")
            if mean < 0 or mean >= 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の平均は 0 以上 "
                    "1 未満で書いてください"
                )
            # 🎲 1 以上の整数で、平均が大きいほど大きな値が
            # 出やすい。平均 0 でも生成器は 1 手進める。
            unit = self._random_unit()
            if mean == 0:
                return 1
            # 🎲 確率の累積を順に足して、乱数が落ちた位置の
            # 値を返す（項は前の項から作る）。
            term = math.exp(-mean)
            total = term
            value = 1
            while unit >= total:
                value += 1
                if value > 10000000:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                term *= (
                    mean
                    * math.exp(-mean)
                    * (1.0 + 1.0 / (value - 1)) ** (value - 2)
                    if value > 2
                    else mean * math.exp(-mean)
                )
                total += term
            return value
        if name == "random_beta_binomial":
            trials = self._require_integer(
                values[0], line, name, "回数"
            )
            alpha = self._finite_bound(values[1], line, name, "α")
            beta = self._finite_bound(values[2], line, name, "β")
            if trials < 0 or trials > 1000000:
                raise AslRuntimeError(
                    f"line {line}: {name} の回数は 0 から "
                    "1000000 までで書いてください"
                )
            if alpha <= 0 or beta <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の α と β は"
                    "正の数値で書いてください"
                )
            # 🎲 成功確率そのものをベータ分布で決めてから
            # 二項分布で数えるので、ばらつきが大きくなる。
            first = self._random_gamma_shape(alpha)
            second = self._random_gamma_shape(beta)
            if first + second <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            probability = first / (first + second)
            return sum(
                1
                for _ in range(trials)
                if self._random_unit() < probability
            )
        if name == "random_zero_inflated_poisson":
            probability = self._probability(values[0], line, name)
            average = self._finite_bound(
                values[1], line, name, "平均"
            )
            if average < 0 or average > 100:
                raise AslRuntimeError(
                    f"line {line}: {name} の平均は 0 から "
                    "100 までで書いてください"
                )
            # 🎲 確率の分だけ余分に 0 が出るポアソン分布。
            # 0 に決まっても平均 0 でも生成器は進める。
            if self._random_unit() < probability:
                return 0
            if average == 0:
                self._random_unit()
                return 0
            limit = math.exp(-average)
            count = 0
            product = 1.0
            while True:
                product *= self._random_unit()
                if product <= limit:
                    return count
                count += 1
        if name == "random_truncated_normal":
            mean = self._finite_bound(values[0], line, name, "平均")
            deviation = self._finite_bound(
                values[1], line, name, "標準偏差"
            )
            low = self._finite_bound(values[2], line, name, "下限")
            high = self._finite_bound(values[3], line, name, "上限")
            if deviation <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の標準偏差は"
                    "正の数値で書いてください"
                )
            if low >= high:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は上限より"
                    "小さい数値で書いてください"
                )
            # 🎲 正規分布を下限から上限の範囲だけに切り取る。
            # 累積分布の範囲へ乱数を写し、二分法で戻す。
            unit = self._random_unit()
            low_z = (low - mean) / deviation
            high_z = (high - mean) / deviation
            if not (
                math.isfinite(low_z) and math.isfinite(high_z)
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が大きすぎます"
                )
            low_cdf = 0.5 * (
                1.0 + math.erf(low_z / math.sqrt(2.0))
            )
            high_cdf = 0.5 * (
                1.0 + math.erf(high_z / math.sqrt(2.0))
            )
            if high_cdf <= low_cdf:
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が平均から"
                    "遠すぎます"
                )
            target = low_cdf + unit * (high_cdf - low_cdf)
            lower = low_z
            upper = high_z
            for _ in range(100):
                middle = (lower + upper) / 2.0
                cdf = 0.5 * (
                    1.0 + math.erf(middle / math.sqrt(2.0))
                )
                if cdf < target:
                    lower = middle
                else:
                    upper = middle
            result = mean + deviation * (lower + upper) / 2.0
            return max(low, min(high, result))
        if name == "random_erlang":
            shape = self._require_integer(
                values[0], line, name, "形"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape < 1 or shape > 10000:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は 1 から "
                    "10000 までの整数で書いてください"
                )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 指数分布を整数回足した待ち時間の分布で、
            # 形が整数のガンマ分布と同じ。尺度 0 でも
            # 生成器は進める。
            result = self._random_gamma_shape(float(shape)) * scale
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_inverse_gamma":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 ガンマ分布の逆数に尺度を掛けた 0 以上の
            # 分布。まれに大きな値が出る。尺度 0 でも
            # 生成器は進める。
            drawn = self._random_gamma_shape(shape)
            if drawn <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            result = scale / drawn
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_lomax":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 0 以上で、まれに大きな値が出る分布
            # （パレート分布を 0 から始まるようずらした形）。
            # 尺度 0 でも生成器は進める。
            result = scale * (
                (1.0 - self._random_unit()) ** (-1.0 / shape)
                - 1.0
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_hypsecant":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 位置を中心に対称で、正規分布より裾の重い
            # 分布。尺度 0 でも生成器は進める。
            unit = self._random_unit()
            while unit == 0:
                unit = self._random_unit()
            result = location + scale * (2.0 / math.pi) * math.log(
                math.tan(math.pi / 2.0 * unit)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_half_logistic":
            scale = self._finite_bound(
                values[0], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 ロジスティック分布の絶対値にあたる 0 以上
            # の分布。尺度 0 でも生成器は進める。
            unit = self._random_unit()
            result = scale * math.log(
                (1.0 + unit) / (1.0 - unit)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_reciprocal":
            low = self._finite_bound(values[0], line, name, "下限")
            high = self._finite_bound(values[1], line, name, "上限")
            if low <= 0 or low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} は 0 より大きい下限から "
                    "上限までで書いてください"
                )
            # 🎲 対数を取ると一様になる分布で、倍率の
            # ばらつきに合う。下限と上限が同じでも
            # 生成器は 1 手進める。
            unit = self._random_unit()
            if low == high:
                return low
            result = low * (high / low) ** unit
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return min(high, max(low, result))
        if name == "random_skellam":
            first_mean = self._finite_bound(
                values[0], line, name, "1 つ目の平均"
            )
            second_mean = self._finite_bound(
                values[1], line, name, "2 つ目の平均"
            )
            if (
                first_mean < 0
                or first_mean > 100
                or second_mean < 0
                or second_mean > 100
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の平均はどちらも "
                    "0 から 100 までで書いてください"
                )
            # 🎲 2 つのポアソン分布の差で、正にも負にも
            # なる整数。平均 0 でも生成器は進める。
            return self._random_poisson_count(
                first_mean
            ) - self._random_poisson_count(second_mean)
        if name == "random_sibuya":
            theta = self._finite_bound(
                values[0], line, name, "θ"
            )
            if theta <= 0 or theta > 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の θ は 0 より大きく "
                    "1 以下で書いてください"
                )
            # 🎲 1 以上の整数で、小さい値ほど出やすい。
            # θ が 1 なら常に 1。確率の累積を順に足して、
            # 乱数が落ちた位置の値を返す（項は前の項から
            # 作る）。
            unit = self._random_unit()
            term = theta
            total = term
            value = 1
            while unit >= total:
                value += 1
                if value > 10000000:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                term *= (value - 1 - theta) / value
                total += term
            return value
        if name == "random_chi":
            degrees = self._finite_bound(
                values[0], line, name, "自由度"
            )
            if degrees <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の自由度は"
                    "正の数値で書いてください"
                )
            # 🎲 カイ分布はカイ二乗分布の平方根で、0 以上の
            # 値になる。自由度が大きいほど大きな値が出やすい。
            result = math.sqrt(
                2.0 * self._random_gamma_shape(degrees / 2.0)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_log_logistic":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 対数を取るとロジスティック分布になる 0 以上
            # の分布。尺度 0 でも生成器は進める。
            unit = self._random_unit()
            while unit == 0:
                unit = self._random_unit()
            result = scale * (unit / (1.0 - unit)) ** (
                1.0 / shape
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_birnbaum_saunders":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 疲労寿命の分布で、尺度を中心に 0 より大きい
            # 値になる。尺度 0 でも生成器は進める。
            half = shape * self._random_standard_normal() / 2.0
            result = scale * (half + math.sqrt(half**2 + 1.0)) ** 2
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_raised_cosine":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 位置を中心に尺度までの範囲だけに出る、山の
            # 形の分布。累積分布の逆を二分法で求める。
            # 尺度 0 でも生成器は進める。
            unit = self._random_unit()
            if scale == 0:
                return location
            lower = -1.0
            upper = 1.0
            for _ in range(100):
                middle = (lower + upper) / 2.0
                cdf = 0.5 * (
                    1.0
                    + middle
                    + math.sin(math.pi * middle) / math.pi
                )
                if cdf < unit:
                    lower = middle
                else:
                    upper = middle
            result = location + scale * (lower + upper) / 2.0
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return max(
                location - scale, min(location + scale, result)
            )
        if name == "random_continuous_bernoulli":
            probability = self._probability(values[0], line, name)
            # 🎲 0 から 1 までの連続値で、確率が大きいほど
            # 1 に寄る。確率 0 では 0、1 では 1、0.5 では
            # 一様になる。どの確率でも生成器は進める。
            unit = self._random_unit()
            if probability == 0:
                return 0.0
            if probability == 1:
                return 1.0
            if probability == 0.5:
                return unit
            result = math.log(
                1.0
                + unit
                * (2.0 * probability - 1.0)
                / (1.0 - probability)
            ) / math.log(probability / (1.0 - probability))
            return max(0.0, min(1.0, result))
        if name in ("random_irwin_hall", "random_bates"):
            count = self._require_integer(
                values[0], line, name, "個数"
            )
            if count < 1 or count > 10000:
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は 1 から "
                    "10000 までの整数で書いてください"
                )
            # 🎲 一様な乱数を個数分足した合計（アーウィン・
            # ホール）と、その平均（ベイツ）。平均は 0 から
            # 1 までで、個数が多いほど 0.5 に寄る。
            total = math.fsum(
                self._random_unit() for _ in range(count)
            )
            if name == "random_bates":
                return total / count
            return total
        if name == "random_poisson_binomial":
            probabilities = self._require_list(
                values[0], line, name
            )
            if not probabilities:
                raise AslRuntimeError(
                    f"line {line}: {name} の確率は空でない"
                    "リストで書いてください"
                )
            if len(probabilities) > 1000000:
                raise AslRuntimeError(
                    f"line {line}: {name} の確率は "
                    "1000000 個までで書いてください"
                )
            checked = [
                self._probability(probability, line, name)
                for probability in probabilities
            ]
            # 🎲 確率の違う試行ごとに成功かどうかを決め、
            # 成功した回数を数える。確率 0 / 1 でも生成器は
            # 試行ごとに進める。
            return sum(
                1
                for probability in checked
                if self._random_unit() < probability
            )
        if name == "random_exponential_power":
            shape = self._finite_bound(values[0], line, name, "形")
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if shape <= 0 or scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の形は正、尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 指数べき分布（一般化正規分布）。形が 1 で
            # ラプラス分布、2 で正規分布に近い形になる。
            # 尺度 0 でも生成器は進める。
            magnitude = scale * self._random_gamma_shape(
                1.0 / shape
            ) ** (1.0 / shape)
            if self._random_unit() < 0.5:
                magnitude = -magnitude
            if not math.isfinite(magnitude):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return magnitude
        if name == "random_moyal":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            if scale < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は "
                    "0 以上で書いてください"
                )
            # 🎲 モヤル分布。位置を中心に右へ長く伸びる。
            # 尺度 0 でも生成器は進める。
            unit = self._random_unit()
            while unit == 0:
                unit = self._random_unit()
            result = location - scale * math.log(
                -2.0 * math.log(unit)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_asymmetric_laplace":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            skew = self._finite_bound(
                values[2], line, name, "偏り"
            )
            if scale < 0 or skew <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は 0 以上、"
                    "偏りは正の数値で書いてください"
                )
            # 🎲 非対称ラプラス分布。偏りが 1 で左右対称、
            # 大きいほど右へ、小さいほど左へ長く伸びる。
            # 2 つの指数分布の差で作る。尺度 0 でも生成器は
            # 進める。
            first = -math.log(1.0 - self._random_unit())
            second = -math.log(1.0 - self._random_unit())
            result = location + scale * (
                first / skew - skew * second
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_hermite":
            first_mean = self._finite_bound(
                values[0], line, name, "1 つ目の平均"
            )
            second_mean = self._finite_bound(
                values[1], line, name, "2 つ目の平均"
            )
            if (
                first_mean < 0
                or first_mean > 100
                or second_mean < 0
                or second_mean > 100
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の平均はどちらも "
                    "0 から 100 までで書いてください"
                )
            # 🎲 エルミート分布。ポアソン分布の値と、別の
            # ポアソン分布の値の 2 倍の合計で、0 以上の整数。
            return self._random_poisson_count(
                first_mean
            ) + 2 * self._random_poisson_count(second_mean)
        if name == "random_polya_aeppli":
            average = self._finite_bound(
                values[0], line, name, "平均"
            )
            probability = self._probability(values[1], line, name)
            if average < 0 or average > 100 or probability == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の平均は 0 から 100 "
                    "まで、確率は 0 より大きく 1 以下で"
                    "書いてください"
                )
            # 🎲 ポーヤ・エップリ分布。まとまりの個数は
            # ポアソン分布で、まとまりごとの大きさは幾何
            # 分布（1 以上）。合計は 0 以上の整数。
            total = 0
            for _ in range(self._random_poisson_count(average)):
                size = 1
                while self._random_unit() >= probability:
                    size += 1
                    if size > 10000000:
                        raise AslRuntimeError(
                            f"line {line}: {name} の結果が"
                            "大きすぎます"
                        )
                total += size
            return total
        if name == "random_neyman_type_a":
            average = self._finite_bound(
                values[0], line, name, "平均"
            )
            inner = self._finite_bound(
                values[1], line, name, "内側の平均"
            )
            if (
                average < 0
                or average > 100
                or inner < 0
                or inner > 100
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の平均と内側の平均は"
                    "どちらも 0 から 100 までで書いてください"
                )
            # 🎲 ネイマン A 型分布。まとまりの個数はポアソン
            # 分布で、まとまりごとの個数もポアソン分布。
            # 合計は 0 以上の整数。
            return sum(
                self._random_poisson_count(inner)
                for _ in range(
                    self._random_poisson_count(average)
                )
            )
        if name == "random_discrete_uniform":
            low = self._require_integer(
                values[0], line, name, "下限"
            )
            high = self._require_integer(
                values[1], line, name, "上限"
            )
            if low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は上限以下で"
                    "書いてください"
                )
            if high - low >= 1 << 64:
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が大きすぎます"
                )
            # 🎲 下限と上限を含む整数を同じ確率で選ぶ。
            return low + self._random_below(high - low + 1)
        if name == "random_truncated_exponential":
            rate = self._finite_bound(values[0], line, name, "率")
            low = self._finite_bound(values[1], line, name, "下限")
            high = self._finite_bound(
                values[2], line, name, "上限"
            )
            if rate < 0 or low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} の率は 0 以上、下限は"
                    "上限以下で書いてください"
                )
            # 🎲 下限から上限までの範囲だけに出る指数分布。
            # 率が 0 なら一様、下限と上限が同じならその値。
            # どちらでも生成器は進める。
            unit = self._random_unit()
            width = high - low
            if not math.isfinite(width):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が大きすぎます"
                )
            if width == 0:
                return low
            if rate == 0:
                result = low + width * unit
            else:
                span = -math.expm1(-rate * width)
                result = low - math.log1p(-unit * span) / rate
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return max(low, min(high, result))
        if name == "random_lindley":
            rate = self._finite_bound(values[0], line, name, "率")
            if rate <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の率は正の数値で"
                    "書いてください"
                )
            # 🎲 リンドレー分布。指数分布と、形 2 のガンマ
            # 分布の混ぜ合わせで、0 以上の値になる。
            if self._random_unit() < rate / (1.0 + rate):
                result = -math.log(
                    1.0 - self._random_unit()
                ) / rate
            else:
                result = self._random_gamma_shape(2.0) / rate
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_pert":
            low = self._finite_bound(values[0], line, name, "下限")
            mode = self._finite_bound(
                values[1], line, name, "最頻値"
            )
            high = self._finite_bound(
                values[2], line, name, "上限"
            )
            if low > mode or mode > high:
                raise AslRuntimeError(
                    f"line {line}: {name} は下限 <= 最頻値 <= "
                    "上限で書いてください"
                )
            width = high - low
            if not math.isfinite(width):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が大きすぎます"
                )
            # 🎲 PERT 分布。下限から上限までの範囲で、
            # 最頻値のあたりに出やすい。範囲が 0 でも
            # 生成器は進める。
            if width == 0:
                self._random_unit()
                return low
            first_shape = 1.0 + 4.0 * (mode - low) / width
            second_shape = 1.0 + 4.0 * (high - mode) / width
            first = self._random_gamma_shape(first_shape)
            second = self._random_gamma_shape(second_shape)
            total = first + second
            if total <= 0 or not math.isfinite(total):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            result = low + width * first / total
            return max(low, min(high, result))
        if name == "random_trapezoidal":
            low = self._finite_bound(values[0], line, name, "下限")
            left_mode = self._finite_bound(
                values[1], line, name, "左の最頻値"
            )
            right_mode = self._finite_bound(
                values[2], line, name, "右の最頻値"
            )
            high = self._finite_bound(
                values[3], line, name, "上限"
            )
            if (
                low > left_mode
                or left_mode > right_mode
                or right_mode > high
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} は下限 <= 左の最頻値 "
                    "<= 右の最頻値 <= 上限で書いてください"
                )
            width = high - low
            flat = right_mode - left_mode
            if not math.isfinite(width) or not math.isfinite(flat):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が大きすぎます"
                )
            # 🎲 台形分布。左の最頻値から右の最頻値までは
            # 平らで、両端へ向けて直線的に減る。範囲が 0
            # でも生成器は進める。
            unit = self._random_unit()
            if width == 0:
                return low
            height = 2.0 / (width + flat)
            left_area = (left_mode - low) * height / 2.0
            flat_area = flat * height
            if unit < left_area:
                result = low + math.sqrt(
                    2.0 * unit * (left_mode - low) / height
                )
            elif unit < left_area + flat_area:
                result = left_mode + (unit - left_area) / height
            else:
                result = high - math.sqrt(
                    2.0
                    * (1.0 - unit)
                    * (high - right_mode)
                    / height
                )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return max(low, min(high, result))
        if name == "random_benford":
            # 🎲 ベンフォードの法則に従う先頭の数字（1 から
            # 9）。小さい数字ほど出やすい。
            unit = self._random_unit()
            running = 0.0
            for digit in range(1, 10):
                running += math.log10(1.0 + 1.0 / digit)
                if unit < running:
                    return digit
            return 9
        if name == "random_discrete_weibull":
            survival = self._finite_bound(
                values[0], line, name, "残る割合"
            )
            shape = self._finite_bound(
                values[1], line, name, "形"
            )
            if survival < 0 or survival >= 1 or shape <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の残る割合は 0 以上 "
                    "1 未満、形は正の数値で書いてください"
                )
            # 🎲 離散ワイブル分布。0 以上の整数で、残る割合
            # が 0 なら常に 0（生成器は進める）。
            unit = self._random_unit()
            if survival == 0:
                return 0
            try:
                drawn = (
                    math.log(1.0 - unit) / math.log(survival)
                ) ** (1.0 / shape)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                ) from None
            if not math.isfinite(drawn) or drawn > 10000000:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return int(math.floor(drawn))
        if name == "random_discrete_laplace":
            probability = self._probability(values[0], line, name)
            if probability == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の確率は 0 より大きく"
                    "書いてください"
                )
            # 🎲 離散ラプラス分布。成功までの失敗回数を
            # 2 つ引き、その差を返すので負にもなる。
            # 確率が 1 なら常に 0（生成器は進める）。
            counts: list[int] = []
            for _ in range(2):
                unit = self._random_unit()
                if probability == 1:
                    counts.append(0)
                else:
                    drawn = math.floor(
                        math.log(1.0 - unit)
                        / math.log(1.0 - probability)
                    )
                    if drawn > 10000000:
                        raise AslRuntimeError(
                            f"line {line}: {name} の結果が"
                            "大きすぎます"
                        )
                    counts.append(int(drawn))
            return counts[0] - counts[1]
        if name == "random_folded_normal":
            mean = self._finite_bound(values[0], line, name, "平均")
            deviation = self._finite_bound(
                values[1], line, name, "標準偏差"
            )
            if deviation < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の標準偏差は 0 以上で"
                    "書いてください"
                )
            # 🎲 折り返し正規分布。正規分布の値を 0 で
            # 折り返すので、0 以上の値になる。標準偏差が
            # 0 でも生成器は進める。
            result = abs(
                mean + deviation * self._random_standard_normal()
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_truncated_laplace":
            location = self._finite_bound(
                values[0], line, name, "位置"
            )
            scale = self._finite_bound(
                values[1], line, name, "尺度"
            )
            low = self._finite_bound(values[2], line, name, "下限")
            high = self._finite_bound(
                values[3], line, name, "上限"
            )
            if scale < 0 or low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} の尺度は 0 以上、下限は"
                    "上限以下で書いてください"
                )
            width = high - low
            if not math.isfinite(width):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が大きすぎます"
                )
            # 🎲 下限から上限までの範囲だけに出るラプラス
            # 分布。尺度が 0 なら位置を範囲へ寄せた値、
            # 範囲が 0 ならその値。どちらでも生成器は
            # 進める。
            unit = self._random_unit()
            if width == 0:
                return low
            if scale == 0:
                return max(low, min(high, location))
            if low >= location:
                # 🎲 範囲が位置より右だけなら、切り取った
                # 指数分布と同じ形になる。
                span = -math.expm1(-width / scale)
                result = low - scale * math.log1p(-unit * span)
            elif high <= location:
                # 🎲 範囲が位置より左だけなら、右端から
                # 切り取った指数分布を引いた形になる。
                span = -math.expm1(-width / scale)
                result = high + scale * math.log1p(-unit * span)
            else:
                lower = 0.5 * math.exp((low - location) / scale)
                upper = 1.0 - 0.5 * math.exp(
                    -(high - location) / scale
                )
                point = lower + unit * (upper - lower)
                if point <= 0:
                    return low
                if point >= 1:
                    return high
                if point < 0.5:
                    result = location + scale * math.log(
                        2.0 * point
                    )
                else:
                    result = location - scale * math.log(
                        2.0 * (1.0 - point)
                    )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return max(low, min(high, result))
        if name == "random_circular_uniform":
            # 🎲 円周上の向きを均一に選ぶ角度（0 以上
            # 2π 未満のラジアン）。
            return 2.0 * math.pi * self._random_unit()
        if name == "random_beta_geometric":
            alpha = self._finite_bound(values[0], line, name, "α")
            beta = self._finite_bound(values[1], line, name, "β")
            if alpha <= 0 or beta <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の α と β は"
                    "正の数値で書いてください"
                )
            # 🎲 成功確率そのものをベータ分布で引き、その
            # 確率で初めて成功するまでの失敗の回数を返す。
            first = self._random_gamma_shape(alpha)
            second = self._random_gamma_shape(beta)
            total = first + second
            if total <= 0 or not math.isfinite(total):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            probability = first / total
            unit = self._random_unit()
            if probability >= 1:
                return 0
            if probability <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            drawn = math.floor(
                math.log(1.0 - unit)
                / math.log(1.0 - probability)
            )
            if drawn > 10000000:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return int(drawn)
        if name == "random_exponential_logarithmic":
            probability = self._finite_bound(
                values[0], line, name, "確率"
            )
            rate = self._finite_bound(values[1], line, name, "率")
            if probability < 0 or probability >= 1 or rate <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の確率は 0 以上 1 未満、"
                    "率は正の数値で書いてください"
                )
            # 🎲 対数級数分布で個数を引き、その個数だけ
            # 指数分布の値を足す（合計は math.fsum）。
            unit = self._random_unit()
            if probability == 0:
                count = 1
            else:
                factor = -1.0 / math.log1p(-probability)
                term = factor * probability
                running = term
                count = 1
                while unit >= running:
                    count += 1
                    if count > 1000000:
                        raise AslRuntimeError(
                            f"line {line}: {name} の結果が"
                            "大きすぎます"
                        )
                    term *= probability * (count - 1) / count
                    running += term
            result = math.fsum(
                -math.log(1.0 - self._random_unit()) / rate
                for _ in range(count)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_galton_watson":
            mean = self._finite_bound(values[0], line, name, "平均")
            generations = self._require_integer(
                values[1], line, name, "世代数"
            )
            if mean < 0 or mean > 100:
                raise AslRuntimeError(
                    f"line {line}: {name} の平均は 0 から 100 "
                    "までで書いてください"
                )
            if generations < 0 or generations > 1000:
                raise AslRuntimeError(
                    f"line {line}: {name} の世代数は 0 から "
                    "1000 までで書いてください"
                )
            # 🎲 1 個体から始め、世代ごとに各個体が平均
            # mean のポアソン分布で子を残す。絶滅したら
            # そこで終わり、最終世代の個体数を返す。
            population = 1
            for _ in range(generations):
                if population == 0:
                    break
                population = sum(
                    self._random_poisson_count(mean)
                    for _ in range(population)
                )
                if population > 100000:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
            return population
        if name == "random_compound_poisson":
            average = self._finite_bound(
                values[0], line, name, "平均"
            )
            amount_mean = self._finite_bound(
                values[1], line, name, "金額の平均"
            )
            if average < 0 or average > 100 or amount_mean <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の平均は 0 から 100 "
                    "まで、金額の平均は正の数値で書いてください"
                )
            # 🎲 ポアソン分布で件数を引き、件数だけ平均
            # amount_mean の指数分布の金額を足す
            # （合計は math.fsum）。
            count = self._random_poisson_count(average)
            result = math.fsum(
                -amount_mean
                * math.log(1.0 - self._random_unit())
                for _ in range(count)
            )
            if not math.isfinite(result):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return result
        if name == "random_rounded_normal":
            mean = self._finite_bound(values[0], line, name, "平均")
            deviation = self._finite_bound(
                values[1], line, name, "標準偏差"
            )
            if deviation < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の標準偏差は 0 以上で"
                    "書いてください"
                )
            # 🎲 正規分布の値を最も近い整数へ丸める
            # （ちょうど中間は大きい側）。標準偏差が 0 でも
            # 生成器は進める。
            drawn = mean + deviation * (
                self._random_standard_normal()
            )
            if not math.isfinite(drawn):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return int(math.floor(drawn + 0.5))
        if name in (
            "random_delaporte",
            "random_zero_inflated_negative_binomial",
        ):
            if name == "random_delaporte":
                poisson_mean = self._finite_bound(
                    values[0], line, name, "ポアソン平均"
                )
                successes = self._require_integer(
                    values[1], line, name, "成功回数"
                )
                probability = self._probability(
                    values[2], line, name
                )
                if poisson_mean < 0 or poisson_mean > 100:
                    raise AslRuntimeError(
                        f"line {line}: {name} のポアソン平均は "
                        "0 から 100 までで書いてください"
                    )
                # 🎲 ポアソン分布の個数と、成功までの失敗
                # 回数（負の二項分布）を足す。
                base = self._random_poisson_count(poisson_mean)
            else:
                zero_probability = self._probability(
                    values[0], line, name, "0 の確率"
                )
                successes = self._require_integer(
                    values[1], line, name, "成功回数"
                )
                probability = self._probability(
                    values[2], line, name
                )
                # 🎲 まず 0 の確率で 0 を返し、そうでなければ
                # 負の二項分布（成功までの失敗回数）を返す。
                if self._random_unit() < zero_probability:
                    if successes < 0 or successes > 100000:
                        raise AslRuntimeError(
                            f"line {line}: {name} の成功回数は "
                            "0 から 100000 までで書いてください"
                        )
                    if probability == 0:
                        raise AslRuntimeError(
                            f"line {line}: {name} の確率は 0 より"
                            "大きく書いてください"
                        )
                    return 0
                base = 0
            if successes < 0 or successes > 100000:
                raise AslRuntimeError(
                    f"line {line}: {name} の成功回数は 0 から "
                    "100000 までで書いてください"
                )
            if probability == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の確率は 0 より大きく"
                    "書いてください"
                )
            if successes == 0 or probability == 1:
                self._random_unit()
                return base
            denominator = math.log(1.0 - probability)
            failures = 0
            for _ in range(successes):
                failures += int(
                    math.floor(
                        math.log(1.0 - self._random_unit())
                        / denominator
                    )
                )
                if failures > 10000000:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
            return base + failures
        if name == "random_multinomial":
            trials = self._require_integer(
                values[0], line, name, "回数"
            )
            probabilities = self._require_list(
                values[1], line, name
            )
            if trials < 0 or trials > 1000000:
                raise AslRuntimeError(
                    f"line {line}: {name} の回数は 0 から "
                    "1000000 までで書いてください"
                )
            if not probabilities:
                raise AslRuntimeError(
                    f"line {line}: {name} の確率は空でない"
                    "リストで書いてください"
                )
            checked_probabilities: list[float] = []
            for probability in probabilities:
                value = self._finite_bound(
                    probability, line, name, "確率"
                )
                if value < 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} の確率は "
                        "0 以上で書いてください"
                    )
                checked_probabilities.append(value)
            total_probability = math.fsum(checked_probabilities)
            if total_probability <= 0 or not math.isfinite(
                total_probability
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の確率の合計は"
                    "正の有限の数値で書いてください"
                )
            # 🎲 確率は合計で割って割合に直すので、合計が
            # 1 でなくてもよい。戻り値は候補ごとの回数で、
            # 合計は回数と一致する。
            counts = [0] * len(checked_probabilities)
            for _ in range(trials):
                point = self._random_unit() * total_probability
                running = 0.0
                for index, probability in enumerate(
                    checked_probabilities
                ):
                    running += probability
                    if point < running:
                        counts[index] += 1
                        break
                else:
                    # 🎲 丸めで末尾を超えたら、確率のある
                    # 最後の候補に数える。
                    for index in range(
                        len(checked_probabilities) - 1, -1, -1
                    ):
                        if checked_probabilities[index] > 0:
                            counts[index] += 1
                            break
            return counts
        if name == "random_dirichlet":
            alphas = self._require_list(values[0], line, name)
            if not alphas:
                raise AslRuntimeError(
                    f"line {line}: {name} の α は空でない"
                    "リストで書いてください"
                )
            checked_alphas: list[float] = []
            for alpha in alphas:
                value = self._finite_bound(
                    alpha, line, name, "α"
                )
                if value <= 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} の α は"
                        "正の数値で書いてください"
                    )
                checked_alphas.append(value)
            # 🎲 α ごとのガンマ分布の値を合計で割り、
            # 合計が 1 になる割合のリストにする。
            drawn = [
                self._random_gamma_shape(alpha)
                for alpha in checked_alphas
            ]
            total_drawn = math.fsum(drawn)
            if total_drawn <= 0 or not math.isfinite(total_drawn):
                raise AslRuntimeError(
                    f"line {line}: {name} の結果が大きすぎます"
                )
            return [value / total_drawn for value in drawn]
        # 🎲 random_walk は 0 から始めて、1 歩ごとに +1 / -1
        # した位置のリスト（開始位置は含めない）。
        steps = self._require_integer(values[0], line, name, "歩数")
        if steps < 0 or steps > 1000000:
            raise AslRuntimeError(
                f"line {line}: random_walk の歩数は 0 から "
                "1000000 までで書いてください"
            )
        position = 0
        walk: list[int] = []
        for _ in range(steps):
            position += 1 if self._random_unit() < 0.5 else -1
            walk.append(position)
        return walk

    def _random_poisson_count(self, average: float) -> int:
        # 🎲 平均 average のポアソン分布の個数。平均 0 でも
        # 生成器は 1 手進める（random_poisson と同じ流儀）。
        if average == 0:
            self._random_unit()
            return 0
        limit = math.exp(-average)
        count = 0
        product = 1.0
        while True:
            product *= self._random_unit()
            if product <= limit:
                return count
            count += 1

    def _random_standard_normal(self) -> float:
        # 🎲 Box-Muller 法で標準正規分布の値を 1 つ作る
        # （生成器は 2 手進める）。
        first = 1.0 - self._random_unit()
        second = self._random_unit()
        return math.sqrt(-2.0 * math.log(first)) * math.cos(
            2.0 * math.pi * second
        )

    def _random_gamma_shape(self, shape: float) -> float:
        # 🎲 形 shape・尺度 1 のガンマ分布（Marsaglia-Tsang 法）。
        # 形が 1 未満のときは、形+1 の結果へ乱数の累乗を掛ける。
        if shape < 1:
            return self._random_gamma_shape(shape + 1.0) * (
                1.0 - self._random_unit()
            ) ** (1.0 / shape)
        adjusted = shape - 1.0 / 3.0
        factor = 1.0 / math.sqrt(9.0 * adjusted)
        while True:
            standard = self._random_standard_normal()
            base = 1.0 + factor * standard
            if base <= 0:
                continue
            cubed = base**3
            unit = self._random_unit()
            if unit < 1.0 - 0.0331 * standard**4:
                return adjusted * cubed
            if math.log(1.0 - unit) < (
                0.5 * standard**2
                + adjusted * (1.0 - cubed + math.log(cubed))
            ):
                return adjusted * cubed

    @staticmethod
    def _finite_bound(
        value: object, line: int, name: str, label: str
    ) -> float:
        # 🎲 小数の乱数の下限・上限。数値でない・無限大・
        # 小数に直せないほど大きい値は日本語エラーにする。
        if not _is_number(value):
            raise AslRuntimeError(
                f"line {line}: {name} の{label}は数値で"
                "書いてください"
            )
        try:
            result = float(value)
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: {name} の{label}が大きすぎます"
            ) from None
        if not math.isfinite(result):
            raise AslRuntimeError(
                f"line {line}: {name} の{label}は有限の数値で"
                "書いてください"
            )
        return result

    def _random_unit(self) -> float:
        # 🎲 0 以上 1 未満の小数。生成器の上位 53 ビットを使い、
        # 小数の仮数部にちょうど収まる刻みにする。
        return (self._next_random() >> 11) * (1.0 / (1 << 53))
