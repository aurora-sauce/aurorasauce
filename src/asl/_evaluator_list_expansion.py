# 🧺 リスト拡充（後半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math

from ._evaluator_common import _LIST_RESULT_LIMIT, AslRuntimeError, _is_number


class _ListExpansionMixin:
    """🧺 リスト拡充（後半）。Evaluator のミックスインとして使う。"""

    def _list_expansion8_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 検索・変換・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。値の比べ方は == と同じ
        # （入れ子は中身で比べ、1 と 1.0 は同じ、1 と true は別）。
        target = self._require_list(values[0], line, name)
        if name in (
            "remove_last_value",
            "replace_first_value",
            "replace_last_value",
        ):
            # 🧺 remove_value は最初の 1 個、replace_value は
            # 全部が対象なので、こちらは最後の 1 個と
            # 最初・最後の 1 個だけを対象にする。値が無ければ
            # remove_value / replace_value と同じく知らせる。
            positions = [
                position
                for position, item in enumerate(target)
                if self._equal(item, values[1], set())
            ]
            if not positions:
                raise AslRuntimeError(
                    f"line {line}: {name} の値は"
                    "リストにありません"
                )
            result = list(target)
            if name == "remove_last_value":
                del result[positions[-1]]
            elif name == "replace_first_value":
                result[positions[0]] = values[2]
            else:
                result[positions[-1]] = values[2]
            return result
        if name in ("trim_start_value", "trim_end_value"):
            # 🧺 先頭・末尾に続く同じ値だけを取り除く。途中の
            # 同じ値は残り、値が無ければ写しをそのまま返す。
            start = 0
            end = len(target)
            if name == "trim_start_value":
                while start < end and self._equal(
                    target[start], values[1], set()
                ):
                    start += 1
            else:
                while end > start and self._equal(
                    target[end - 1], values[1], set()
                ):
                    end -= 1
            return list(target[start:end])
        if name in (
            "group_consecutive",
            "run_lengths",
            "run_values",
        ):
            # 🧺 隣り合う同じ値を 1 つの連続としてまとめる
            # （runs_of と同じ分け方）。空のリストは空の
            # リストになる。
            groups: list[list[object]] = []
            for item in target:
                if groups and self._equal(
                    groups[-1][0], item, set()
                ):
                    groups[-1].append(item)
                else:
                    groups.append([item])
            if name == "group_consecutive":
                return groups
            if name == "run_lengths":
                return [len(group) for group in groups]
            return [group[0] for group in groups]
        if name == "split_into":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 1 or count > 10000:
                raise AslRuntimeError(
                    f"line {line}: split_into の個数は "
                    "1 から 10000 までで書いてください"
                )
            # 🧺 順序を保ったまま、大きさの差が 1 以下になる
            # よう均等に分ける。余りは先頭のかたまりへ 1 個
            # ずつ配り、個数が要素数より多ければ空のかたまり
            # もできる。
            base, extra = divmod(len(target), count)
            result = []
            start = 0
            for index in range(count):
                size = base + (1 if index < extra else 0)
                result.append(list(target[start : start + size]))
                start += size
            return result
        if name == "windows_with_step":
            size = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if size < 1:
                raise AslRuntimeError(
                    f"line {line}: windows_with_step の大きさは "
                    "1 以上で書いてください"
                )
            step = self._require_integer(
                values[2], line, name, "間隔"
            )
            if step < 1:
                raise AslRuntimeError(
                    f"line {line}: windows_with_step の間隔は "
                    "1 以上で書いてください"
                )
            # 🧺 windows と同じく、要素数が足りる窓だけを返す。
            # 間隔が大きさより広ければ、飛ばした要素はどの窓
            # にも入らない。
            return [
                list(target[start : start + size])
                for start in range(
                    0, len(target) - size + 1, step
                )
            ]
        # 🧺 共通する種類の数え上げと包含・共通なしの判定。
        # 重複は種類として 1 つに数え、空のリストは相手に
        # 何があっても包含され、共通なしになる。
        other = self._require_list(values[1], line, name)

        def kinds(items: list) -> list[object]:
            found: list[object] = []
            for item in items:
                if not any(
                    self._equal(kind, item, set())
                    for kind in found
                ):
                    found.append(item)
            return found

        target_kinds = kinds(target)
        other_kinds = kinds(other)
        common = [
            kind
            for kind in target_kinds
            if any(
                self._equal(kind, other_kind, set())
                for other_kind in other_kinds
            )
        ]
        if name == "count_common":
            return len(common)
        if name == "is_subset":
            return len(common) == len(target_kinds)
        return not common

    def _list_expansion9_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 抽出・変換・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。値の比べ方は == と同じ
        # （入れ子は中身で比べ、1 と 1.0 は同じ、1 と true は別）。
        target = self._require_list(values[0], line, name)
        if name in (
            "take_at_indices",
            "drop_at_indices",
            "replace_at_indices",
        ):
            # 🧺 位置は 0 始まりの整数の並び。抽出は書いた順の
            # まま重なった位置もその回数だけ取り出し、
            # 取り除きと置き換えは重なった位置を 1 回分として
            # 扱う。範囲外の位置は知らせる。
            raw_positions = self._require_list(
                values[1], line, name
            )
            positions = []
            for raw in raw_positions:
                position = self._require_integer(
                    raw, line, name, "位置"
                )
                if position < 0 or position >= len(target):
                    raise AslRuntimeError(
                        f"line {line}: {name} の位置 {position} は"
                        f"範囲外です（要素は {len(target)} 個です）"
                    )
                positions.append(position)
            if name == "take_at_indices":
                return [target[position] for position in positions]
            chosen = set(positions)
            if name == "drop_at_indices":
                return [
                    item
                    for position, item in enumerate(target)
                    if position not in chosen
                ]
            return [
                values[2] if position in chosen else item
                for position, item in enumerate(target)
            ]
        if name == "move_element":
            # 🧺 移動先は、移した後の位置（0 始まり）で書く。
            # 同じ位置への移動は写しをそのまま返す。
            source = self._list_position(
                values[1], len(target), line, name
            )
            destination = self._list_position(
                values[2], len(target), line, name
            )
            result = list(target)
            result.insert(destination, result.pop(source))
            return result
        if name in ("remove_values", "keep_values"):
            # 🧺 値の並びに含まれる要素を全部取り除くか、
            # 含まれる要素だけを残す。並びが空なら、
            # 取り除きは写し、残しは空のリストになる。
            wanted = self._require_list(values[1], line, name)
            return [
                item
                for item in target
                if any(
                    self._equal(item, value, set())
                    for value in wanted
                )
                == (name == "keep_values")
            ]
        if name in (
            "count_runs",
            "longest_run_length",
            "shortest_run_length",
        ):
            # 🧺 隣り合う同じ値を 1 つの連続として数える
            # （run_lengths と同じ分け方）。件数は空のリスト
            # でも 0 だが、長さは比べる連続が無いので
            # 空のリストでは知らせる。
            lengths: list[int] = []
            previous: object = None
            for item in target:
                if lengths and self._equal(previous, item, set()):
                    lengths[-1] += 1
                else:
                    lengths.append(1)
                previous = item
            if name == "count_runs":
                return len(lengths)
            if not lengths:
                raise AslRuntimeError(
                    f"line {line}: 空のリストの{name}は"
                    "求められません"
                )
            if name == "longest_run_length":
                return max(lengths)
            return min(lengths)
        if name in (
            "most_common_values",
            "least_common_values",
        ):
            # 🧺 種類ごとに現れた順に数え、最も多い・少ない
            # 個数の値を同点も含めて全部返す。空のリストは
            # 比べる値が無いので知らせる。
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空のリストの{name}は"
                    "求められません"
                )
            kinds: list[list[object]] = []
            for item in target:
                for kind in kinds:
                    if self._equal(kind[0], item, set()):
                        kind[1] = int(kind[1]) + 1
                        break
                else:
                    kinds.append([item, 1])
            counts = [int(kind[1]) for kind in kinds]
            wanted_count = (
                max(counts)
                if name == "most_common_values"
                else min(counts)
            )
            return [
                kind[0]
                for kind in kinds
                if int(kind[1]) == wanted_count
            ]
        if name == "zip_longest_lists":
            # 🧺 zip_lists と違い、長い方に合わせて組を作り、
            # 足りない側は埋める値にする。どちらも空なら
            # 空のリストになる。
            other = self._require_list(values[1], line, name)
            size = max(len(target), len(other))
            return [
                [
                    target[index]
                    if index < len(target)
                    else values[2],
                    other[index]
                    if index < len(other)
                    else values[2],
                ]
                for index in range(size)
            ]
        # 🧺 transpose_padded は、行の長さがそろっていなくても
        # 一番長い行に合わせて転置し、足りない場所は埋める
        # 値にする。行がリストでなければ知らせる。
        rows = [
            self._require_list(row, line, name) for row in target
        ]
        width = max((len(row) for row in rows), default=0)
        if len(rows) * width > _LIST_RESULT_LIMIT:
            raise AslRuntimeError(
                f"line {line}: transpose_padded の結果は "
                f"{_LIST_RESULT_LIMIT} 個までです"
            )
        return [
            [
                row[column] if column < len(row) else values[1]
                for row in rows
            ]
            for column in range(width)
        ]

    # 📌 リストの拡充 10（Phase 124）
    def _list_expansion10_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 抽出・変換・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。値の比べ方は == と同じ
        # （入れ子は中身で比べ、1 と 1.0 は同じ、1 と true は別）。
        target = self._require_list(values[0], line, name)
        if name == "swap_elements":
            # 🧺 位置は 0 始まり。同じ位置同士の入れ替えは
            # 写しをそのまま返す。
            first = self._list_position(
                values[1], len(target), line, name
            )
            second = self._list_position(
                values[2], len(target), line, name
            )
            result = list(target)
            result[first], result[second] = (
                result[second],
                result[first],
            )
            return result
        if name == "reverse_range":
            # 🧺 終了位置の要素は逆順に含めない
            # （remove_range と同じ流儀）。空の範囲は写し。
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: reverse_range の開始位置は "
                    "0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: reverse_range の開始位置は"
                    "終了位置以下で書いてください"
                )
            if end > len(target):
                raise AslRuntimeError(
                    f"line {line}: reverse_range の終了位置 {end} は"
                    f"範囲外です（要素は {len(target)} 個です）"
                )
            return (
                list(target[:start])
                + list(reversed(target[start:end]))
                + list(target[end:])
            )
        if name == "center_elements":
            # 🧺 奇数個なら真ん中の 1 個、偶数個なら真ん中の
            # 2 個をリストで返す。空のリストには中央が無い。
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空のリストのcenter_elementsは"
                    "求められません"
                )
            middle = len(target) // 2
            if len(target) % 2:
                return [target[middle]]
            return [target[middle - 1], target[middle]]
        if name in ("adjacent_sums", "adjacent_products"):
            # 🧺 隣り合う数値同士の和・積。要素が 1 個以下なら
            # 空のリスト。有限でない数値は受け付けない。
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
            result = []
            for left, right in zip(
                target, target[1:], strict=False
            ):
                try:
                    value = (
                        left + right
                        if name == "adjacent_sums"
                        else left * right
                    )
                except OverflowError:
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    ) from None
                if isinstance(value, float) and not math.isfinite(
                    value
                ):
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    )
                result.append(value)
            return result
        if name == "count_equal_pairs":
            # 🧺 隣り合う同じ値の組の数。型は問わない。
            return sum(
                1
                for left, right in zip(
                    target, target[1:], strict=False
                )
                if self._equal(left, right, set())
            )
        # 🧺 ここから先は順番を比べるもの。対象は数値だけか
        # 文字列だけのリストで、sort と同じ流儀。有限でない
        # 数値は順番を決められないため受け付けない。
        self._require_orderable(target, line, name)
        for item in target:
            if isinstance(item, float) and not math.isfinite(item):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "有限の数値だけか文字列だけのリストです"
                )
        if name == "count_inversions":
            # 🧺 前の要素が後の要素より大きい組の数。
            # 同じ値は数えない。
            return sum(
                1
                for index, left in enumerate(target)
                for right in target[index + 1 :]
                if left > right
            )
        if name in (
            "count_ascending_pairs",
            "count_descending_pairs",
        ):
            # 🧺 隣り合う組のうち、増えている・減っている
            # ものの数。同じ値はどちらにも数えない。
            if name == "count_ascending_pairs":
                return sum(
                    1
                    for left, right in zip(
                        target, target[1:], strict=False
                    )
                    if left < right
                )
            return sum(
                1
                for left, right in zip(
                    target, target[1:], strict=False
                )
                if left > right
            )
        # 🧺 単調な連続は、同じ値が続く分も含める
        # （減らない・増えない並び）。切り分けは向きが
        # 変わる場所で分け、境目の要素は新しい組の先頭になる。
        ascending = name in (
            "longest_ascending_run",
            "split_ascending_runs",
        )
        runs: list[list[object]] = []
        for item in target:
            if runs and (
                runs[-1][-1] <= item
                if ascending
                else runs[-1][-1] >= item
            ):
                runs[-1].append(item)
            else:
                runs.append([item])
        if name in (
            "split_ascending_runs",
            "split_descending_runs",
        ):
            return runs
        if not runs:
            return []
        # 🧺 最も長い連続。同点なら先に現れた方を返す。
        return list(max(runs, key=len))

    def _list_expansion11_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 抽出・変換・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。
        target = self._require_list(values[0], line, name)
        if name in ("first_half", "second_half"):
            # 🧺 奇数個では真ん中の要素を前半に入れる。
            # 空のリストはどちらも空のリスト。
            middle = (len(target) + 1) // 2
            if name == "first_half":
                return list(target[:middle])
            return list(target[middle:])
        if name in ("even_index_elements", "odd_index_elements"):
            # 🧺 位置は 0 始まり。偶数位置は先頭から、
            # 奇数位置は 2 番目から 1 つおきに取り出す。
            start = 0 if name == "even_index_elements" else 1
            return list(target[start::2])
        if name in ("adjacent_ratios", "count_sign_changes"):
            # 🧺 数値だけのリストが対象。有限でない数値は
            # 比も符号も決められないため受け付けない。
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
            if name == "count_sign_changes":
                # 🧺 0 は符号を持たないものとして読み飛ばし、
                # 正と負が入れ替わる回数を数える。
                signs = [
                    1 if item > 0 else -1
                    for item in target
                    if item != 0
                ]
                return sum(
                    1
                    for left, right in zip(
                        signs, signs[1:], strict=False
                    )
                    if left != right
                )
            # 🧺 隣り合う数値で、後の値を前の値で割った比。
            # 要素が 1 個以下なら空のリスト。
            result = []
            for left, right in zip(
                target, target[1:], strict=False
            ):
                if left == 0:
                    raise AslRuntimeError(
                        f"line {line}: adjacent_ratios では"
                        "0 では割れません"
                    )
                try:
                    value = right / left
                except OverflowError:
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    ) from None
                if isinstance(value, float) and not math.isfinite(
                    value
                ):
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    )
                result.append(value)
            return result
        if name in ("sort_range", "rotate_range"):
            # 🧺 終了位置の要素は範囲に含めない
            # （reverse_range と同じ流儀）。空の範囲は写し。
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の開始位置は "
                    "0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: {name} の開始位置は"
                    "終了位置以下で書いてください"
                )
            if end > len(target):
                raise AslRuntimeError(
                    f"line {line}: {name} の終了位置 {end} は"
                    f"範囲外です（要素は {len(target)} 個です）"
                )
            segment = list(target[start:end])
            if name == "sort_range":
                # 🧺 範囲の中だけを小さい順に並び替える。
                # 対象は数値だけか文字列だけの範囲。
                self._require_orderable(segment, line, name)
                for item in segment:
                    if isinstance(item, float) and not math.isfinite(
                        item
                    ):
                        raise AslRuntimeError(
                            f"line {line}: {name} できるのは"
                            "有限の数値だけか文字列だけの"
                            "リストです"
                        )
                segment.sort()
            else:
                # 🧺 正の数だけ左へ、負の数だけ右へ回す。
                # 範囲の長さで割った余りだけずらす。
                shift = self._require_integer(
                    values[3], line, name, "ずらす数"
                )
                if segment:
                    shift %= len(segment)
                    segment = segment[shift:] + segment[:shift]
            return list(target[:start]) + segment + list(target[end:])
        if name == "count_between":
            # 🧺 下限から上限まで（両端を含む）に入る要素の
            # 件数。下限と上限は要素と同じ種類で書く。
            low, high = values[1], values[2]
            self._require_orderable(target, line, name)
            numeric = not target or all(
                _is_number(item) for item in target
            )
            if numeric and target:
                bounds_ok = all(
                    _is_number(bound)
                    and not (
                        isinstance(bound, float)
                        and not math.isfinite(bound)
                    )
                    for bound in (low, high)
                )
            elif target:
                bounds_ok = all(
                    isinstance(bound, str) for bound in (low, high)
                )
            else:
                # 🧺 空のリストでは、数値同士か文字列同士の
                # どちらでも下限と上限を受け付ける。
                bounds_ok = all(
                    _is_number(bound)
                    and not (
                        isinstance(bound, float)
                        and not math.isfinite(bound)
                    )
                    for bound in (low, high)
                ) or all(
                    isinstance(bound, str) for bound in (low, high)
                )
            if not bounds_ok:
                raise AslRuntimeError(
                    f"line {line}: count_between の下限と上限は"
                    "要素と同じ種類で書いてください"
                )
            for item in target:
                if isinstance(item, float) and not math.isfinite(item):
                    raise AslRuntimeError(
                        f"line {line}: count_between できるのは"
                        "有限の数値だけか文字列だけのリストです"
                    )
            if low > high:
                raise AslRuntimeError(
                    f"line {line}: count_between の下限は"
                    "上限以下で書いてください"
                )
            return sum(1 for item in target if low <= item <= high)
        # 🧺 ここから先は順番を比べるもの。対象は数値だけか
        # 文字列だけのリストで、有限でない数値は受け付けない。
        self._require_orderable(target, line, name)
        for item in target:
            if isinstance(item, float) and not math.isfinite(item):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "有限の数値だけか文字列だけのリストです"
                )
        if name in ("local_maxima", "local_minima"):
            # 🧺 両隣より厳密に大きい・小さい内側の要素だけ。
            # 端の要素と、同じ値が並ぶ場所は含めない。
            result = []
            for index in range(1, len(target) - 1):
                left, item, right = (
                    target[index - 1],
                    target[index],
                    target[index + 1],
                )
                if name == "local_maxima":
                    if left < item and right < item:
                        result.append(item)
                elif left > item and right > item:
                    result.append(item)
            return result
        # 🧺 最小・最大の要素を 1 個だけ取り除く。
        # 同じ値が複数ある場合は最初に現れたものを取る。
        if not target:
            raise AslRuntimeError(
                f"line {line}: 空のリストには {name} "
                "できる要素がありません"
            )
        if name == "remove_min_element":
            index = min(
                range(len(target)), key=lambda i: target[i]
            )
        else:
            index = max(
                range(len(target)), key=lambda i: target[i]
            )
        return list(target[:index]) + list(target[index + 1 :])

    def _list_expansion12_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 抽出・変換・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。
        target = self._require_list(values[0], line, name)
        if name in ("first_third", "middle_third", "last_third"):
            # 🧺 3 つに分けたときの大きさの差は 1 個までで、
            # 余りは先の部分から順に 1 個ずつ多くする。
            base, extra = divmod(len(target), 3)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(3)
            ]
            starts = [0, sizes[0], sizes[0] + sizes[1]]
            index = (
                "first_third",
                "middle_third",
                "last_third",
            ).index(name)
            start = starts[index]
            return list(target[start : start + sizes[index]])
        if name == "adjacent_absolute_differences":
            # 🧺 数値だけのリストが対象。有限でない数値は
            # 差を決められないため受け付けない。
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
            # 🧺 隣り合う数値の差の絶対値。要素が 1 個以下
            # なら空のリスト。
            result = []
            for left, right in zip(
                target, target[1:], strict=False
            ):
                try:
                    value = abs(right - left)
                except OverflowError:
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    ) from None
                if isinstance(value, float) and not math.isfinite(
                    value
                ):
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    )
                result.append(value)
            return result
        if name == "reverse_sort_range":
            # 🧺 終了位置の要素は範囲に含めない
            # （sort_range と同じ流儀）。空の範囲は写し。
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の開始位置は "
                    "0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: {name} の開始位置は"
                    "終了位置以下で書いてください"
                )
            if end > len(target):
                raise AslRuntimeError(
                    f"line {line}: {name} の終了位置 {end} は"
                    f"範囲外です（要素は {len(target)} 個です）"
                )
            segment = list(target[start:end])
            # 🧺 範囲の中だけを大きい順に並び替える。
            # 対象は数値だけか文字列だけの範囲。
            self._require_orderable(segment, line, name)
            for item in segment:
                if isinstance(item, float) and not math.isfinite(
                    item
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} できるのは"
                        "有限の数値だけか文字列だけの"
                        "リストです"
                    )
            segment.sort(reverse=True)
            return list(target[:start]) + segment + list(target[end:])
        # 🧺 ここから先は順番を比べるもの。対象は数値だけか
        # 文字列だけのリストで、有限でない数値は受け付けない。
        self._require_orderable(target, line, name)
        for item in target:
            if isinstance(item, float) and not math.isfinite(item):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "有限の数値だけか文字列だけのリストです"
                )
        if name in (
            "drop_smallest",
            "drop_largest",
            "keep_smallest",
            "keep_largest",
        ):
            # 🧺 個数は 0 から要素の個数まで。同じ値が複数
            # ある場合は、最初に現れたものから取り除く。
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > len(target):
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は 0 から "
                    f"{len(target)} までで書いてください"
                )
            if name in ("keep_smallest", "keep_largest"):
                # 🧺 小さいものは小さい順、大きいものは
                # 大きい順に並べて返す。
                ordered = sorted(
                    target, reverse=name == "keep_largest"
                )
                return list(ordered[:count])
            # 🧺 取り除く位置を決めてから、残りを元の順の
            # まま返す。
            if name == "drop_smallest":
                ranked = sorted(
                    range(len(target)),
                    key=lambda index: (target[index], index),
                )
            else:
                ranked = sorted(
                    range(len(target)),
                    key=lambda index: (target[index], -index),
                    reverse=True,
                )
            removed = set(ranked[:count])
            return [
                item
                for index, item in enumerate(target)
                if index not in removed
            ]
        # 🧺 境界や下限・上限は要素と同じ種類で書く。
        # 空のリストでは、数値同士か文字列同士のどちらでも
        # 受け付ける。
        bounds = values[1:]
        if target and all(_is_number(item) for item in target):
            bounds_ok = all(
                _is_number(bound)
                and not (
                    isinstance(bound, float)
                    and not math.isfinite(bound)
                )
                for bound in bounds
            )
        elif target:
            bounds_ok = all(
                isinstance(bound, str) for bound in bounds
            )
        else:
            bounds_ok = all(
                _is_number(bound)
                and not (
                    isinstance(bound, float)
                    and not math.isfinite(bound)
                )
                for bound in bounds
            ) or all(
                isinstance(bound, str) for bound in bounds
            )
        if not bounds_ok:
            label = (
                "境界"
                if name in ("count_above_value", "count_below_value")
                else "下限と上限"
            )
            raise AslRuntimeError(
                f"line {line}: {name} の{label}は"
                "要素と同じ種類で書いてください"
            )
        if name == "count_above_value":
            # 🧺 境界より厳密に大きい要素の件数。
            return sum(1 for item in target if item > bounds[0])
        if name == "count_below_value":
            # 🧺 境界より厳密に小さい要素の件数。
            return sum(1 for item in target if item < bounds[0])
        low, high = bounds
        if low > high:
            raise AslRuntimeError(
                f"line {line}: {name} の下限は"
                "上限以下で書いてください"
            )
        if name == "indices_between":
            # 🧺 下限から上限まで（両端を含む）に入る要素の
            # 位置を、現れた順に返す。
            return [
                index
                for index, item in enumerate(target)
                if low <= item <= high
            ]
        # 🧺 下限から上限まで（両端を含む）に入る要素を、
        # 現れた順に返す。
        return [
            item for item in target if low <= item <= high
        ]

    def _list_expansion13_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 抽出・変換・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。
        target = self._require_list(values[0], line, name)
        if name in (
            "first_quarter",
            "second_quarter",
            "third_quarter",
            "fourth_quarter",
        ):
            # 🧺 4 つに分けたときの大きさの差は 1 個までで、
            # 余りは先の部分から順に 1 個ずつ多くする
            # （3 等分と同じ流儀）。
            base, extra = divmod(len(target), 4)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(4)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = (
                "first_quarter",
                "second_quarter",
                "third_quarter",
                "fourth_quarter",
            ).index(name)
            start = starts[index]
            return list(target[start : start + sizes[index]])
        if name == "adjacent_averages":
            # 🧺 数値だけのリストが対象。有限でない数値は
            # 平均を決められないため受け付けない。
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
            # 🧺 隣り合う数値の平均。合計は math.fsum 経由で
            # 求め、版によらず同じ結果にする。要素が 1 個
            # 以下なら空のリスト。
            result = []
            for left, right in zip(
                target, target[1:], strict=False
            ):
                try:
                    value = self._sum_statistic([left, right]) / 2
                except OverflowError:
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    ) from None
                if isinstance(value, float) and not math.isfinite(
                    value
                ):
                    raise AslRuntimeError(
                        f"line {line}: 計算結果が大きすぎます"
                    )
                result.append(value)
            return result
        # 🧺 ここから先は順番を比べるもの。対象は数値だけか
        # 文字列だけのリストで、有限でない数値は受け付けない。
        self._require_orderable(target, line, name)
        for item in target:
            if isinstance(item, float) and not math.isfinite(item):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "有限の数値だけか文字列だけのリストです"
                )
        if name in ("adjacent_maxima", "adjacent_minima"):
            # 🧺 隣り合う要素の大きい方・小さい方。要素が
            # 1 個以下なら空のリスト。
            pick = max if name == "adjacent_maxima" else min
            return [
                pick(left, right)
                for left, right in zip(
                    target, target[1:], strict=False
                )
            ]
        # 🧺 境界は要素と同じ種類で書く。空のリストでは、
        # 数値同士か文字列同士のどちらでも受け付ける。
        bound = values[1]
        if target and all(_is_number(item) for item in target):
            bound_ok = _is_number(bound) and not (
                isinstance(bound, float)
                and not math.isfinite(bound)
            )
        elif target:
            bound_ok = isinstance(bound, str)
        else:
            bound_ok = (
                _is_number(bound)
                and not (
                    isinstance(bound, float)
                    and not math.isfinite(bound)
                )
            ) or isinstance(bound, str)
        if not bound_ok:
            raise AslRuntimeError(
                f"line {line}: {name} の境界は"
                "要素と同じ種類で書いてください"
            )
        if name == "count_at_least_value":
            # 🧺 境界以上の要素の件数（境界そのものも数える）。
            return sum(1 for item in target if item >= bound)
        if name == "count_at_most_value":
            # 🧺 境界以下の要素の件数（境界そのものも数える）。
            return sum(1 for item in target if item <= bound)
        if name == "indices_above":
            # 🧺 境界より厳密に大きい要素の位置を、現れた
            # 順に返す。
            return [
                index
                for index, item in enumerate(target)
                if item > bound
            ]
        if name == "indices_below":
            # 🧺 境界より厳密に小さい要素の位置を、現れた
            # 順に返す。
            return [
                index
                for index, item in enumerate(target)
                if item < bound
            ]
        if name == "elements_above":
            # 🧺 境界より厳密に大きい要素を、現れた順に返す。
            return [item for item in target if item > bound]
        # 🧺 境界より厳密に小さい要素を、現れた順に返す。
        return [item for item in target if item < bound]

    @staticmethod
    def _require_orderable(
        items: list[object], line: int, name: str
    ) -> None:
        # 🧺 順番を決められるのは数値だけか文字列だけの並び
        # （sort と同じ）。真偽値や混ざった型は知らせる。
        if not (
            all(_is_number(item) for item in items)
            or all(isinstance(item, str) for item in items)
        ):
            raise AslRuntimeError(
                f"line {line}: {name} できるのは数値だけか"
                "文字列だけのリストです"
            )

    def _range_list_builtin(
        self, values: list[object], line: int
    ) -> list[int]:
        # 🧺 開始から終了まで、両端を含む整数のリストを作る。
        # 刻みを省略したら、開始と終了の向きに合わせて 1 ずつ
        # 進む。刻みが向きと合わない形は、空のリストを黙って
        # 返さず知らせる（書き間違いに気付けるようにするため）。
        start = self._require_integer(
            values[0], line, "range_list", "開始"
        )
        end = self._require_integer(
            values[1], line, "range_list", "終了"
        )
        if len(values) == 3:
            step = self._require_integer(
                values[2], line, "range_list", "刻み"
            )
        else:
            step = 1 if start <= end else -1
        if step == 0:
            raise AslRuntimeError(
                f"line {line}: range_list の刻みは "
                "0 以外で書いてください"
            )
        if (start < end and step < 0) or (start > end and step > 0):
            raise AslRuntimeError(
                f"line {line}: range_list の刻みの向きが"
                "開始と終了に合っていません"
            )
        count = (end - start) // step + 1
        if count > _LIST_RESULT_LIMIT:
            raise AslRuntimeError(
                f"line {line}: range_list の結果は "
                f"{_LIST_RESULT_LIMIT} 個までです"
            )
        return [start + step * index for index in range(count)]

    def _list_position(
        self,
        value: object,
        length: int,
        line: int,
        name: str,
        *,
        allow_end: bool = False,
    ) -> int:
        # 🧺 位置は添字と同じ 0 始まりの整数。insert_at だけは
        # 末尾へ足せるよう、要素数と同じ位置も受け付ける。
        position = self._require_integer(
            value, line, name, "位置"
        )
        limit = length if allow_end else length - 1
        if position < 0 or position > limit:
            if length == 0 and not allow_end:
                raise AslRuntimeError(
                    f"line {line}: 空のリストには {name} "
                    "できる位置がありません"
                )
            raise AslRuntimeError(
                f"line {line}: {name} の位置 {position} は"
                f"範囲外です（要素は {length} 個です）"
            )
        return position
