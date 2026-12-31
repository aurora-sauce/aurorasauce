# 🧺 コレクションとリスト拡充（前半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math

from ._evaluator_common import _LIST_RESULT_LIMIT, AslRuntimeError, _is_number
from .suggestions import suggestion as _suggestion


class _CollectionMixin:
    """🧺 コレクションとリスト拡充（前半）。Evaluator のミックスインとして使う。"""

    # 📌 辞書とリストの拡充（Phase 30 / 36）
    def _collection_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の結合・絞り込みと、リストの変換・絞り込み。
        # push / pop / remove と違い、どれも元の辞書・リストは
        # 変えず、新しい辞書・リストや値を返す。中身の値は
        # 添字で取り出すのと同じく参照で受け渡す。無いキーや
        # 形の違う要素は、黙って飛ばさず行番号付き日本語エラー
        # にする（書き間違いに気付けるようにするため）。
        if name in (
            "map_list",
            "filter_list_type",
            "partition_value",
            "split_at",
            "windows",
            "concat_lists",
            "interleave",
            "transpose",
            "unzip_lists",
            "enumerate_list",
            "cumulative_sum",
            "differences",
        ):
            return self._list_expansion3_builtin(name, values, line)
        if name in (
            "dedupe_adjacent",
            "runs_of",
            "split_by_value",
            "indices_of",
            "starts_with_list",
            "ends_with_list",
            "common_prefix",
            "common_suffix",
            "move_to_front",
            "move_to_back",
            "insert_sorted",
            "is_sorted_list",
            "pair_up",
        ):
            return self._list_expansion4_builtin(name, values, line)
        if name in (
            "take_while_value",
            "drop_while_value",
            "every_nth",
            "pad_start_list",
            "pad_end_list",
            "remove_range",
            "insert_list_at",
            "arg_min",
            "arg_max",
            "longest_run",
            "all_equal",
            "prefixes",
            "flatten_deep",
        ):
            return self._list_expansion5_builtin(name, values, line)
        if name in (
            "suffixes",
            "take_last",
            "drop_last",
            "take_until_value",
            "drop_until_value",
            "repeat_list",
            "replace_range",
            "count_distinct",
            "mode_value",
            "least_common_value",
            "value_ratio",
            "is_palindrome_list",
            "contains_sublist",
        ):
            return self._list_expansion6_builtin(name, values, line)
        if name in (
            "index_of_sublist",
            "last_index_of_sublist",
            "count_sublist",
            "replace_sublist",
            "remove_sublist",
            "duplicate_values",
            "singleton_values",
            "values_with_count",
            "has_duplicates",
            "all_distinct",
            "adjacent_pairs",
            "expand_runs",
            "nth_from_end",
        ):
            return self._list_expansion7_builtin(name, values, line)
        if name in (
            "remove_last_value",
            "replace_first_value",
            "replace_last_value",
            "trim_start_value",
            "trim_end_value",
            "group_consecutive",
            "split_into",
            "windows_with_step",
            "run_lengths",
            "run_values",
            "count_common",
            "is_subset",
            "is_disjoint",
        ):
            return self._list_expansion8_builtin(name, values, line)
        if name in (
            "take_at_indices",
            "drop_at_indices",
            "replace_at_indices",
            "move_element",
            "remove_values",
            "keep_values",
            "count_runs",
            "longest_run_length",
            "shortest_run_length",
            "most_common_values",
            "least_common_values",
            "zip_longest_lists",
            "transpose_padded",
        ):
            return self._list_expansion9_builtin(name, values, line)
        if name in (
            "swap_elements",
            "reverse_range",
            "center_elements",
            "count_inversions",
            "longest_ascending_run",
            "longest_descending_run",
            "split_ascending_runs",
            "split_descending_runs",
            "count_ascending_pairs",
            "count_descending_pairs",
            "count_equal_pairs",
            "adjacent_sums",
            "adjacent_products",
        ):
            return self._list_expansion10_builtin(name, values, line)
        if name in (
            "first_half",
            "second_half",
            "even_index_elements",
            "odd_index_elements",
            "local_maxima",
            "local_minima",
            "remove_min_element",
            "remove_max_element",
            "sort_range",
            "rotate_range",
            "adjacent_ratios",
            "count_sign_changes",
            "count_between",
        ):
            return self._list_expansion11_builtin(name, values, line)
        if name in (
            "first_third",
            "middle_third",
            "last_third",
            "drop_smallest",
            "drop_largest",
            "keep_smallest",
            "keep_largest",
            "adjacent_absolute_differences",
            "count_above_value",
            "count_below_value",
            "indices_between",
            "elements_between",
            "reverse_sort_range",
        ):
            return self._list_expansion12_builtin(name, values, line)
        if name in (
            "first_quarter",
            "second_quarter",
            "third_quarter",
            "fourth_quarter",
            "count_at_least_value",
            "count_at_most_value",
            "indices_above",
            "indices_below",
            "elements_above",
            "elements_below",
            "adjacent_maxima",
            "adjacent_minima",
            "adjacent_averages",
        ):
            return self._list_expansion13_builtin(name, values, line)
        if name == "range_list":
            return self._range_list_builtin(values, line)
        if name == "repeat_value":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: repeat_value の個数は "
                    "0 以上で書いてください"
                )
            if count > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: repeat_value の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            # 🧺 同じ値を繰り返す。中身がリスト・辞書なら、
            # 添字で取り出すのと同じく参照で受け渡す。
            return [values[0]] * count
        if name in (
            "merge_dicts",
            "get_or",
            "pick",
            "omit",
            "entries",
        ):
            return self._dict_expansion_builtin(name, values, line)
        if name == "from_entries":
            return self._from_entries_builtin(values[0], line)
        if name in (
            "map_values",
            "filter_type",
            "keep_value",
            "drop_value",
            "invert_dict",
            "rename_keys",
            "fill_defaults",
            "get_path",
            "get_path_or",
            "has_value",
            "keys_with_value",
            "zip_dict",
            "sort_dict_by_key",
            "sort_dict_by_value",
        ):
            return self._dict_expansion2_builtin(name, values, line)
        if name in (
            "sum_values",
            "average_values",
            "min_entry",
            "max_entry",
            "type_counts",
            "common_keys",
            "diff_keys",
            "changed_keys",
            "deep_merge",
            "flatten_dict",
            "prefix_keys",
            "scale_values",
        ):
            return self._dict_expansion3_builtin(name, values, line)
        if name in (
            "map_keys",
            "suffix_keys",
            "strip_key_prefix",
            "unflatten_dict",
            "value_counts",
            "median_values",
            "product_values",
            "top_entries",
            "bottom_entries",
            "has_path",
            "set_path",
            "remove_path",
            "dict_diff",
        ):
            return self._dict_expansion4_builtin(name, values, line)
        if name in (
            "reverse_dict",
            "take_entries",
            "drop_entries",
            "filter_key_prefix",
            "filter_key_suffix",
            "strip_key_suffix",
            "keys_by_value",
            "add_dicts",
            "subtract_dicts",
            "normalize_values",
            "range_values",
            "variance_values",
            "stddev_values",
        ):
            return self._dict_expansion5_builtin(name, values, line)
        if name in (
            "take_last_entries",
            "drop_last_entries",
            "first_entry",
            "last_entry",
            "entry_at",
            "filter_key_contains",
            "dict_from_keys",
            "multiply_dicts",
            "clamp_values",
            "round_values",
            "cumulative_values",
            "rank_values",
            "distinct_values",
        ):
            return self._dict_expansion6_builtin(name, values, line)
        if name in (
            "keys_with_type",
            "entry_with_value",
            "last_entry_with_value",
            "count_entries_with_value",
            "has_duplicate_values",
            "swap_keys",
            "move_key",
            "rotate_entries",
            "sort_dict_by_key_length",
            "divide_dicts",
            "filter_value_range",
            "geometric_mean_values",
            "harmonic_mean_values",
        ):
            return self._dict_expansion7_builtin(name, values, line)
        if name in (
            "keys_starting_with",
            "keys_ending_with",
            "keys_containing",
            "rename_key",
            "put_if_absent",
            "replace_dict_value",
            "drop_type",
            "sort_dict_by_value_length",
            "key_length_counts",
            "longest_key",
            "shortest_key",
            "sum_squares_values",
            "root_mean_square_values",
        ):
            return self._dict_expansion8_builtin(name, values, line)
        if name in (
            "slice_entries",
            "split_entries",
            "chunk_entries",
            "keys_above_value",
            "keys_below_value",
            "remove_empty_values",
            "fill_missing_keys",
            "group_keys_by_type",
            "increment_values",
            "value_length_counts",
            "total_value_length",
            "longest_value_key",
            "shortest_value_key",
        ):
            return self._dict_expansion9_builtin(name, values, line)
        if name in (
            "keys_at_least_value",
            "keys_at_most_value",
            "center_entries",
            "every_nth_entry",
            "reverse_range_entries",
            "wrap_values",
            "negate_values",
            "absolute_values",
            "reciprocal_values",
            "count_positive_values",
            "count_negative_values",
            "count_zero_values",
            "average_value_length",
        ):
            return self._dict_expansion10_builtin(name, values, line)
        if name in (
            "first_half_entries",
            "second_half_entries",
            "even_index_entries",
            "odd_index_entries",
            "remove_min_entry",
            "remove_max_entry",
            "sort_range_entries",
            "rotate_range_entries",
            "keys_between_values",
            "count_values_between",
            "square_values",
            "sqrt_values",
            "sign_values",
        ):
            return self._dict_expansion11_builtin(name, values, line)
        if name in (
            "first_third_entries",
            "middle_third_entries",
            "last_third_entries",
            "drop_smallest_entries",
            "drop_largest_entries",
            "keep_smallest_entries",
            "keep_largest_entries",
            "adjacent_value_differences",
            "reverse_sort_range_entries",
            "count_values_above",
            "count_values_below",
            "entries_between_values",
            "values_between_values",
        ):
            return self._dict_expansion12_builtin(name, values, line)
        if name in (
            "first_quarter_entries",
            "second_quarter_entries",
            "third_quarter_entries",
            "fourth_quarter_entries",
            "count_values_at_least",
            "count_values_at_most",
            "entries_above_values",
            "entries_below_values",
            "values_above_values",
            "values_below_values",
            "adjacent_value_maxima",
            "adjacent_value_minima",
            "adjacent_value_averages",
        ):
            return self._dict_expansion13_builtin(name, values, line)
        target = self._require_list(values[0], line, name)
        if name in ("first", "last"):
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空のリストの{name}は"
                    "取り出せません"
                )
            return target[0] if name == "first" else target[-1]
        if name in ("take", "drop"):
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は "
                    "0 以上で書いてください"
                )
            # 🧺 要素数より多く指定したら、ある分だけを返す
            # （take は全部、drop は空のリスト）。
            if name == "take":
                return list(target[:count])
            return list(target[count:])
        if name == "flatten":
            # 🧺 1 段だけ平らにする。要素がリストでなければ
            # 形の違いとして知らせる（黙ってそのまま残さない）。
            flattened: list[object] = []
            for index, item in enumerate(target, start=1):
                if not isinstance(item, list):
                    raise AslRuntimeError(
                        f"line {line}: flatten の {index} 番目は"
                        "リストで書いてください"
                    )
                flattened.extend(item)
            return flattened
        if name == "chunk":
            size = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if size < 1:
                raise AslRuntimeError(
                    f"line {line}: chunk の大きさは "
                    "1 以上で書いてください"
                )
            return [
                list(target[start : start + size])
                for start in range(0, len(target), size)
            ]
        if name == "zip_lists":
            other = self._require_list(values[1], line, name)
            if len(target) != len(other):
                raise AslRuntimeError(
                    f"line {line}: zip_lists の 2 つのリストは"
                    "同じ長さで書いてください"
                    f"（{len(target)} 個と {len(other)} 個です）"
                )
            return [
                [left, right]
                for left, right in zip(target, other, strict=True)
            ]
        if name == "rotate":
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if not target:
                return []
            # 🧺 正の数は末尾の要素を先頭へ回す右回転、負の数は
            # その逆。要素数以上の回転は一周分を読み飛ばす。
            shift = count % len(target)
            if shift == 0:
                return list(target)
            return list(target[-shift:]) + list(target[:-shift])
        if name in ("insert_at", "remove_at", "replace_at"):
            position = self._list_position(
                values[1],
                len(target),
                line,
                name,
                allow_end=name == "insert_at",
            )
            result = list(target)
            if name == "insert_at":
                # 🧺 位置は 0 始まりで、要素数と同じ位置なら
                # 末尾へ足す（push と同じ結果になる）。
                result.insert(position, values[2])
            elif name == "remove_at":
                del result[position]
            else:
                result[position] = values[2]
            return result
        if name == "swap_at":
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
        if name in (
            "remove_value",
            "replace_value",
            "count_value",
            "last_index_of",
        ):
            # 🧺 値の比べ方は == と同じ（入れ子は中身で比べ、
            # 1 と 1.0 は同じ、1 と true は別）。
            positions = [
                position
                for position, item in enumerate(target)
                if self._equal(item, values[1], set())
            ]
            if name == "count_value":
                return len(positions)
            if name == "last_index_of":
                # 🧺 最後に見つかった位置（0 始まり）。無ければ
                # index_of と同じく -1 を返す。
                return positions[-1] if positions else -1
            if not positions:
                raise AslRuntimeError(
                    f"line {line}: {name} の値は"
                    "リストにありません"
                )
            result = list(target)
            if name == "remove_value":
                # 🧺 最初に見つかった 1 個だけを取り除く。
                del result[positions[0]]
            else:
                # 🧺 見つかった全部を新しい値へ置き換える。
                for position in positions:
                    result[position] = values[2]
            return result
        if name == "slice_list":
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: slice_list の開始位置は "
                    "0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: slice_list の開始位置は"
                    "終了位置以下で書いてください"
                )
            if end > len(target):
                raise AslRuntimeError(
                    f"line {line}: slice_list の終了位置 {end} は"
                    f"範囲外です（要素は {len(target)} 個です）"
                )
            # 🧺 終了位置の要素は含めない（文字列の slice と
            # 同じ流儀）。take / drop と違い、範囲外は知らせる。
            return list(target[start:end])
        # 🧺 pluck は辞書のリストから、同じキーの値を順に集める。
        key = self._require_key(values[1], line, name)
        plucked: list[object] = []
        for item in target:
            if not isinstance(item, dict):
                raise AslRuntimeError(
                    f"line {line}: pluck できるのは"
                    "辞書だけのリストです"
                )
            if key not in item:
                raise AslRuntimeError(
                    f"line {line}: キー '{key}' は辞書にありません"
                    f"{_suggestion(key, item)}"
                )
            plucked.append(item[key])
        return plucked

    # 📌 リストの拡充 3（Phase 47）
    def _list_expansion3_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 変換・分割・結合まわり。どれも元のリストは変えず、
        # 新しいリストを返す。中身の値は添字で取り出すのと
        # 同じく参照で受け渡す。形の違う入力は黙って飛ばさず、
        # 何番目か分かる行番号付き日本語エラーにする。
        if name == "concat_lists":
            result: list[object] = []
            for index, value in enumerate(values, start=1):
                if not isinstance(value, list):
                    raise AslRuntimeError(
                        f"line {line}: concat_lists の {index} 番目は"
                        "リストで書いてください"
                    )
                result.extend(value)
                if len(result) > _LIST_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: concat_lists の結果は "
                        f"{_LIST_RESULT_LIMIT} 個までです"
                    )
            return result
        target = self._require_list(values[0], line, name)
        if name == "map_list":
            return self._map_list_builtin(target, values[1], line)
        if name == "filter_list_type":
            type_name = values[1]
            if type_name not in (
                "数値",
                "文字列",
                "真偽値",
                "リスト",
                "辞書",
            ):
                raise AslRuntimeError(
                    f"line {line}: filter_list_type の型は \"数値\" / "
                    "\"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" の"
                    "どれかで書いてください"
                )
            return [
                item
                for item in target
                if self._type_builtin("type_of", item) == type_name
            ]
        if name == "partition_value":
            # 🧺 値の比べ方は == と同じ。合うものと合わないものを
            # それぞれ元の順のまま、2 つのリストで返す。
            matched: list[object] = []
            rest: list[object] = []
            for item in target:
                if self._equal(item, values[1], set()):
                    matched.append(item)
                else:
                    rest.append(item)
            return [matched, rest]
        if name == "split_at":
            position = self._require_integer(
                values[1], line, name, "位置"
            )
            if position < 0 or position > len(target):
                raise AslRuntimeError(
                    f"line {line}: split_at の位置 {position} は"
                    f"範囲外です（要素は {len(target)} 個です）"
                )
            # 🧺 位置の要素は後ろ側に入る。0 なら前が空、
            # 要素数と同じなら後ろが空になる。
            return [list(target[:position]), list(target[position:])]
        if name == "windows":
            size = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if size < 1:
                raise AslRuntimeError(
                    f"line {line}: windows の大きさは "
                    "1 以上で書いてください"
                )
            # 🧺 1 つずつずらした窓。大きさが要素数より多ければ
            # 窓は作れないので空のリストになる。
            return [
                list(target[start : start + size])
                for start in range(len(target) - size + 1)
            ]
        if name == "interleave":
            other = self._require_list(values[1], line, name)
            result = []
            for index in range(max(len(target), len(other))):
                if index < len(target):
                    result.append(target[index])
                if index < len(other):
                    result.append(other[index])
            return result
        if name == "transpose":
            rows: list[list] = []
            width = None
            for index, item in enumerate(target, start=1):
                if not isinstance(item, list):
                    raise AslRuntimeError(
                        f"line {line}: transpose の {index} 番目は"
                        "リストで書いてください"
                    )
                if width is None:
                    width = len(item)
                elif len(item) != width:
                    raise AslRuntimeError(
                        f"line {line}: transpose の行の長さは"
                        f"そろえて書いてください（1 番目は {width} 個、"
                        f"{index} 番目は {len(item)} 個です）"
                    )
                rows.append(item)
            if not rows or width == 0:
                return []
            return [
                [row[column] for row in rows]
                for column in range(width)
            ]
        if name == "unzip_lists":
            # 🧺 zip_lists の逆向き。要素は 2 個のリストで、
            # 1 つ目同士・2 つ目同士をそれぞれ集める。
            lefts: list[object] = []
            rights: list[object] = []
            for index, item in enumerate(target, start=1):
                if not isinstance(item, list) or len(item) != 2:
                    raise AslRuntimeError(
                        f"line {line}: unzip_lists の {index} 番目は"
                        "2 個のリストで書いてください"
                    )
                lefts.append(item[0])
                rights.append(item[1])
            return [lefts, rights]
        if name == "enumerate_list":
            # 🧺 entries と同じく、組は辞書で表す。番号は
            # 添字と同じ 0 始まり。
            return [
                {"index": index, "value": item}
                for index, item in enumerate(target)
            ]
        # 🧺 ここから先は累積和と隣との差。要素は数値だけ
        # （真偽値は除く）で、有限でない数値は受け付けない。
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
        try:
            if name == "cumulative_sum":
                totals: list[int | float] = []
                running: int | float = 0
                for item in target:
                    running = running + item
                    if isinstance(running, float) and not math.isfinite(
                        running
                    ):
                        raise AslRuntimeError(
                            f"line {line}: 計算結果が大きすぎます"
                        )
                    totals.append(running)
                return totals
            differences = [
                target[index + 1] - target[index]
                for index in range(len(target) - 1)
            ]
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        for difference in differences:
            if isinstance(difference, float) and not math.isfinite(
                difference
            ):
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                )
        return differences

    def _map_list_builtin(
        self, target: list, operation: object, line: int
    ) -> list[object]:
        # 🧺 変換は map_values と同じく名前で指定する。text /
        # number は同名の組み込みと同じ変換、upper / lower /
        # trim は文字列だけ、abs / negate は数値だけが対象。
        # 変換できない要素は、何番目か分かる形で知らせる。
        if operation not in (
            "text",
            "number",
            "upper",
            "lower",
            "trim",
            "abs",
            "negate",
        ):
            raise AslRuntimeError(
                f"line {line}: map_list の変換は \"text\" / "
                "\"number\" / \"upper\" / \"lower\" / \"trim\" / "
                "\"abs\" / \"negate\" のどれかで書いてください"
            )
        result: list[object] = []
        for index, item in enumerate(target, start=1):
            if operation == "text":
                result.append(self._display(item))
            elif operation == "number":
                try:
                    result.append(self._to_number(item, line))
                except AslRuntimeError:
                    raise AslRuntimeError(
                        f"line {line}: map_list の {index} 番目を"
                        "数値に変換できません"
                    ) from None
            elif operation in ("upper", "lower", "trim"):
                if not isinstance(item, str):
                    raise AslRuntimeError(
                        f"line {line}: map_list の {index} 番目は"
                        "文字列で書いてください"
                    )
                if operation == "upper":
                    result.append(item.upper())
                elif operation == "lower":
                    result.append(item.lower())
                else:
                    result.append(item.strip())
            else:
                if not _is_number(item):
                    raise AslRuntimeError(
                        f"line {line}: map_list の {index} 番目は"
                        "数値で書いてください"
                    )
                result.append(abs(item) if operation == "abs" else -item)
        return result

    # 📌 リストの拡充 4（Phase 58）
    def _list_expansion4_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 変換・分割・検索まわり。元のリストは変えず、新しい
        # リストや値を返す。値の比べ方は == と同じ（入れ子は
        # 中身で比べ、1 と 1.0 は同じ、1 と true は別）。
        target = self._require_list(values[0], line, name)
        if name == "dedupe_adjacent":
            # 🧺 隣り合って同じ値が続く分だけを 1 個に圧縮する。
            # 離れた場所の同じ値は残る（unique との違い）。
            result: list[object] = []
            for item in target:
                if not result or not self._equal(
                    result[-1], item, set()
                ):
                    result.append(item)
            return result
        if name == "runs_of":
            # 🧺 同じ値の連続を [値, 個数] の組のリストにする。
            runs: list[object] = []
            for item in target:
                if runs and self._equal(runs[-1][0], item, set()):
                    runs[-1][1] += 1
                else:
                    runs.append([item, 1])
            return runs
        if name == "split_by_value":
            # 🧺 区切りの値の場所で分け、区切り自体は除く。
            # 先頭・末尾・連続した区切りの前後には空のリストが
            # 残る（文字列の分割と同じ流儀）。空のリストは
            # 空のリスト 1 個のリストになる。
            groups: list[object] = [[]]
            for item in target:
                if self._equal(item, values[1], set()):
                    groups.append([])
                else:
                    groups[-1].append(item)
            return groups
        if name == "indices_of":
            # 🧺 値が現れる位置（0 始まり）をすべて返す。
            # 無ければ空のリスト（index_of の -1 とは違う）。
            return [
                position
                for position, item in enumerate(target)
                if self._equal(item, values[1], set())
            ]
        if name in ("starts_with_list", "ends_with_list"):
            other = self._require_list(values[1], line, name)
            if len(other) > len(target):
                return False
            # 🧺 空のリストは先頭・末尾のどちらにも一致する。
            part = (
                target[: len(other)]
                if name == "starts_with_list"
                else target[len(target) - len(other) :]
            )
            return all(
                self._equal(left, right, set())
                for left, right in zip(part, other, strict=True)
            )
        if name in ("common_prefix", "common_suffix"):
            # 🧺 リストのリストに共通する先頭・末尾の部分を
            # 返す。要素は最初のリストのものをそのまま返す。
            # 空のリストを渡したら空のリスト。
            lists: list[list[object]] = []
            for index, item in enumerate(target, start=1):
                if not isinstance(item, list):
                    raise AslRuntimeError(
                        f"line {line}: {name} の {index} 番目は"
                        "リストで書いてください"
                    )
                lists.append(item)
            if not lists:
                return []
            shortest = min(len(item) for item in lists)
            count = 0
            while count < shortest:
                if name == "common_prefix":
                    heads = [item[count] for item in lists]
                else:
                    heads = [item[-1 - count] for item in lists]
                if not all(
                    self._equal(heads[0], head, set())
                    for head in heads[1:]
                ):
                    break
                count += 1
            if name == "common_prefix":
                return list(lists[0][:count])
            if count == 0:
                return []
            return list(lists[0][len(lists[0]) - count :])
        if name in ("move_to_front", "move_to_back"):
            position = self._list_position(
                values[1], len(target), line, name
            )
            result = list(target)
            item = result.pop(position)
            if name == "move_to_front":
                result.insert(0, item)
            else:
                result.append(item)
            return result
        if name == "pair_up":
            # 🧺 先頭から 2 個ずつの組に分ける。奇数個なら
            # 最後の組は 1 個だけになる（黙って捨てない）。
            return [
                list(target[start : start + 2])
                for start in range(0, len(target), 2)
            ]
        # 🧺 ここから先は並びの確認と、並んだリストへの挿入。
        # 対象は数値だけか文字列だけのリストで、sort と同じ
        # 流儀。向きは省略・"asc" で小さい順、"desc" で
        # 大きい順。同じ値が並んでいても並んでいるとみなす。
        if name == "is_sorted_list":
            direction = values[1] if len(values) == 2 else "asc"
            if direction not in ("asc", "desc"):
                raise AslRuntimeError(
                    f'line {line}: {name} の向きは "asc" か '
                    '"desc" で書いてください'
                )
            self._require_orderable(target, line, name)
            pairs = zip(target, target[1:], strict=False)
            if direction == "asc":
                return all(left <= right for left, right in pairs)
            return all(left >= right for left, right in pairs)
        # 🧺 insert_sorted は小さい順に並んだリストへ、並びを
        # 保つ位置へ値を入れる。同じ値がある場合はその後ろへ
        # 入る。並んでいないリストは、黙って変な位置へ入れず
        # 知らせる。
        value = values[1]
        if not (_is_number(value) or isinstance(value, str)):
            raise AslRuntimeError(
                f"line {line}: insert_sorted の値は数値か"
                "文字列で書いてください"
            )
        self._require_orderable([*target, value], line, name)
        if any(
            left > right
            for left, right in zip(target, target[1:], strict=False)
        ):
            raise AslRuntimeError(
                f"line {line}: insert_sorted できるのは"
                "小さい順に並んだリストだけです"
            )
        result = list(target)
        position = 0
        while position < len(result) and result[position] <= value:
            position += 1
        result.insert(position, value)
        return result

    # 📌 リストの拡充 5（Phase 69）
    def _list_expansion5_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 変換・抽出・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。値の比べ方は == と同じ
        # （入れ子は中身で比べ、1 と 1.0 は同じ、1 と true は別）。
        target = self._require_list(values[0], line, name)
        if name in ("take_while_value", "drop_while_value"):
            # 🧺 先頭から同じ値が続く分だけを取り出す／落とす。
            # 途中で別の値になったら、後ろに同じ値があっても
            # そこで止まる。
            count = 0
            while count < len(target) and self._equal(
                target[count], values[1], set()
            ):
                count += 1
            if name == "take_while_value":
                return list(target[:count])
            return list(target[count:])
        if name == "every_nth":
            interval = self._require_integer(
                values[1], line, name, "間隔"
            )
            if interval < 1:
                raise AslRuntimeError(
                    f"line {line}: every_nth の間隔は "
                    "1 以上で書いてください"
                )
            start = (
                self._require_integer(
                    values[2], line, name, "開始位置"
                )
                if len(values) == 3
                else 0
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: every_nth の開始位置は "
                    "0 以上で書いてください"
                )
            # 🧺 開始位置が要素数以上なら、取り出すものが無いので
            # 空のリスト（範囲外として知らせない）。
            return list(target[start::interval])
        if name in ("pad_start_list", "pad_end_list"):
            length = self._require_integer(
                values[1], line, name, "長さ"
            )
            if length < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の長さは "
                    "0 以上で書いてください"
                )
            if length > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            # 🧺 すでに指定の長さ以上なら、そのままの写しを返す
            # （切り詰めない）。埋める値は参照で受け渡す。
            if len(target) >= length:
                return list(target)
            padding = [values[2]] * (length - len(target))
            if name == "pad_start_list":
                return padding + list(target)
            return list(target) + padding
        if name == "remove_range":
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: remove_range の開始位置は "
                    "0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: remove_range の開始位置は"
                    "終了位置以下で書いてください"
                )
            if end > len(target):
                raise AslRuntimeError(
                    f"line {line}: remove_range の終了位置 {end} は"
                    f"範囲外です（要素は {len(target)} 個です）"
                )
            # 🧺 終了位置の要素は残る（slice_list と同じ流儀）。
            return list(target[:start]) + list(target[end:])
        if name == "insert_list_at":
            position = self._list_position(
                values[1], len(target), line, name, allow_end=True
            )
            other = self._require_list(values[2], line, name)
            if len(target) + len(other) > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: insert_list_at の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            return (
                list(target[:position])
                + list(other)
                + list(target[position:])
            )
        if name in ("arg_min", "arg_max"):
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空のリストの{name}は"
                    "求められません"
                )
            self._require_orderable(target, line, name)
            # 🧺 同じ値が複数あるときは、最初の位置を返す。
            best = 0
            for position in range(1, len(target)):
                if name == "arg_min":
                    better = target[position] < target[best]
                else:
                    better = target[position] > target[best]
                if better:
                    best = position
            return best
        if name == "longest_run":
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空のリストのlongest_runは"
                    "求められません"
                )
            # 🧺 同じ長さの連続が複数あるときは、最初のものを
            # [値, 個数] で返す（runs_of と同じ形）。
            best_value = target[0]
            best_count = 1
            current_value = target[0]
            current_count = 1
            for position in range(1, len(target)):
                if self._equal(
                    target[position], target[position - 1], set()
                ):
                    current_count += 1
                else:
                    current_value = target[position]
                    current_count = 1
                if current_count > best_count:
                    best_value = current_value
                    best_count = current_count
            return [best_value, best_count]
        if name == "all_equal":
            # 🧺 空のリストと要素 1 個のリストは、比べる相手が
            # 無いので全部同じとみなす。
            return all(
                self._equal(target[0], item, set())
                for item in target[1:]
            )
        if name == "prefixes":
            # 🧺 空のリストから全体まで、先頭からの部分リストを
            # 短い順に返す。要素の合計が上限を超える形は、
            # 作り始める前に知らせる。
            total = len(target) * (len(target) + 1) // 2
            if total > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: prefixes の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            return [
                list(target[:count])
                for count in range(len(target) + 1)
            ]
        # 🧺 flatten_deep は入れ子のリストを深さに関係なく
        # 平らにする。辞書は要素としてそのまま残す。自分自身を
        # 含むリストは終わらなくなるので知らせる（同じ部分
        # リストを離れた場所で使い回す形は受け付ける）。
        flattened: list[object] = []

        def visit(items: list[object], path: set[int]) -> None:
            if id(items) in path:
                raise AslRuntimeError(
                    f"line {line}: flatten_deep できるのは"
                    "自分自身を含まないリストだけです"
                )
            path.add(id(items))
            try:
                for item in items:
                    if isinstance(item, list):
                        visit(item, path)
                    else:
                        flattened.append(item)
                        if len(flattened) > _LIST_RESULT_LIMIT:
                            raise AslRuntimeError(
                                f"line {line}: flatten_deep の結果は "
                                f"{_LIST_RESULT_LIMIT} 個までです"
                            )
            finally:
                path.discard(id(items))

        visit(target, set())
        return flattened

    # 📌 リストの拡充 6（Phase 80）
    def _list_expansion6_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 変換・抽出・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。値の比べ方は == と同じ
        # （入れ子は中身で比べ、1 と 1.0 は同じ、1 と true は別）。
        target = self._require_list(values[0], line, name)
        if name == "suffixes":
            # 🧺 全体から空のリストまで、末尾からの部分リストを
            # 長い順に返す（prefixes の末尾版）。要素の合計が
            # 上限を超える形は、作り始める前に知らせる。
            total = len(target) * (len(target) + 1) // 2
            if total > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: suffixes の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            return [
                list(target[start:])
                for start in range(len(target) + 1)
            ]
        if name in ("take_last", "drop_last"):
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は "
                    "0 以上で書いてください"
                )
            # 🧺 要素数より多く指定したら、ある分だけを返す
            # （take_last は全部、drop_last は空のリスト。
            # take / drop と同じ流儀）。
            if name == "take_last":
                return list(target[max(0, len(target) - count) :])
            return list(target[: max(0, len(target) - count)])
        if name in ("take_until_value", "drop_until_value"):
            # 🧺 最初にその値が現れる場所で分ける。手前は値自体を
            # 含めず、その場所からは値自体を含める。値が無ければ
            # 手前は全部、その場所からは空のリストになる。
            position = len(target)
            for index, item in enumerate(target):
                if self._equal(item, values[1], set()):
                    position = index
                    break
            if name == "take_until_value":
                return list(target[:position])
            return list(target[position:])
        if name == "repeat_list":
            count = self._require_integer(
                values[1], line, name, "回数"
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: repeat_list の回数は "
                    "0 以上で書いてください"
                )
            if len(target) * count > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: repeat_list の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            # 🧺 リスト全体を繰り返す。中身の要素は添字で
            # 取り出すのと同じく参照で受け渡す。
            return list(target) * count
        if name == "replace_range":
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: replace_range の開始位置は "
                    "0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: replace_range の開始位置は"
                    "終了位置以下で書いてください"
                )
            if end > len(target):
                raise AslRuntimeError(
                    f"line {line}: replace_range の終了位置 {end} は"
                    f"範囲外です（要素は {len(target)} 個です）"
                )
            other = self._require_list(values[3], line, name)
            result_length = len(target) - (end - start) + len(other)
            if result_length > _LIST_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: replace_range の結果は "
                    f"{_LIST_RESULT_LIMIT} 個までです"
                )
            # 🧺 終了位置の要素は残る（remove_range と同じ流儀）。
            # 開始と終了が同じなら、その場所への挿入になる。
            return (
                list(target[:start])
                + list(other)
                + list(target[end:])
            )
        if name in (
            "count_distinct",
            "mode_value",
            "least_common_value",
        ):
            # 🧺 種類ごとに、最初に現れた値と個数を現れた順に
            # 数える。入れ子のリスト・辞書も中身で比べるので、
            # キーにできない値でも数えられる。
            kinds: list[list[object]] = []
            for item in target:
                for kind in kinds:
                    if self._equal(kind[0], item, set()):
                        kind[1] = int(kind[1]) + 1
                        break
                else:
                    kinds.append([item, 1])
            if name == "count_distinct":
                return len(kinds)
            if not kinds:
                raise AslRuntimeError(
                    f"line {line}: 空のリストの{name}は"
                    "求められません"
                )
            # 🧺 同点のときは、先に現れた値を返す（数値専用の
            # mode が一番小さい値を返すのとは違う）。
            best = kinds[0]
            for kind in kinds[1:]:
                if name == "mode_value":
                    better = int(kind[1]) > int(best[1])
                else:
                    better = int(kind[1]) < int(best[1])
                if better:
                    best = kind
            return best[0]
        if name == "value_ratio":
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空のリストのvalue_ratioは"
                    "求められません"
                )
            # 🧺 その値が全体に占める割合（0 から 1）。
            # 無ければ 0.0 になる。
            matched = sum(
                1
                for item in target
                if self._equal(item, values[1], set())
            )
            return matched / len(target)
        if name == "is_palindrome_list":
            # 🧺 前から読んでも後ろから読んでも同じ並びか。
            # 空のリストと要素 1 個は回文とみなす。
            return all(
                self._equal(
                    target[index],
                    target[len(target) - 1 - index],
                    set(),
                )
                for index in range(len(target) // 2)
            )
        # 🧺 contains_sublist は、相手の並びが連続した部分として
        # 現れるか。空のリストはどこにでも現れるとみなし、
        # 相手の方が長ければ現れない。
        other = self._require_list(values[1], line, name)
        if len(other) > len(target):
            return False
        return any(
            all(
                self._equal(
                    target[start + offset], other[offset], set()
                )
                for offset in range(len(other))
            )
            for start in range(len(target) - len(other) + 1)
        )

    # 📌 リストの拡充 7（Phase 91）
    def _list_expansion7_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 検索・変換・集計まわり。元のリストは変えず、
        # 新しいリストや値を返す。値の比べ方は == と同じ
        # （入れ子は中身で比べ、1 と 1.0 は同じ、1 と true は別）。
        target = self._require_list(values[0], line, name)
        if name in (
            "index_of_sublist",
            "last_index_of_sublist",
            "count_sublist",
            "replace_sublist",
            "remove_sublist",
        ):
            other = self._require_list(values[1], line, name)

            def matches_at(start: int) -> bool:
                return all(
                    self._equal(
                        target[start + offset], other[offset], set()
                    )
                    for offset in range(len(other))
                )

            if name in (
                "index_of_sublist",
                "last_index_of_sublist",
                "count_sublist",
            ):
                # 🧺 空の並びは、要素と要素の間も含めてどこにでも
                # 現れるとみなす（contains_sublist と同じ流儀）。
                # 最初は 0、最後は要素数、件数は要素数 + 1 になる。
                # 重なって現れる場所もそれぞれ数える。
                if len(other) > len(target):
                    return 0 if name == "count_sublist" else -1
                positions = [
                    start
                    for start in range(len(target) - len(other) + 1)
                    if matches_at(start)
                ]
                if name == "count_sublist":
                    return len(positions)
                if not positions:
                    return -1
                if name == "index_of_sublist":
                    return positions[0]
                return positions[-1]
            # 🧺 置換と取り除きは左から順に、重ならない場所だけを
            # 対象にする。空の並びは、どこを置き換えるのかが
            # 定まらないので知らせる。
            if not other:
                raise AslRuntimeError(
                    f"line {line}: {name} の探す並びは"
                    "空にできません"
                )
            if name == "replace_sublist":
                replacement = self._require_list(
                    values[2], line, name
                )
            else:
                replacement = []
            result: list[object] = []
            position = 0
            while position < len(target):
                if position + len(other) <= len(target) and (
                    matches_at(position)
                ):
                    result.extend(replacement)
                    position += len(other)
                else:
                    result.append(target[position])
                    position += 1
                if len(result) > _LIST_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果は "
                        f"{_LIST_RESULT_LIMIT} 個までです"
                    )
            return result
        if name in (
            "duplicate_values",
            "singleton_values",
            "values_with_count",
            "has_duplicates",
            "all_distinct",
        ):
            # 🧺 種類ごとに、最初に現れた値と個数を現れた順に
            # 数える（count_distinct と同じ流儀）。入れ子の
            # リスト・辞書も中身で比べる。
            kinds: list[list[object]] = []
            for item in target:
                for kind in kinds:
                    if self._equal(kind[0], item, set()):
                        kind[1] = int(kind[1]) + 1
                        break
                else:
                    kinds.append([item, 1])
            if name == "has_duplicates":
                return any(int(kind[1]) > 1 for kind in kinds)
            if name == "all_distinct":
                # 🧺 空のリストは、重なる相手が無いので全部別と
                # みなす。
                return all(int(kind[1]) == 1 for kind in kinds)
            if name == "duplicate_values":
                return [
                    kind[0] for kind in kinds if int(kind[1]) > 1
                ]
            if name == "singleton_values":
                return [
                    kind[0] for kind in kinds if int(kind[1]) == 1
                ]
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 1:
                raise AslRuntimeError(
                    f"line {line}: values_with_count の個数は "
                    "1 以上で書いてください"
                )
            return [
                kind[0] for kind in kinds if int(kind[1]) == count
            ]
        if name == "adjacent_pairs":
            # 🧺 隣り合う要素の組を順に返す。要素が 2 個未満なら
            # 空のリストになる。
            return [
                [target[index], target[index + 1]]
                for index in range(len(target) - 1)
            ]
        if name == "expand_runs":
            # 🧺 runs_of の逆向きで、[値, 個数] の組をその個数だけ
            # 並べ直す。個数 0 の組は何も並べない。要素の合計が
            # 上限を超える形は、作り始める前に知らせる。
            pairs: list[tuple[object, int]] = []
            total = 0
            for item in target:
                if not isinstance(item, list) or len(item) != 2:
                    raise AslRuntimeError(
                        f"line {line}: expand_runs の要素は "
                        "[値, 個数] の組で書いてください"
                    )
                count = self._require_integer(
                    item[1], line, name, "個数"
                )
                if count < 0:
                    raise AslRuntimeError(
                        f"line {line}: expand_runs の個数は "
                        "0 以上で書いてください"
                    )
                pairs.append((item[0], count))
                total += count
                if total > _LIST_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: expand_runs の結果は "
                        f"{_LIST_RESULT_LIMIT} 個までです"
                    )
            return [
                value for value, count in pairs for _ in range(count)
            ]
        # 🧺 nth_from_end の位置は 0 始まりで、0 が末尾の要素。
        position = self._require_integer(
            values[1], line, name, "位置"
        )
        if position < 0:
            raise AslRuntimeError(
                f"line {line}: nth_from_end の位置は "
                "0 以上で書いてください"
            )
        if position >= len(target):
            raise AslRuntimeError(
                f"line {line}: nth_from_end の位置 {position} は"
                f"範囲外です（要素は {len(target)} 個です）"
            )
        return target[len(target) - 1 - position]
