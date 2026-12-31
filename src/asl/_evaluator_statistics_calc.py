# 📈 統計の計算部品
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math

from ._evaluator_common import AslRuntimeError, _is_number


class _StatisticsCalcMixin:
    """📈 統計の計算部品。Evaluator のミックスインとして使う。"""

    def _require_numeric_list(
        self, value: object, line: int, name: str
    ) -> list[int | float]:
        # 📈 統計の対象は数値だけ（真偽値は除く）の空でない
        # リスト。有限でない数値は並び順や平均を決められない。
        target = self._require_list(value, line, name)
        if not target:
            raise AslRuntimeError(
                f"line {line}: 空のリストの{name}は求められません"
            )
        for item in target:
            if not _is_number(item):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "数値だけのリストです"
                )
            if isinstance(item, float) and not math.isfinite(item):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "有限の数値だけのリストです"
                )
        return target

    @staticmethod
    def _sum_statistic(values) -> int | float:
        # 📈 統計の合計。整数だけなら整数のまま正確に足し、
        # 小数が混ざる場合は math.fsum で足す。組み込みの
        # sum は Python 3.12 から補償付き加算になり、3.11 と
        # 末尾の桁がずれるため、版によらず同じ結果にする。
        items = list(values)
        if all(isinstance(item, int) for item in items):
            return sum(items)
        if any(
            isinstance(item, float) and not math.isfinite(item)
            for item in items
        ):
            # 📈 無限大・NaN を含む合計は組み込みの sum と同じ
            # 結果（無限大や NaN）にする。math.fsum は
            # -inf + inf で ValueError になるため分ける。
            return sum(items)
        try:
            return math.fsum(items)
        except OverflowError:
            if any(
                isinstance(item, int) and item.bit_length() > 1024
                for item in items
            ):
                # 📈 float 化できない巨大な整数との混合は、
                # 呼び出し側で日本語エラーにできるよう伝播させる。
                raise
            # 📈 有限の小数同士でも合計が float の範囲を超える
            # 場合は、組み込みの sum と同じく無限大を返す
            # （統計側では _finite_statistic が日本語エラーにする）。
            largest = max(items, key=abs)
            return math.copysign(math.inf, largest)

    @staticmethod
    def _finite_statistic(
        value: int | float, line: int
    ) -> int | float:
        # 📈 巨大な整数と小数の混合や 2 乗で生じるあふれを、
        # 行番号付き日本語エラーへそろえる。
        if isinstance(value, float) and not math.isfinite(value):
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            )
        return value

    @staticmethod
    def _average_ranks(
        target: list[int | float],
    ) -> list[int | float]:
        # 📈 小さい順に 1 から数えた順位を元の順で返す。
        # 同じ値は占める順位の平均（2.5 のような小数も可で、
        # 整数になる順位は整数のまま）。
        ordered = sorted(target)
        result: list[int | float] = [0] * len(target)
        start = 0
        while start < len(ordered):
            end = start
            while (
                end + 1 < len(ordered)
                and ordered[end + 1] == ordered[start]
            ):
                end += 1
            rank = (start + 1 + end + 1) / 2
            if rank == int(rank):
                rank = int(rank)
            for position, item in enumerate(target):
                if item == ordered[start]:
                    result[position] = rank
            start = end + 1
        return result

    def _paired_statistics(
        self,
        name: str,
        target: list[int | float],
        other_value: object,
        line: int,
    ) -> int | float:
        # 📈 共分散と相関。2 つのリストは同じ長さで、位置ごとに
        # 対応付ける。covariance は母集団として要素数で割り、
        # sample_covariance は要素数 - 1 で割る。correlation は
        # -1 から 1 の範囲で、どちらかが一定の値だけなら
        # ばらつきが無く求められない。回帰と順位相関も位置ごと
        # に対応付け、プールした標準偏差と効果量だけは長さの
        # 違う 2 つの集まりを比べる。
        other = self._require_numeric_list(other_value, line, name)
        if name in (
            "mann_whitney_u",
            "cliffs_delta",
            "common_language_effect_size",
        ):
            return self._group_rank_statistics(
                name, target, other, line
            )
        if name in (
            "pooled_standard_deviation",
            "cohens_d",
            "hedges_g",
        ):
            if len(target) < 2 or len(other) < 2:
                raise AslRuntimeError(
                    f"line {line}: {name} のリストには"
                    "どちらも 2 個以上の数値が必要です"
                )
            return self._pooled_statistics(
                name, target, other, line
            )
        if name == "glass_delta":
            return self._glass_delta(target, other, line)
        if name in (
            "kolmogorov_smirnov_statistic",
            "wasserstein_distance",
        ):
            return self._distribution_distance(
                name, target, other, line
            )
        if len(target) != len(other):
            raise AslRuntimeError(
                f"line {line}: {name} の 2 つのリストは"
                "同じ長さにしてください"
            )
        if name in (
            "dot_product",
            "euclidean_distance",
            "manhattan_distance",
            "cosine_similarity",
            "chebyshev_distance",
        ):
            return self._vector_statistics(
                name, target, other, line
            )
        if name == "sample_covariance" and len(target) < 2:
            raise AslRuntimeError(
                f"line {line}: {name} には "
                "2 個以上の数値が必要です"
            )
        if name == "kendall_tau":
            return self._kendall_tau(target, other, line)
        if name == "gamma_correlation":
            return self._gamma_correlation(target, other, line)
        if name == "theil_sen_slope":
            return self._theil_sen_slope(target, other, line)
        if name in (
            "linear_slope",
            "linear_intercept",
            "r_squared",
            "spearman_correlation",
        ):
            return self._regression_statistics(
                name, target, other, line
            )
        try:
            mean = self._sum_statistic(target) / len(target)
            other_mean = self._sum_statistic(other) / len(other)
            paired = self._sum_statistic(
                (item - mean) * (pair - other_mean)
                for item, pair in zip(target, other, strict=True)
            )
            if name != "correlation":
                divisor = (
                    len(target) - 1
                    if name == "sample_covariance"
                    else len(target)
                )
                return self._finite_statistic(
                    paired / divisor, line
                )
            spread = math.sqrt(
                self._sum_statistic((item - mean) ** 2 for item in target)
                * self._sum_statistic(
                    (pair - other_mean) ** 2 for pair in other
                )
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        if spread == 0:
            raise AslRuntimeError(
                f"line {line}: 一定の値だけのリストを含む"
                "correlation は求められません"
            )
        result = self._finite_statistic(paired / spread, line)
        # 📈 丸め誤差で範囲をわずかに超えたら端へ寄せる。
        return max(-1.0, min(1.0, result))

    def _regression_statistics(
        self,
        name: str,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 最小二乗法の直線（傾きと切片）、当てはまりの
        # 割合、順位に直してから求める相関。1 つ目のリストを
        # 横軸、2 つ目を縦軸として位置ごとに対応付ける。
        if len(target) < 2:
            raise AslRuntimeError(
                f"line {line}: {name} には "
                "2 個以上の数値が必要です"
            )
        if name == "spearman_correlation":
            # 📈 値そのものではなく順位の相関。どちらかが
            # 一定の値だけなら順位にもばらつきが無く、
            # correlation と同じく求められない。
            if all(item == target[0] for item in target) or all(
                item == other[0] for item in other
            ):
                raise AslRuntimeError(
                    f"line {line}: 一定の値だけのリストを含む"
                    "spearman_correlation は求められません"
                )
            ranked = self._average_ranks(target)
            ranked_other = self._average_ranks(other)
            return self._paired_statistics(
                "correlation", ranked, ranked_other, line
            )
        try:
            mean = self._sum_statistic(target) / len(target)
            other_mean = self._sum_statistic(other) / len(other)
            spread = self._sum_statistic((item - mean) ** 2 for item in target)
            if spread == 0:
                raise AslRuntimeError(
                    f"line {line}: 一定の値だけのリストを"
                    f"横軸にした{name}は求められません"
                )
            paired = self._sum_statistic(
                (item - mean) * (pair - other_mean)
                for item, pair in zip(target, other, strict=True)
            )
            slope = paired / spread
            if name == "linear_slope":
                return self._finite_statistic(slope, line)
            if name == "linear_intercept":
                return self._finite_statistic(
                    other_mean - slope * mean, line
                )
            # 📈 縦軸が一定なら直線はその値にぴったり重なる
            # ため、当てはまりは 1 とする。それ以外は相関の
            # 2 乗で、0 から 1 の範囲に収まる。
            total = self._sum_statistic(
                (pair - other_mean) ** 2 for pair in other
            )
            if total == 0:
                return 1.0
            result = paired * paired / (spread * total)
            return max(
                0.0,
                min(1.0, self._finite_statistic(result, line)),
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

    def _pooled_statistics(
        self,
        name: str,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 2 つの集まりのばらつきを 1 つにまとめた標準偏差と、
        # 平均の差をそれで割った効果量（正なら 1 つ目の平均が
        # 大きい）。長さは違っていてもよい。
        try:
            mean = self._sum_statistic(target) / len(target)
            other_mean = self._sum_statistic(other) / len(other)
            squared = self._sum_statistic(
                (item - mean) ** 2 for item in target
            ) + self._sum_statistic((item - other_mean) ** 2 for item in other)
            pooled = math.sqrt(
                squared / (len(target) + len(other) - 2)
            )
            if name == "pooled_standard_deviation":
                return self._finite_statistic(pooled, line)
            if pooled == 0:
                # 📈 どちらも一定の値だけなら、平均が同じときは
                # 差が無いので 0、違うときは割る数が無く
                # 求められない。
                if mean == other_mean:
                    return 0.0
                raise AslRuntimeError(
                    f"line {line}: ばらつきの無いリスト同士の"
                    f"{name} は求められません"
                )
            effect = (mean - other_mean) / pooled
            if name == "hedges_g":
                # 📈 要素数が少ないときの偏りを補正した効果量。
                # cohens_d より少し小さく、要素数が増えるほど
                # 近づく。
                effect *= 1 - 3 / (
                    4 * (len(target) + len(other)) - 9
                )
            return self._finite_statistic(effect, line)
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

    def _kendall_tau(
        self,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 2 つの値の組ごとに大小の向きがそろうかを見る
        # 順位相関（tau-b）。-1 から 1 の範囲で、同点の組は
        # そろったとも逆とも数えず、分母で割り引く。どちらか
        # が全部同点なら求められない。組の数が膨らみすぎる
        # 場合は知らせる。
        if len(target) < 2:
            raise AslRuntimeError(
                f"line {line}: kendall_tau には "
                "2 個以上の数値が必要です"
            )
        if len(target) * (len(target) - 1) // 2 > 1000000:
            raise AslRuntimeError(
                f"line {line}: kendall_tau の要素数が"
                "多すぎます"
            )
        concordant = 0
        discordant = 0
        tied_target = 0
        tied_other = 0
        for first in range(len(target)):
            for second in range(first + 1, len(target)):
                target_order = (target[first] > target[second]) - (
                    target[first] < target[second]
                )
                other_order = (other[first] > other[second]) - (
                    other[first] < other[second]
                )
                if target_order == 0 and other_order == 0:
                    continue
                if target_order == 0:
                    tied_target += 1
                elif other_order == 0:
                    tied_other += 1
                elif target_order == other_order:
                    concordant += 1
                else:
                    discordant += 1
        pairs = concordant + discordant
        denominator = math.sqrt(
            (pairs + tied_target) * (pairs + tied_other)
        )
        if denominator == 0:
            raise AslRuntimeError(
                f"line {line}: 一定の値だけのリストを含む"
                "kendall_tau は求められません"
            )
        result = (concordant - discordant) / denominator
        return max(-1.0, min(1.0, result))

    def _distribution_distance(
        self,
        name: str,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 2 つの集まりの分布の離れ具合。長さは違っていて
        # よい。kolmogorov_smirnov_statistic は累積割合の
        # 差の最大（0 から 1）、wasserstein_distance は
        # 累積割合の差を値の幅で積み上げた距離で、同じ
        # 分布ならどちらも 0。
        points = sorted(set(target) | set(other))
        try:
            if name == "kolmogorov_smirnov_statistic":
                return max(
                    abs(
                        self._sum_statistic(
                            1
                            for item in target
                            if item <= point
                        )
                        / len(target)
                        - self._sum_statistic(
                            1
                            for item in other
                            if item <= point
                        )
                        / len(other)
                    )
                    for point in points
                )
            total = 0.0
            for position in range(len(points) - 1):
                point = points[position]
                difference = abs(
                    self._sum_statistic(
                        1 for item in target if item <= point
                    )
                    / len(target)
                    - self._sum_statistic(
                        1 for item in other if item <= point
                    )
                    / len(other)
                )
                total += difference * (
                    points[position + 1] - point
                )
            return self._finite_statistic(total, line)
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

    def _group_rank_statistics(
        self,
        name: str,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 2 つの集まりの全ての組み合わせで大小を比べる。
        # mann_whitney_u は 1 つ目の値が大きい組み合わせの
        # 数（同じ値の組み合わせは 0.5 と数える）。
        # cliffs_delta は大きい組み合わせと小さい組み合わせ
        # の差の割合で、-1 から 1 の範囲。長さは違っていて
        # もよい。組み合わせが膨らみすぎる場合は知らせる。
        if len(target) * len(other) > 1000000:
            raise AslRuntimeError(
                f"line {line}: {name} の要素数が多すぎます"
            )
        greater = 0
        less = 0
        equal = 0
        for item in target:
            for pair in other:
                if item > pair:
                    greater += 1
                elif item < pair:
                    less += 1
                else:
                    equal += 1
        if name == "mann_whitney_u":
            return greater + equal / 2
        if name == "common_language_effect_size":
            # 📈 1 つ目から無作為に選んだ値が 2 つ目より
            # 大きい割合（同じ値は半分と数える）。0 から 1。
            return (greater + equal / 2) / (
                len(target) * len(other)
            )
        return (greater - less) / (len(target) * len(other))

    def _vector_statistics(
        self,
        name: str,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 位置ごとに対応付けた 2 つのリストの内積・距離・
        # 向きの近さ。cosine_similarity は -1 から 1 の範囲で、
        # どちらかが全部 0 なら向きを決められない。
        try:
            if name == "dot_product":
                return self._finite_statistic(
                    self._sum_statistic(
                        item * pair
                        for item, pair in zip(
                            target, other, strict=True
                        )
                    ),
                    line,
                )
            if name == "manhattan_distance":
                return self._finite_statistic(
                    self._sum_statistic(
                        abs(item - pair)
                        for item, pair in zip(
                            target, other, strict=True
                        )
                    ),
                    line,
                )
            if name == "chebyshev_distance":
                # 📈 位置ごとの差の絶対値のうち一番大きいもの。
                return self._finite_statistic(
                    max(
                        abs(item - pair)
                        for item, pair in zip(
                            target, other, strict=True
                        )
                    ),
                    line,
                )
            if name == "euclidean_distance":
                return self._finite_statistic(
                    math.sqrt(
                        self._sum_statistic(
                            (item - pair) ** 2
                            for item, pair in zip(
                                target, other, strict=True
                            )
                        )
                    ),
                    line,
                )
            target_length = math.sqrt(
                self._sum_statistic(item * item for item in target)
            )
            other_length = math.sqrt(
                self._sum_statistic(item * item for item in other)
            )
            if target_length == 0 or other_length == 0:
                raise AslRuntimeError(
                    f"line {line}: 全部 0 のリストを含む"
                    "cosine_similarity は求められません"
                )
            result = (
                self._sum_statistic(
                    item * pair
                    for item, pair in zip(
                        target, other, strict=True
                    )
                )
                / target_length
                / other_length
            )
            # 📈 丸め誤差で範囲をわずかに超えたら端へ寄せる。
            return max(
                -1.0,
                min(1.0, self._finite_statistic(result, line)),
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

    def _gamma_correlation(
        self,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 2 つの値の組ごとに大小の向きがそろうかを見る
        # 順位相関（グッドマンとクラスカルのガンマ）。
        # kendall_tau と違い同点の組は数えず、そろった組と
        # 逆の組だけの割合で決める。-1 から 1 の範囲。
        if len(target) < 2:
            raise AslRuntimeError(
                f"line {line}: gamma_correlation には "
                "2 個以上の数値が必要です"
            )
        if len(target) * (len(target) - 1) // 2 > 1000000:
            raise AslRuntimeError(
                f"line {line}: gamma_correlation の要素数が"
                "多すぎます"
            )
        concordant = 0
        discordant = 0
        for first in range(len(target)):
            for second in range(first + 1, len(target)):
                target_order = (target[first] > target[second]) - (
                    target[first] < target[second]
                )
                other_order = (other[first] > other[second]) - (
                    other[first] < other[second]
                )
                if target_order == 0 or other_order == 0:
                    continue
                if target_order == other_order:
                    concordant += 1
                else:
                    discordant += 1
        if concordant + discordant == 0:
            raise AslRuntimeError(
                f"line {line}: 同点でない組の無いリスト同士の"
                "gamma_correlation は求められません"
            )
        result = (concordant - discordant) / (
            concordant + discordant
        )
        return max(-1.0, min(1.0, result))

    def _theil_sen_slope(
        self,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 2 点ずつの組から求めた傾きの中央値。最小二乗法
        # の linear_slope と違い、外れ値に引っ張られにくい。
        # 横軸が同じ組は傾きを決められないので数えない。
        if len(target) < 2:
            raise AslRuntimeError(
                f"line {line}: theil_sen_slope には "
                "2 個以上の数値が必要です"
            )
        if len(target) * (len(target) - 1) // 2 > 1000000:
            raise AslRuntimeError(
                f"line {line}: theil_sen_slope の要素数が"
                "多すぎます"
            )
        try:
            slopes = sorted(
                (other[second] - other[first])
                / (target[second] - target[first])
                for first in range(len(target))
                for second in range(first + 1, len(target))
                if target[second] != target[first]
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        if not slopes:
            raise AslRuntimeError(
                f"line {line}: 一定の値だけのリストを"
                "横軸にしたtheil_sen_slopeは求められません"
            )
        return self._finite_statistic(
            self._percentile_value(slopes, 50, line), line
        )

    def _minkowski_distance(
        self,
        target: list[int | float],
        other_value: object,
        exponent: object,
        line: int,
    ) -> int | float:
        # 📈 位置ごとの差の絶対値を指数乗して合計し、
        # 指数乗根を取った距離。指数 1 で
        # manhattan_distance、2 で euclidean_distance と
        # 一致し、大きくするほど chebyshev_distance に
        # 近づく。一番大きい差で割ってから計算し、途中で
        # あふれにくくする。
        other = self._require_numeric_list(
            other_value, line, "minkowski_distance"
        )
        if len(target) != len(other):
            raise AslRuntimeError(
                f"line {line}: minkowski_distance の 2 つの"
                "リストは同じ長さにしてください"
            )
        if not _is_number(exponent) or (
            isinstance(exponent, float)
            and not math.isfinite(exponent)
        ):
            raise AslRuntimeError(
                f"line {line}: minkowski_distance の指数は"
                "有限の数値で書いてください"
            )
        if exponent < 1:
            raise AslRuntimeError(
                f"line {line}: minkowski_distance の指数は "
                "1 以上で書いてください"
            )
        try:
            differences = [
                abs(item - pair)
                for item, pair in zip(target, other, strict=True)
            ]
            largest = max(differences)
            if largest == 0:
                return 0.0
            scaled = self._sum_statistic(
                (difference / largest) ** exponent
                for difference in differences
            )
            return self._finite_statistic(
                largest * scaled ** (1 / exponent), line
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

    def _glass_delta(
        self,
        target: list[int | float],
        other: list[int | float],
        line: int,
    ) -> int | float:
        # 📈 平均の差を 2 つ目（対照群）の標本標準偏差で
        # 割った効果量。正なら 1 つ目の平均が大きい。
        # 長さは違っていてもよいが、対照群はばらつきを
        # 決めるため 2 個以上が必要。
        if len(other) < 2:
            raise AslRuntimeError(
                f"line {line}: glass_delta の 2 つ目の"
                "リストには 2 個以上の数値が必要です"
            )
        try:
            mean = self._sum_statistic(target) / len(target)
            other_mean = self._sum_statistic(other) / len(other)
            deviation = math.sqrt(
                self._sum_statistic(
                    (item - other_mean) ** 2 for item in other
                )
                / (len(other) - 1)
            )
            if deviation == 0:
                # 📈 対照群が一定の値だけなら、平均が同じ
                # ときは差が無いので 0、違うときは割る数が
                # 無く求められない。
                if mean == other_mean:
                    return 0.0
                raise AslRuntimeError(
                    f"line {line}: ばらつきの無い対照群との"
                    "glass_delta は求められません"
                )
            return self._finite_statistic(
                (mean - other_mean) / deviation, line
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

    def _linear_predict(
        self,
        target: list[int | float],
        other_value: object,
        value: object,
        line: int,
    ) -> int | float:
        # 📈 回帰直線（linear_slope / linear_intercept と同じ
        # 直線）で、横軸の値に対する縦軸の予測値を返す。
        other = self._require_numeric_list(
            other_value, line, "linear_predict"
        )
        if len(target) != len(other):
            raise AslRuntimeError(
                f"line {line}: linear_predict の 2 つのリストは"
                "同じ長さにしてください"
            )
        if not _is_number(value) or (
            isinstance(value, float) and not math.isfinite(value)
        ):
            raise AslRuntimeError(
                f"line {line}: linear_predict の値は"
                "有限の数値で書いてください"
            )
        if len(target) < 2:
            raise AslRuntimeError(
                f"line {line}: linear_predict には "
                "2 個以上の数値が必要です"
            )
        try:
            mean = self._sum_statistic(target) / len(target)
            other_mean = self._sum_statistic(other) / len(other)
            spread = self._sum_statistic((item - mean) ** 2 for item in target)
            if spread == 0:
                raise AslRuntimeError(
                    f"line {line}: 一定の値だけのリストを"
                    "横軸にしたlinear_predictは求められません"
                )
            paired = self._sum_statistic(
                (item - mean) * (pair - other_mean)
                for item, pair in zip(target, other, strict=True)
            )
            slope = paired / spread
            return self._finite_statistic(
                other_mean + slope * (value - mean), line
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

    @staticmethod
    def _percentile_value(
        ordered: list[int | float],
        percent: int | float,
        line: int,
    ) -> int | float:
        # 📈 並び替えたリストの百分位数。位置は
        # （要素数 - 1）× 百分位 ÷ 100 で、要素と要素の間は
        # 線形補間する。ちょうど要素の上ならその要素そのもの
        # （整数なら整数のまま）を返す。0 は最小値、100 は
        # 最大値になる。
        position = (len(ordered) - 1) * percent / 100
        lower = math.floor(position)
        fraction = position - lower
        if fraction == 0 or ordered[lower] == ordered[lower + 1]:
            # 📈 隣り合う要素が同じ値なら、補間してもその値。
            return ordered[lower]
        try:
            result = ordered[lower] + fraction * (
                ordered[lower + 1] - ordered[lower]
            )
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        if isinstance(result, float) and not math.isfinite(result):
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            )
        return result
