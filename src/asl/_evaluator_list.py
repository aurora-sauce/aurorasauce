# 🧺 リストと集合の基本操作
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


from ._evaluator_common import AslRuntimeError, _is_number
from .suggestions import suggestion as _suggestion


class _ListMixin:
    """🧺 リストと集合の基本操作。Evaluator のミックスインとして使う。"""

    # 📌 並び替えの指定（Phase 20）
    def _sort_builtin(
        self,
        name: str,
        target: list[object],
        values: list[object],
        line: int,
    ) -> list[object]:
        # 🧺 sort は要素そのもの、sort_by は辞書のキーの値を
        # 比べて並び替える。向きは省略・"asc" で小さい順、
        # "desc" で大きい順。元のリストは変えず、同じ値の
        # 並びは元の順のまま（降順でも安定した並び替え）。
        if name == "sort":
            direction = values[1] if len(values) == 2 else "asc"
            keys = list(target)
            subject = "sort できるのは数値だけか文字列だけのリストです"
        else:
            key = values[1]
            if not isinstance(key, str):
                raise AslRuntimeError(
                    f"line {line}: sort_by のキーは文字列で"
                    "書いてください"
                )
            direction = values[2] if len(values) == 3 else "asc"
            keys = []
            for item in target:
                if not isinstance(item, dict):
                    raise AslRuntimeError(
                        f"line {line}: sort_by できるのは"
                        "辞書だけのリストです"
                    )
                if key not in item:
                    raise AslRuntimeError(
                        f"line {line}: キー '{key}' は辞書にありません"
                        f"{_suggestion(key, item)}"
                    )
                keys.append(item[key])
            subject = (
                "sort_by できるのは、キーの値が数値だけか"
                "文字列だけの辞書のリストです"
            )
        if direction not in ("asc", "desc"):
            raise AslRuntimeError(
                f'line {line}: {name} の向きは "asc" か "desc" で'
                "書いてください"
            )
        if not (
            all(_is_number(item) for item in keys)
            or all(isinstance(item, str) for item in keys)
        ):
            raise AslRuntimeError(f"line {line}: {subject}")
        # 🧺 文字列は文字コード順（辞書式）。降順は reverse で
        # 並び替えるため、同じ値同士は元の順のまま残る
        # （reverse(list) でひっくり返すのとは違う）。
        order = sorted(
            range(len(target)),
            key=lambda index: keys[index],
            reverse=direction == "desc",
        )
        return [target[index] for index in order]

    # 📌 重複除去と集合演算（Phase 21）
    def _set_builtin(
        self,
        name: str,
        target: list[object],
        values: list[object],
        line: int,
    ) -> list[object]:
        # 🧺 比べ方は == と同じ（入れ子は中身で比べ、1 と 1.0 は
        # 同じ、1 と true は別）。並びは最初に現れた順を保ち、
        # 元のリストは変えず新しいリストを返す。中身は元の
        # 要素そのもの（参照で受け渡す既存の流儀）。
        if name == "unique":
            return self._unique_items(target)
        other = self._require_list(values[1], line, name)
        if name == "union":
            # 🧺 左の要素を先に、右にだけある要素を後ろに並べる。
            return self._unique_items([*target, *other])
        if name == "intersection":
            return self._unique_items(
                [
                    item
                    for item in target
                    if self._contains_equal(other, item)
                ]
            )
        if name == "difference":
            return self._unique_items(
                [
                    item
                    for item in target
                    if not self._contains_equal(other, item)
                ]
            )
        # 🧺 symmetric_difference は、どちらか一方にだけある
        # 要素を、左だけのものから右だけのものの順に並べる。
        return [
            *self._unique_items(
                [
                    item
                    for item in target
                    if not self._contains_equal(other, item)
                ]
            ),
            *self._unique_items(
                [
                    item
                    for item in other
                    if not self._contains_equal(target, item)
                ]
            ),
        ]

    # 📌 集計（グループ化・数え上げ）（Phase 22）
    def _aggregate_builtin(
        self,
        name: str,
        target: list[object],
        values: list[object],
        line: int,
    ) -> list[object]:
        # 🧺 tally は値ごとの件数、group_by は辞書リストを
        # キーの値でまとめた要素、count_by はキーごとの件数を
        # 返す。辞書のキーは文字列だけのため、数値や入れ子も
        # そのまま扱えるよう、結果は辞書のリストで返す
        # （tally は value / count、group_by は key / items、
        # count_by は key / count）。並びは最初に現れた順で、
        # 比べ方は == と同じ（1 と 1.0 は同じ、1 と true は別）。
        # 元のリストは変えず、要素は元のものそのもの。
        if name == "tally":
            entries: list[object] = []
            for item in target:
                entry = self._find_entry(entries, "value", item)
                if entry is None:
                    entries.append({"value": item, "count": 1})
                else:
                    entry["count"] += 1
            return entries
        key = self._require_key(values[1], line, name)
        entries = []
        for item in target:
            if not isinstance(item, dict):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "辞書だけのリストです"
                )
            if key not in item:
                raise AslRuntimeError(
                    f"line {line}: キー '{key}' は辞書にありません"
                    f"{_suggestion(key, item)}"
                )
            entry = self._find_entry(entries, "key", item[key])
            if entry is None:
                if name == "group_by":
                    entry = {"key": item[key], "items": []}
                else:
                    entry = {"key": item[key], "count": 0}
                entries.append(entry)
            if name == "group_by":
                entry["items"].append(item)
            else:
                entry["count"] += 1
        return entries

    def _find_entry(
        self, entries: list[object], field: str, wanted: object
    ) -> dict | None:
        # 🧺 集計結果の中から、== と同じ比べ方で合う項目を探す。
        for entry in entries:
            if self._equal(entry[field], wanted, set()):
                return entry
        return None

    def _unique_items(self, items: list[object]) -> list[object]:
        # 🧺 最初に現れた要素だけを、現れた順のまま残す。
        result: list[object] = []
        for item in items:
            if not self._contains_equal(result, item):
                result.append(item)
        return result

    def _contains_equal(
        self, items: list[object], wanted: object
    ) -> bool:
        # 🧺 == と同じ比べ方で含むか確かめる。自分自身を含む
        # リスト・辞書でも止まるよう、比べるたびに組を数え直す。
        return any(
            self._equal(item, wanted, set()) for item in items
        )

    # 📌 リスト操作の拡充（Phase 14）
    def _list_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧺 並び替え・逆順・検索・合計・平均。push / pop と違い、
        # 元のリストは変えず、新しいリストや値を返す（参照で
        # 受け渡した先にも影響しない）。並び替えは数値だけ・
        # 文字列だけのリストで、混ざった型や真偽値・リスト・
        # 辞書の要素は順番を決められないため日本語エラー。
        target = self._require_list(values[0], line, name)
        if name == "reverse":
            return list(reversed(target))
        if name in ("sort", "sort_by"):
            return self._sort_builtin(name, target, values, line)
        if name in (
            "unique",
            "union",
            "intersection",
            "difference",
            "symmetric_difference",
        ):
            return self._set_builtin(name, target, values, line)
        if name in ("tally", "group_by", "count_by"):
            return self._aggregate_builtin(name, target, values, line)
        if name == "index_of":
            # 🧺 最初に見つかった位置（0 始まり）。無ければ -1。
            # 比べ方は == と同じ（中身の比較、1 と true は別）。
            for position, item in enumerate(target):
                if self._equal(item, values[1], set()):
                    return position
            return -1
        # 🧺 ここから先は合計と平均。要素は数値だけ（真偽値は除く）。
        for item in target:
            if not _is_number(item):
                raise AslRuntimeError(
                    f"line {line}: {name} できるのは"
                    "数値だけのリストです"
                )
        if name == "average" and not target:
            raise AslRuntimeError(
                f"line {line}: 空のリストの平均は求められません"
            )
        try:
            # 🧺 小数の合計は統計と同じく math.fsum 経由で求め、
            # Python の版で末尾の桁がずれないようにする。
            total = self._sum_statistic(target)
        except OverflowError:
            # 🧺 巨大な整数と小数の混合など、float 化できない合計。
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
        if name == "sum":
            # 🧺 空のリストの合計は 0。整数だけなら整数のまま。
            return total
        try:
            return total / len(target)
        except OverflowError:
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None
