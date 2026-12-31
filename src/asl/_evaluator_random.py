# 🎲 乱数の組み込み
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import hashlib
import math

from ._evaluator_common import _MASK64, AslRuntimeError, _is_number


class _RandomMixin:
    """🎲 乱数の組み込み。Evaluator のミックスインとして使う。"""

    def _random_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🎲 乱数の組み込み。整数・小数・リストからの選択は
        # すべて同じ生成器の並びを使うので、seed で種を固定
        # すれば呼び出しの順番どおりに再現できる。
        if name == "seed":
            value = values[0]
            if isinstance(value, str):
                # 🎲 文字列の種は UTF-8 の SHA-256 の先頭 8 バイト
                # を状態にする。同じ文字列からは常に同じ並びに
                # なり、Python のバージョンにもよらない。
                digest = hashlib.sha256(value.encode("utf-8")).digest()
                self._random_state = int.from_bytes(
                    digest[:8], "big"
                )
                return value
            if not _is_number(value):
                raise AslRuntimeError(
                    f"line {line}: seed の種は整数か文字列で"
                    "書いてください"
                )
            seed = self._require_integer(value, line, name, "種")
            self._random_state = seed & _MASK64
            # 🎲 渡した種をそのまま返す（文としても式としても使える）。
            return seed
        if name == "random":
            low = self._require_integer(values[0], line, name, "下限")
            high = self._require_integer(values[1], line, name, "上限")
            if low > high:
                raise AslRuntimeError(
                    f"line {line}: random の下限は上限以下で"
                    "書いてください"
                )
            if high - low >= 1 << 64:
                raise AslRuntimeError(
                    f"line {line}: random の範囲が大きすぎます"
                )
            return low + self._random_below(high - low + 1)
        if name == "random_decimal":
            return self._random_unit()
        if name == "random_decimal_between":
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
            # 🎲 下限と上限が同じでも生成器は 1 手進める
            # （random(5, 5) と同じ流儀）。
            unit = self._random_unit()
            if width == 0:
                return low
            result = low + width * unit
            # 🎲 丸めで上限そのものになったら、上限未満の
            # 一番近い小数へ戻す（上限は含めない約束を守る）。
            if result >= high:
                result = math.nextafter(high, low)
            if result < low:
                result = low
            return result
        if name in (
            "random_chance",
            "random_normal",
            "random_triangular",
            "random_exponential",
            "random_poisson",
            "random_binomial",
            "random_geometric",
            "roll_dice",
            "random_lottery",
            "random_walk",
            "random_lognormal",
            "random_beta",
            "random_gamma",
            "random_weibull",
            "random_cauchy",
            "random_laplace",
            "random_negative_binomial",
            "random_hypergeometric",
            "random_student_t",
            "random_chi_squared",
            "random_f_distribution",
            "random_pareto",
            "random_rayleigh",
            "random_gumbel",
            "random_logistic",
            "random_multinomial",
            "random_dirichlet",
            "random_beta_prime",
            "random_burr",
            "random_frechet",
            "random_gompertz",
            "random_power",
            "random_von_mises",
            "random_inverse_gaussian",
            "random_bernoulli",
            "random_rademacher",
            "random_half_normal",
            "random_half_cauchy",
            "random_maxwell",
            "random_nakagami",
            "random_rice",
            "random_levy",
            "random_log_series",
            "random_zipf",
            "random_kumaraswamy",
            "random_arcsine",
            "random_wigner_semicircle",
            "random_yule_simon",
            "random_borel",
            "random_beta_binomial",
            "random_zero_inflated_poisson",
            "random_truncated_normal",
            "random_erlang",
            "random_inverse_gamma",
            "random_lomax",
            "random_hypsecant",
            "random_half_logistic",
            "random_reciprocal",
            "random_skellam",
            "random_sibuya",
            "random_chi",
            "random_log_logistic",
            "random_birnbaum_saunders",
            "random_raised_cosine",
            "random_continuous_bernoulli",
            "random_irwin_hall",
            "random_bates",
            "random_poisson_binomial",
            "random_exponential_power",
            "random_moyal",
            "random_asymmetric_laplace",
            "random_hermite",
            "random_polya_aeppli",
            "random_neyman_type_a",
            "random_discrete_uniform",
            "random_truncated_exponential",
            "random_lindley",
            "random_pert",
            "random_trapezoidal",
            "random_benford",
            "random_discrete_weibull",
            "random_discrete_laplace",
            "random_folded_normal",
            "random_truncated_laplace",
            "random_circular_uniform",
            "random_beta_geometric",
            "random_exponential_logarithmic",
            "random_galton_watson",
            "random_compound_poisson",
            "random_rounded_normal",
            "random_delaporte",
            "random_zero_inflated_negative_binomial",
        ):
            return self._random_distribution_builtin(name, values, line)
        if name == "random_order":
            count = self._require_integer(
                values[0], line, name, "個数"
            )
            if count < 0 or count > 1000000:
                raise AslRuntimeError(
                    f"line {line}: random_order の個数は 0 から "
                    "1000000 までで書いてください"
                )
            # 🎲 0 から個数-1 までの位置を並び替えた順列。
            order = list(range(count))
            for index in range(len(order) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                order[index], order[chosen] = (
                    order[chosen],
                    order[index],
                )
            return order
        items = self._require_list(values[0], line, name)
        if name in (
            "weighted_choice",
            "weighted_choices",
            "weighted_sample",
            "weighted_order",
        ):
            weights = self._require_list(values[1], line, name)
            checked, total = self._checked_weights(
                items, weights, line, name
            )
            if name == "weighted_choices":
                count = self._require_integer(
                    values[2], line, name, "個数"
                )
                if count < 0 or count > 1000000:
                    raise AslRuntimeError(
                        f"line {line}: weighted_choices の個数は "
                        "0 から 1000000 までで書いてください"
                    )
                # 🎲 重み付きの復元抽出。同じ候補が何度でも出る。
                return [
                    self._weighted_pick(items, checked, total)
                    for _ in range(count)
                ]
            if name == "weighted_sample":
                count = self._require_integer(
                    values[2], line, name, "個数"
                )
                positive = sum(1 for weight in checked if weight > 0)
                if count < 0 or count > positive:
                    raise AslRuntimeError(
                        f"line {line}: weighted_sample の個数は "
                        f"0 から {positive} までで書いてください"
                    )
                # 🎲 重み付きの重複なし抽出。候補ごとに
                # log(乱数) / 重み の鍵を作り、大きい順に取る
                # （重み 0 の候補は対象外）。引いた順に返す。
                keyed = [
                    (
                        math.log(1.0 - self._random_unit()) / weight,
                        index,
                        item,
                    )
                    for index, (item, weight) in enumerate(
                        zip(items, checked, strict=True)
                    )
                    if weight > 0
                ]
                keyed.sort(key=lambda entry: (-entry[0], entry[1]))
                return [item for _, _, item in keyed[:count]]
            if name == "weighted_order":
                # 🎲 全候補の重み付き順列。重みのある候補は
                # log(乱数) / 重み の鍵の大きい順、重み 0 の
                # 候補は元の順のまま最後に置く。
                keyed_order = [
                    (
                        math.log(1.0 - self._random_unit()) / weight
                        if weight > 0
                        else -math.inf,
                        index,
                        item,
                    )
                    for index, (item, weight) in enumerate(
                        zip(items, checked, strict=True)
                    )
                ]
                keyed_order.sort(
                    key=lambda entry: (-entry[0], entry[1])
                )
                return [item for _, _, item in keyed_order]
            return self._weighted_pick(items, checked, total)
        if name == "random_pairs":
            # 🎲 並び替えてから 2 つずつの組にする。奇数個なら
            # 最後の組だけ 1 つになる。元のリストは変えない。
            shuffled_pairs = list(items)
            for index in range(len(shuffled_pairs) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                shuffled_pairs[index], shuffled_pairs[chosen] = (
                    shuffled_pairs[chosen],
                    shuffled_pairs[index],
                )
            return [
                shuffled_pairs[index : index + 2]
                for index in range(0, len(shuffled_pairs), 2)
            ]
        if name == "random_rotation":
            # 🎲 開始位置だけをランダムにずらす回転。並びの
            # 順序そのものは保ち、元のリストは変えない。
            if not items:
                return []
            offset = self._random_below(len(items))
            return items[offset:] + items[:offset]
        if name == "random_interleave":
            # 🎲 2 つのリストそれぞれの順序を保ちながら、
            # 残りの個数に比例した確率で次を取り出して混ぜる。
            others = self._require_list(values[1], line, name)
            merged: list[object] = []
            first_index = 0
            second_index = 0
            while first_index < len(items) and second_index < len(
                others
            ):
                remaining_first = len(items) - first_index
                remaining_second = len(others) - second_index
                if (
                    self._random_unit()
                    * (remaining_first + remaining_second)
                    < remaining_first
                ):
                    merged.append(items[first_index])
                    first_index += 1
                else:
                    merged.append(others[second_index])
                    second_index += 1
            merged.extend(items[first_index:])
            merged.extend(others[second_index:])
            return merged
        if name == "random_subset":
            # 🎲 各要素を独立に確率で残す部分集合。確率は
            # 省略時 0.5 で、元の順序とリストは変えない。
            probability = (
                self._probability(values[1], line, name)
                if len(values) == 2
                else 0.5
            )
            return [
                item
                for item in items
                if self._random_unit() < probability
            ]
        if name == "random_cut":
            # 🎲 切る位置を 0 から要素数までで選び、前半と
            # 後半の 2 つのリストにする（どちらかが空でもよい）。
            offset = self._random_below(len(items) + 1)
            return [items[:offset], items[offset:]]
        if name == "random_adjacent_swap":
            # 🎲 隣り合う 1 組だけを入れ替える。要素が
            # 2 個未満なら写しをそのまま返す。
            swapped = list(items)
            if len(swapped) >= 2:
                index = self._random_below(len(swapped) - 1)
                swapped[index], swapped[index + 1] = (
                    swapped[index + 1],
                    swapped[index],
                )
            return swapped
        if name == "random_reverse_segment":
            # 🎲 連続した部分を 1 か所選び、その中だけを
            # 逆順にする。要素が 2 個未満なら写しを返す。
            reversed_items = list(items)
            if len(reversed_items) >= 2:
                start = self._random_below(len(reversed_items))
                end = start + self._random_below(
                    len(reversed_items) - start
                )
                reversed_items[start : end + 1] = reversed(
                    reversed_items[start : end + 1]
                )
            return reversed_items
        if name == "random_swap":
            # 🎲 離れた位置同士でもよい 2 か所を入れ替える。
            # 要素が 2 個未満なら写しをそのまま返す。
            swapped = list(items)
            if len(swapped) >= 2:
                first = self._random_below(len(swapped))
                second = self._random_below(len(swapped) - 1)
                if second >= first:
                    second += 1
                swapped[first], swapped[second] = (
                    swapped[second],
                    swapped[first],
                )
            return swapped
        if name == "random_move":
            # 🎲 1 つの要素を抜き取り、別の位置へ差し込む。
            # 残りの要素同士の順序は保たれる。要素が 2 個
            # 未満なら写しをそのまま返す。
            moved = list(items)
            if len(moved) >= 2:
                source = self._random_below(len(moved))
                item = moved.pop(source)
                target = self._random_below(len(moved))
                if target >= source:
                    target += 1
                moved.insert(target, item)
            return moved
        if name == "random_insert":
            # 🎲 先頭から末尾までのどこかへ値を差し込む。
            # 空のリストならその値だけのリストになる。
            inserted = list(items)
            inserted.insert(
                self._random_below(len(inserted) + 1), values[1]
            )
            return inserted
        if name == "random_remove":
            # 🎲 1 つの要素を取り除いた写しを返す。空の
            # リストからは取り除けない。
            if not items:
                raise AslRuntimeError(
                    f"line {line}: random_remove の空のリストからは"
                    "取り除けません"
                )
            removed = list(items)
            removed.pop(self._random_below(len(removed)))
            return removed
        if name == "random_groups":
            groups = self._require_integer(
                values[1], line, name, "グループ数"
            )
            if groups < 1 or groups > 10000:
                raise AslRuntimeError(
                    f"line {line}: random_groups のグループ数は "
                    "1 から 10000 までで書いてください"
                )
            # 🎲 要素ごとに行き先を独立に選ぶので、グループの
            # 個数はそろわない（空のグループもあり得る）。
            # グループの中では元の順序を保つ。
            result: list[list[object]] = [
                [] for _ in range(groups)
            ]
            for item in items:
                result[self._random_below(groups)].append(item)
            return result
        if name == "random_window":
            size = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if size < 0 or size > len(items):
                raise AslRuntimeError(
                    f"line {line}: random_window の大きさは 0 から "
                    f"{len(items)} までで書いてください"
                )
            # 🎲 連続した部分を 1 か所選び、その写しを返す。
            # 大きさ 0 でも開始位置の抽選で生成器は進める。
            start = self._random_below(len(items) - size + 1)
            return items[start : start + size]
        if name == "random_chunks":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 1 or count > 10000:
                raise AslRuntimeError(
                    f"line {line}: random_chunks の個数は "
                    "1 から 10000 までで書いてください"
                )
            # 🎲 切る位置を重複ありで選び、並び替えてから
            # 順序を保ったまま切り分ける。同じ位置が重なれば
            # 空のかたまりもできる。元のリストは変えない。
            cuts = sorted(
                self._random_below(len(items) + 1)
                for _ in range(count - 1)
            )
            chunks: list[list[object]] = []
            start = 0
            for cut in cuts:
                chunks.append(items[start:cut])
                start = cut
            chunks.append(items[start:])
            return chunks
        if name == "random_replace":
            # 🎲 1 つの要素を渡した値へ置き換えた写しを返す。
            # 空のリストでは置き換えられない。
            if not items:
                raise AslRuntimeError(
                    f"line {line}: random_replace の空のリストでは"
                    "置き換えられません"
                )
            replaced = list(items)
            replaced[self._random_below(len(replaced))] = values[1]
            return replaced
        if name == "random_duplicate":
            # 🎲 1 つの要素の写しを、そのすぐ後ろへ差し込む。
            # 空のリストからは複製できない。
            if not items:
                raise AslRuntimeError(
                    f"line {line}: random_duplicate の空のリスト"
                    "からは複製できません"
                )
            duplicated = list(items)
            index = self._random_below(len(duplicated))
            duplicated.insert(index + 1, duplicated[index])
            return duplicated
        if name == "random_shuffle_segment":
            # 🎲 連続した部分を 1 か所選び、その中だけを
            # 並び替える。要素が 2 個未満なら写しを返す。
            shuffled_segment = list(items)
            if len(shuffled_segment) >= 2:
                start = self._random_below(len(shuffled_segment))
                end = start + self._random_below(
                    len(shuffled_segment) - start
                )
                segment = shuffled_segment[start : end + 1]
                for index in range(len(segment) - 1, 0, -1):
                    chosen = self._random_below(index + 1)
                    segment[index], segment[chosen] = (
                        segment[chosen],
                        segment[index],
                    )
                shuffled_segment[start : end + 1] = segment
            return shuffled_segment
        if name == "random_prefix":
            # 🎲 先頭からランダムな長さ（0 から要素数まで）の
            # 部分を返す。空のリストでも生成器は進める。
            length = self._random_below(len(items) + 1)
            return items[:length]
        if name == "random_suffix":
            # 🎲 末尾からランダムな長さ（0 から要素数まで）の
            # 部分を返す。空のリストでも生成器は進める。
            length = self._random_below(len(items) + 1)
            return items[len(items) - length :]
        if name == "random_extract":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > len(items):
                raise AslRuntimeError(
                    f"line {line}: random_extract の個数は 0 から "
                    f"{len(items)} までで書いてください"
                )
            # 🎲 重複なしで取り出した分と、残りを組で返す。
            # 取り出した分は引いた順、残りは元の順序のまま。
            # 元のリストは変えない。
            positions = list(range(len(items)))
            for index in range(count):
                chosen = index + self._random_below(
                    len(items) - index
                )
                positions[index], positions[chosen] = (
                    positions[chosen],
                    positions[index],
                )
            taken_positions = positions[:count]
            taken_set = set(taken_positions)
            return [
                [items[position] for position in taken_positions],
                [
                    item
                    for index, item in enumerate(items)
                    if index not in taken_set
                ],
            ]
        if name == "random_remove_many":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > len(items):
                raise AslRuntimeError(
                    f"line {line}: random_remove_many の個数は "
                    f"0 から {len(items)} までで書いてください"
                )
            # 🎲 指定した個数を重複なしで取り除き、残りを
            # 元の順序のまま返す。元のリストは変えない。
            positions = list(range(len(items)))
            for index in range(count):
                chosen = index + self._random_below(
                    len(items) - index
                )
                positions[index], positions[chosen] = (
                    positions[chosen],
                    positions[index],
                )
            removed_set = set(positions[:count])
            return [
                item
                for index, item in enumerate(items)
                if index not in removed_set
            ]
        if name == "random_rotate_segment":
            # 🎲 連続した部分を 1 か所選び、その中だけを
            # ランダムな位置から始まるよう回転させる。
            # 要素が 2 個未満なら写しを返す。
            rotated = list(items)
            if len(rotated) >= 2:
                start = self._random_below(len(rotated))
                end = start + self._random_below(
                    len(rotated) - start
                )
                segment = rotated[start : end + 1]
                if len(segment) >= 2:
                    offset = self._random_below(len(segment))
                    segment = segment[offset:] + segment[:offset]
                    rotated[start : end + 1] = segment
            return rotated
        if name == "random_segment":
            # 🎲 連続した部分を 1 か所選び、その写しを返す。
            # 長さは 0 から残りの要素数までで、空のリストでも
            # 開始位置と長さの抽選で生成器は進める。
            start = self._random_below(len(items) + 1)
            length = self._random_below(len(items) - start + 1)
            return items[start : start + length]
        if name == "random_drop_segment":
            # 🎲 連続した部分を 1 か所選び、取り除いた残りを
            # 元の順序のまま返す。長さは 0 から残りの要素数
            # までで、元のリストは変えない。
            start = self._random_below(len(items) + 1)
            length = self._random_below(len(items) - start + 1)
            return items[:start] + items[start + length :]
        if name == "random_stride":
            # 🎲 間隔（1 から要素数まで）と開始位置を選び、
            # 間隔ごとに要素を取り出す。空のリストでも間隔と
            # 開始位置の抽選で生成器は進める。
            step = self._random_below(max(1, len(items))) + 1
            offset = self._random_below(step)
            return items[offset::step]
        if name == "random_reverse_prefix":
            # 🎲 先頭からランダムな長さ（0 から要素数まで）の
            # 部分だけを逆順にする。元のリストは変えない。
            length = self._random_below(len(items) + 1)
            return list(reversed(items[:length])) + items[length:]
        if name == "random_reverse_suffix":
            # 🎲 末尾からランダムな長さ（0 から要素数まで）の
            # 部分だけを逆順にする。元のリストは変えない。
            length = self._random_below(len(items) + 1)
            start = len(items) - length
            return items[:start] + list(reversed(items[start:]))
        if name in (
            "random_shuffle_prefix",
            "random_shuffle_suffix",
            "random_rotate_prefix",
            "random_rotate_suffix",
        ):
            # 🎲 先頭・末尾からランダムな長さ（0 から要素数
            # まで）の部分だけを並び替え・回転させる。
            # 元のリストは変えない。
            length = self._random_below(len(items) + 1)
            if name.endswith("_prefix"):
                part = list(items[:length])
                rest = items[length:]
                if name == "random_shuffle_prefix":
                    for index in range(len(part) - 1, 0, -1):
                        chosen = self._random_below(index + 1)
                        part[index], part[chosen] = (
                            part[chosen],
                            part[index],
                        )
                elif len(part) >= 2:
                    offset = self._random_below(len(part))
                    part = part[offset:] + part[:offset]
                return part + rest
            start = len(items) - length
            part = list(items[start:])
            if name == "random_shuffle_suffix":
                for index in range(len(part) - 1, 0, -1):
                    chosen = self._random_below(index + 1)
                    part[index], part[chosen] = (
                        part[chosen],
                        part[index],
                    )
            elif len(part) >= 2:
                offset = self._random_below(len(part))
                part = part[offset:] + part[:offset]
            return items[:start] + part
        if name == "random_interleave_halves":
            # 🎲 前半と後半に分け、それぞれの順序を保ちながら
            # 交互に混ぜる。どちらから始めるかはランダムで、
            # 空のリストでも生成器は進める。奇数個では前半が
            # 1 個多くなる。元のリストは変えない。
            first_start = self._random_unit() < 0.5
            middle = (len(items) + 1) // 2
            first = items[:middle]
            second = items[middle:]
            if not first_start:
                first, second = second, first
            result: list[object] = []
            for index in range(max(len(first), len(second))):
                if index < len(first):
                    result.append(first[index])
                if index < len(second):
                    result.append(second[index])
            return result
        if name in ("random_shuffle_even", "random_shuffle_odd"):
            # 🎲 偶数位置・奇数位置（0 始まり）の要素だけを
            # その位置同士で並び替える。他の位置の要素と
            # 元のリストは変えない。
            offset = 0 if name == "random_shuffle_even" else 1
            positions = list(range(offset, len(items), 2))
            part = [items[position] for position in positions]
            for index in range(len(part) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                part[index], part[chosen] = (
                    part[chosen],
                    part[index],
                )
            shuffled = list(items)
            for position, item in zip(positions, part, strict=True):
                shuffled[position] = item
            return shuffled
        if name == "random_shuffle_pairs":
            # 🎲 隣り合う組ごとに、半々の確率で入れ替える。
            # 奇数個では最後の要素はそのまま。元のリストは
            # 変えない。
            paired = list(items)
            for index in range(0, len(paired) - 1, 2):
                if self._random_unit() < 0.5:
                    paired[index], paired[index + 1] = (
                        paired[index + 1],
                        paired[index],
                    )
            return paired
        if name == "random_permute_blocks":
            size = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if size < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の大きさは 1 以上で"
                    "書いてください"
                )
            # 🎲 大きさごとの塊に分け、塊の中の順序を保った
            # まま塊同士を並び替える。最後の塊だけ短くても
            # よい。元のリストは変えない。
            blocks = [
                items[index : index + size]
                for index in range(0, len(items), size)
            ]
            for index in range(len(blocks) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                blocks[index], blocks[chosen] = (
                    blocks[chosen],
                    blocks[index],
                )
            return [
                item for block in blocks for item in block
            ]
        if name == "random_tournament":
            # 🎲 並び替えてから 2 つずつの組にし、各組から
            # 半々の確率で勝ち残りを 1 つ選ぶ。奇数個では
            # 最後の 1 つがそのまま勝ち残る。要素が 2 個
            # 未満なら写しをそのまま返す。元のリストは
            # 変えない。
            entrants = list(items)
            if len(entrants) < 2:
                return entrants
            for index in range(len(entrants) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                entrants[index], entrants[chosen] = (
                    entrants[chosen],
                    entrants[index],
                )
            winners: list[object] = []
            for index in range(0, len(entrants) - 1, 2):
                if self._random_unit() < 0.5:
                    winners.append(entrants[index])
                else:
                    winners.append(entrants[index + 1])
            if len(entrants) % 2 == 1:
                winners.append(entrants[-1])
            return winners
        if name == "random_partition":
            groups = self._require_integer(
                values[1], line, name, "グループ数"
            )
            if groups < 1 or groups > 10000:
                raise AslRuntimeError(
                    f"line {line}: random_partition のグループ数は "
                    "1 から 10000 までで書いてください"
                )
            # 🎲 並び替えてから順番に配るので、各グループの
            # 個数の差は最大でも 1。元のリストは変えない。
            shuffled = list(items)
            for index in range(len(shuffled) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                shuffled[index], shuffled[chosen] = (
                    shuffled[chosen],
                    shuffled[index],
                )
            result: list[list[object]] = [
                [] for _ in range(groups)
            ]
            for index, item in enumerate(shuffled):
                result[index % groups].append(item)
            return result
        if name == "random_derangement":
            if len(items) == 1:
                raise AslRuntimeError(
                    f"line {line}: random_derangement は要素が "
                    "1 個のリストでは元の位置を避けられません"
                )
            # 🎲 位置の並び替えで、元の位置に残ったもの同士を
            # 入れ替えて直す。残りが 1 個だけのときは、残って
            # いない位置と入れ替える（その位置も元の位置には
            # ならない）。同じ値が複数あっても位置で判定する。
            positions = list(range(len(items)))
            for index in range(len(positions) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                positions[index], positions[chosen] = (
                    positions[chosen],
                    positions[index],
                )
            fixed = [
                index
                for index, position in enumerate(positions)
                if index == position
            ]
            if len(fixed) == 1:
                target = fixed[0]
                other = 0 if target != 0 else 1
                positions[target], positions[other] = (
                    positions[other],
                    positions[target],
                )
            elif len(fixed) > 1:
                rotated = fixed[1:] + fixed[:1]
                for index, position in zip(
                    fixed, rotated, strict=True
                ):
                    positions[index] = position
            return [items[position] for position in positions]
        if name in (
            "random_shuffle_blocks",
            "random_reverse_blocks",
            "random_rotate_blocks",
        ):
            size = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if size < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の大きさは 1 以上で"
                    "書いてください"
                )
            # 🎲 大きさごとの塊の中でだけ並び替え・逆転・
            # 回転させる。塊同士の順序と元のリストは変えない。
            # 最後の塊だけ短くてもよい。
            blocks = [
                list(items[index : index + size])
                for index in range(0, len(items), size)
            ]
            for block in blocks:
                if name == "random_shuffle_blocks":
                    for index in range(len(block) - 1, 0, -1):
                        chosen = self._random_below(index + 1)
                        block[index], block[chosen] = (
                            block[chosen],
                            block[index],
                        )
                elif name == "random_reverse_blocks":
                    if self._random_unit() < 0.5:
                        block.reverse()
                else:
                    offset = self._random_below(len(block))
                    block[:] = block[offset:] + block[:offset]
            return [
                item for block in blocks for item in block
            ]
        if name == "random_shuffle_triples":
            # 🎲 3 つずつの組の中でだけ並び替える。最後の組
            # だけ短くてもよい。元のリストは変えない。
            triples = [
                list(items[index : index + 3])
                for index in range(0, len(items), 3)
            ]
            for triple in triples:
                for index in range(len(triple) - 1, 0, -1):
                    chosen = self._random_below(index + 1)
                    triple[index], triple[chosen] = (
                        triple[chosen],
                        triple[index],
                    )
            return [
                item for triple in triples for item in triple
            ]
        if name == "random_knockout":
            if not items:
                raise AslRuntimeError(
                    f"line {line}: random_knockout の空のリスト"
                    "からは選べません"
                )
            # 🎲 並び替えてから 2 つずつの組にし、各組から
            # 半々の確率で勝ち残りを選ぶ。奇数個では最後の
            # 1 つがそのまま勝ち残る。1 つになるまで繰り返し、
            # 優勝した要素を返す。元のリストは変えない。
            entrants = list(items)
            for index in range(len(entrants) - 1, 0, -1):
                chosen = self._random_below(index + 1)
                entrants[index], entrants[chosen] = (
                    entrants[chosen],
                    entrants[index],
                )
            while len(entrants) > 1:
                winners: list[object] = []
                for index in range(0, len(entrants) - 1, 2):
                    if self._random_unit() < 0.5:
                        winners.append(entrants[index])
                    else:
                        winners.append(entrants[index + 1])
                if len(entrants) % 2 == 1:
                    winners.append(entrants[-1])
                entrants = winners
            return entrants[0]
        if name == "random_choices":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > 1000000:
                raise AslRuntimeError(
                    f"line {line}: random_choices の個数は 0 から "
                    "1000000 までで書いてください"
                )
            if count and not items:
                raise AslRuntimeError(
                    f"line {line}: random_choices の空のリストからは"
                    "選べません"
                )
            # 🎲 復元抽出なので同じ要素が何度でも出る。
            return [
                items[self._random_below(len(items))]
                for _ in range(count)
            ]
        if name == "random_choice":
            if not items:
                raise AslRuntimeError(
                    f"line {line}: random_choice の空のリストからは"
                    "選べません"
                )
            return items[self._random_below(len(items))]
        if name == "random_sample":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > len(items):
                raise AslRuntimeError(
                    f"line {line}: random_sample の個数は 0 から "
                    f"{len(items)} までで書いてください"
                )
            # 🎲 位置の並びの先頭 count 個を、残りから選んで
            # 入れ替える（重複なしの抽出）。元のリストは変えず、
            # 要素そのものは参照で渡す。
            positions = list(range(len(items)))
            for index in range(count):
                chosen = index + self._random_below(
                    len(items) - index
                )
                positions[index], positions[chosen] = (
                    positions[chosen],
                    positions[index],
                )
            return [items[position] for position in positions[:count]]
        # 🎲 random_shuffle は写しを後ろから入れ替える
        # （Fisher-Yates）。元のリストは変えない。
        shuffled = list(items)
        for index in range(len(shuffled) - 1, 0, -1):
            chosen = self._random_below(index + 1)
            shuffled[index], shuffled[chosen] = (
                shuffled[chosen],
                shuffled[index],
            )
        return shuffled

    def _checked_weights(
        self,
        items: list[object],
        weights: list[object],
        line: int,
        name: str,
    ) -> tuple[list[float], float]:
        # 🎲 重み付き抽選の重み。候補と同じ個数の 0 以上の
        # 有限の数値で、合計は正でなければならない。
        if not items:
            raise AslRuntimeError(
                f"line {line}: {name} の空のリストからは"
                "選べません"
            )
        if len(weights) != len(items):
            raise AslRuntimeError(
                f"line {line}: {name} の重みは候補と"
                "同じ個数で書いてください"
            )
        checked: list[float] = []
        for weight in weights:
            value = self._finite_bound(weight, line, name, "重み")
            if value < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の重みは"
                    "0 以上で書いてください"
                )
            checked.append(value)
        total = math.fsum(checked)
        if total <= 0 or not math.isfinite(total):
            raise AslRuntimeError(
                f"line {line}: {name} の重みの合計は"
                "正の有限の数値で書いてください"
            )
        return checked, total

    def _weighted_pick(
        self,
        items: list[object],
        checked: list[float],
        total: float,
    ) -> object:
        # 🎲 重み 0 の候補は選ばれない。合計へ割合を掛けた
        # 位置が落ちた区間の候補を返す。
        point = self._random_unit() * total
        running = 0.0
        for item, weight in zip(items, checked, strict=True):
            running += weight
            if point < running:
                return item
        # 🎲 丸めで末尾を超えたら、重みのある最後の候補。
        for item, weight in zip(
            reversed(items), reversed(checked), strict=True
        ):
            if weight > 0:
                return item
        raise AssertionError("unreachable")

    def _probability(
        self, value: object, line: int, name: str, label: str = "確率"
    ) -> float:
        # 🎲 確率は 0 から 1 までの有限の数値だけを受ける。
        result = self._finite_bound(value, line, name, label)
        if result < 0 or result > 1:
            raise AslRuntimeError(
                f"line {line}: {name} の{label}は 0 から 1 までで"
                "書いてください"
            )
        return result
