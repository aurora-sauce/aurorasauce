# 📈 統計の組み込み
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math

from ._evaluator_common import AslRuntimeError, _is_number


class _StatisticsMixin:
    """📈 統計の組み込み。Evaluator のミックスインとして使う。"""

    # 📌 統計の拡充（Phase 32）
    def _statistics_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📈 中央値・最頻値・分散・標準偏差・四分位数・百分位数と
        # リストの最小・最大。対象は数値だけ（真偽値は除く）の
        # 空でないリストで、有限でない数値（無限大・NaN）は
        # 並び順や平均を決められないため受け付けない。並び替えは
        # 写しに対して行い、元のリストは変えない。
        target = self._require_numeric_list(values[0], line, name)
        if name in ("mode", "modes"):
            # 📈 最頻値。1 と 1.0 は同じ値として数える（== と同じ）。
            # mode は最も多い値のうち一番小さいものを返し、modes は
            # 最も多い値をすべて小さい順のリストで返す（同点の
            # 取りこぼしを避けたいときはこちら）。すべて 1 回ずつ
            # なら、mode は最小値、modes は全部の値になる。
            counts: dict[int | float, int] = {}
            for item in target:
                counts[item] = counts.get(item, 0) + 1
            highest = max(counts.values())
            winners = sorted(
                value
                for value, count in counts.items()
                if count == highest
            )
            return winners[0] if name == "mode" else winners
        ordered = sorted(target)
        if name == "minimum":
            return ordered[0]
        if name == "maximum":
            return ordered[-1]
        if name == "median":
            return self._percentile_value(ordered, 50, line)
        if name == "quartiles":
            # 📈 第 1 四分位数・中央値・第 3 四分位数のリスト。
            # 百分位数と同じ線形補間で求めるので、真ん中は
            # median と必ず一致する。
            return [
                self._percentile_value(ordered, 25, line),
                self._percentile_value(ordered, 50, line),
                self._percentile_value(ordered, 75, line),
            ]
        if name == "percentile":
            percent = values[1]
            if not _is_number(percent) or (
                isinstance(percent, float)
                and not math.isfinite(percent)
            ):
                raise AslRuntimeError(
                    f"line {line}: percentile の百分位は"
                    "有限の数値で書いてください"
                )
            if percent < 0 or percent > 100:
                raise AslRuntimeError(
                    f"line {line}: percentile の百分位は "
                    "0 から 100 の間で書いてください"
                )
            return self._percentile_value(ordered, percent, line)
        if name == "cumulative_average":
            # 📈 先頭からその位置までの平均を順に返す。
            # 最後の値は全体の平均と一致する。
            try:
                result = []
                total = 0
                for position, item in enumerate(target, start=1):
                    total += item
                    result.append(
                        self._finite_statistic(
                            total / position, line
                        )
                    )
                return result
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "cumulative_product",
            "cumulative_maximum",
            "cumulative_minimum",
            "successive_differences",
            "relative_frequencies",
        ):
            try:
                if name == "successive_differences":
                    # 📈 隣り合う値の差（後ろ - 前）を順に返す。
                    # 要素が 1 個なら空のリスト。
                    return [
                        self._finite_statistic(
                            target[position + 1]
                            - target[position],
                            line,
                        )
                        for position in range(len(target) - 1)
                    ]
                if name == "relative_frequencies":
                    # 📈 値ごとの割合を、値の小さい順に
                    # [値, 割合] の組のリストで返す。割合の
                    # 合計は 1。1 と 1.0 は同じ値として数える。
                    counts: dict[int | float, int] = {}
                    for item in target:
                        counts[item] = counts.get(item, 0) + 1
                    return [
                        [value, counts[value] / len(target)]
                        for value in sorted(counts)
                    ]
                # 📈 先頭からその位置までの積・最大・最小を
                # 順に返す。最後の値は全体の積・最大・最小。
                result = []
                current = target[0]
                for item in target:
                    if name == "cumulative_product":
                        if result:
                            current = current * item
                    elif name == "cumulative_maximum":
                        current = max(current, item)
                    else:
                        current = min(current, item)
                    result.append(
                        self._finite_statistic(current, line)
                    )
                return result
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "five_number_summary",
            "quartile_deviation",
            "bowley_skewness",
        ):
            first = self._percentile_value(ordered, 25, line)
            center = self._percentile_value(ordered, 50, line)
            third = self._percentile_value(ordered, 75, line)
            if name == "five_number_summary":
                # 📈 最小値・第 1 四分位数・中央値・第 3
                # 四分位数・最大値。四分位数は quartiles と
                # 同じ線形補間で求める。
                return [
                    ordered[0],
                    first,
                    center,
                    third,
                    ordered[-1],
                ]
            if name == "quartile_deviation":
                # 📈 四分位範囲の半分。中央の半分の散らばり。
                return self._finite_statistic(
                    (third - first) / 2, line
                )
            # 📈 四分位数から求める歪み。-1 から 1 の範囲で、
            # 正なら右に裾が長い。四分位範囲が 0 では
            # 割る数が無く求められない。
            if third == first:
                raise AslRuntimeError(
                    f"line {line}: 四分位範囲が 0 のリストの"
                    "bowley_skewness は求められません"
                )
            result = (third + first - 2 * center) / (
                third - first
            )
            return max(
                -1.0,
                min(1.0, self._finite_statistic(result, line)),
            )
        if name == "median_skewness":
            # 📈 平均と中央値の差を標準偏差で割った歪み
            # （ピアソンの第 2 歪度）。正なら平均が中央値より
            # 大きく右に裾が長い。一定の値だけなら求められない。
            try:
                mean = self._sum_statistic(target) / len(target)
                squared = self._sum_statistic(
                    (item - mean) ** 2 for item in target
                ) / len(target)
                if squared == 0:
                    raise AslRuntimeError(
                        f"line {line}: 一定の値だけのリストの"
                        "median_skewness は求められません"
                    )
                center = self._percentile_value(ordered, 50, line)
                return self._finite_statistic(
                    3 * (mean - center) / math.sqrt(squared),
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "herfindahl_index",
            "simpson_diversity",
            "top_share",
            "bottom_share",
        ):
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "0 以上の数値だけのリストです"
                )
            try:
                total = self._sum_statistic(target)
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} の合計は"
                        "正の数値にしてください"
                    )
                if name in ("top_share", "bottom_share"):
                    count = self._require_integer(
                        values[1], line, name, "個数"
                    )
                    if count < 1 or count > len(target):
                        raise AslRuntimeError(
                            f"line {line}: {name} の個数は "
                            "1 以上で要素数以下にしてください"
                        )
                    # 📈 大きい方から数えた上位（top_share）と
                    # 小さい方から数えた下位（bottom_share）の
                    # 合計が全体に占める割合。全部数えれば 1。
                    part = (
                        ordered[-count:]
                        if name == "top_share"
                        else ordered[:count]
                    )
                    return self._finite_statistic(
                        self._sum_statistic(part) / total, line
                    )
                # 📈 割合の 2 乗の合計が集中度（1 つに集まれば
                # 1、均等なら要素数の逆数）。1 から引いたものが
                # 多様さで、1 つに集まれば 0。
                concentration = self._sum_statistic(
                    (item / total) ** 2 for item in target
                )
                if name == "herfindahl_index":
                    return self._finite_statistic(
                        concentration, line
                    )
                return self._finite_statistic(
                    1 - concentration, line
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "minkowski_distance":
            return self._minkowski_distance(
                target, values[1], values[2], line
            )
        if name == "linear_predict":
            return self._linear_predict(
                target, values[1], values[2], line
            )
        if name in (
            "covariance",
            "sample_covariance",
            "correlation",
            "linear_slope",
            "linear_intercept",
            "r_squared",
            "spearman_correlation",
            "kendall_tau",
            "mann_whitney_u",
            "cliffs_delta",
            "pooled_standard_deviation",
            "cohens_d",
            "hedges_g",
            "dot_product",
            "euclidean_distance",
            "manhattan_distance",
            "cosine_similarity",
            "glass_delta",
            "chebyshev_distance",
            "theil_sen_slope",
            "gamma_correlation",
            "kolmogorov_smirnov_statistic",
            "wasserstein_distance",
            "common_language_effect_size",
        ):
            return self._paired_statistics(
                name, target, values[1], line
            )
        if name == "value_range":
            return self._finite_statistic(
                ordered[-1] - ordered[0], line
            )
        if name == "interquartile_range":
            return self._finite_statistic(
                self._percentile_value(ordered, 75, line)
                - self._percentile_value(ordered, 25, line),
                line,
            )
        if name == "deciles":
            # 📈 10% 刻みの 9 個。percentile と同じ線形補間。
            return [
                self._percentile_value(ordered, percent, line)
                for percent in range(10, 100, 10)
            ]
        if name == "quintiles":
            # 📈 20% 刻みの 4 個。percentile と同じ線形補間。
            return [
                self._percentile_value(ordered, percent, line)
                for percent in range(20, 100, 20)
            ]
        if name == "midrange":
            # 📈 最小値と最大値の真ん中。
            return self._finite_statistic(
                (ordered[0] + ordered[-1]) / 2, line
            )
        if name in ("midhinge", "trimean", "iqr_outliers"):
            first = self._percentile_value(ordered, 25, line)
            third = self._percentile_value(ordered, 75, line)
            if name == "midhinge":
                # 📈 第 1・第 3 四分位数の真ん中。
                return self._finite_statistic(
                    (first + third) / 2, line
                )
            if name == "trimean":
                # 📈 中央値を 2 倍の重みで数えた四分位数の平均。
                center = self._percentile_value(ordered, 50, line)
                return self._finite_statistic(
                    (first + 2 * center + third) / 4, line
                )
            # 📈 四分位範囲の 1.5 倍を超えた値を、元の順で返す。
            spread = third - first
            return [
                item
                for item in target
                if item < first - 1.5 * spread
                or item > third + 1.5 * spread
            ]
        if name in ("ranks", "dense_ranks", "competition_ranks"):
            # 📈 小さい順に 1 から数えた順位を元の順で返す。
            # ranks は同じ値に占める順位の平均（2.5 のような
            # 小数も可）、dense_ranks は同点の次も 1 つだけ
            # 進む順位（1、2、2、3）、competition_ranks は
            # 同点の人数分だけ次が飛ぶ順位（1、2、2、4）。
            if name == "ranks":
                return self._average_ranks(target)
            distinct = sorted(set(target))
            if name == "dense_ranks":
                dense = {
                    value: position + 1
                    for position, value in enumerate(distinct)
                }
                return [dense[item] for item in target]
            competition = {
                value: 1
                + sum(1 for item in target if item < value)
                for value in distinct
            }
            return [competition[item] for item in target]
        if name == "percentile_rank":
            value = values[1]
            if not _is_number(value) or (
                isinstance(value, float)
                and not math.isfinite(value)
            ):
                raise AslRuntimeError(
                    f"line {line}: percentile_rank の値は"
                    "有限の数値で書いてください"
                )
            # 📈 値より小さい個数に、同じ値の半分を足した割合。
            below = sum(1 for item in target if item < value)
            equal = sum(1 for item in target if item == value)
            return (below + equal / 2) / len(target) * 100
        if name in ("skewness", "excess_kurtosis", "z_scores"):
            try:
                mean = self._sum_statistic(target) / len(target)
                squared = self._sum_statistic(
                    (item - mean) ** 2 for item in target
                ) / len(target)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
            if name == "z_scores":
                # 📈 平均を 0、母集団の標準偏差を 1 にそろえる。
                # 一定の値だけなら、ばらつきが無いので全部 0。
                if squared == 0:
                    return [0.0] * len(target)
                deviation = math.sqrt(squared)
                return [
                    self._finite_statistic(
                        (item - mean) / deviation, line
                    )
                    for item in target
                ]
            if squared == 0:
                raise AslRuntimeError(
                    f"line {line}: 一定の値だけのリストの"
                    f"{name}は求められません"
                )
            try:
                if name == "skewness":
                    # 📈 母集団の 3 次モーメントを標準偏差の
                    # 3 乗で割る。正なら右に裾が長い。
                    moment = self._sum_statistic(
                        (item - mean) ** 3 for item in target
                    ) / len(target)
                    return self._finite_statistic(
                        moment / squared**1.5, line
                    )
                # 📈 母集団の 4 次モーメントから正規分布の 3 を
                # 引いた超過尖度。正なら裾が重い。
                moment = self._sum_statistic(
                    (item - mean) ** 4 for item in target
                ) / len(target)
                return self._finite_statistic(
                    moment / squared**2 - 3, line
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "rolling_sum",
            "rolling_minimum",
            "rolling_maximum",
            "rolling_median",
        ):
            window = self._require_integer(
                values[1], line, name, "窓の大きさ"
            )
            if window < 1 or window > len(target):
                raise AslRuntimeError(
                    f"line {line}: {name} の窓の大きさは "
                    "1 以上で要素数以下にしてください"
                )
            # 📈 先頭から窓を 1 つずつずらした合計・最小・
            # 最大・中央値のリスト。結果の個数は
            # 要素数 - 窓の大きさ + 1。
            try:
                result = []
                for start in range(len(target) - window + 1):
                    part = target[start : start + window]
                    if name == "rolling_sum":
                        value = self._sum_statistic(part)
                    elif name == "rolling_minimum":
                        value = min(part)
                    elif name == "rolling_maximum":
                        value = max(part)
                    else:
                        value = self._percentile_value(
                            sorted(part), 50, line
                        )
                    result.append(
                        self._finite_statistic(value, line)
                    )
                return result
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "quantiles":
            parts = self._require_integer(
                values[1], line, name, "分ける数"
            )
            if parts < 2 or parts > 10000:
                raise AslRuntimeError(
                    f"line {line}: quantiles の分ける数は "
                    "2 から 10000 までの整数で書いてください"
                )
            # 📈 小さい順に分ける数だけ等分する境目の値。
            # 2 なら中央値だけ、4 なら四分位数と同じ 3 個。
            # 百分位数と同じ線形補間で求める。
            return [
                self._percentile_value(
                    ordered, 100 * position / parts, line
                )
                for position in range(1, parts)
            ]
        if name == "min_max_normalize":
            # 📈 最小値を 0、最大値を 1 にそろえた並び。
            # 一定の値だけなら散らばりが無いので全部 0。
            low = ordered[0]
            spread = ordered[-1] - low
            if spread == 0:
                return [0.0] * len(target)
            try:
                return [
                    self._finite_statistic(
                        (item - low) / spread, line
                    )
                    for item in target
                ]
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "robust_z_scores":
            # 📈 中央値を 0、中央絶対偏差を正規分布の
            # 標準偏差に合わせた 1.4826 倍を 1 にそろえた
            # 標準化。外れ値に引っ張られにくい。
            center = self._percentile_value(ordered, 50, line)
            deviations = sorted(
                abs(item - center) for item in target
            )
            scale = 1.4826 * self._percentile_value(
                deviations, 50, line
            )
            if scale == 0:
                if all(item == center for item in target):
                    return [0.0] * len(target)
                raise AslRuntimeError(
                    f"line {line}: 中央絶対偏差が 0 のリストの"
                    "robust_z_scores は求められません"
                )
            try:
                return [
                    self._finite_statistic(
                        (item - center) / scale, line
                    )
                    for item in target
                ]
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "quartile_coefficient_of_dispersion":
            # 📈 四分位範囲を第 1・第 3 四分位数の合計で
            # 割った散らばり。0 以上の数値だけが対象で、
            # 0 から 1 の範囲になる。
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "0 以上の数値だけのリストです"
                )
            first = self._percentile_value(ordered, 25, line)
            third = self._percentile_value(ordered, 75, line)
            if first + third == 0:
                raise AslRuntimeError(
                    f"line {line}: 第 1・第 3 四分位数が"
                    "どちらも 0 のリストの"
                    "quartile_coefficient_of_dispersion は"
                    "求められません"
                )
            result = (third - first) / (third + first)
            return max(
                0.0,
                min(1.0, self._finite_statistic(result, line)),
            )
        if name == "mean_difference":
            # 📈 全ての組の差の絶対値の平均（同じ要素同士の
            # 0 も数えるため、順序を区別した組の平均）。
            # 一定の値だけなら 0。組が膨らみすぎる場合は
            # 知らせる。
            if len(target) * (len(target) - 1) // 2 > 1000000:
                raise AslRuntimeError(
                    f"line {line}: mean_difference の要素数が"
                    "多すぎます"
                )
            try:
                total = self._sum_statistic(
                    abs(target[first] - target[second])
                    for first in range(len(target))
                    for second in range(first + 1, len(target))
                )
                return self._finite_statistic(
                    2 * total / len(target) ** 2, line
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "power_mean":
            exponent = values[1]
            if not _is_number(exponent) or (
                isinstance(exponent, float)
                and not math.isfinite(exponent)
            ):
                raise AslRuntimeError(
                    f"line {line}: power_mean の指数は"
                    "有限の数値で書いてください"
                )
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: power_mean できるのは"
                    "0 以上の数値だけのリストです"
                )
            if exponent <= 0 and any(
                item == 0 for item in target
            ):
                raise AslRuntimeError(
                    f"line {line}: 指数が 0 以下の power_mean "
                    "には 0 を含められません"
                )
            # 📈 指数 1 で相加平均、2 で二乗平均平方根、
            # -1 で調和平均、0 で幾何平均になる一般化平均。
            try:
                if exponent == 0:
                    result = math.exp(
                        self._sum_statistic(math.log(item) for item in target)
                        / len(target)
                    )
                else:
                    result = (
                        self._sum_statistic(
                            item**exponent for item in target
                        )
                        / len(target)
                    ) ** (1 / exponent)
                return self._finite_statistic(result, line)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "contraharmonic_mean":
            # 📈 二乗和を合計で割る平均。相加平均以上で、
            # 大きい値に引っ張られる。0 以上の数値だけ。
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: contraharmonic_mean "
                    "できるのは 0 以上の数値だけのリストです"
                )
            try:
                total = self._sum_statistic(target)
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: contraharmonic_mean の"
                        "合計は正の数値にしてください"
                    )
                return self._finite_statistic(
                    self._sum_statistic(item**2 for item in target) / total,
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in ("interquartile_mean", "olympic_mean"):
            if name == "olympic_mean" and len(target) < 3:
                raise AslRuntimeError(
                    f"line {line}: olympic_mean には "
                    "3 個以上の数値が必要です"
                )
            # 📈 interquartile_mean は小さい順の両端 4 分の
            # 1 ずつ（切り捨て）を取り除いた中央の平均。
            # olympic_mean は最小値と最大値を 1 つずつ
            # 取り除いた平均。外れ値に引っ張られにくい。
            if name == "olympic_mean":
                kept = ordered[1:-1]
            else:
                cut = len(ordered) // 4
                kept = (
                    ordered[cut : len(ordered) - cut]
                    if cut
                    else ordered
                )
            try:
                return self._finite_statistic(
                    self._sum_statistic(kept) / len(kept), line
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "octiles":
            # 📈 12.5% 刻みの 7 個。percentile と同じ線形補間。
            return [
                self._percentile_value(
                    ordered, percent, line
                )
                for percent in (
                    12.5,
                    25,
                    37.5,
                    50,
                    62.5,
                    75,
                    87.5,
                )
            ]
        if name in (
            "interdecile_range",
            "kelly_skewness",
            "moors_kurtosis",
        ):
            tenth = self._percentile_value(ordered, 10, line)
            ninetieth = self._percentile_value(
                ordered, 90, line
            )
            if name == "interdecile_range":
                # 📈 中央 80% の幅。第 1・第 9 十分位数の差。
                return self._finite_statistic(
                    ninetieth - tenth, line
                )
            if name == "kelly_skewness":
                # 📈 十分位数から求める歪み。-1 から 1 で、
                # 正なら右に裾が長い。幅が 0 では求められない。
                if ninetieth == tenth:
                    raise AslRuntimeError(
                        f"line {line}: 第 1・第 9 十分位数が"
                        "同じリストの kelly_skewness は"
                        "求められません"
                    )
                center = self._percentile_value(
                    ordered, 50, line
                )
                result = (
                    ninetieth + tenth - 2 * center
                ) / (ninetieth - tenth)
                return max(
                    -1.0,
                    min(
                        1.0,
                        self._finite_statistic(result, line),
                    ),
                )
            # 📈 八分位数から求める尖り（ムーアズ尖度）。
            # 正規分布では約 1.23 で、大きいほど裾が重い。
            first = self._percentile_value(ordered, 25, line)
            third = self._percentile_value(ordered, 75, line)
            if third == first:
                raise AslRuntimeError(
                    f"line {line}: 四分位範囲が 0 のリストの"
                    "moors_kurtosis は求められません"
                )
            result = (
                (
                    self._percentile_value(
                        ordered, 87.5, line
                    )
                    - self._percentile_value(
                        ordered, 62.5, line
                    )
                )
                + (
                    self._percentile_value(
                        ordered, 37.5, line
                    )
                    - self._percentile_value(
                        ordered, 12.5, line
                    )
                )
            ) / (third - first)
            return self._finite_statistic(result, line)
        if name == "cumulative_frequencies":
            # 📈 値ごとの累積割合を、値の小さい順に
            # [値, その値以下の割合] の組のリストで返す。
            # 最後は 1。1 と 1.0 は同じ値として数える。
            counts: dict[int | float, int] = {}
            for item in target:
                counts[item] = counts.get(item, 0) + 1
            result = []
            cumulative = 0
            for value in sorted(counts):
                cumulative += counts[value]
                result.append(
                    [value, cumulative / len(target)]
                )
            return result
        if name == "lorenz_curve":
            # 📈 小さい順に並べたときの、人数の割合と
            # 合計の割合の組のリスト。偏りが無いほど
            # 対角線に近づく。0 以上の数値だけが対象。
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: lorenz_curve できるのは"
                    "0 以上の数値だけのリストです"
                )
            try:
                total = self._sum_statistic(target)
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: lorenz_curve の合計は"
                        "正の数値にしてください"
                    )
                result = [[0.0, 0.0]]
                cumulative = 0
                for position, item in enumerate(
                    ordered, start=1
                ):
                    cumulative += item
                    result.append(
                        [
                            position / len(target),
                            self._finite_statistic(
                                cumulative / total, line
                            ),
                        ]
                    )
                return result
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in ("frequency_table", "mode_count"):
            # 📈 値ごとの個数を値の小さい順に [値, 個数] の組で
            # 返す度数表と、最頻値の個数。1 と 1.0 は同じ値
            # として数える。
            counts: dict[int | float, int] = {}
            for item in target:
                counts[item] = counts.get(item, 0) + 1
            if name == "mode_count":
                return max(counts.values())
            return [
                [value, counts[value]]
                for value in sorted(counts)
            ]
        if name in (
            "percentage_below",
            "percentage_above",
            "percentage_between",
        ):
            bounds = []
            for value in values[1:]:
                if not _is_number(value) or (
                    isinstance(value, float)
                    and not math.isfinite(value)
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の境界は"
                        "有限の数値で書いてください"
                    )
                bounds.append(value)
            if name == "percentage_between" and (
                bounds[0] > bounds[1]
            ):
                raise AslRuntimeError(
                    f"line {line}: percentage_between の下限は"
                    "上限以下にしてください"
                )
            # 📈 境界より小さい・大きい割合と、下限から上限まで
            # （両端を含む）に入る割合。0 から 100 の百分率で、
            # 境界と等しい値は小さい・大きいには数えない。
            if name == "percentage_below":
                count = self._sum_statistic(
                    1 for item in target if item < bounds[0]
                )
            elif name == "percentage_above":
                count = self._sum_statistic(
                    1 for item in target if item > bounds[0]
                )
            else:
                count = self._sum_statistic(
                    1
                    for item in target
                    if bounds[0] <= item <= bounds[1]
                )
            return count / len(target) * 100
        if name in ("trimmed_values", "winsorized_values"):
            percent = values[1]
            if not _is_number(percent) or (
                isinstance(percent, float)
                and not math.isfinite(percent)
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の割合は"
                    "有限の数値で書いてください"
                )
            if percent < 0 or percent >= 50:
                raise AslRuntimeError(
                    f"line {line}: {name} の割合は "
                    "0 以上 50 未満で書いてください"
                )
            # 📈 両端から切り取る・寄せる個数は trimmed_mean /
            # winsorized_mean と同じく割合から切り捨てで決める。
            # trimmed_values は小さい順の中央だけを返し、
            # winsorized_values は元の順のまま残る端の値へ寄せる。
            cut = math.floor(len(ordered) * percent / 100)
            if name == "trimmed_values":
                if cut == 0:
                    return list(ordered)
                return ordered[cut : len(ordered) - cut]
            if cut == 0:
                return list(target)
            low = ordered[cut]
            high = ordered[-cut - 1]
            return [
                min(max(item, low), high) for item in target
            ]
        if name in (
            "rolling_variance",
            "rolling_standard_deviation",
            "rolling_range",
        ):
            window = self._require_integer(
                values[1], line, name, "窓の大きさ"
            )
            if window < 1 or window > len(target):
                raise AslRuntimeError(
                    f"line {line}: {name} の窓の大きさは "
                    "1 以上で要素数以下にしてください"
                )
            # 📈 先頭から窓を 1 つずつずらした母集団の分散・
            # 標準偏差・範囲（最大 - 最小）のリスト。結果の
            # 個数は要素数 - 窓の大きさ + 1 で、窓が 1 なら
            # 分散と標準偏差と範囲は全部 0。
            try:
                result = []
                for start in range(len(target) - window + 1):
                    part = target[start : start + window]
                    if name == "rolling_range":
                        value = max(part) - min(part)
                    else:
                        mean = self._sum_statistic(part) / window
                        value = self._sum_statistic(
                            (item - mean) ** 2 for item in part
                        ) / window
                        if (
                            name
                            == "rolling_standard_deviation"
                        ):
                            value = math.sqrt(value)
                    result.append(
                        self._finite_statistic(value, line)
                    )
                return result
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "cumulative_variance",
            "cumulative_standard_deviation",
        ):
            # 📈 先頭からその位置までの母集団の分散・標準偏差を
            # 順に返す。最初の値はばらつきが無いので 0 で、
            # 最後の値は全体の variance /
            # standard_deviation と一致する。
            try:
                result = []
                for end in range(1, len(target) + 1):
                    part = target[:end]
                    mean = self._sum_statistic(part) / end
                    value = self._sum_statistic(
                        (item - mean) ** 2 for item in part
                    ) / end
                    if (
                        name
                        == "cumulative_standard_deviation"
                    ):
                        value = math.sqrt(value)
                    result.append(
                        self._finite_statistic(value, line)
                    )
                return result
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "hoover_index":
            # 📈 均等な分け方にするために移す必要のある割合
            # （フーバー指数）。全部同じなら 0、1 つに集まる
            # ほど 1 に近づく。0 以上の数値だけが対象。
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: hoover_index できるのは"
                    "0 以上の数値だけのリストです"
                )
            try:
                total = self._sum_statistic(target)
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: hoover_index の合計は"
                        "正の数値にしてください"
                    )
                result = (
                    self._sum_statistic(
                        abs(
                            item / total
                            - 1 / len(target)
                        )
                        for item in target
                    )
                    / 2
                )
                return max(
                    0.0,
                    min(
                        1.0,
                        self._finite_statistic(result, line),
                    ),
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "atkinson_index",
            "theil_index",
            "palma_ratio",
            "index_of_dispersion",
        ):
            # 📈 不平等と散らばりの指数。対象は 0 以上の数値で
            # 合計は正。全部同じならアトキンソン指数とタイル
            # 指数は 0、パルマ比は上位 10% と下位 40% の
            # 割合の比なので 0.25 になる。
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "0 以上の数値だけのリストです"
                )
            try:
                total = self._sum_statistic(target)
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} の合計は"
                        "正の数値にしてください"
                    )
                mean = total / len(target)
                if name == "index_of_dispersion":
                    # 📈 母集団の分散を平均で割る。平均と分散が
                    # 同じ大きさなら 1。
                    variance = self._sum_statistic(
                        (item - mean) ** 2 for item in target
                    ) / len(target)
                    return self._finite_statistic(
                        variance / mean, line
                    )
                if name == "theil_index":
                    # 📈 平均に対する比の対数を重み付けする。
                    # 0 の要素は寄与しないものとして数えない。
                    result = self._sum_statistic(
                        (item / mean) * math.log(item / mean)
                        for item in target
                        if item > 0
                    ) / len(target)
                    return max(
                        0.0,
                        self._finite_statistic(result, line),
                    )
                if name == "palma_ratio":
                    # 📈 人数の割合で切り分け、境目の要素は
                    # 必要な分だけ数える。下位 40% の合計が
                    # 0 では割る数が無く求められない。
                    def share(fraction, from_top):
                        values = (
                            reversed(ordered)
                            if from_top
                            else ordered
                        )
                        remaining = len(target) * fraction
                        part = 0.0
                        for item in values:
                            taken = min(1.0, remaining)
                            part += item * taken
                            remaining -= taken
                            if remaining <= 0:
                                break
                        return part / total

                    bottom = share(0.4, False)
                    if bottom == 0:
                        raise AslRuntimeError(
                            f"line {line}: 下位 40% の合計が 0 の"
                            "リストの palma_ratio は"
                            "求められません"
                        )
                    return self._finite_statistic(
                        share(0.1, True) / bottom, line
                    )
                epsilon = values[1]
                if not _is_number(epsilon) or (
                    isinstance(epsilon, float)
                    and not math.isfinite(epsilon)
                ):
                    raise AslRuntimeError(
                        f"line {line}: atkinson_index の"
                        "不平等回避度は有限の数値で"
                        "書いてください"
                    )
                if epsilon < 0:
                    raise AslRuntimeError(
                        f"line {line}: atkinson_index の"
                        "不平等回避度は 0 以上で"
                        "書いてください"
                    )
                # 📈 不平等回避度が大きいほど小さい値の不足を
                # 重く見る。0 なら常に 0、1 なら幾何平均と
                # 平均の差、1 以上で 0 を含むと 1 になる。
                if epsilon == 0:
                    return 0.0
                if epsilon >= 1 and any(
                    item == 0 for item in target
                ):
                    return 1.0
                if epsilon == 1:
                    equivalent = math.exp(
                        self._sum_statistic(
                            math.log(item / mean)
                            for item in target
                        )
                        / len(target)
                    )
                else:
                    equivalent = (
                        self._sum_statistic(
                            (item / mean) ** (1 - epsilon)
                            for item in target
                        )
                        / len(target)
                    ) ** (1 / (1 - epsilon))
                return max(
                    0.0,
                    min(
                        1.0,
                        self._finite_statistic(
                            1 - equivalent, line
                        ),
                    ),
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "percentile_ratio":
            percents = []
            for value in values[1:]:
                if not _is_number(value) or (
                    isinstance(value, float)
                    and not math.isfinite(value)
                ):
                    raise AslRuntimeError(
                        f"line {line}: percentile_ratio の"
                        "百分位は有限の数値で書いてください"
                    )
                if value < 0 or value > 100:
                    raise AslRuntimeError(
                        f"line {line}: percentile_ratio の"
                        "百分位は 0 から 100 の間で"
                        "書いてください"
                    )
                percents.append(value)
            if percents[0] < percents[1]:
                raise AslRuntimeError(
                    f"line {line}: percentile_ratio の"
                    "高い側の百分位は低い側以上に"
                    "してください"
                )
            # 📈 高い側の百分位数を低い側の百分位数で割る。
            # percentile と同じ線形補間で求める。
            denominator = self._percentile_value(
                ordered, percents[1], line
            )
            if denominator == 0:
                raise AslRuntimeError(
                    f"line {line}: 低い側の百分位数が 0 の"
                    "リストの percentile_ratio は"
                    "求められません"
                )
            return self._finite_statistic(
                self._percentile_value(
                    ordered, percents[0], line
                )
                / denominator,
                line,
            )
        if name in (
            "relative_mean_deviation",
            "pearson_mode_skewness",
        ):
            try:
                mean = self._sum_statistic(target) / len(target)
                if name == "relative_mean_deviation":
                    # 📈 平均絶対偏差を平均の大きさで割る。
                    if mean == 0:
                        raise AslRuntimeError(
                            f"line {line}: 平均が 0 のリストの"
                            "relative_mean_deviation は"
                            "求められません"
                        )
                    return self._finite_statistic(
                        self._sum_statistic(
                            abs(item - mean)
                            for item in target
                        )
                        / len(target)
                        / abs(mean),
                        line,
                    )
                # 📈 平均と最頻値の差を母集団の標準偏差で
                # 割る。正なら平均が最頻値より大きい。
                variance = self._sum_statistic(
                    (item - mean) ** 2 for item in target
                ) / len(target)
                if variance == 0:
                    raise AslRuntimeError(
                        f"line {line}: 一定の値だけのリストの"
                        "pearson_mode_skewness は"
                        "求められません"
                    )
                counts: dict[int | float, int] = {}
                for item in target:
                    counts[item] = counts.get(item, 0) + 1
                highest = max(counts.values())
                mode = min(
                    value
                    for value, count in counts.items()
                    if count == highest
                )
                return self._finite_statistic(
                    (mean - mode) / math.sqrt(variance),
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "hodges_lehmann_estimator":
            # 📈 自分自身との組も含めた全ての組の平均の
            # 中央値。外れ値に強い代表値で、組の数が
            # 膨らみすぎる場合は知らせる。
            if (
                len(target) * (len(target) + 1) // 2
                > 1000000
            ):
                raise AslRuntimeError(
                    f"line {line}: hodges_lehmann_estimator "
                    "の要素数が多すぎます"
                )
            try:
                averages = sorted(
                    (target[first] + target[second]) / 2
                    for first in range(len(target))
                    for second in range(first, len(target))
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
            return self._percentile_value(averages, 50, line)
        if name == "shorth_mean":
            # 📈 小さい順に並べ、要素の半分より 1 個多い
            # 値が入る最も短い区間の平均。同点なら小さい
            # 側の区間を使う。
            width = len(ordered) // 2 + 1
            start = min(
                range(len(ordered) - width + 1),
                key=lambda position: (
                    ordered[position + width - 1]
                    - ordered[position]
                ),
            )
            part = ordered[start : start + width]
            try:
                return self._finite_statistic(
                    self._sum_statistic(part) / width, line
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "autocorrelation",
            "durbin_watson_statistic",
        ):
            if len(target) < 2:
                raise AslRuntimeError(
                    f"line {line}: {name} には "
                    "2 個以上の数値が必要です"
                )
            lag = 1
            if name == "autocorrelation":
                lag = self._require_integer(
                    values[1], line, name, "ずらす数"
                )
                if lag < 1 or lag >= len(target):
                    raise AslRuntimeError(
                        f"line {line}: autocorrelation の"
                        "ずらす数は 1 以上で要素数未満に"
                        "してください"
                    )
            try:
                mean = self._sum_statistic(target) / len(target)
                squared = self._sum_statistic(
                    (item - mean) ** 2 for item in target
                )
                if squared == 0:
                    raise AslRuntimeError(
                        f"line {line}: 一定の値だけのリストの"
                        f"{name} は求められません"
                    )
                if name == "autocorrelation":
                    # 📈 ずらした位置同士のずれの積の合計を、
                    # 全体のずれの 2 乗の合計で割る。
                    result = self._sum_statistic(
                        (target[position] - mean)
                        * (target[position - lag] - mean)
                        for position in range(
                            lag, len(target)
                        )
                    ) / squared
                    return max(
                        -1.0,
                        min(
                            1.0,
                            self._finite_statistic(
                                result, line
                            ),
                        ),
                    )
                # 📈 隣り合う値の差の 2 乗の合計を、平均
                # からのずれの 2 乗の合計で割る。滑らかに
                # 変わるほど小さく、上下に振れるほど大きい。
                result = self._sum_statistic(
                    (target[position] - target[position - 1])
                    ** 2
                    for position in range(1, len(target))
                ) / squared
                return self._finite_statistic(result, line)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "weighted_moving_average":
            window = self._require_integer(
                values[1], line, name, "窓の大きさ"
            )
            if window < 1 or window > len(target):
                raise AslRuntimeError(
                    f"line {line}: weighted_moving_average の"
                    "窓の大きさは 1 以上で要素数以下に"
                    "してください"
                )
            # 📈 窓の中で古い値から新しい値へ 1、2、…と
            # 大きくなる重みを付ける。窓が 1 なら元の並び。
            try:
                denominator = window * (window + 1) / 2
                return [
                    self._finite_statistic(
                        self._sum_statistic(
                            (offset + 1)
                            * target[start + offset]
                            for offset in range(window)
                        )
                        / denominator,
                        line,
                    )
                    for start in range(
                        len(target) - window + 1
                    )
                ]
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "interpercentile_range",
            "decile_ratio",
            "quartile_ratio",
            "coefficient_of_quartile_variation",
            "coefficient_of_range_variation",
        ):
            # 📈 百分位数・四分位数・最大最小から求める差と比と
            # 相対的な散らばり。百分位数は percentile と同じ
            # 線形補間で求める。割る数が 0 では求められない。
            if name == "interpercentile_range":
                percents = []
                for value in values[1:]:
                    if not _is_number(value) or (
                        isinstance(value, float)
                        and not math.isfinite(value)
                    ):
                        raise AslRuntimeError(
                            f"line {line}: interpercentile_range "
                            "の百分位は有限の数値で"
                            "書いてください"
                        )
                    if value < 0 or value > 100:
                        raise AslRuntimeError(
                            f"line {line}: interpercentile_range "
                            "の百分位は 0 から 100 の間で"
                            "書いてください"
                        )
                    percents.append(value)
                if percents[0] < percents[1]:
                    raise AslRuntimeError(
                        f"line {line}: interpercentile_range の"
                        "高い側の百分位は低い側以上に"
                        "してください"
                    )
                high = self._percentile_value(
                    ordered, percents[0], line
                )
                low = self._percentile_value(
                    ordered, percents[1], line
                )
                return self._finite_statistic(high - low, line)
            if name == "decile_ratio":
                high = self._percentile_value(ordered, 90, line)
                low = self._percentile_value(ordered, 10, line)
                if low == 0:
                    raise AslRuntimeError(
                        f"line {line}: 10 百分位数が 0 の"
                        "リストの decile_ratio は"
                        "求められません"
                    )
                return self._finite_statistic(high / low, line)
            if name in (
                "quartile_ratio",
                "coefficient_of_quartile_variation",
            ):
                first = self._percentile_value(ordered, 25, line)
                third = self._percentile_value(ordered, 75, line)
                if name == "quartile_ratio":
                    if first == 0:
                        raise AslRuntimeError(
                            f"line {line}: 第 1 四分位数が 0 の"
                            "リストの quartile_ratio は"
                            "求められません"
                        )
                    return self._finite_statistic(
                        third / first, line
                    )
                if third + first == 0:
                    raise AslRuntimeError(
                        f"line {line}: 第 1 四分位数と第 3 "
                        "四分位数の合計が 0 のリストの"
                        "coefficient_of_quartile_variation は"
                        "求められません"
                    )
                return self._finite_statistic(
                    (third - first) / (third + first), line
                )
            if ordered[-1] + ordered[0] == 0:
                raise AslRuntimeError(
                    f"line {line}: 最大値と最小値の合計が 0 の"
                    "リストの coefficient_of_range_variation "
                    "は求められません"
                )
            return self._finite_statistic(
                (ordered[-1] - ordered[0])
                / (ordered[-1] + ordered[0]),
                line,
            )
        if name in (
            "trimmed_variance",
            "winsorized_variance",
            "trimmed_standard_deviation",
            "winsorized_standard_deviation",
            "trimmed_sample_variance",
            "trimmed_sample_standard_deviation",
            "winsorized_sample_variance",
            "winsorized_sample_standard_deviation",
        ):
            percent = values[1]
            if not _is_number(percent) or (
                isinstance(percent, float)
                and not math.isfinite(percent)
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の割合は"
                    "有限の数値で書いてください"
                )
            if percent < 0 or percent >= 50:
                raise AslRuntimeError(
                    f"line {line}: {name} の割合は "
                    "0 以上 50 未満で書いてください"
                )
            # 📈 両端から切り取る・寄せる個数は trimmed_values /
            # winsorized_values と同じく割合から切り捨てで
            # 決める。sample_ の付く方は標本として残りの
            # 個数 - 1 で割り、それ以外は母集団として残りの
            # 個数で割る。割合が 0 なら variance /
            # sample_variance と一致する。
            cut = math.floor(len(ordered) * percent / 100)
            if name.startswith("winsorized_"):
                if cut == 0:
                    part = list(target)
                else:
                    low = ordered[cut]
                    high = ordered[-cut - 1]
                    part = [
                        min(max(item, low), high)
                        for item in target
                    ]
            elif cut == 0:
                part = list(ordered)
            else:
                part = ordered[cut : len(ordered) - cut]
            sample = "_sample_" in name
            if sample and len(part) < 2:
                raise AslRuntimeError(
                    f"line {line}: {name} には両端を除いた後に "
                    "2 個以上の数値が必要です"
                )
            try:
                mean = self._sum_statistic(part) / len(part)
                divisor = len(part) - 1 if sample else len(part)
                variance = self._sum_statistic(
                    (item - mean) ** 2 for item in part
                ) / divisor
                if name.endswith("standard_deviation"):
                    variance = math.sqrt(variance)
                return self._finite_statistic(variance, line)
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in ("qn_scale_estimator", "sn_scale_estimator"):
            if len(target) < 2:
                raise AslRuntimeError(
                    f"line {line}: {name} には "
                    "2 個以上の数値が必要です"
                )
            if len(target) * (len(target) - 1) // 2 > 1000000:
                raise AslRuntimeError(
                    f"line {line}: {name} の要素数が"
                    "多すぎます"
                )
            # 📈 外れ値に強い尺度（ルーソーとクルーの Qn / Sn）。
            # Qn は組同士の差の小さい側の四分位あたりに定数を
            # 掛け、Sn は各値から他の値までの差の低い側の
            # 中央値の、さらに低い側の中央値に定数を掛ける。
            # どちらも一定の値だけなら 0。
            try:
                if name == "qn_scale_estimator":
                    differences = sorted(
                        abs(target[first] - target[second])
                        for first in range(len(target))
                        for second in range(
                            first + 1, len(target)
                        )
                    )
                    half = len(target) // 2 + 1
                    rank = half * (half - 1) // 2
                    return self._finite_statistic(
                        2.2219 * differences[rank - 1], line
                    )
                medians = []
                for item in target:
                    differences = sorted(
                        abs(item - other) for other in target
                    )
                    medians.append(
                        differences[(len(differences) - 1) // 2]
                    )
                medians.sort()
                return self._finite_statistic(
                    1.1926
                    * medians[(len(medians) - 1) // 2],
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "normalized_entropy",
            "renyi_entropy",
            "effective_number_of_species",
        ):
            # 📈 割合に直したときの散らばり。対象は 0 以上の
            # 数値で合計は正。0 の要素は割合が 0 として数え
            # ない（正規化の分母の要素数には含める）。
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "0 以上の数値だけのリストです"
                )
            order = None
            if name == "renyi_entropy":
                order = values[1]
                if not _is_number(order) or (
                    isinstance(order, float)
                    and not math.isfinite(order)
                ):
                    raise AslRuntimeError(
                        f"line {line}: renyi_entropy の次数は"
                        "有限の数値で書いてください"
                    )
                if order < 0 or order == 1:
                    raise AslRuntimeError(
                        f"line {line}: renyi_entropy の次数は "
                        "0 以上で 1 以外にしてください"
                    )
            try:
                total = self._sum_statistic(target)
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} の合計は"
                        "正の数値にしてください"
                    )
                shares = [
                    item / total for item in target if item > 0
                ]
                if name == "renyi_entropy":
                    if order == 0:
                        return self._finite_statistic(
                            math.log2(len(shares)), line
                        )
                    return self._finite_statistic(
                        math.log2(
                            self._sum_statistic(
                                share**order for share in shares
                            )
                        )
                        / (1 - order)
                        + 0.0,
                        line,
                    )
                entropy = -self._sum_statistic(
                    share * math.log(share) for share in shares
                )
                if name == "effective_number_of_species":
                    # 📈 均等に分かれたときに同じ散らばりになる
                    # 種類数。1 つに集まれば 1、均等なら
                    # 正の要素の個数と一致する。
                    return self._finite_statistic(
                        math.exp(entropy), line
                    )
                if len(target) == 1:
                    return 0.0
                # 📈 ビットで求めて要素数の対数で割る。
                # 均等に分かれれば 1 になる。
                bits = -self._sum_statistic(
                    share * math.log2(share)
                    for share in shares
                )
                return max(
                    0.0,
                    min(
                        1.0,
                        self._finite_statistic(
                            bits / math.log2(len(target))
                            + 0.0,
                            line,
                        ),
                    ),
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "normalized_median_absolute_deviation",
            "shamos_scale_estimator",
            "biweight_location",
            "biweight_midvariance",
        ):
            # 📈 外れ値に強い尺度と代表値。中央値と中央絶対偏差
            # （MAD）を土台にするため、極端な値に引きずられ
            # にくい。一定の値だけなら尺度は 0、代表値は
            # その値になる。
            center = self._percentile_value(ordered, 50, line)
            deviations = sorted(
                abs(item - center) for item in target
            )
            mad = self._percentile_value(deviations, 50, line)
            try:
                if name == "normalized_median_absolute_deviation":
                    # 📈 MAD に 1.4826 を掛け、正規分布の
                    # 標準偏差と同じ尺度にそろえる。
                    return self._finite_statistic(
                        1.4826 * mad, line
                    )
                if name == "shamos_scale_estimator":
                    if len(target) < 2:
                        raise AslRuntimeError(
                            f"line {line}: {name} には "
                            "2 個以上の数値が必要です"
                        )
                    if (
                        len(target) * (len(target) - 1) // 2
                        > 1000000
                    ):
                        raise AslRuntimeError(
                            f"line {line}: {name} の要素数が"
                            "多すぎます"
                        )
                    # 📈 組同士の差の中央値に定数を掛ける
                    # （シャモスの推定量）。差の中央値は
                    # percentile と同じ線形補間で求める。
                    differences = sorted(
                        abs(target[first] - target[second])
                        for first in range(len(target))
                        for second in range(
                            first + 1, len(target)
                        )
                    )
                    return self._finite_statistic(
                        1.048358
                        * self._percentile_value(
                            differences, 50, line
                        ),
                        line,
                    )
                if mad == 0:
                    # 📈 半分以上が中央値と同じなら、重みを
                    # 決められないため中央値・0 を返す。
                    if name == "biweight_location":
                        return self._finite_statistic(
                            float(center), line
                        )
                    return 0.0
                if name == "biweight_location":
                    # 📈 中央値から遠い値ほど重みを小さくする
                    # 1 段のバイウェイト位置推定量（調整定数
                    # 6）。中央値から 6 MAD 以上離れた値は
                    # 重み 0 になる。
                    weighted = []
                    weights = []
                    for item in target:
                        ratio = (item - center) / (6 * mad)
                        if abs(ratio) < 1:
                            weight = (1 - ratio**2) ** 2
                            weighted.append(
                                (item - center) * weight
                            )
                            weights.append(weight)
                    return self._finite_statistic(
                        center
                        + self._sum_statistic(weighted)
                        / self._sum_statistic(weights),
                        line,
                    )
                # 📈 バイウェイト中分散（調整定数 9）。
                # 中央値から 9 MAD 以上離れた値は数えない。
                numerator = []
                denominator = []
                for item in target:
                    ratio = (item - center) / (9 * mad)
                    if abs(ratio) < 1:
                        numerator.append(
                            (item - center) ** 2
                            * (1 - ratio**2) ** 4
                        )
                        denominator.append(
                            (1 - ratio**2)
                            * (1 - 5 * ratio**2)
                        )
                bottom = self._sum_statistic(denominator)
                if bottom == 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} は"
                        "求められません"
                    )
                return self._finite_statistic(
                    len(target)
                    * self._sum_statistic(numerator)
                    / bottom**2,
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in (
            "tsallis_entropy",
            "hill_number",
            "inverse_simpson_index",
            "berger_parker_index",
        ):
            # 📈 割合に直したときの散らばりの続き。対象は
            # 0 以上の数値で合計は正。0 の要素は割合が 0 と
            # して数えない。
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "0 以上の数値だけのリストです"
                )
            order = None
            if name in ("tsallis_entropy", "hill_number"):
                order = values[1]
                if not _is_number(order) or (
                    isinstance(order, float)
                    and not math.isfinite(order)
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の次数は"
                        "有限の数値で書いてください"
                    )
                if order < 0 or (
                    name == "tsallis_entropy" and order == 1
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の次数は "
                        + (
                            "0 以上で 1 以外にしてください"
                            if name == "tsallis_entropy"
                            else "0 以上で書いてください"
                        )
                    )
            try:
                total = self._sum_statistic(target)
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: {name} の合計は"
                        "正の数値にしてください"
                    )
                shares = [
                    item / total for item in target if item > 0
                ]
                if name == "berger_parker_index":
                    # 📈 一番大きい割合。1 つに集まれば 1、
                    # 均等なら正の要素の個数の逆数になる。
                    return self._finite_statistic(
                        max(shares), line
                    )
                if name == "inverse_simpson_index":
                    # 📈 割合の 2 乗の合計の逆数。均等に
                    # 分かれたときに同じ散らばりになる
                    # 種類数で、hill_number の次数 2 と
                    # 一致する。
                    return self._finite_statistic(
                        1
                        / self._sum_statistic(
                            share**2 for share in shares
                        ),
                        line,
                    )
                if name == "hill_number":
                    # 📈 次数に応じた有効な種類数。次数 0 は
                    # 正の要素の個数、1 は
                    # effective_number_of_species、2 は
                    # inverse_simpson_index と一致する。
                    if order == 0:
                        return float(len(shares))
                    if order == 1:
                        entropy = -self._sum_statistic(
                            share * math.log(share)
                            for share in shares
                        )
                        return self._finite_statistic(
                            math.exp(entropy), line
                        )
                    return self._finite_statistic(
                        self._sum_statistic(
                            share**order for share in shares
                        )
                        ** (1 / (1 - order)),
                        line,
                    )
                # 📈 ツァリスエントロピー（ビット）。次数が
                # 1 に近づくと shannon_entropy に近づく。
                # 1 つに集まれば 0 になる。
                return self._finite_statistic(
                    (
                        1
                        - self._sum_statistic(
                            share**order for share in shares
                        )
                    )
                    / ((order - 1) * math.log(2))
                    + 0.0,
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "cumulative_median":
            # 📈 先頭からその位置までの中央値を順に返す。
            # 最後の値は全体の median と一致する。
            return [
                self._percentile_value(
                    sorted(target[:end]), 50, line
                )
                for end in range(1, len(target) + 1)
            ]
        if name == "moving_average":
            window = self._require_integer(
                values[1], line, name, "窓の大きさ"
            )
            if window < 1 or window > len(target):
                raise AslRuntimeError(
                    f"line {line}: moving_average の窓の大きさは "
                    "1 以上で要素数以下にしてください"
                )
            # 📈 先頭から窓を 1 つずつずらした平均のリスト。
            # 結果の個数は要素数 - 窓の大きさ + 1。
            try:
                return [
                    self._finite_statistic(
                        self._sum_statistic(target[start : start + window])
                        / window,
                        line,
                    )
                    for start in range(len(target) - window + 1)
                ]
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "exponential_moving_average":
            alpha = values[1]
            if not _is_number(alpha) or (
                isinstance(alpha, float)
                and not math.isfinite(alpha)
            ):
                raise AslRuntimeError(
                    f"line {line}: exponential_moving_average の"
                    "重みは有限の数値で書いてください"
                )
            if alpha <= 0 or alpha > 1:
                raise AslRuntimeError(
                    f"line {line}: exponential_moving_average の"
                    "重みは 0 より大きく 1 以下で書いてください"
                )
            # 📈 最初の値はそのまま、次からは新しい値に重みを
            # 掛けて前の結果と混ぜる。重みが 1 なら元の並び。
            try:
                result = [float(target[0])]
                for item in target[1:]:
                    result.append(
                        self._finite_statistic(
                            alpha * item
                            + (1 - alpha) * result[-1],
                            line,
                        )
                    )
                return result
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in ("gini_coefficient", "shannon_entropy"):
            if any(item < 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "0 以上の数値だけのリストです"
                )
            try:
                total = self._sum_statistic(target)
                if name == "gini_coefficient":
                    # 📈 分布の偏り。全部同じなら 0、1 つに
                    # 集まるほど 1 に近づく。全部 0 なら偏りは
                    # 無いものとして 0。
                    if total == 0:
                        return 0.0
                    weighted = self._sum_statistic(
                        (position + 1) * item
                        for position, item in enumerate(ordered)
                    )
                    result = (
                        2 * weighted / (len(target) * total)
                        - (len(target) + 1) / len(target)
                    )
                    return max(
                        0.0,
                        min(
                            1.0,
                            self._finite_statistic(result, line),
                        ),
                    )
                # 📈 割合に直したときの散らばり（ビット）。
                # 0 の要素は数えず、1 つに集まれば 0。
                if total == 0:
                    raise AslRuntimeError(
                        f"line {line}: shannon_entropy の合計は"
                        "正の数値にしてください"
                    )
                return self._finite_statistic(
                    -self._sum_statistic(
                        (item / total)
                        * math.log2(item / total)
                        for item in target
                        if item > 0
                    )
                    + 0.0,
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "standard_error":
            if len(target) < 2:
                raise AslRuntimeError(
                    f"line {line}: standard_error には "
                    "2 個以上の数値が必要です"
                )
            # 📈 標本の標準偏差を要素数の平方根で割る。
            # 一定の値だけなら 0。
            try:
                mean = self._sum_statistic(target) / len(target)
                squared = self._sum_statistic(
                    (item - mean) ** 2 for item in target
                )
                return self._finite_statistic(
                    math.sqrt(
                        squared
                        / (len(target) - 1)
                        / len(target)
                    ),
                    line,
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "winsorized_mean":
            percent = values[1]
            if not _is_number(percent) or (
                isinstance(percent, float)
                and not math.isfinite(percent)
            ):
                raise AslRuntimeError(
                    f"line {line}: winsorized_mean の割合は"
                    "有限の数値で書いてください"
                )
            if percent < 0 or percent >= 50:
                raise AslRuntimeError(
                    f"line {line}: winsorized_mean の割合は "
                    "0 以上 50 未満で書いてください"
                )
            # 📈 両端を切り取る代わりに、残る端の値へ寄せる。
            # 寄せる個数は trimmed_mean と同じく切り捨て。
            cut = math.floor(len(ordered) * percent / 100)
            if cut == 0:
                kept = ordered
            else:
                kept = (
                    [ordered[cut]] * cut
                    + ordered[cut : len(ordered) - cut]
                    + [ordered[-cut - 1]] * cut
                )
            return self._finite_statistic(
                self._sum_statistic(kept) / len(kept), line
            )
        if name in (
            "weighted_mean",
            "weighted_variance",
            "weighted_standard_deviation",
            "weighted_median",
        ):
            weights = self._require_numeric_list(
                values[1], line, name
            )
            if len(weights) != len(target):
                raise AslRuntimeError(
                    f"line {line}: {name} の値と重みは"
                    "同じ長さにしてください"
                )
            if any(weight < 0 for weight in weights):
                raise AslRuntimeError(
                    f"line {line}: {name} の重みは"
                    "0 以上の数値で書いてください"
                )
            total_weight = self._sum_statistic(weights)
            if total_weight == 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の重みの合計は"
                    "正の数値にしてください"
                )
            if name == "weighted_median":
                # 📈 小さい順に重みを積み上げ、合計の半分へ
                # 初めて届いた値を返す（重み 0 の値は届く
                # きっかけにならない）。重みが全部同じなら、
                # 偶数個では小さい方の真ん中になる。
                accumulated = 0
                for item, weight in sorted(
                    zip(target, weights, strict=True)
                ):
                    accumulated += weight
                    if accumulated * 2 >= total_weight:
                        return item
                raise AssertionError("到達しない")
            try:
                # 📈 小数の合計は math.fsum で求める。組み込みの
                # sum は Python 3.12 から補償付き加算になり、
                # 3.11 と末尾の桁がずれるため、版によらず
                # 同じ結果になる形へそろえる。
                weighted_mean = (
                    math.fsum(
                        item * weight
                        for item, weight in zip(
                            target, weights, strict=True
                        )
                    )
                    / total_weight
                )
                if name == "weighted_mean":
                    return self._finite_statistic(
                        weighted_mean, line
                    )
                # 📈 重み付き平均からのずれの 2 乗を重みで
                # 平均した母集団の分散と、その平方根。
                # 重みが全部同じなら variance と一致する。
                weighted_variance = (
                    math.fsum(
                        weight * (item - weighted_mean) ** 2
                        for item, weight in zip(
                            target, weights, strict=True
                        )
                    )
                    / total_weight
                )
                if name == "weighted_variance":
                    return self._finite_statistic(
                        weighted_variance, line
                    )
                return self._finite_statistic(
                    math.sqrt(weighted_variance), line
                )
            except OverflowError:
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name == "histogram_counts":
            bins = values[1]
            if (
                not _is_number(bins)
                or int(bins) != bins
                or bins < 1
                or bins > 10000
            ):
                raise AslRuntimeError(
                    f"line {line}: histogram_counts の区間数は "
                    "1 から 10000 までの整数で書いてください"
                )
            # 📈 最小値から最大値までを同じ幅に分け、各区間の
            # 個数を返す。最大値は最後の区間に入れ、一定の
            # 値だけなら全部が最初の区間に入る。
            counts = [0] * int(bins)
            low = ordered[0]
            width = (ordered[-1] - low) / int(bins)
            for item in target:
                if width == 0:
                    counts[0] += 1
                else:
                    index = min(
                        int((item - low) / width), int(bins) - 1
                    )
                    counts[index] += 1
            return counts
        if name == "trimmed_mean":
            percent = values[1]
            if not _is_number(percent) or (
                isinstance(percent, float)
                and not math.isfinite(percent)
            ):
                raise AslRuntimeError(
                    f"line {line}: trimmed_mean の割合は"
                    "有限の数値で書いてください"
                )
            if percent < 0 or percent >= 50:
                raise AslRuntimeError(
                    f"line {line}: trimmed_mean の割合は "
                    "0 以上 50 未満で書いてください"
                )
            # 📈 両端から切り取る個数は割合から切り捨てで決める。
            # 50% 未満なので、真ん中が必ず残る。
            cut = math.floor(len(ordered) * percent / 100)
            kept = ordered[cut : len(ordered) - cut]
            return self._finite_statistic(
                self._sum_statistic(kept) / len(kept), line
            )
        if name in ("geometric_mean", "harmonic_mean"):
            if any(item <= 0 for item in target):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "正の数値だけのリストです"
                )
            if name == "geometric_mean":
                if all(item == target[0] for item in target):
                    # 📈 すべて同じ値なら幾何平均もその値。
                    # 対数を経由する丸め誤差を避ける。
                    return float(target[0])
                # 📈 積を直接作らず対数の平均から戻し、大きな値
                # でも途中であふれにくくする。
                return self._finite_statistic(
                    math.exp(
                        self._sum_statistic(math.log(item) for item in target)
                        / len(target)
                    ),
                    line,
                )
            return self._finite_statistic(
                len(target)
                / self._sum_statistic(1 / item for item in target),
                line,
            )
        if name == "root_mean_square":
            return self._finite_statistic(
                math.sqrt(
                    self._sum_statistic(item * item for item in target)
                    / len(target)
                ),
                line,
            )
        if name == "median_absolute_deviation":
            center = self._percentile_value(ordered, 50, line)
            deviations = sorted(
                abs(item - center) for item in target
            )
            return self._finite_statistic(
                self._percentile_value(deviations, 50, line),
                line,
            )
        if name in (
            "mean_absolute_deviation",
            "coefficient_of_variation",
        ):
            mean = self._sum_statistic(target) / len(target)
            if name == "mean_absolute_deviation":
                return self._finite_statistic(
                    self._sum_statistic(abs(item - mean) for item in target)
                    / len(target),
                    line,
                )
            if mean == 0:
                raise AslRuntimeError(
                    f"line {line}: 平均が 0 のリストの"
                    "coefficient_of_variation は"
                    "求められません"
                )
            deviation = math.sqrt(
                self._sum_statistic((item - mean) ** 2 for item in target)
                / len(target)
            )
            return self._finite_statistic(
                deviation / abs(mean), line
            )
        # 📈 ここから先は分散と標準偏差。variance /
        # standard_deviation は母集団として要素数で割り、
        # sample_ の付く方は標本として要素数 - 1 で割る
        # （要素が 1 個では標本のばらつきを決められない）。
        sample = name.startswith("sample_")
        if sample and len(target) < 2:
            raise AslRuntimeError(
                f"line {line}: {name} には "
                "2 個以上の数値が必要です"
            )
        try:
            mean = self._sum_statistic(target) / len(target)
            squared = self._sum_statistic((item - mean) ** 2 for item in target)
            divisor = len(target) - 1 if sample else len(target)
            variance = squared / divisor
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        if isinstance(variance, float) and not math.isfinite(variance):
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            )
        if name.endswith("variance"):
            return variance
        return math.sqrt(variance)
