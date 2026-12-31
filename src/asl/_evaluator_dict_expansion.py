# 📖 辞書の拡充（後半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math
from decimal import ROUND_HALF_UP, Decimal, localcontext

from ._evaluator_common import AslRuntimeError, _is_number
from .suggestions import suggestion as _suggestion


class _DictExpansionMixin:
    """📖 辞書の拡充（後半）。Evaluator のミックスインとして使う。"""

    def _dict_expansion8_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 8（Phase 103）。検索・変換・集計のどれも
        # 元の辞書は変えず、新しい辞書・リストや値を返す。
        # 中身の値は参照で受け渡し、形の違う入力は行番号付き
        # 日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        if name in (
            "keys_starting_with",
            "keys_ending_with",
            "keys_containing",
        ):
            # 📖 filter_key_prefix などと同じく、空の文字列を
            # 指定したら全てのキーが合う。並びは元の順のまま。
            pattern = values[1]
            labels = {
                "keys_starting_with": "接頭辞",
                "keys_ending_with": "接尾辞",
                "keys_containing": "部分",
            }
            if not isinstance(pattern, str):
                raise AslRuntimeError(
                    f"line {line}: {name} の{labels[name]}は"
                    "文字列で書いてください"
                )
            if name == "keys_starting_with":
                return [
                    key
                    for key in target
                    if key.startswith(pattern)
                ]
            if name == "keys_ending_with":
                return [
                    key for key in target if key.endswith(pattern)
                ]
            return [key for key in target if pattern in key]
        if name == "rename_key":
            # 📖 rename_keys の 1 キー版。並びは元の位置のまま、
            # 同じ名前への改名は写しをそのまま返す。改名先が
            # 別のキーと重なったら知らせる。
            old_key = self._require_key(values[1], line, name)
            new_key = values[2]
            if not isinstance(new_key, str):
                raise AslRuntimeError(
                    f"line {line}: rename_key の新しい名前は"
                    "文字列で書いてください"
                )
            if old_key not in target:
                raise AslRuntimeError(
                    f"line {line}: キー '{old_key}' は"
                    "辞書にありません"
                )
            if new_key != old_key and new_key in target:
                raise AslRuntimeError(
                    f"line {line}: rename_key の新しいキー "
                    f"'{new_key}' が重なっています"
                )
            return {
                new_key if key == old_key else key: value
                for key, value in target.items()
            }
        if name == "put_if_absent":
            # 📖 既にあるキーはそのまま、無いキーだけを末尾に
            # 足す（fill_defaults の 1 キー版）。
            key = self._require_key(values[1], line, name)
            result = dict(target)
            if key not in result:
                result[key] = values[2]
            return result
        if name == "replace_dict_value":
            # 📖 値の比べ方は == と同じ（入れ子は中身で比べ、
            # 1 と 1.0 は同じ、1 と true は別）。合う値が
            # 無ければ写しをそのまま返す。
            return {
                key: (
                    values[2]
                    if self._equal(value, values[1], set())
                    else value
                )
                for key, value in target.items()
            }
        if name == "drop_type":
            # 📖 filter_type の逆向き。型の名前は type_of が
            # 返す日本語の名前で指定する。
            type_name = values[1]
            if type_name not in ("数値", "文字列", "真偽値",
                                 "リスト", "辞書"):
                raise AslRuntimeError(
                    f"line {line}: drop_type の型は \"数値\" / "
                    "\"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" の"
                    "どれかで書いてください"
                )
            return {
                key: value
                for key, value in target.items()
                if self._type_builtin("type_of", value) != type_name
            }
        if name == "sort_dict_by_value_length":
            # 📖 向きは sort_dict_by_key_length と同じく省略・
            # "asc" が短い順、"desc" が長い順。対象は長さの
            # ある値（文字列・リスト・辞書）だけで、種類が
            # 混ざっていても長さで比べる。同じ長さの並びは
            # 元の順のまま。
            descending = self._sort_descending(values, line, name)
            for key, value in target.items():
                if not isinstance(value, (str, list, dict)):
                    raise AslRuntimeError(
                        f"line {line}: sort_dict_by_value_length "
                        f"のキー '{key}' の値は文字列・リスト・"
                        "辞書で書いてください"
                    )
            ordered = sorted(
                target.items(),
                key=lambda item: len(item[1]),
                reverse=descending,
            )
            return dict(ordered)
        if name == "key_length_counts":
            # 📖 キーの長さごとの件数を、長さの文字列表現を
            # キーにして短い順に返す。空の辞書は空の辞書。
            counts: dict[int, int] = {}
            for key in target:
                counts[len(key)] = counts.get(len(key), 0) + 1
            return {
                str(length): counts[length]
                for length in sorted(counts)
            }
        if name in ("longest_key", "shortest_key"):
            # 📖 同じ長さのキーが複数あれば、先に現れたものを
            # 返す。空の辞書は知らせる。
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空の辞書の{name}は"
                    "取り出せません"
                )
            if name == "longest_key":
                return max(target, key=len)
            return min(target, key=len)
        # 📖 sum_squares_values / root_mean_square_values。
        # 対象は有限の数値だけの辞書。二乗和は空の辞書で 0、
        # 二乗平均平方根は空の辞書では求められない。
        numbers = self._numeric_dict_values(target, line, name)
        if name == "sum_squares_values":
            if all(isinstance(value, int) for value in numbers.values()):
                return sum(
                    value * value for value in numbers.values()
                )
            try:
                total = math.fsum(
                    value * value for value in numbers.values()
                )
            except OverflowError:
                total = math.inf
            if not math.isfinite(total):
                raise AslRuntimeError(
                    f"line {line}: sum_squares_values の結果が"
                    "大きすぎます"
                )
            return total
        if not numbers:
            raise AslRuntimeError(
                f"line {line}: 空の辞書の{name}は求められません"
            )
        # 📖 一番大きい絶対値で割ってから二乗し、大きな値でも
        # 途中であふれないようにする。全部 0 なら 0。
        largest = max(abs(value) for value in numbers.values())
        if largest == 0:
            return 0.0
        try:
            result = largest * math.sqrt(
                math.fsum(
                    (value / largest) ** 2
                    for value in numbers.values()
                )
                / len(numbers)
            )
        except OverflowError:
            result = math.inf
        if not math.isfinite(result):
            raise AslRuntimeError(
                f"line {line}: {name} の結果が大きすぎます"
            )
        return result

    def _dict_expansion9_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 9（Phase 114）。抽出・変換・集計の
        # どれも元の辞書は変えず、新しい辞書・リストや値を
        # 返す。中身の値は参照で受け渡し、範囲外の指定や形の
        # 違う入力は行番号付き日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        items = list(target.items())
        if name == "slice_entries":
            # 📖 slice_list と同じ流儀で、開始位置から終了位置
            # の手前までを取り出す。範囲外は知らせる。
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: slice_entries の開始位置は "
                    "0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: slice_entries の開始位置は"
                    "終了位置以下で書いてください"
                )
            if end > len(items):
                raise AslRuntimeError(
                    f"line {line}: slice_entries の終了位置 "
                    f"{end} は範囲外です"
                    f"（組は {len(items)} 個です）"
                )
            return dict(items[start:end])
        if name == "split_entries":
            # 📖 split_at と同じ流儀で、位置の組は後ろ側に
            # 入る。0 なら前が空、組の数と同じなら後ろが空。
            position = self._require_integer(
                values[1], line, name, "位置"
            )
            if position < 0 or position > len(items):
                raise AslRuntimeError(
                    f"line {line}: split_entries の位置 "
                    f"{position} は範囲外です"
                    f"（組は {len(items)} 個です）"
                )
            return [
                dict(items[:position]),
                dict(items[position:]),
            ]
        if name == "chunk_entries":
            # 📖 chunk と同じ流儀で、指定した大きさずつに
            # 分ける。空の辞書は空のリストになる。
            size = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if size < 1:
                raise AslRuntimeError(
                    f"line {line}: chunk_entries の大きさは "
                    "1 以上で書いてください"
                )
            return [
                dict(items[start : start + size])
                for start in range(0, len(items), size)
            ]
        if name in ("keys_above_value", "keys_below_value"):
            # 📖 対象は有限の数値だけの辞書。しきい値と
            # 同じ値のキーはどちらにも含めない。並びは
            # 元の順のまま。
            threshold = values[1]
            if not _is_number(threshold) or not math.isfinite(
                threshold
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} のしきい値は"
                    "有限の数値で書いてください"
                )
            numbers = self._numeric_dict_values(target, line, name)
            if name == "keys_above_value":
                return [
                    key
                    for key, value in numbers.items()
                    if value > threshold
                ]
            return [
                key
                for key, value in numbers.items()
                if value < threshold
            ]
        if name == "remove_empty_values":
            # 📖 空の文字列・リスト・辞書の組だけを取り除く。
            # 0 と false は空ではないので残す。
            return {
                key: value
                for key, value in items
                if not (
                    isinstance(value, (str, list, dict))
                    and len(value) == 0
                )
            }
        if name == "fill_missing_keys":
            # 📖 キーの並びにあって辞書に無いキーだけを、
            # 書いた順に末尾へ足す。重なった指定は 1 回分。
            wanted = self._require_key_list(values[1], line, name)
            result = dict(target)
            for key in wanted:
                if key not in result:
                    result[key] = values[2]
            return result
        if name == "group_keys_by_type":
            # 📖 型の名前は type_of と同じ日本語の名前で、
            # 型は最初に現れた順、キーは元の順のまま。
            # 空の辞書は空の辞書になる。
            grouped: dict[str, list[str]] = {}
            for key, value in items:
                type_name = self._type_builtin("type_of", value)
                assert isinstance(type_name, str)
                grouped.setdefault(type_name, []).append(key)
            return grouped
        if name == "increment_values":
            # 📖 scale_values の加算版。対象は有限の数値だけ
            # の辞書で、足す数も有限の数値。結果があふれたら
            # 知らせる。
            amount = values[1]
            if not _is_number(amount) or not math.isfinite(amount):
                raise AslRuntimeError(
                    f"line {line}: increment_values の足す数は"
                    "有限の数値で書いてください"
                )
            numbers = self._numeric_dict_values(target, line, name)
            result: dict[str, object] = {}
            for key, value in numbers.items():
                total = value + amount
                if isinstance(total, float) and not math.isfinite(
                    total
                ):
                    raise AslRuntimeError(
                        f"line {line}: increment_values の"
                        f"キー '{key}' の結果が大きすぎます"
                    )
                result[key] = total
            return result
        # 📖 value_length_counts / total_value_length /
        # longest_value_key / shortest_value_key。対象は
        # 長さのある値（文字列・リスト・辞書）だけ。
        lengths: dict[str, int] = {}
        for key, value in items:
            if not isinstance(value, (str, list, dict)):
                raise AslRuntimeError(
                    f"line {line}: {name} のキー '{key}' の値は"
                    "文字列・リスト・辞書で書いてください"
                )
            lengths[key] = len(value)
        if name == "value_length_counts":
            # 📖 key_length_counts と同じく、長さの文字列表現
            # をキーにして短い順に返す。空の辞書は空の辞書。
            counts: dict[int, int] = {}
            for length in lengths.values():
                counts[length] = counts.get(length, 0) + 1
            return {
                str(length): counts[length]
                for length in sorted(counts)
            }
        if name == "total_value_length":
            return sum(lengths.values())
        # 📖 同じ長さのキーが複数あれば、先に現れたものを
        # 返す。空の辞書は知らせる。
        if not lengths:
            raise AslRuntimeError(
                f"line {line}: 空の辞書の{name}は"
                "取り出せません"
            )
        if name == "longest_value_key":
            return max(lengths, key=lambda key: lengths[key])
        return min(lengths, key=lambda key: lengths[key])

    def _dict_expansion10_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 10（Phase 125）。抽出・変換・集計の
        # どれも元の辞書は変えず、新しい辞書・リストや値を
        # 返す。中身の値は参照で受け渡し、範囲外の指定や形の
        # 違う入力は行番号付き日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        items = list(target.items())
        if name in ("keys_at_least_value", "keys_at_most_value"):
            # 📖 keys_above_value / keys_below_value の対で、
            # しきい値と同じ値のキーも含める。対象は有限の
            # 数値だけの辞書で、並びは元の順のまま。
            threshold = values[1]
            if not _is_number(threshold) or not math.isfinite(
                threshold
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} のしきい値は"
                    "有限の数値で書いてください"
                )
            numbers = self._numeric_dict_values(target, line, name)
            if name == "keys_at_least_value":
                return [
                    key
                    for key, value in numbers.items()
                    if value >= threshold
                ]
            return [
                key
                for key, value in numbers.items()
                if value <= threshold
            ]
        if name == "center_entries":
            # 📖 center_elements と同じ流儀で、奇数個なら
            # 真ん中の 1 組、偶数個なら真ん中の 2 組を返す。
            if not items:
                raise AslRuntimeError(
                    f"line {line}: 空の辞書のcenter_entriesは"
                    "取り出せません"
                )
            middle = len(items) // 2
            if len(items) % 2:
                return dict(items[middle : middle + 1])
            return dict(items[middle - 1 : middle + 1])
        if name == "every_nth_entry":
            # 📖 every_nth と同じ流儀で、先頭の組から間隔
            # ごとに取り出す。間隔は 1 以上。
            step = self._require_integer(
                values[1], line, name, "間隔"
            )
            if step < 1:
                raise AslRuntimeError(
                    f"line {line}: every_nth_entry の間隔は "
                    "1 以上で書いてください"
                )
            return dict(items[::step])
        if name == "reverse_range_entries":
            # 📖 reverse_range と同じ流儀で、開始位置から
            # 終了位置の手前までの組だけを逆順にする。
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: reverse_range_entries の"
                    "開始位置は 0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: reverse_range_entries の"
                    "開始位置は終了位置以下で書いてください"
                )
            if end > len(items):
                raise AslRuntimeError(
                    f"line {line}: reverse_range_entries の"
                    f"終了位置 {end} は範囲外です"
                    f"（組は {len(items)} 個です）"
                )
            return dict(
                items[:start]
                + list(reversed(items[start:end]))
                + items[end:]
            )
        if name == "wrap_values":
            # 📖 文字列の値だけが対象で、前後に付けた新しい
            # 文字列にする。付ける文字列は空でもよい。
            prefix, suffix = values[1], values[2]
            if not isinstance(prefix, str):
                raise AslRuntimeError(
                    f"line {line}: wrap_values の前に付ける"
                    "文字列は文字列で書いてください"
                )
            if not isinstance(suffix, str):
                raise AslRuntimeError(
                    f"line {line}: wrap_values の後ろに付ける"
                    "文字列は文字列で書いてください"
                )
            result: dict[str, object] = {}
            for key, value in items:
                if not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: wrap_values のキー "
                        f"'{key}' の値は文字列で書いてください"
                    )
                result[key] = prefix + value + suffix
            return result
        if name == "average_value_length":
            # 📖 total_value_length と同じく、長さのある値
            # （文字列・リスト・辞書）だけが対象。空の辞書は
            # 平均を求められないので知らせる。
            if not items:
                raise AslRuntimeError(
                    f"line {line}: 空の辞書の平均は"
                    "求められません"
                )
            total = 0
            for key, value in items:
                if not isinstance(value, (str, list, dict)):
                    raise AslRuntimeError(
                        f"line {line}: average_value_length の"
                        f"キー '{key}' の値は文字列・リスト・"
                        "辞書で書いてください"
                    )
                total += len(value)
            return total / len(items)
        # 📖 negate_values / absolute_values /
        # reciprocal_values / count_positive_values /
        # count_negative_values / count_zero_values。
        # 対象は有限の数値だけの辞書。
        numbers = self._numeric_dict_values(target, line, name)
        if name == "count_positive_values":
            return sum(1 for value in numbers.values() if value > 0)
        if name == "count_negative_values":
            return sum(1 for value in numbers.values() if value < 0)
        if name == "count_zero_values":
            return sum(1 for value in numbers.values() if value == 0)
        converted: dict[str, object] = {}
        for key, value in numbers.items():
            if name == "negate_values":
                converted[key] = -value
            elif name == "absolute_values":
                converted[key] = abs(value)
            else:
                # 📖 0 の逆数は求められない。結果があふれたら
                # 知らせる（increment_values と同じ流儀）。
                if value == 0:
                    raise AslRuntimeError(
                        f"line {line}: reciprocal_values のキー "
                        f"'{key}' の値は 0 ではない数値で"
                        "書いてください"
                    )
                reciprocal = 1 / value
                if not math.isfinite(reciprocal):
                    raise AslRuntimeError(
                        f"line {line}: reciprocal_values の"
                        f"キー '{key}' の結果が大きすぎます"
                    )
                converted[key] = reciprocal
        return converted

    def _dict_expansion11_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 11（Phase 136）。抽出・変換・集計の
        # どれも元の辞書は変えず、新しい辞書・リストや値を
        # 返す。中身の値は参照で受け渡し、範囲外の指定や形の
        # 違う入力は行番号付き日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        items = list(target.items())
        if name in ("first_half_entries", "second_half_entries"):
            # 📖 first_half / second_half と同じ流儀で、
            # 奇数個では真ん中の組を前半に入れる。
            # 空の辞書はどちらも空の辞書。
            middle = (len(items) + 1) // 2
            if name == "first_half_entries":
                return dict(items[:middle])
            return dict(items[middle:])
        if name in ("even_index_entries", "odd_index_entries"):
            # 📖 位置は 0 始まり。偶数位置は先頭の組から、
            # 奇数位置は 2 番目の組から 1 つおきに取り出す。
            start = 0 if name == "even_index_entries" else 1
            return dict(items[start::2])
        if name in ("sort_range_entries", "rotate_range_entries"):
            # 📖 終了位置の組は範囲に含めない
            # （reverse_range_entries と同じ流儀）。
            # 空の範囲は写し。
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
            if end > len(items):
                raise AslRuntimeError(
                    f"line {line}: {name} の終了位置 {end} は"
                    f"範囲外です（組は {len(items)} 個です）"
                )
            segment = list(items[start:end])
            if name == "sort_range_entries":
                # 📖 範囲の中だけを値の小さい順に並び替える。
                # 同じ値では元の順のまま。対象は値が有限の
                # 数値だけか文字列だけの範囲。
                self._require_orderable_dict_values(
                    segment, line, name
                )
                segment.sort(key=lambda item: item[1])
            else:
                # 📖 正の数だけ左へ、負の数だけ右へ回す。
                # 範囲の長さで割った余りだけずらす。
                shift = self._require_integer(
                    values[3], line, name, "ずらす数"
                )
                if segment:
                    shift %= len(segment)
                    segment = segment[shift:] + segment[:shift]
            return dict(items[:start] + segment + items[end:])
        if name in ("keys_between_values", "count_values_between"):
            # 📖 下限から上限まで（両端を含む）に値が入る
            # キーとその件数。対象は有限の数値だけの辞書で、
            # 並びは元の順のまま。
            low, high = values[1], values[2]
            for bound in (low, high):
                if not _is_number(bound) or not math.isfinite(
                    bound
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の下限と上限は"
                        "有限の数値で書いてください"
                    )
            if low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は"
                    "上限以下で書いてください"
                )
            numbers = self._numeric_dict_values(target, line, name)
            keys = [
                key
                for key, value in numbers.items()
                if low <= value <= high
            ]
            if name == "keys_between_values":
                return keys
            return len(keys)
        if name in ("square_values", "sqrt_values", "sign_values"):
            # 📖 対象は有限の数値だけの辞書。2 乗は整数なら
            # 整数のまま、平方根は 0 以上の値だけ、符号は
            # 正なら 1、負なら -1、0 なら 0。
            numbers = self._numeric_dict_values(target, line, name)
            converted: dict[str, object] = {}
            for key, value in numbers.items():
                if name == "sign_values":
                    converted[key] = (
                        1 if value > 0 else -1 if value < 0 else 0
                    )
                elif name == "sqrt_values":
                    if value < 0:
                        raise AslRuntimeError(
                            f"line {line}: sqrt_values のキー "
                            f"'{key}' の値は 0 以上の数値で"
                            "書いてください"
                        )
                    converted[key] = math.sqrt(value)
                else:
                    try:
                        squared = value * value
                    except OverflowError:
                        raise AslRuntimeError(
                            f"line {line}: square_values のキー "
                            f"'{key}' の結果が大きすぎます"
                        ) from None
                    if isinstance(squared, float) and not (
                        math.isfinite(squared)
                    ):
                        raise AslRuntimeError(
                            f"line {line}: square_values のキー "
                            f"'{key}' の結果が大きすぎます"
                        )
                    converted[key] = squared
            return converted
        # 📖 remove_min_entry / remove_max_entry。値が最小・
        # 最大の組を 1 組だけ取り除く。同じ値が複数ある
        # 場合は最初に現れたものを取る。対象は値が有限の
        # 数値だけか文字列だけの辞書。
        if not items:
            raise AslRuntimeError(
                f"line {line}: 空の辞書には {name} "
                "できる組がありません"
            )
        self._require_orderable_dict_values(items, line, name)
        if name == "remove_min_entry":
            index = min(
                range(len(items)), key=lambda i: items[i][1]
            )
        else:
            index = max(
                range(len(items)), key=lambda i: items[i][1]
            )
        return dict(items[:index] + items[index + 1 :])

    def _dict_expansion12_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 12（Phase 147）。抽出・変換・集計の
        # どれも元の辞書は変えず、新しい辞書・リストや値を
        # 返す。範囲外の指定や形の違う入力は行番号付き
        # 日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        items = list(target.items())
        if name in (
            "first_third_entries",
            "middle_third_entries",
            "last_third_entries",
        ):
            # 📖 大きさの差は 1 組までで、余りは先の部分から
            # 順に多くする。組が 2 組以下では後の部分が空。
            base, extra = divmod(len(items), 3)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(3)
            ]
            starts = [0, sizes[0], sizes[0] + sizes[1]]
            index = (
                0
                if name == "first_third_entries"
                else 1
                if name == "middle_third_entries"
                else 2
            )
            return dict(
                items[starts[index] : starts[index] + sizes[index]]
            )
        if name in (
            "drop_smallest_entries",
            "drop_largest_entries",
            "keep_smallest_entries",
            "keep_largest_entries",
        ):
            # 📖 個数は 0 から組の個数まで。取り除いた残りは
            # 元の順、保持した組は小さい順・大きい順。
            # 同じ値では最初に現れた組を先に扱う。
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > len(items):
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は 0 から"
                    f" {len(items)} までで書いてください"
                )
            self._require_orderable_dict_values(items, line, name)
            order = sorted(
                range(len(items)),
                key=lambda index: items[index][1],
                reverse=name in (
                    "drop_largest_entries",
                    "keep_largest_entries",
                ),
            )
            # 📖 同じ値では元の順を保つため、大きい順でも
            # 安定な並び替えの結果を使う。
            chosen = set(order[:count])
            if name.startswith("keep_"):
                return dict(items[index] for index in order[:count])
            return dict(
                item
                for index, item in enumerate(items)
                if index not in chosen
            )
        if name == "adjacent_value_differences":
            # 📖 隣り合う数値の差の絶対値。組が 1 組以下なら
            # 空のリスト。対象は有限の数値だけの辞書。
            numbers = self._numeric_dict_values(target, line, name)
            ordered = list(numbers.values())
            differences: list[object] = []
            for before, after in zip(ordered, ordered[1:], strict=False):
                difference = abs(after - before)
                if isinstance(difference, float) and not (
                    math.isfinite(difference)
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                differences.append(difference)
            return differences
        if name == "reverse_sort_range_entries":
            # 📖 終了位置の組は範囲に含めない。範囲の中だけを
            # 値の大きい順に並び替え、同じ値では元の順。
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
            if end > len(items):
                raise AslRuntimeError(
                    f"line {line}: {name} の終了位置 {end} は"
                    f"範囲外です（組は {len(items)} 個です）"
                )
            segment = list(items[start:end])
            self._require_orderable_dict_values(segment, line, name)
            segment.sort(
                key=lambda item: item[1], reverse=True
            )
            return dict(items[:start] + segment + items[end:])
        # 📖 count_values_above / count_values_below /
        # entries_between_values / values_between_values。
        # 境界や下限・上限は値と同じ種類で、空の辞書では
        # 数値同士か文字列同士のどちらでもよい。
        bounds = values[1:]
        numeric_bounds = all(
            _is_number(bound) and math.isfinite(bound)
            for bound in bounds
        )
        string_bounds = all(
            isinstance(bound, str) for bound in bounds
        )
        if not (numeric_bounds or string_bounds):
            raise AslRuntimeError(
                f"line {line}: {name} の境界は有限の数値か"
                "文字列で書いてください"
            )
        self._require_orderable_dict_values(items, line, name)
        if items:
            values_are_numeric = _is_number(items[0][1])
            if values_are_numeric != numeric_bounds:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は値と"
                    "同じ種類で書いてください"
                )
        if name in ("count_values_above", "count_values_below"):
            bound = bounds[0]
            if name == "count_values_above":
                return sum(
                    1 for _, value in items if value > bound
                )
            return sum(1 for _, value in items if value < bound)
        low, high = bounds
        if low > high:
            raise AslRuntimeError(
                f"line {line}: {name} の下限は"
                "上限以下で書いてください"
            )
        selected = [
            item for item in items if low <= item[1] <= high
        ]
        if name == "entries_between_values":
            return dict(selected)
        return [value for _, value in selected]

    def _dict_expansion13_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 13（Phase 158）。抽出・集計のどれも
        # 元の辞書は変えず、新しい辞書・リストや値を返す。
        # 範囲外の指定や形の違う入力は行番号付き日本語
        # エラーにする。
        target = self._require_dict(values[0], line, name)
        items = list(target.items())
        if name in (
            "first_quarter_entries",
            "second_quarter_entries",
            "third_quarter_entries",
            "fourth_quarter_entries",
        ):
            # 📖 大きさの差は 1 組までで、余りは先の部分から
            # 順に多くする。組が 3 組以下では後の部分が空に
            # なることがある。
            base, extra = divmod(len(items), 4)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(4)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = (
                "first_quarter_entries",
                "second_quarter_entries",
                "third_quarter_entries",
                "fourth_quarter_entries",
            ).index(name)
            start = starts[index]
            return dict(items[start : start + sizes[index]])
        if name == "adjacent_value_averages":
            # 📖 隣り合う数値の平均。対象は有限の数値だけの
            # 辞書で、合計は math.fsum 経由で求め、版に
            # よらず同じ結果にする。組が 1 組以下なら空の
            # リスト。
            numbers = self._numeric_dict_values(target, line, name)
            ordered = list(numbers.values())
            averages: list[object] = []
            for before, after in zip(ordered, ordered[1:], strict=False):
                try:
                    value = (
                        self._sum_statistic([before, after]) / 2
                    )
                except OverflowError:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    ) from None
                if isinstance(value, float) and not (
                    math.isfinite(value)
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果が"
                        "大きすぎます"
                    )
                averages.append(value)
            return averages
        if name in (
            "adjacent_value_maxima",
            "adjacent_value_minima",
        ):
            # 📖 隣り合う値の大きい方・小さい方。組が 1 組
            # 以下なら空のリスト。
            self._require_orderable_dict_values(items, line, name)
            ordered = [value for _, value in items]
            pick = (
                max if name == "adjacent_value_maxima" else min
            )
            return [
                pick(before, after)
                for before, after in zip(ordered, ordered[1:], strict=False)
            ]
        # 📖 count_values_at_least / count_values_at_most /
        # entries_above_values / entries_below_values /
        # values_above_values / values_below_values。
        # 境界は値と同じ種類で、空の辞書では数値同士か
        # 文字列同士のどちらでもよい。
        bound = values[1]
        numeric_bound = _is_number(bound) and math.isfinite(bound)
        string_bound = isinstance(bound, str)
        if not (numeric_bound or string_bound):
            raise AslRuntimeError(
                f"line {line}: {name} の境界は有限の数値か"
                "文字列で書いてください"
            )
        self._require_orderable_dict_values(items, line, name)
        if items:
            values_are_numeric = _is_number(items[0][1])
            if values_are_numeric != numeric_bound:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は値と"
                    "同じ種類で書いてください"
                )
        if name == "count_values_at_least":
            # 📖 境界以上の値の件数（境界そのものも数える）。
            return sum(
                1 for _, value in items if value >= bound
            )
        if name == "count_values_at_most":
            # 📖 境界以下の値の件数（境界そのものも数える）。
            return sum(
                1 for _, value in items if value <= bound
            )
        if name in ("entries_above_values", "values_above_values"):
            # 📖 境界より厳密に大きい値の組・値を、現れた
            # 順に返す。
            selected = [
                item for item in items if item[1] > bound
            ]
        else:
            # 📖 境界より厳密に小さい値の組・値を、現れた
            # 順に返す。
            selected = [
                item for item in items if item[1] < bound
            ]
        if name.startswith("entries_"):
            return dict(selected)
        return [value for _, value in selected]

    @staticmethod
    def _require_orderable_dict_values(
        items: list[tuple[str, object]], line: int, name: str
    ) -> None:
        # 📖 値の順番を決められるのは、値が有限の数値だけか
        # 文字列だけの組（sort_dict_by_value と同じ）。
        # 真偽値や混ざった型は知らせる。
        values = [value for _, value in items]
        if not (
            all(
                _is_number(value) and math.isfinite(value)
                for value in values
            )
            or all(isinstance(value, str) for value in values)
        ):
            raise AslRuntimeError(
                f"line {line}: {name} できるのは"
                "値が有限の数値だけか文字列だけの辞書です"
            )

    @staticmethod
    def _round_dict_value(
        value: int | float, digits: int, line: int
    ) -> int | float:
        # 📖 round_to と同じ決まりで 1 つの値を丸める。
        if isinstance(value, int) and digits >= 0:
            return value
        decimal_value = (
            Decimal(value)
            if isinstance(value, int)
            else Decimal(str(value))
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
                f"line {line}: round_values の結果が"
                "大きすぎます"
            )
        return result

    def _map_keys_builtin(
        self, target: dict, operation: object, line: int
    ) -> dict[str, object]:
        # 📖 キーの変換は map_values と同じく名前で指定する。
        # 変換後のキーが空になったり重なったりしたら、黙って
        # 上書きせず知らせる。並びは元の位置のまま。
        if operation not in ("upper", "lower", "trim"):
            raise AslRuntimeError(
                f"line {line}: map_keys の変換は \"upper\" / "
                "\"lower\" / \"trim\" のどれかで書いてください"
            )
        result: dict[str, object] = {}
        for key, value in target.items():
            if operation == "upper":
                new_key = key.upper()
            elif operation == "lower":
                new_key = key.lower()
            else:
                new_key = key.strip()
            if not new_key:
                raise AslRuntimeError(
                    f"line {line}: map_keys のキー '{key}' は"
                    "変換すると空になります"
                )
            if new_key in result:
                raise AslRuntimeError(
                    f"line {line}: map_keys の新しいキー "
                    f"'{new_key}' が重なっています"
                )
            result[new_key] = value
        return result

    @staticmethod
    def _unflatten_dict(
        target: dict, separator: str, line: int
    ) -> dict[str, object]:
        # 📖 flatten_dict の逆向き。区切りでキーを分けて入れ子
        # に戻す。空の部分、値と入れ子の衝突、重なりは知らせる。
        result: dict[str, object] = {}
        created: set[int] = set()
        for key, value in target.items():
            parts = key.split(separator)
            if any(not part for part in parts):
                raise AslRuntimeError(
                    f"line {line}: unflatten_dict のキー "
                    f"'{key}' に空の部分があります"
                )
            current = result
            for part in parts[:-1]:
                existing = current.get(part)
                if part not in current:
                    nested: dict[str, object] = {}
                    current[part] = nested
                    created.add(id(nested))
                    current = nested
                elif isinstance(existing, dict) and (
                    id(existing) in created
                ):
                    current = existing
                else:
                    raise AslRuntimeError(
                        f"line {line}: unflatten_dict のキー "
                        f"'{key}' が他のキーと衝突しています"
                    )
            last = parts[-1]
            if last in current:
                raise AslRuntimeError(
                    f"line {line}: unflatten_dict のキー "
                    f"'{key}' が他のキーと衝突しています"
                )
            current[last] = value
        return result

    def _ranked_entries_builtin(
        self, name: str, target: dict, count_value: object, line: int
    ) -> list[dict[str, object]]:
        # 📖 上位・下位の組は min_entry / max_entry と同じく、
        # 数値だけ・文字列だけの辞書が対象。同点は元の順の
        # まま、個数が要素数より多ければある分だけ返す。
        count = self._require_integer(count_value, line, name, "個数")
        if count < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の個数は "
                "0 以上で書いてください"
            )
        if count == 0 or not target:
            return []
        kinds = {
            "数値" if _is_number(value) else "文字列"
            for value in target.values()
            if _is_number(value) or isinstance(value, str)
        }
        if len(kinds) != 1 or any(
            not (_is_number(value) or isinstance(value, str))
            for value in target.values()
        ):
            raise AslRuntimeError(
                f"line {line}: {name} できるのは"
                "値が数値だけ・文字列だけの辞書です"
            )
        if kinds == {"数値"} and any(
            not math.isfinite(value)
            for value in target.values()
            if _is_number(value)
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の値は"
                "有限の数値で書いてください"
            )
        ordered = sorted(
            target.items(),
            key=lambda item: item[1],
            reverse=name == "top_entries",
        )
        return [
            {"key": key, "value": value}
            for key, value in ordered[:count]
        ]

    @staticmethod
    def _require_path_keys(
        name: str, path: object, line: int
    ) -> list[str]:
        # 📖 パスの形は get_path と同じ決まりで確かめる。
        if not isinstance(path, list) or not path:
            raise AslRuntimeError(
                f"line {line}: {name} のパスは空でない文字列の"
                "リストで書いてください"
            )
        for index, key in enumerate(path, start=1):
            if not isinstance(key, str):
                raise AslRuntimeError(
                    f"line {line}: {name} のパスの {index} 番目は"
                    "文字列で書いてください"
                )
        return list(path)

    def _set_path_dict(
        self,
        target: dict,
        path: list[str],
        value: object,
        line: int,
    ) -> dict[str, object]:
        # 📖 パスの途中が無ければ辞書を作りながら進む。途中が
        # 辞書でない値なら黙って上書きせず知らせる。元の辞書は
        # 変えず、たどった場所だけを写し替える。
        result = dict(target)
        key = path[0]
        if len(path) == 1:
            result[key] = value
            return result
        existing = target.get(key)
        if key not in target:
            existing = {}
        elif not isinstance(existing, dict):
            raise AslRuntimeError(
                f"line {line}: set_path のキー '{key}' の"
                "手前は辞書ではありません"
            )
        result[key] = self._set_path_dict(
            existing, path[1:], value, line
        )
        return result

    def _remove_path_dict(
        self, target: dict, path: list[str], line: int
    ) -> dict[str, object]:
        # 📖 パスの先のキーを取り除いた新しい辞書を返す。無い
        # キー・辞書でない途中は知らせ、空になった親は残す。
        key = path[0]
        if key not in target:
            raise AslRuntimeError(
                f"line {line}: キー '{key}' は辞書にありません"
                f"{_suggestion(key, target)}"
            )
        result = dict(target)
        if len(path) == 1:
            del result[key]
            return result
        existing = target[key]
        if not isinstance(existing, dict):
            raise AslRuntimeError(
                f"line {line}: remove_path のキー '{path[1]}' の"
                "手前は辞書ではありません"
            )
        result[key] = self._remove_path_dict(
            existing, path[1:], line
        )
        return result

    @staticmethod
    def _numeric_dict_values(
        target: dict, line: int, name: str
    ) -> dict[str, int | float]:
        # 📖 集計と倍率変換は有限の数値だけが対象。真偽値は
        # 数値として扱わず、どのキーか分かる形で知らせる。
        numbers: dict[str, int | float] = {}
        for key, value in target.items():
            if not _is_number(value) or not math.isfinite(value):
                raise AslRuntimeError(
                    f"line {line}: {name} のキー '{key}' の値は"
                    "有限の数値で書いてください"
                )
            numbers[key] = value
        return numbers

    def _extreme_entry_builtin(
        self, name: str, target: dict, line: int
    ) -> dict[str, object]:
        # 📖 最小・最大の組は sort_dict_by_value と同じく、
        # 数値だけ・文字列だけの辞書が対象。同点は先に
        # 現れたキーを返し、空の辞書は知らせる。
        if not target:
            raise AslRuntimeError(
                f"line {line}: 空の辞書の{name}は"
                "取り出せません"
            )
        kinds = {
            "数値" if _is_number(value) else "文字列"
            for value in target.values()
            if _is_number(value) or isinstance(value, str)
        }
        if len(kinds) != 1 or any(
            not (_is_number(value) or isinstance(value, str))
            for value in target.values()
        ):
            raise AslRuntimeError(
                f"line {line}: {name} できるのは"
                "値が数値だけ・文字列だけの辞書です"
            )
        if kinds == {"数値"} and any(
            not math.isfinite(value)
            for value in target.values()
            if _is_number(value)
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の値は"
                "有限の数値で書いてください"
            )
        pick = min if name == "min_entry" else max
        key, value = pick(
            target.items(), key=lambda item: item[1]
        )
        return {"key": key, "value": value}

    def _deep_merge_dicts(
        self, target: dict, other: dict
    ) -> dict[str, object]:
        # 📖 両方とも辞書のキーは中まで結合し、それ以外は
        # 右側の値にする。並びは merge_dicts と同じく左の
        # 順のまま、新しいキーが後ろに付く。
        result: dict[str, object] = {}
        for key, value in target.items():
            if key not in other:
                result[key] = value
            elif isinstance(value, dict) and isinstance(
                other[key], dict
            ):
                result[key] = self._deep_merge_dicts(
                    value, other[key]
                )
            else:
                result[key] = other[key]
        for key, value in other.items():
            if key not in target:
                result[key] = value
        return result

    def _flatten_dict_into(
        self,
        target: dict,
        prefix: str,
        separator: str,
        result: dict[str, object],
        line: int,
    ) -> None:
        # 📖 入れ子の辞書を区切りでつないだキーに平ら化する。
        # 空の辞書とリストは値のまま残し、平ら化したキーが
        # 重なったら黙って上書きせず知らせる。
        for key, value in target.items():
            flat_key = prefix + key if not prefix else (
                prefix + separator + key
            )
            if isinstance(value, dict) and value:
                self._flatten_dict_into(
                    value, flat_key, separator, result, line
                )
            elif flat_key in result:
                raise AslRuntimeError(
                    f"line {line}: flatten_dict のキー "
                    f"'{flat_key}' が重なっています"
                )
            else:
                result[flat_key] = value
