# 📖 辞書の拡充（前半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import math

from ._evaluator_common import AslRuntimeError, _is_number
from .suggestions import suggestion as _suggestion


class _DictMixin:
    """📖 辞書の拡充（前半）。Evaluator のミックスインとして使う。"""

    def _dict_expansion_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 結合は辞書同士の + と同じで、同じキーは右側の値に
        # なり、並びは左の順のまま新しいキーが後ろに付く。
        target = self._require_dict(values[0], line, name)
        if name == "merge_dicts":
            other = self._require_dict(values[1], line, name)
            return {**target, **other}
        if name == "get_or":
            key = self._require_key(values[1], line, name)
            return target[key] if key in target else values[2]
        if name == "entries":
            # 📖 tally / group_by と同じく、組は key / value の
            # 辞書で表す（入れた順のまま）。
            return [
                {"key": key, "value": value}
                for key, value in target.items()
            ]
        # 📖 pick は指定したキーだけを、指定した順に残す。
        # omit は指定したキーだけを取り除き、元の並びを保つ。
        # 重なった指定は 1 回分として扱う。無いキーは書き間違い
        # として知らせる（remove と同じ流儀）。
        wanted = self._require_key_list(values[1], line, name)
        for key in wanted:
            if key not in target:
                raise AslRuntimeError(
                    f"line {line}: キー '{key}' は辞書にありません"
                    f"{_suggestion(key, target)}"
                )
        if name == "pick":
            return {key: target[key] for key in wanted}
        omitted = set(wanted)
        return {
            key: value
            for key, value in target.items()
            if key not in omitted
        }

    def _from_entries_builtin(
        self, value: object, line: int
    ) -> dict[str, object]:
        # 📖 entries の逆向き。要素は key / value だけを持つ
        # 辞書で、キーは文字列。重なったキーは黙って上書きせず
        # 知らせる（entries から戻すときに組を失わないため）。
        entries = self._require_list(value, line, "from_entries")
        result: dict[str, object] = {}
        for index, entry in enumerate(entries, start=1):
            if not isinstance(entry, dict):
                raise AslRuntimeError(
                    f"line {line}: from_entries の {index} 番目は"
                    "辞書で書いてください"
                )
            if set(entry) != {"key", "value"}:
                raise AslRuntimeError(
                    f"line {line}: from_entries の {index} 番目は"
                    "key と value だけを持つ辞書で書いてください"
                )
            key = entry["key"]
            if not isinstance(key, str):
                raise AslRuntimeError(
                    f"line {line}: from_entries の {index} 番目の"
                    "key は文字列で書いてください"
                )
            if key in result:
                raise AslRuntimeError(
                    f"line {line}: from_entries のキー '{key}' が"
                    "重なっています"
                )
            result[key] = entry["value"]
        return result

    @staticmethod
    def _require_key_list(
        value: object, line: int, name: str
    ) -> list[str]:
        # 📖 pick / omit のキーの指定は文字列のリストで書く。
        # 重なった指定は最初の 1 回だけを残す。
        if not isinstance(value, list):
            raise AslRuntimeError(
                f"line {line}: {name} のキーは"
                "文字列のリストで書いてください"
            )
        keys: list[str] = []
        for index, key in enumerate(value, start=1):
            if not isinstance(key, str):
                raise AslRuntimeError(
                    f"line {line}: {name} のキーの {index} 番目は"
                    "文字列で書いてください"
                )
            if key not in keys:
                keys.append(key)
        return keys

    def _dict_expansion2_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 2（Phase 37）。どれも元の辞書は変えず、
        # 新しい辞書・リストや値を返す。中身の値は添字で取り
        # 出すのと同じく参照で受け渡す。形の違う入力は黙って
        # 飛ばさず、行番号付き日本語エラーにする。
        if name == "zip_dict":
            return self._zip_dict_builtin(values, line)
        target = self._require_dict(values[0], line, name)
        if name == "map_values":
            return self._map_values_builtin(target, values[1], line)
        if name == "filter_type":
            return self._filter_type_builtin(target, values[1], line)
        if name in ("keep_value", "drop_value", "has_value",
                    "keys_with_value"):
            # 📖 値の比べ方は == と同じ（入れ子は中身で比べ、
            # 1 と 1.0 は同じ、1 と true は別）。
            matched = [
                key
                for key, value in target.items()
                if self._equal(value, values[1], set())
            ]
            if name == "has_value":
                return bool(matched)
            if name == "keys_with_value":
                return matched
            if name == "keep_value":
                return {key: target[key] for key in matched}
            matched_set = set(matched)
            return {
                key: value
                for key, value in target.items()
                if key not in matched_set
            }
        if name == "invert_dict":
            inverted: dict[str, object] = {}
            for key, value in target.items():
                if not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: invert_dict のキー '{key}' の"
                        "値は文字列で書いてください"
                    )
                if value in inverted:
                    raise AslRuntimeError(
                        f"line {line}: invert_dict の値 '{value}' が"
                        "重なっています"
                    )
                inverted[value] = key
            return inverted
        if name == "rename_keys":
            return self._rename_keys_builtin(target, values[1], line)
        if name == "fill_defaults":
            defaults = self._require_dict(values[1], line, name)
            # 📖 既にあるキーはそのまま、無いキーだけを既定値で
            # 埋める。並びは元の順のまま、埋めたキーは既定値の
            # 辞書の順で後ろに付く。
            result = dict(target)
            for key, value in defaults.items():
                if key not in result:
                    result[key] = value
            return result
        if name in ("get_path", "get_path_or"):
            return self._get_path_builtin(name, target, values, line)
        # 📖 sort_dict_by_key / sort_dict_by_value。向きは
        # sort と同じく省略・"asc" が小さい順、"desc" が
        # 大きい順。同じ値の並びは元の順のまま。
        descending = self._sort_descending(values, line, name)
        if name == "sort_dict_by_key":
            ordered = sorted(
                target.items(),
                key=lambda item: item[0],
                reverse=descending,
            )
            return dict(ordered)
        kinds = {
            "数値" if _is_number(value) else "文字列"
            for value in target.values()
            if _is_number(value) or isinstance(value, str)
        }
        if target and (
            len(kinds) != 1
            or any(
                not (_is_number(value) or isinstance(value, str))
                for value in target.values()
            )
        ):
            raise AslRuntimeError(
                f"line {line}: sort_dict_by_value できるのは"
                "値が数値だけ・文字列だけの辞書です"
            )
        if kinds == {"数値"} and any(
            not math.isfinite(value)
            for value in target.values()
            if _is_number(value)
        ):
            raise AslRuntimeError(
                f"line {line}: sort_dict_by_value の値は"
                "有限の数値で書いてください"
            )
        ordered = sorted(
            target.items(),
            key=lambda item: item[1],
            reverse=descending,
        )
        return dict(ordered)

    @staticmethod
    def _sort_descending(
        values: list[object], line: int, name: str
    ) -> bool:
        # 📖 向きの指定は sort と同じ綴りだけを受け付ける。
        if len(values) == 1:
            return False
        direction = values[1]
        if direction == "asc":
            return False
        if direction == "desc":
            return True
        raise AslRuntimeError(
            f"line {line}: {name} の向きは \"asc\" か \"desc\" で"
            "書いてください"
        )

    def _map_values_builtin(
        self, target: dict, operation: object, line: int
    ) -> dict[str, object]:
        # 📖 値の変換は名前で指定する（レシピは値として渡せ
        # ないため）。text / number は同名の組み込みと同じ変換、
        # upper / lower / trim は文字列だけが対象。変換できない
        # 値は、どのキーか分かる形で知らせる。
        if operation not in ("text", "number", "upper", "lower",
                             "trim"):
            raise AslRuntimeError(
                f"line {line}: map_values の変換は \"text\" / "
                "\"number\" / \"upper\" / \"lower\" / \"trim\" の"
                "どれかで書いてください"
            )
        result: dict[str, object] = {}
        for key, value in target.items():
            if operation == "text":
                result[key] = self._display(value)
            elif operation == "number":
                try:
                    result[key] = self._to_number(value, line)
                except AslRuntimeError:
                    raise AslRuntimeError(
                        f"line {line}: map_values のキー '{key}' の"
                        "値を数値に変換できません"
                    ) from None
            else:
                if not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: map_values のキー '{key}' の"
                        "値は文字列で書いてください"
                    )
                if operation == "upper":
                    result[key] = value.upper()
                elif operation == "lower":
                    result[key] = value.lower()
                else:
                    result[key] = value.strip()
        return result

    def _filter_type_builtin(
        self, target: dict, type_name: object, line: int
    ) -> dict[str, object]:
        # 📖 型の名前は type_of が返す日本語の名前で指定する。
        if type_name not in ("数値", "文字列", "真偽値", "リスト",
                             "辞書"):
            raise AslRuntimeError(
                f"line {line}: filter_type の型は \"数値\" / "
                "\"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" の"
                "どれかで書いてください"
            )
        return {
            key: value
            for key, value in target.items()
            if self._type_builtin("type_of", value) == type_name
        }

    def _rename_keys_builtin(
        self, target: dict, mapping_value: object, line: int
    ) -> dict[str, object]:
        # 📖 改名の指定は「元のキー: 新しいキー」の辞書で書く。
        # 無いキー、文字列でない新しいキー、改名先の重なりは
        # 黙って上書きせず知らせる。並びは元の位置のまま。
        mapping = self._require_dict(mapping_value, line, "rename_keys")
        for old_key, new_key in mapping.items():
            if old_key not in target:
                raise AslRuntimeError(
                    f"line {line}: キー '{old_key}' は辞書にありません"
                    f"{_suggestion(old_key, target)}"
                )
            if not isinstance(new_key, str):
                raise AslRuntimeError(
                    f"line {line}: rename_keys のキー '{old_key}' の"
                    "新しい名前は文字列で書いてください"
                )
        result: dict[str, object] = {}
        for key, value in target.items():
            new_key = mapping.get(key, key)
            if new_key in result:
                raise AslRuntimeError(
                    f"line {line}: rename_keys の新しいキー "
                    f"'{new_key}' が重なっています"
                )
            result[new_key] = value
        return result

    def _get_path_builtin(
        self,
        name: str,
        target: dict,
        values: list[object],
        line: int,
    ) -> object:
        # 📖 入れ子の辞書を、キーのリストの順にたどる。
        # get_path は無いキー・辞書でない途中の値で知らせ、
        # get_path_or はその場合に既定値を返す。パスの形の
        # 誤り（空・文字列でない要素）はどちらも知らせる。
        path = values[1]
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
        current: object = target
        for key in path:
            if not isinstance(current, dict) or key not in current:
                if name == "get_path_or":
                    return values[2]
                if not isinstance(current, dict):
                    raise AslRuntimeError(
                        f"line {line}: {name} のキー '{key}' の"
                        "手前は辞書ではありません"
                    )
                raise AslRuntimeError(
                    f"line {line}: キー '{key}' は辞書にありません"
                    f"{_suggestion(key, target)}"
                )
            current = current[key]
        return current

    def _zip_dict_builtin(
        self, values: list[object], line: int
    ) -> dict[str, object]:
        # 📖 キーのリストと値のリストを対応付けて辞書を作る。
        # 長さの違いとキーの重なりは、黙って切り捨て・上書き
        # せず知らせる（zip_lists / from_entries と同じ流儀）。
        keys = values[0]
        items = self._require_list(values[1], line, "zip_dict")
        if not isinstance(keys, list):
            raise AslRuntimeError(
                f"line {line}: zip_dict のキーは"
                "文字列のリストで書いてください"
            )
        for index, key in enumerate(keys, start=1):
            if not isinstance(key, str):
                raise AslRuntimeError(
                    f"line {line}: zip_dict のキーの {index} 番目は"
                    "文字列で書いてください"
                )
        if len(keys) != len(items):
            raise AslRuntimeError(
                f"line {line}: zip_dict のキーと値は同じ長さで"
                f"書いてください（{len(keys)} 個と "
                f"{len(items)} 個です）"
            )
        result: dict[str, object] = {}
        for key, value in zip(keys, items, strict=True):
            if key in result:
                raise AslRuntimeError(
                    f"line {line}: zip_dict のキー '{key}' が"
                    "重なっています"
                )
            result[key] = value
        return result

    def _dict_expansion3_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 3（Phase 48）。集計・比較・変換のどれも
        # 元の辞書は変えず、新しい辞書・リストや値を返す。
        # 中身の値は参照で受け渡し、形の違う入力は行番号付き
        # 日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        if name in ("sum_values", "average_values", "scale_values"):
            numbers = self._numeric_dict_values(target, line, name)
            if name == "sum_values":
                return self._sum_statistic(numbers.values())
            if name == "average_values":
                if not numbers:
                    raise AslRuntimeError(
                        f"line {line}: 空の辞書の平均は"
                        "求められません"
                    )
                return self._sum_statistic(numbers.values()) / len(numbers)
            factor = values[1]
            if not _is_number(factor) or not math.isfinite(factor):
                raise AslRuntimeError(
                    f"line {line}: scale_values の倍率は"
                    "有限の数値で書いてください"
                )
            return {
                key: value * factor
                for key, value in numbers.items()
            }
        if name in ("min_entry", "max_entry"):
            return self._extreme_entry_builtin(name, target, line)
        if name == "type_counts":
            counts: dict[str, int] = {}
            for value in target.values():
                type_name = self._type_builtin("type_of", value)
                counts[type_name] = counts.get(type_name, 0) + 1
            return counts
        if name in ("common_keys", "diff_keys", "changed_keys",
                    "deep_merge"):
            other = self._require_dict(values[1], line, name)
            if name == "common_keys":
                return [key for key in target if key in other]
            if name == "diff_keys":
                return [key for key in target if key not in other]
            if name == "changed_keys":
                return [
                    key
                    for key, value in target.items()
                    if key in other
                    and not self._equal(value, other[key], set())
                ]
            return self._deep_merge_dicts(target, other)
        if name == "flatten_dict":
            separator = values[1] if len(values) == 2 else "."
            if not isinstance(separator, str) or not separator:
                raise AslRuntimeError(
                    f"line {line}: flatten_dict の区切りは"
                    "空でない文字列で書いてください"
                )
            result: dict[str, object] = {}
            self._flatten_dict_into(
                target, "", separator, result, line
            )
            return result
        prefix = values[1]
        if not isinstance(prefix, str):
            raise AslRuntimeError(
                f"line {line}: prefix_keys の接頭辞は"
                "文字列で書いてください"
            )
        return {
            prefix + key: value for key, value in target.items()
        }

    def _dict_expansion4_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 4（Phase 59）。変換・集計・検索のどれも
        # 元の辞書は変えず、新しい辞書・リストや値を返す。
        # 中身の値は参照で受け渡し、形の違う入力は行番号付き
        # 日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        if name == "map_keys":
            return self._map_keys_builtin(target, values[1], line)
        if name in ("suffix_keys", "strip_key_prefix"):
            affix = values[1]
            label = "接尾辞" if name == "suffix_keys" else "接頭辞"
            if not isinstance(affix, str):
                raise AslRuntimeError(
                    f"line {line}: {name} の{label}は"
                    "文字列で書いてください"
                )
            result: dict[str, object] = {}
            for key, value in target.items():
                if name == "suffix_keys":
                    new_key = key + affix
                elif affix and key.startswith(affix):
                    new_key = key[len(affix):]
                    if not new_key:
                        raise AslRuntimeError(
                            f"line {line}: strip_key_prefix のキー "
                            f"'{key}' は接頭辞だけのキーです"
                        )
                else:
                    new_key = key
                if new_key in result:
                    raise AslRuntimeError(
                        f"line {line}: {name} の新しいキー "
                        f"'{new_key}' が重なっています"
                    )
                result[new_key] = value
            return result
        if name == "unflatten_dict":
            separator = values[1] if len(values) == 2 else "."
            if not isinstance(separator, str) or not separator:
                raise AslRuntimeError(
                    f"line {line}: unflatten_dict の区切りは"
                    "空でない文字列で書いてください"
                )
            return self._unflatten_dict(target, separator, line)
        if name == "value_counts":
            counts: dict[str, int] = {}
            for key, value in target.items():
                if not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: value_counts のキー "
                        f"'{key}' の値は文字列で書いてください"
                    )
                counts[value] = counts.get(value, 0) + 1
            return counts
        if name in ("median_values", "product_values"):
            numbers = self._numeric_dict_values(target, line, name)
            if name == "product_values":
                product: int | float = 1
                for value in numbers.values():
                    product *= value
                if isinstance(product, float) and not math.isfinite(
                    product
                ):
                    raise AslRuntimeError(
                        f"line {line}: product_values の結果が"
                        "大きすぎます"
                    )
                return product
            if not numbers:
                raise AslRuntimeError(
                    f"line {line}: 空の辞書の中央値は"
                    "求められません"
                )
            ordered = sorted(numbers.values())
            middle = len(ordered) // 2
            if len(ordered) % 2:
                return ordered[middle]
            return (ordered[middle - 1] + ordered[middle]) / 2
        if name in ("top_entries", "bottom_entries"):
            return self._ranked_entries_builtin(
                name, target, values[1], line
            )
        if name in ("has_path", "set_path", "remove_path"):
            path = self._require_path_keys(name, values[1], line)
            if name == "has_path":
                current: object = target
                for key in path:
                    if not isinstance(current, dict) or (
                        key not in current
                    ):
                        return False
                    current = current[key]
                return True
            if name == "set_path":
                return self._set_path_dict(
                    target, path, values[2], line
                )
            return self._remove_path_dict(target, path, line)
        other = self._require_dict(values[1], line, name)
        return {
            "added": [key for key in other if key not in target],
            "removed": [key for key in target if key not in other],
            "changed": [
                key
                for key, value in target.items()
                if key in other
                and not self._equal(value, other[key], set())
            ],
        }

    def _dict_expansion5_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 5（Phase 70）。変換・抽出・集計のどれも
        # 元の辞書は変えず、新しい辞書・リストや値を返す。
        # 中身の値は参照で受け渡し、形の違う入力は行番号付き
        # 日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        if name == "reverse_dict":
            return dict(reversed(list(target.items())))
        if name in ("take_entries", "drop_entries"):
            # 📖 個数は take / drop / top_entries と同じく、
            # 要素数より多く指定したらある分だけを返す。
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は "
                    "0 以上で書いてください"
                )
            items = list(target.items())
            if name == "take_entries":
                return dict(items[:count])
            return dict(items[count:])
        if name in (
            "filter_key_prefix",
            "filter_key_suffix",
            "strip_key_suffix",
        ):
            affix = values[1]
            label = (
                "接頭辞" if name == "filter_key_prefix" else "接尾辞"
            )
            if not isinstance(affix, str):
                raise AslRuntimeError(
                    f"line {line}: {name} の{label}は"
                    "文字列で書いてください"
                )
            result: dict[str, object] = {}
            for key, value in target.items():
                if name == "filter_key_prefix":
                    if key.startswith(affix):
                        result[key] = value
                elif name == "filter_key_suffix":
                    if key.endswith(affix):
                        result[key] = value
                else:
                    # 📖 strip_key_prefix の対。接尾辞で終わる
                    # キーだけを短くし、空になるキーと重なりは
                    # 黙って上書きせず知らせる。
                    if affix and key.endswith(affix):
                        new_key = key[: -len(affix)]
                        if not new_key:
                            raise AslRuntimeError(
                                f"line {line}: strip_key_suffix "
                                f"のキー '{key}' は接尾辞だけの"
                                "キーです"
                            )
                    else:
                        new_key = key
                    if new_key in result:
                        raise AslRuntimeError(
                            f"line {line}: strip_key_suffix の"
                            f"新しいキー '{new_key}' が"
                            "重なっています"
                        )
                    result[new_key] = value
            return result
        if name == "keys_by_value":
            # 📖 value_counts のキー版。値は文字列だけが対象で、
            # 値の並びは最初に現れた順、キーの並びは元の順。
            grouped: dict[str, list[str]] = {}
            for key, value in target.items():
                if not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: keys_by_value のキー "
                        f"'{key}' の値は文字列で書いてください"
                    )
                grouped.setdefault(value, []).append(key)
            return grouped
        if name in ("add_dicts", "subtract_dicts"):
            # 📖 両方とも有限の数値だけの辞書が対象。片方に
            # しかないキーは、もう片方を 0 として計算する。
            # 並びは左の順のまま、右だけのキーが後ろに付く。
            left = self._numeric_dict_values(target, line, name)
            other = self._require_dict(values[1], line, name)
            right = self._numeric_dict_values(other, line, name)
            result = {}
            for key in [*left, *(k for k in right if k not in left)]:
                if name == "add_dicts":
                    total = left.get(key, 0) + right.get(key, 0)
                else:
                    total = left.get(key, 0) - right.get(key, 0)
                if isinstance(total, float) and not math.isfinite(
                    total
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} のキー '{key}' の"
                        "結果が大きすぎます"
                    )
                result[key] = total
            return result
        numbers = self._numeric_dict_values(target, line, name)
        if name == "normalize_values":
            # 📖 合計が 1 になる割合に直す。負の値と合計 0 は
            # 割合として読めないため知らせる。
            if not numbers:
                raise AslRuntimeError(
                    f"line {line}: 空の辞書は割合に直せません"
                )
            for key, value in numbers.items():
                if value < 0:
                    raise AslRuntimeError(
                        f"line {line}: normalize_values のキー "
                        f"'{key}' の値は 0 以上で書いてください"
                    )
            total = self._sum_statistic(numbers.values())
            if not math.isfinite(total):
                raise AslRuntimeError(
                    f"line {line}: normalize_values の合計が"
                    "大きすぎます"
                )
            if total == 0:
                raise AslRuntimeError(
                    f"line {line}: 合計が 0 の辞書は"
                    "割合に直せません"
                )
            return {
                key: value / total
                for key, value in numbers.items()
            }
        if not numbers:
            labels = {
                "range_values": "値の幅",
                "variance_values": "分散",
                "stddev_values": "標準偏差",
            }
            raise AslRuntimeError(
                f"line {line}: 空の辞書の{labels[name]}は"
                "求められません"
            )
        if name == "range_values":
            width = max(numbers.values()) - min(numbers.values())
            if isinstance(width, float) and not math.isfinite(width):
                raise AslRuntimeError(
                    f"line {line}: range_values の結果が"
                    "大きすぎます"
                )
            return width
        # 📖 分散は母分散（平均との差の二乗の平均）で、
        # 標準偏差はその平方根。要素が 1 個ならどちらも 0。
        mean = self._sum_statistic(numbers.values()) / len(numbers)
        variance = self._sum_statistic(
            (value - mean) ** 2 for value in numbers.values()
        ) / len(numbers)
        if not math.isfinite(variance):
            raise AslRuntimeError(
                f"line {line}: {name} の結果が大きすぎます"
            )
        if name == "variance_values":
            return variance
        return math.sqrt(variance)

    def _dict_expansion6_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 6（Phase 81）。変換・抽出・集計のどれも
        # 元の辞書は変えず、新しい辞書・リストや値を返す。
        # 中身の値は参照で受け渡し、形の違う入力は行番号付き
        # 日本語エラーにする。
        if name == "dict_from_keys":
            # 📖 キーは文字列のリストで、重なりは黙って上書き
            # せず知らせる。既定値は中身も含めて参照で受け渡す。
            keys = values[0]
            if not isinstance(keys, list):
                raise AslRuntimeError(
                    f"line {line}: dict_from_keys のキーは"
                    "文字列のリストで書いてください"
                )
            result: dict[str, object] = {}
            for index, key in enumerate(keys, start=1):
                if not isinstance(key, str):
                    raise AslRuntimeError(
                        f"line {line}: dict_from_keys のキーの "
                        f"{index} 番目は文字列で書いてください"
                    )
                if key in result:
                    raise AslRuntimeError(
                        f"line {line}: dict_from_keys のキー "
                        f"'{key}' が重なっています"
                    )
                result[key] = values[1]
            return result
        target = self._require_dict(values[0], line, name)
        if name in ("take_last_entries", "drop_last_entries"):
            # 📖 個数は take_entries / drop_entries と同じく、
            # 要素数より多く指定したらある分だけを返す。
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は "
                    "0 以上で書いてください"
                )
            items = list(target.items())
            if name == "take_last_entries":
                return dict(items[-count:] if count else [])
            return dict(items[:-count] if count else items)
        if name in ("first_entry", "last_entry", "entry_at"):
            # 📖 組は entries / min_entry と同じく key / value の
            # 辞書で返す。位置は添字と同じ 0 始まり。
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空の辞書の{name}は"
                    "取り出せません"
                )
            items = list(target.items())
            if name == "entry_at":
                index = self._require_integer(
                    values[1], line, name, "位置"
                )
                if not 0 <= index < len(items):
                    raise AslRuntimeError(
                        f"line {line}: entry_at の位置は "
                        f"0 から {len(items) - 1} までで"
                        "書いてください"
                    )
                key, value = items[index]
            elif name == "first_entry":
                key, value = items[0]
            else:
                key, value = items[-1]
            return {"key": key, "value": value}
        if name == "filter_key_contains":
            part = values[1]
            if not isinstance(part, str):
                raise AslRuntimeError(
                    f"line {line}: filter_key_contains の"
                    "部分は文字列で書いてください"
                )
            return {
                key: value
                for key, value in target.items()
                if part in key
            }
        if name == "distinct_values":
            # 📖 値の比べ方は == と同じ（1 と 1.0 は同じ、
            # 1 と true は別）。入れ子も中身で比べ、最初に
            # 現れた値を現れた順に残す。
            result_values: list[object] = []
            for value in target.values():
                if not any(
                    self._equal(value, kept, set())
                    for kept in result_values
                ):
                    result_values.append(value)
            return result_values
        if name == "multiply_dicts":
            # 📖 両方とも有限の数値だけの辞書が対象。両方に
            # あるキーだけを掛け、並びは左の順のままにする。
            left = self._numeric_dict_values(target, line, name)
            other = self._require_dict(values[1], line, name)
            right = self._numeric_dict_values(other, line, name)
            result = {}
            for key, value in left.items():
                if key not in right:
                    continue
                total = value * right[key]
                if isinstance(total, float) and not math.isfinite(
                    total
                ):
                    raise AslRuntimeError(
                        f"line {line}: multiply_dicts のキー "
                        f"'{key}' の結果が大きすぎます"
                    )
                result[key] = total
            return result
        numbers = self._numeric_dict_values(target, line, name)
        if name == "clamp_values":
            lower = values[1]
            upper = values[2]
            for label, bound in (("下限", lower), ("上限", upper)):
                if not _is_number(bound) or not math.isfinite(bound):
                    raise AslRuntimeError(
                        f"line {line}: clamp_values の{label}は"
                        "有限の数値で書いてください"
                    )
            if lower > upper:
                raise AslRuntimeError(
                    f"line {line}: clamp_values の下限は上限"
                    "以下で書いてください"
                )
            return {
                key: min(max(value, lower), upper)
                for key, value in numbers.items()
            }
        if name == "round_values":
            # 📖 round_to と同じく十進の形から四捨五入する。
            # 桁数の省略時は 0 で、負の桁数は十の位などへの
            # 丸めになる。
            digits = (
                self._require_integer(values[1], line, name, "桁数")
                if len(values) == 2
                else 0
            )
            if not -100 <= digits <= 100:
                raise AslRuntimeError(
                    f"line {line}: round_values の桁数は "
                    "-100 から 100 までで書いてください"
                )
            return {
                key: self._round_dict_value(value, digits, line)
                for key, value in numbers.items()
            }
        if name == "cumulative_values":
            # 📖 先頭からそのキーまでの合計。並びは元のまま。
            result = {}
            total: int | float = 0
            for key, value in numbers.items():
                total += value
                if isinstance(total, float) and not math.isfinite(
                    total
                ):
                    raise AslRuntimeError(
                        f"line {line}: cumulative_values のキー "
                        f"'{key}' の結果が大きすぎます"
                    )
                result[key] = total
            return result
        # 📖 rank_values は大きい値から 1 位とし、同点は同じ
        # 順位にする。次の順位は同点の個数分だけ飛ばす。
        return {
            key: 1
            + sum(
                1
                for other in numbers.values()
                if other > value
            )
            for key, value in numbers.items()
        }

    def _dict_expansion7_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📖 辞書の拡充 7（Phase 92）。検索・変換・集計のどれも
        # 元の辞書は変えず、新しい辞書・リストや値を返す。
        # 中身の値は参照で受け渡し、形の違う入力は行番号付き
        # 日本語エラーにする。
        target = self._require_dict(values[0], line, name)
        if name == "keys_with_type":
            # 📖 型の名前は filter_type と同じく type_of が返す
            # 日本語の名前で指定する。
            type_name = values[1]
            if type_name not in ("数値", "文字列", "真偽値",
                                 "リスト", "辞書"):
                raise AslRuntimeError(
                    f"line {line}: keys_with_type の型は \"数値\" / "
                    "\"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" の"
                    "どれかで書いてください"
                )
            return [
                key
                for key, value in target.items()
                if self._type_builtin("type_of", value) == type_name
            ]
        if name in ("entry_with_value", "last_entry_with_value",
                    "count_entries_with_value"):
            # 📖 値の比べ方は == と同じ（入れ子は中身で比べ、
            # 1 と 1.0 は同じ、1 と true は別）。見つからない
            # 組は空の辞書で返す。
            matched = [
                (key, value)
                for key, value in target.items()
                if self._equal(value, values[1], set())
            ]
            if name == "count_entries_with_value":
                return len(matched)
            if not matched:
                return {}
            key, value = (
                matched[0]
                if name == "entry_with_value"
                else matched[-1]
            )
            return {"key": key, "value": value}
        if name == "has_duplicate_values":
            # 📖 distinct_values と同じ比べ方で、値の種類が
            # 要素数より少なければ重複がある。空の辞書は
            # 重複なし。
            seen: list[object] = []
            for value in target.values():
                if any(
                    self._equal(value, kept, set()) for kept in seen
                ):
                    return True
                seen.append(value)
            return False
        if name == "swap_keys":
            # 📖 2 つのキーの値を入れ替える。並びは元のまま、
            # 同じキーを 2 回指定したら写しをそのまま返す。
            keys: list[str] = []
            for key in values[1:]:
                if not isinstance(key, str):
                    raise AslRuntimeError(
                        f"line {line}: swap_keys のキーは"
                        "文字列で書いてください"
                    )
                if key not in target:
                    raise AslRuntimeError(
                        f"line {line}: キー '{key}' は"
                        "辞書にありません"
                    )
                keys.append(key)
            result = dict(target)
            result[keys[0]], result[keys[1]] = (
                target[keys[1]],
                target[keys[0]],
            )
            return result
        if name == "move_key":
            # 📖 指定のキーの組を指定の位置（0 始まり）へ移し、
            # 残りの並びはそのまま保つ。
            key = values[1]
            if not isinstance(key, str):
                raise AslRuntimeError(
                    f"line {line}: move_key のキーは"
                    "文字列で書いてください"
                )
            if key not in target:
                raise AslRuntimeError(
                    f"line {line}: キー '{key}' は辞書にありません"
                    f"{_suggestion(key, target)}"
                )
            position = self._require_integer(
                values[2], line, name, "位置"
            )
            if not 0 <= position < len(target):
                raise AslRuntimeError(
                    f"line {line}: move_key の位置は "
                    f"0 から {len(target) - 1} までで"
                    "書いてください"
                )
            items = [
                item for item in target.items() if item[0] != key
            ]
            items.insert(position, (key, target[key]))
            return dict(items)
        if name == "rotate_entries":
            # 📖 rotate と同じく、正の数は末尾の組を先頭へ回す
            # 右回転、負の数はその逆。要素数以上の回転は
            # 一周分を読み飛ばす。
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            items = list(target.items())
            if not items:
                return {}
            shift = count % len(items)
            if shift == 0:
                return dict(items)
            return dict(items[-shift:] + items[:-shift])
        if name == "sort_dict_by_key_length":
            # 📖 向きは sort_dict_by_key と同じく省略・"asc" が
            # 短い順、"desc" が長い順。同じ長さの並びは
            # 元の順のまま。
            descending = self._sort_descending(values, line, name)
            ordered = sorted(
                target.items(),
                key=lambda item: len(item[0]),
                reverse=descending,
            )
            return dict(ordered)
        if name == "divide_dicts":
            # 📖 multiply_dicts と同じく、両方とも有限の数値
            # だけの辞書が対象で、両方にあるキーだけを割る。
            # 並びは左の順のまま、0 では割れない。
            left = self._numeric_dict_values(target, line, name)
            other = self._require_dict(values[1], line, name)
            right = self._numeric_dict_values(other, line, name)
            result: dict[str, object] = {}
            for key, value in left.items():
                if key not in right:
                    continue
                if right[key] == 0:
                    raise AslRuntimeError(
                        f"line {line}: divide_dicts のキー "
                        f"'{key}' は 0 で割れません"
                    )
                total = value / right[key]
                if not math.isfinite(total):
                    raise AslRuntimeError(
                        f"line {line}: divide_dicts のキー "
                        f"'{key}' の結果が大きすぎます"
                    )
                result[key] = total
            return result
        if name == "filter_value_range":
            # 📖 下限と上限は両方とも有限の数値か、両方とも
            # 文字列で書く。対象は sort_dict_by_value と同じく
            # 数値だけ・文字列だけの辞書で、範囲の両端を含む。
            lower, upper = values[1], values[2]
            numeric_bounds = (
                _is_number(lower)
                and math.isfinite(lower)
                and _is_number(upper)
                and math.isfinite(upper)
            )
            text_bounds = isinstance(lower, str) and isinstance(
                upper, str
            )
            if not (numeric_bounds or text_bounds):
                raise AslRuntimeError(
                    f"line {line}: filter_value_range の下限と"
                    "上限は両方とも有限の数値か、両方とも"
                    "文字列で書いてください"
                )
            if lower > upper:
                raise AslRuntimeError(
                    f"line {line}: filter_value_range の下限は"
                    "上限以下で書いてください"
                )
            for key, value in target.items():
                if numeric_bounds:
                    if not _is_number(value) or not math.isfinite(
                        value
                    ):
                        raise AslRuntimeError(
                            f"line {line}: filter_value_range の"
                            f"キー '{key}' の値は有限の数値で"
                            "書いてください"
                        )
                elif not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: filter_value_range の"
                        f"キー '{key}' の値は文字列で"
                        "書いてください"
                    )
            return {
                key: value
                for key, value in target.items()
                if lower <= value <= upper
            }
        # 📖 geometric_mean_values / harmonic_mean_values。
        # 対象は正の有限の数値だけの空でない辞書。幾何平均は
        # 対数の平均から、調和平均は最小値で割ってから求め、
        # 大きすぎる・小さすぎる値でも溢れないようにする。
        numbers = self._numeric_dict_values(target, line, name)
        if not numbers:
            raise AslRuntimeError(
                f"line {line}: 空の辞書の{name}は"
                "求められません"
            )
        for key, value in numbers.items():
            if value <= 0:
                raise AslRuntimeError(
                    f"line {line}: {name} のキー '{key}' の値は"
                    "正の数値で書いてください"
                )
        ordered_values = list(numbers.values())
        if all(
            value == ordered_values[0] for value in ordered_values
        ):
            # 📖 すべて同じ値なら平均もその値。対数を経由する
            # 丸め誤差を避ける（geometric_mean と同じ）。
            return float(ordered_values[0])
        if name == "geometric_mean_values":
            return math.exp(
                math.fsum(math.log(value) for value in numbers.values())
                / len(numbers)
            )
        smallest = min(numbers.values())
        return (
            len(numbers)
            * smallest
            / math.fsum(
                smallest / value for value in numbers.values()
            )
        )
